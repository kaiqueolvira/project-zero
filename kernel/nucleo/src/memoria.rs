//! Memória física e virtual do kernel (spec K03, parte básica).

use crate::celula::Celula;
use crate::cpu;
use basculante_comum::entrega::*;
use basculante_comum::paginas::{self, *};
use basculante_comum::quadros::Quadros;
use basculante_comum::PAGINA;

/// Área em que ficam os registradores dos dispositivos, sem cache.
const DISPOSITIVOS: u64 = 0xffff_d000_0000_0000;
/// Pilhas do kernel, uma por thread, com espaço vazio entre elas.
pub const PILHAS: u64 = 0xffff_c000_0000_0000;
/// Primeiro endereço que nunca pertence a um programa.
pub const FIM_DO_USUARIO: u64 = 0x7fff_ffff_f000;
/// Quadros que programas não podem gastar, para o kernel continuar funcionando.
const RESERVA: u64 = 1024;

pub struct Gerente {
    quadros: Quadros<'static>,
    pub raiz: u64,
}

static GERENTE: Celula<Option<Gerente>> = Celula::nova(None);

/// Acesso exclusivo ao gerente de memória.
pub fn com<R>(f: impl FnOnce(&mut Gerente) -> R) -> R {
    GERENTE.com(|g| f(g.as_mut().expect("memória ainda não iniciada")))
}

/// Endereço do espelho para uma posição física.
pub fn espelho(fisico: u64) -> *mut u8 {
    (ESPELHO + fisico) as *mut u8
}

impl Memoria for Gerente {
    fn ler(&self, tabela: u64, i: usize) -> u64 {
        // SAFETY: só recebe tabelas de páginas do kernel, que o espelho cobre; `i` < 512.
        unsafe { espelho(tabela).cast::<u64>().add(i).read_volatile() }
    }
    fn gravar(&mut self, tabela: u64, i: usize, v: u64) {
        // SAFETY: como em `ler`.
        unsafe { espelho(tabela).cast::<u64>().add(i).write_volatile(v) }
    }
    fn nova_tabela(&mut self) -> Option<u64> {
        self.quadro()
    }
}

impl Gerente {
    /// Um quadro zerado.
    pub fn quadro(&mut self) -> Option<u64> {
        let e = self.quadros.pegar()? * PAGINA;
        // SAFETY: o quadro estava livre e está no espelho.
        unsafe { espelho(e).write_bytes(0, PAGINA as usize) };
        Some(e)
    }

    pub fn devolver(&mut self, e: u64) {
        assert!(self.quadros.liberar(e / PAGINA), "quadro {e:#x} devolvido duas vezes");
    }

    pub fn livres(&self) -> u64 {
        self.quadros.livres()
    }

    /// Quadro para um programa, respeitando a reserva do kernel.
    pub fn quadro_de_usuario(&mut self) -> Option<u64> {
        if self.livres() > RESERVA { self.quadro() } else { None }
    }

    /// Quadros vizinhos, sem zerar. Devolve o endereço físico.
    pub fn seguidos(&mut self, n: u64) -> Option<u64> {
        self.quadros.pegar_seguidos(n).map(|q| q * PAGINA)
    }

    /// Tabela nova, com o kernel mapeado e a metade baixa vazia.
    pub fn novo_espaco(&mut self) -> Option<u64> {
        let r = self.quadro_de_usuario()?;
        for i in 256..512 {
            let v = self.ler(self.raiz, i);
            self.gravar(r, i, v);
        }
        Some(r)
    }

    /// Devolve toda a memória da metade baixa e a própria tabela, que não pode estar em uso.
    pub fn liberar_espaco(&mut self, raiz: u64) {
        assert!(raiz != self.raiz && raiz != cpu::tabela_de_paginas(), "espaço em uso");
        for i in 0..256 {
            self.liberar_ramo(raiz, i, 3);
        }
        self.devolver(raiz);
    }

