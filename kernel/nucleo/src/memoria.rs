//! Memória física e virtual do kernel (spec K03, parte básica).

use crate::celula::Celula;
use crate::cpu;
use basculante_comum::entrega::*;
use basculante_comum::paginas::{self, *};
use basculante_comum::quadros::Quadros;
use basculante_comum::PAGINA;

/// Área em que ficam os registradores dos dispositivos, sem cache.
const DISPOSITIVOS: u64 = 0xffff_d000_0000_0000;
/// Pilhas do kernel, uma por thread, com espaço vazio entre elas. Nunca são desfeitas: quem
/// termina deixa a sua para a próxima.
pub const PILHAS: u64 = 0xffff_c000_0000_0000;
/// Programas usam endereços deste até antes de `FIM_DO_USUARIO`.
pub const INICIO_DO_USUARIO: u64 = 0x1_0000;
pub const FIM_DO_USUARIO: u64 = 0x7fff_ffff_0000;
/// Quadros que programas não podem gastar, para o kernel continuar funcionando.
pub const RESERVA: u64 = 1024;

pub struct Gerente {
    quadros: Quadros<'static>,
    pub total: u64,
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

    /// Devolve as tabelas da metade baixa, que não podem estar em uso nem ter mais páginas.
    pub fn liberar_tabelas(&mut self, raiz: u64) {
        assert!(raiz != self.raiz && raiz != cpu::tabela_de_paginas(), "espaço em uso");
        for i in 0..256 {
            self.liberar_ramo(raiz, i, 3);
        }
        self.devolver(raiz);
    }

    /// `nivel` é o da tabela que contém o item.
    fn liberar_ramo(&mut self, tabela: u64, i: usize, nivel: u32) {
        let e = self.ler(tabela, i);
        if nivel == 0 {
            assert!(e == 0, "página esquecida em um espaço liberado");
            return;
        }
        if e & PRESENTE == 0 {
            return;
        }
        let abaixo = e & ENDERECO;
        for j in 0..512 {
            self.liberar_ramo(abaixo, j, nivel - 1);
        }
        self.devolver(abaixo);
    }

    /// Item da tabela de um programa; zero se nunca foi escrito.
    pub fn item(&mut self, raiz: u64, e: u64) -> u64 {
        folha(self, raiz, e, false).map_or(0, |(t, i)| self.ler(t, i))
    }

    /// Grava o item, criando as tabelas que faltarem. Quem chama limpa o cache de tradução.
    pub fn por_item(&mut self, raiz: u64, e: u64, v: u64) -> bool {
        let Some((t, i)) = folha(self, raiz, e, true) else { return false };
        self.gravar(t, i, v);
        true
    }

    /// Passa por todos os itens não vazios do trecho e grava o que `f` devolver.
    pub fn percorrer(
        &mut self,
        raiz: u64,
        inicio: u64,
        fim: u64,
        f: &mut dyn FnMut(&mut Self, u64, u64) -> u64,
    ) {
        self.percorrer_ramo(raiz, 3, 0, inicio, fim, f);
    }

    fn percorrer_ramo(
        &mut self,
        tabela: u64,
        nivel: u32,
        base: u64,
        inicio: u64,
        fim: u64,
        f: &mut dyn FnMut(&mut Self, u64, u64) -> u64,
    ) {
        let cobre = PAGINA << (9 * nivel);
        let de = (inicio.max(base) - base) / cobre;
        for i in de..512 {
            let aqui = base + i * cobre;
            if aqui >= fim {
                break;
            }
            let e = self.ler(tabela, i as usize);
            if nivel > 0 {
                if e & PRESENTE != 0 {
                    self.percorrer_ramo(e & ENDERECO, nivel - 1, aqui, inicio, fim, f);
                }
            } else if e != 0 {
                let novo = f(self, aqui, e);
                if novo != e {
                    self.gravar(tabela, i as usize, novo);
                }
            }
        }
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

    let mut g = Gerente { quadros, total, raiz: cpu::tabela_de_paginas() };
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

/// Se está no espelho, como tudo o que o monte entrega. Pilhas e constantes do kernel não estão.
pub fn no_espelho<T>(p: *const T) -> bool {
    (ESPELHO..PILHAS).contains(&(p as u64))
}

/// Endereço físico de algo que está no espelho.
pub fn fisico<T>(p: *const T) -> u64 {
    assert!(no_espelho(p), "endereço fora do espelho dado a um dispositivo");
    p as u64 - ESPELHO
}