    /// `nivel` é o da tabela que contém o item; programas só têm páginas de 4 KiB.
    fn liberar_ramo(&mut self, tabela: u64, i: usize, nivel: u32) {
        let e = self.ler(tabela, i);
        if e & PRESENTE == 0 {
            return;
        }
        let abaixo = e & 0x000f_ffff_ffff_f000;
        if nivel > 0 {
            for j in 0..512 {
                self.liberar_ramo(abaixo, j, nivel - 1);
            }
        }
        self.devolver(abaixo);
    }

    /// Página nova e zerada em um programa. Devolve o endereço físico.
    pub fn pagina_de_usuario(&mut self, raiz: u64, e: u64, opcoes: u64) -> Option<u64> {
        let q = self.quadro_de_usuario()?;
        if e >= FIM_DO_USUARIO || mapear(self, raiz, e, q, opcoes | USUARIO).is_err() {
            self.devolver(q);
            return None;
        }
        Some(q)
    }

    /// Chama `f` para cada pedaço, já traduzido, de um trecho que o programa pode acessar.
    /// Nunca toca no endereço do programa: usa o espelho.
    fn pedacos(
        &self,
        raiz: u64,
        inicio: u64,
        tamanho: usize,
        gravar: bool,
        mut f: impl FnMut(*mut u8, usize, usize),
    ) -> Option<()> {
        let fim = inicio.checked_add(tamanho as u64).filter(|f| *f <= FIM_DO_USUARIO)?;
        let traduz = |e| {
            traduzir(self, raiz, e).filter(|t| t.usuario && (t.gravavel || !gravar))
        };
        // Confere tudo antes, para nunca copiar só uma parte.
        let paginas = || (inicio / PAGINA * PAGINA..fim).step_by(PAGINA as usize);
        paginas().try_for_each(|p| traduz(p).map(|_| ()))?;
        for p in paginas() {
            let de = p.max(inicio);
            let n = (p + PAGINA).min(fim) - de;
            f(espelho(traduz(de)?.fisico), (de - inicio) as usize, n as usize);
        }
        Some(())
    }
}

/// Monta o controle de quadros e abandona o mapeamento baixo deixado pelo boot.
pub fn iniciar(e: &Entrega) -> Result<(), &'static str> {
    let n = (e.total_regioes as usize).min(MAXIMO_REGIOES);
    let regioes = &e.regioes[..n];
    // Só o que o espelho alcança e acima de 1 MiB, que guarda restos do firmware.
    let livres = || {
        regioes.iter().filter(|r| r.tipo == REGIAO_LIVRE).filter_map(|r| {
            let fim = r.inicio.checked_add(r.paginas.checked_mul(PAGINA)?)?;
            let (i, f) = (r.inicio.max(1 << 20), fim.min(e.limite_espelho));
            (i < f).then_some((i, f))
        })
    };
    let total = livres().map(|(_, f)| f).max().ok_or("nenhuma memória livre")? / PAGINA;
    let palavras = Quadros::palavras(total);
    let bytes = (palavras as u64 * 8).next_multiple_of(PAGINA);
    let (lugar, _) =
        livres().find(|(i, f)| f - i >= bytes).ok_or("sem espaço para o mapa de memória")?;
    // SAFETY: trecho livre segundo o firmware, do tamanho certo, dentro do espelho e retirado da
    // lista logo abaixo.
    let mapa = unsafe {
        espelho(lugar).write_bytes(0, bytes as usize);
        core::slice::from_raw_parts_mut(espelho(lugar).cast::<u64>(), palavras)
    };
    let mut quadros = Quadros::novo(mapa, total);
    for (i, f) in livres() {
        for q in i / PAGINA..f / PAGINA {
            quadros.liberar(q);
        }
    }
    for q in lugar / PAGINA..(lugar + bytes) / PAGINA {
        quadros.ocupar(q);
    }

    let mut g = Gerente { quadros, raiz: cpu::tabela_de_paginas() };
    g.gravar(g.raiz, 0, 0);
    // SAFETY: mesma tabela; recarregar esquece as traduções baixas. Kernel, pilha e entrega
    // estão na metade alta.
    unsafe { cpu::trocar_tabela(g.raiz) };
    cpu::proteger_escrita();
    // Esta parte da tabela raiz é copiada para cada programa, então precisa existir desde já.
    let raiz = g.raiz;
    let t = g.nova_tabela().ok_or("sem memória para as pilhas")?;
    g.gravar(raiz, (PILHAS >> 39 & 511) as usize, t | PRESENTE | GRAVAVEL);
    GERENTE.com(|x| *x = Some(g));
    Ok(())
}

/// Mapeia registradores de dispositivo, sem cache, e devolve o endereço virtual.
pub fn mapear_dispositivo(fisico: u64, tamanho: u64) -> Result<u64, paginas::Erro> {
    let inicio = fisico / PAGINA * PAGINA;
    com(|g| {
        for p in (inicio..fisico + tamanho).step_by(PAGINA as usize) {
            let raiz = g.raiz;
            let opcoes = GRAVAVEL | SEM_CACHE | NAO_EXECUTAVEL;
            match mapear(g, raiz, DISPOSITIVOS + p, p, opcoes) {
                // Repetir é normal: dois registradores podem dividir a página.
                Ok(()) | Err(paginas::Erro::JaMapeado) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(DISPOSITIVOS + fisico)
    })
}

/// Copia de um programa. `None` se ele não pode ler o trecho inteiro.
pub fn copiar_do_usuario(raiz: u64, de: u64, para: &mut [u8]) -> Option<()> {
    let destino = para.as_mut_ptr();
    com(|g| {
        g.pedacos(raiz, de, para.len(), false, |p, i, n| {
            // SAFETY: `p` tem `n` bytes no espelho e `i + n` cabe em `para`.
            unsafe { core::ptr::copy_nonoverlapping(p, destino.add(i), n) }
        })
    })
}

/// Copia para um programa. `None` se ele não pode gravar no trecho inteiro.
pub fn copiar_ao_usuario(raiz: u64, para: u64, de: &[u8]) -> Option<()> {
    com(|g| {
        g.pedacos(raiz, para, de.len(), true, |p, i, n| {
            // SAFETY: como acima, no sentido contrário.
            unsafe { core::ptr::copy_nonoverlapping(de.as_ptr().add(i), p, n) }
        })
    })
}

/// Prova básica: mapear, usar e desmapear. Devolve o que deu errado.
pub fn testar() -> Result<(), &'static str> {
    const AQUI: u64 = 0xffff_e000_0000_0000;
    let quadro = com(|g| {
        let q = g.quadro().ok_or("sem quadro livre")?;
        let raiz = g.raiz;
        mapear(g, raiz, AQUI, q, GRAVAVEL | NAO_EXECUTAVEL).map_err(|_| "não mapeou")?;
        Ok::<_, &str>(q)
    })?;
    // SAFETY: página recém-mapeada e quadro nosso; as duas formas de acesso são voláteis.
    let visto = unsafe {
        (AQUI as *mut u64).write_volatile(0x1234_5678_9abc_def0);
        espelho(quadro).cast::<u64>().read_volatile()
    };
    if visto != 0x1234_5678_9abc_def0 {
        return Err("a escrita não chegou ao quadro certo");
    }
    com(|g| {
        let raiz = g.raiz;
        if desmapear(g, raiz, AQUI) != Ok(quadro) || traduzir(g, raiz, AQUI).is_some() {
            return Err("não desmapeou");
        }
        cpu::esquecer_pagina(AQUI);
        let antes = g.livres();
        g.devolver(quadro);
        // Código do kernel nunca é gravável; dados nunca são executáveis.
        let codigo = traduzir(g, raiz, testar as *const () as u64).ok_or("código sem tradução")?;
        let dados = traduzir(g, raiz, &raw const GERENTE as u64).ok_or("dados sem tradução")?;
        if codigo.gravavel || !codigo.executavel || !dados.gravavel || dados.executavel {
            return Err("permissões erradas no kernel");
        }
        if traduzir(g, raiz, 0x10_0000).is_some() {
            return Err("sobrou mapeamento baixo do boot");
        }
        if g.livres() != antes + 1 { Err("contagem de quadros errada") } else { Ok(()) }
    })
}

/// Endereço físico de algo que está no espelho.
pub fn fisico<T>(p: *const T) -> u64 {
    p as u64 - ESPELHO
}
