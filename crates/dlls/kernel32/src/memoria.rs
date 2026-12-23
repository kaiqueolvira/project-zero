//! Memória virtual: reservas, proteção, guardas e consultas. Requisitos em `specs/A03/SPEC.md`.
//!
//! Uma tabela só guarda tudo o que o programa enxerga como reserva: memória comum, módulos e
//! vistas de arquivos. O resto do processo é do hospedeiro e aparece pelo que ele informa.

use crate::mapas::Mapa;
use crate::*;
use basculante_plataforma::{paginas, proteger, regiao, Permissao, PAGINA};
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

pub const PASSO: usize = 0x1_0000;
const MENOR_ENDERECO: usize = PASSO;
pub const MAIOR_ENDERECO: usize = 0x7fff_fffe_ffff;

const SEM_ACESSO: u32 = 1;
pub const GUARDA: u32 = 0x100;
const SEM_CACHE: u32 = 0x200;
const COMBINADA: u32 = 0x400;
/// Página reservada, ainda sem memória.
pub const VAZIA: u32 = 0;

/// Um valor por página, guardado só onde muda.
#[derive(Debug, Clone)]
pub struct Trechos {
    mudancas: Vec<(usize, u32)>,
    fim: usize,
}

impl Trechos {
    pub fn novo(paginas: usize, valor: u32) -> Self {
        Self {
            mudancas: vec![(0, valor)],
            fim: paginas,
        }
    }

    fn de(valores: &[u32]) -> Self {
        let muda = |i: &usize| *i == 0 || valores[*i] != valores[*i - 1];
        Self {
            mudancas: (0..valores.len())
                .filter(muda)
                .map(|i| (i, valores[i]))
                .collect(),
            fim: valores.len(),
        }
    }

    /// Valor da página e a primeira página depois dela com outro valor.
    pub fn em(&self, pagina: usize) -> (usize, u32) {
        let i = self.mudancas.partition_point(|(p, _)| *p <= pagina);
        let fim = self.mudancas.get(i).map_or(self.fim, |(p, _)| *p);
        (fim, self.mudancas[i - 1].1)
    }

    pub fn partes(&self, faixa: Range<usize>) -> Vec<(Range<usize>, u32)> {
        let mut lista = Vec::new();
        let mut p = faixa.start;
        while p < faixa.end {
            let (fim, valor) = self.em(p);
            let fim = fim.min(faixa.end);
            lista.push((p..fim, valor));
            p = fim;
        }
        lista
    }

    pub fn trocar(&mut self, faixa: Range<usize>, valor: u32) {
        if faixa.is_empty() {
            return;
        }
        let depois = (faixa.end < self.fim).then(|| self.em(faixa.end).1);
        let i = self.mudancas.partition_point(|(p, _)| *p < faixa.start);
        let f = self.mudancas.partition_point(|(p, _)| *p <= faixa.end);
        let comeca = i == 0 || self.mudancas[i - 1].1 != valor;
        let comeco = comeca.then_some((faixa.start, valor));
        let resto = depois.filter(|d| *d != valor).map(|d| (faixa.end, d));
        self.mudancas.splice(i..f, comeco.into_iter().chain(resto));
    }
}

/// De onde vem a memória de uma reserva.
pub enum Origem {
    Privada,
    /// Módulo. Verdadeiro se dá para saber quais páginas já foram escritas.
    Imagem(bool),
    Vista {
        mapa: Arc<Mapa>,
        posicao: u64,
        /// O que o programa grava fica só na vista.
        copia: bool,
    },
}

pub struct Reserva {
    pub base: usize,
    pub tamanho: usize,
    /// Proteção pedida na reserva.
    pub original: u32,
    pub origem: Origem,
    /// Proteção de cada página, com os números do Windows, ou `VAZIA`.
    pub trechos: Trechos,
    /// 1 nas páginas presas por `VirtualLock`.
    presas: Trechos,
    /// 1 nas páginas cujo conteúdo o programa disse que pode se perder.
    desprezadas: Trechos,
    /// 1 nas páginas que ganharam memória junto com a reserva e não mudaram de proteção depois.
    intactas: Trechos,
    /// Endereços depois do fim que ninguém mais pode usar, para completar o bloco de 64 KB.
    sobra: usize,
}

pub type Tabela = BTreeMap<usize, Reserva>;
static TABELA: Mutex<Tabela> = Mutex::new(BTreeMap::new());

pub fn tabela() -> MutexGuard<'static, Tabela> {
    TABELA.lock().unwrap_or_else(|e| e.into_inner())
}

/// Reserva que contém o endereço.
pub fn achar(t: &mut Tabela, endereco: usize) -> Option<&mut Reserva> {
    let (_, r) = t.range_mut(..=endereco).next_back()?;
    (endereco - r.base < r.tamanho).then_some(r)
}

/// Se o endereço é da sobra de uma reserva, até onde ela vai. Para o programa, está livre.
fn fim_da_sobra(t: &Tabela, endereco: usize) -> Option<usize> {
    let (_, r) = t.range(..=endereco).next_back()?;
    let fim = r.base + r.tamanho + r.sobra;
    (endereco < fim && endereco >= r.base + r.tamanho).then_some(fim)
}

/// Proteção de cópia: 8 vira 4 e 0x80 vira 0x40 quando a página é escrita.
fn de_copia(valor: u32) -> bool {
    matches!(valor & 0xff, 8 | 0x80)
}

/// O que o hospedeiro deve deixar fazer. Página com guarda não deixa nada, até o primeiro toque.
pub fn permissao(valor: u32) -> Permissao {
    let nivel = match valor & 0xff {
        _ if valor & GUARDA != 0 => 0,
        // Página só de execução também pode ser lida, como no Windows.
        0x10 => 2,
        v => v | v >> 4,
    };
    Permissao {
        ler: nivel & 0xe != 0,
        gravar: nivel & 0xc != 0,
        executar: valor & GUARDA == 0 && valor & 0xf0 != 0,
    }
}

/// Endereços sem memória para uma reserva nova: o começo e a sobra até completar 64 KB.
pub fn separar(lugar: Option<usize>, tamanho: usize) -> Option<(usize, usize)> {
    let sobra = tamanho.checked_next_multiple_of(PASSO)? - tamanho;
    if lugar.is_none() {
        let base = paginas::reservar_espaco(None, tamanho + sobra, PASSO)?;
        return Some((base, sobra));
    }
    let base = paginas::reservar_espaco(lugar, tamanho, PASSO)?;
    // Se o hospedeiro já usa a sobra, a reserva vale assim mesmo.
    let fim = (sobra > 0).then(|| base + tamanho);
    let tem = fim.is_some_and(|f| paginas::reservar_espaco(Some(f), sobra, PAGINA).is_some());
    Some((base, if tem { sobra } else { 0 }))
}

/// Como a proteção aparece para o programa.
fn visivel(valor: u32) -> u32 {
    if valor & 0xff == SEM_ACESSO {
        SEM_ACESSO
    } else {
        valor
    }
}

impl Reserva {
    pub fn com_sobra(mut self, sobra: usize) -> Self {
        self.sobra = sobra;
        self
    }

    /// Devolve os endereços ao sistema.
    ///
    /// # Safety
    /// A reserva precisa estar saindo da tabela a pedido do programa.
    pub unsafe fn devolver(&self) {
        // SAFETY: garantido por quem chama; a sobra é desta reserva.
        unsafe { paginas::soltar(self.base, self.tamanho + self.sobra) };
    }

    pub fn nova(base: usize, tamanho: usize, original: u32, origem: Origem, valor: u32) -> Self {
        let paginas = tamanho / PAGINA;
        Self {
            base,
            tamanho,
            original,
            origem,
            trechos: Trechos::novo(paginas, valor),
            presas: Trechos::novo(paginas, 0),
            desprezadas: Trechos::novo(paginas, 0),
            intactas: Trechos::novo(paginas, 0),
            sobra: 0,
        }
    }

    fn enderecos(&self, faixa: &Range<usize>) -> Range<usize> {
        self.base + faixa.start * PAGINA..self.base + faixa.end * PAGINA
    }

    /// Anota as páginas de cópia que já foram escritas.
    fn atualizar(&mut self, faixa: Range<usize>) {
        for (parte, valor) in self.trechos.partes(faixa) {
            if !de_copia(valor) {
                continue;
            }
            let escrita = valor & !0xff | (valor & 0xff) >> 1;
            let copiadas = paginas::copiadas(self.enderecos(&parte));
            for (p, copiada) in parte.zip(copiadas) {
                if copiada {
                    self.trechos.trocar(p..p + 1, escrita);
                }
            }
        }
    }

    /// Aplica a proteção no hospedeiro e na tabela.
    pub fn mudar(&mut self, faixa: Range<usize>, valor: u32) -> Result<(), u32> {
        if faixa.is_empty() {
            return Ok(());
        }
        let p = permissao(valor);
        let aplicar = |e: Range<usize>| {
            // SAFETY: o trecho está dentro de uma reserva do programa, que responde por ele.
            unsafe { proteger(e.start, e.len(), p) }.map_err(|_| ERRO_SEM_LIMITE)
        };
        let troca = de_copia(valor)
            || self
                .trechos
                .partes(faixa.clone())
                .iter()
                .any(|(_, v)| de_copia(*v));
        match &self.origem {
            Origem::Vista {
                mapa,
                posicao,
                copia: false,
            } if troca => {
                // Só as páginas sem cópia própria mudam de lado; as outras têm conteúdo único.
                let copiadas = paginas::copiadas(self.enderecos(&faixa));
                for (i, copiada) in copiadas.into_iter().enumerate() {
                    let pagina = faixa.start + i;
                    let e = self.enderecos(&(pagina..pagina + 1));
                    if copiada {
                        aplicar(e)?;
                        continue;
                    }
                    let onde = posicao + (pagina * PAGINA) as u64;
                    // SAFETY: a página é desta vista e continua mostrando o mesmo arquivo.
                    unsafe {
                        paginas::ver_arquivo(
                            e.start,
                            PAGINA,
                            &mapa.arquivo,
                            onde,
                            de_copia(valor),
                            p,
                        )
                    }
                    .map_err(|_| ERRO_SEM_LIMITE)?;
                }
            }
            _ => aplicar(self.enderecos(&faixa))?,
        }
        self.trechos.trocar(faixa, valor);
        Ok(())
    }

    /// Como a proteção pedida fica nesta reserva, se ela for aceita. `velha` é a da primeira
    /// página do trecho, ou `VAZIA` se ela ainda não tem memória.
    fn adaptar(&self, valor: u32, velha: u32) -> Option<u32> {
        const DE_CACHE: u32 = SEM_CACHE | COMBINADA;
        let base = valor & 0xff;
        match &self.origem {
            Origem::Privada if de_copia(valor) => None,
            Origem::Privada => {
                // Medido: a opção de cache é a da reserva, e com ela a guarda se perde.
                let cache = self.original & DE_CACHE;
                if cache == COMBINADA && base >= 0x10 {
                    return None;
                }
                // Página sem acesso não guarda a guarda: vale a da reserva.
                let velha = match velha {
                    VAZIA | SEM_ACESSO => self.original,
                    v => v,
                };
                Some(match cache {
                    _ if base == SEM_ACESSO => SEM_ACESSO,
                    0 if valor & COMBINADA != 0 => base | velha & GUARDA,
                    0 => valor & !DE_CACHE,
                    _ => base | cache,
                })
            }
            // Medido: módulo não aceita as opções de cache.
            Origem::Imagem(_) if valor & DE_CACHE != 0 => None,
            Origem::Imagem(conta) => match base {
                4 | 0x40 if *conta => Some(valor + base),
                8 | 0x80 if !conta => Some(valor - base / 2),
                _ => Some(valor),
            },
            Origem::Vista { .. } => {
                // A opção de cache é do mapeamento inteiro.
                let valor = valor | self.original & DE_CACHE;
                let original = self.original & 0xff;
                let executa = base < 0x10 || original >= 0x10;
                let grava = !matches!(base, 4 | 0x40) || matches!(original, 4 | 0x40);
                (base == 1 || original != 1 && executa && grava).then_some(valor)
            }
        }
    }

    fn tipo(&self) -> u32 {
        match self.origem {
            Origem::Privada => 0x2_0000,
            Origem::Vista { .. } => 0x4_0000,
            Origem::Imagem(_) => 0x100_0000,
        }
    }

    /// Páginas que cobrem o trecho, se ele couber na reserva.
    fn paginas(&self, endereco: usize, tamanho: usize) -> Option<Range<usize>> {
        let inicio = endereco.checked_sub(self.base)?;
        let fim = inicio.checked_add(tamanho)?;
        (fim <= self.tamanho).then(|| inicio / PAGINA..fim.div_ceil(PAGINA))
    }

    fn tem_vazia(&self, faixa: &Range<usize>) -> bool {
        let partes = self.trechos.partes(faixa.clone());
        partes.iter().any(|(_, v)| *v == VAZIA)
    }
}

/// `conta` diz se dá para saber quais páginas do módulo já foram escritas.
pub fn incluir(base: usize, protecoes: &[u32], conta: bool) {
    const ORIGINAL_DE_IMAGEM: u32 = 0x80;
    let tamanho = protecoes.len() * PAGINA;
    let origem = Origem::Imagem(conta);
    let mut r = Reserva::nova(base, tamanho, ORIGINAL_DE_IMAGEM, origem, VAZIA);
    r.trechos = Trechos::de(protecoes);
    tabela().insert(base, r);
}

pub fn retirar(base: usize) {
    tabela().remove(&base);
}

/// Confere a forma da proteção. O erro 50 é o dos bits que só servem para áreas protegidas.
fn conferir_forma(protecao: u32) -> Result<(), u32> {
    const DE_AREA_PROTEGIDA: u32 = 0x1_f800;
    const SEM_CONTROLE_DE_SALTO: u32 = 0x4000_0000;
    let (base, extra) = (protecao & 0xff, protecao & !0xff);
    if extra & DE_AREA_PROTEGIDA != 0 {
        return Err(ERRO_PEDIDO_SEM_SUPORTE);
    }
    let serve = match extra {
        0 => true,
        GUARDA | SEM_CACHE => base != SEM_ACESSO,
        COMBINADA => matches!(base, 2 | 4 | 8),
        SEM_CONTROLE_DE_SALTO => base >= 0x10,
        _ => false,
    };
    (base.is_power_of_two() && serve)
        .then_some(())
        .ok_or(ERRO_PARAMETRO_INVALIDO)
}

/// Quanto o sistema promete no total: a memória mais a troca em disco.
pub fn limite() -> u64 {
    static LIMITE: OnceLock<u64> = OnceLock::new();
    *LIMITE.get_or_init(|| {
        let q = paginas::quantidades();
        q.total + q.troca
    })
}

const DAR_MEMORIA: u32 = 0x1000;
const RESERVAR: u32 = 0x2000;
const DEVOLVER_MEMORIA: u32 = 0x4000;
const SOLTAR: u32 = 0x8000;
const DESPREZAR: u32 = 0x8_0000;
const NAO_DESPREZAR: u32 = 0x100_0000;

fn conferir_tipo(tipo: u32) -> bool {
    const DO_ALTO: u32 = 0x10_0000;
    const VIGIAR_ESCRITA: u32 = 0x20_0000;
    const FISICA: u32 = 0x40_0000;
    // Aceitos sem efeito, medidos com 0x3000.
    const SEM_EFEITO: u32 = 0x80_0001;
    let resto = tipo & !(DO_ALTO | VIGIAR_ESCRITA | FISICA | SEM_EFEITO);
    match resto {
        DAR_MEMORIA => tipo & (VIGIAR_ESCRITA | FISICA) == 0,
        RESERVAR => true,
        0x3000 => tipo & FISICA == 0,
        DESPREZAR | NAO_DESPREZAR => tipo == resto,
        _ => false,
    }
}

/// O programa diz que o conteúdo pode se perder, ou pede de volta. Só valem as páginas inteiras
/// dentro do trecho. Aqui nada se perde, então a volta só falha para o que não foi desprezado.
fn desprezar(endereco: usize, fim: usize, perde: bool) -> Result<usize, u32> {
    let inicio = endereco.next_multiple_of(PAGINA);
    let fim = fim / PAGINA * PAGINA;
    let mut t = tabela();
    let r = achar(&mut t, inicio).filter(|_| inicio < fim);
    let r = r.ok_or(ERRO_ENDERECO_INVALIDO)?;
    let faixa = r.paginas(inicio, fim - inicio);
    let faixa = faixa.ok_or(ERRO_ENDERECO_INVALIDO)?;
    if matches!(r.origem, Origem::Imagem(_)) {
        return Err(ERRO_ARQUIVO_MAPEADO);
    }
    let partes = r.desprezadas.partes(faixa.clone());
    r.desprezadas.trocar(faixa.clone(), u32::from(perde));
    r.intactas.trocar(faixa, 0);
    if !perde && partes.iter().any(|(_, v)| *v == 0) {
        return Err(ERRO_OCUPADO);
    }
    Ok(inicio)
}

fn alocar(endereco: usize, tamanho: usize, tipo: u32, protecao: u32) -> Result<usize, u32> {
    let fim = endereco.checked_add(tamanho);
    let fim = fim.filter(|f| *f <= MAIOR_ENDERECO + 1);
    let Some(fim) = fim.filter(|_| tamanho > 0 && (endereco == 0 || endereco >= MENOR_ENDERECO))
    else {
        return Err(ERRO_PARAMETRO_INVALIDO);
    };
    if !conferir_tipo(tipo) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    conferir_forma(protecao)?;
    let protecao = protecao & 0xfff;
    if tipo & (DESPREZAR | NAO_DESPREZAR) != 0 {
        return desprezar(endereco, fim, tipo == DESPREZAR);
    }
    let mut t = tabela();
    if tipo & RESERVAR == 0 && endereco != 0 {
        let inicio = endereco / PAGINA * PAGINA;
        let r = achar(&mut t, endereco).ok_or(ERRO_ENDERECO_INVALIDO)?;
        let faixa = r.paginas(inicio, fim - inicio);
        let faixa = faixa.ok_or(ERRO_ENDERECO_INVALIDO)?;
        if matches!(r.origem, Origem::Imagem(_)) {
            return Err(ERRO_NEGADO);
        }
        let velha = r.trechos.em(faixa.start).1;
        let valor = r.adaptar(protecao, velha);
        let valor = valor.ok_or(ERRO_PARAMETRO_INVALIDO)?;
        if tamanho as u64 > limite() {
            return Err(ERRO_SEM_LIMITE);
        }
        r.atualizar(faixa.clone());
        r.mudar(faixa.clone(), valor)?;
        r.desprezadas.trocar(faixa.clone(), 0);
        r.intactas.trocar(faixa.clone(), 0);
        if let Origem::Vista { mapa, posicao, .. } = &r.origem {
            let (mapa, posicao) = (mapa.clone(), *posicao);
            mapas::dar_memoria(&mut t, &mapa, posicao, faixa);
        }
        return Ok(inicio);
    }
    if de_copia(protecao) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let usa = tipo & DAR_MEMORIA != 0;
    if usa && tamanho as u64 > limite() {
        return Err(ERRO_SEM_LIMITE);
    }
    let lugar = (endereco != 0).then_some(endereco / PASSO * PASSO);
    let base = lugar.unwrap_or(0);
    let tamanho = fim.next_multiple_of(PAGINA) - base;
    let falta = if lugar.is_some() {
        ERRO_ENDERECO_INVALIDO
    } else {
        ERRO_SEM_MEMORIA
    };
    let (base, sobra) = separar(lugar, tamanho).ok_or(falta)?;
    let r = Reserva::nova(base, tamanho, protecao, Origem::Privada, VAZIA);
    let mut r = r.com_sobra(sobra);
    if usa {
        if let Err(e) = r.mudar(0..tamanho / PAGINA, protecao) {
            // SAFETY: a reserva acabou de ser feita e ninguém a usa.
            unsafe { r.devolver() };
            return Err(e);
        }
        r.intactas.trocar(0..tamanho / PAGINA, 1);
    }
    t.insert(base, r);
    Ok(base)
}

fn soltar(endereco: usize, tamanho: usize, tipo: u32) -> Result<(), u32> {
    let fim = endereco.checked_add(tamanho);
    let fim = fim.filter(|f| *f <= MAIOR_ENDERECO + 1 && endereco <= MAIOR_ENDERECO);
    let fim = fim.ok_or(ERRO_PARAMETRO_INVALIDO)?;
    if !matches!(tipo, DEVOLVER_MEMORIA | SOLTAR) || tipo == SOLTAR && tamanho != 0 {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let inicio = endereco / PAGINA * PAGINA;
    let mut t = tabela();
    let r = achar(&mut t, endereco).ok_or(ERRO_ENDERECO_INVALIDO)?;
    if !matches!(r.origem, Origem::Privada) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    if tamanho == 0 && inicio != r.base {
        return Err(ERRO_ENDERECO_INVALIDO);
    }
    if tipo == SOLTAR {
        // SAFETY: a reserva é do programa, que pediu para soltá-la.
        unsafe { r.devolver() };
        t.remove(&inicio);
        return Ok(());
    }
    let tamanho = if tamanho == 0 {
        r.tamanho
    } else {
        fim - inicio
    };
    let faixa = r.paginas(inicio, tamanho).ok_or(ERRO_PARAMETRO_INVALIDO)?;
    let e = r.enderecos(&faixa);
    // SAFETY: a reserva é do programa, que pediu para perder o conteúdo.
    unsafe { paginas::esvaziar(e.start, e.len()) }.map_err(|_| ERRO_SEM_LIMITE)?;
    r.trechos.trocar(faixa.clone(), VAZIA);
    r.presas.trocar(faixa.clone(), 0);
    r.desprezadas.trocar(faixa, 0);
    Ok(())
}

/// Troca a proteção e devolve a antiga da primeira página.
fn trocar_protecao(endereco: usize, tamanho: usize, nova: u32) -> Result<u32, u32> {
    let fim = endereco.checked_add(tamanho);
    if fim.is_none_or(|f| f > MAIOR_ENDERECO + 1) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let nova = nova & 0xfff;
    let mut t = tabela();
    let Some(r) = achar(&mut t, endereco) else {
        if fim_da_sobra(&t, endereco).is_some() {
            return Err(ERRO_ENDERECO_INVALIDO);
        }
        drop(t);
        return do_hospedeiro(endereco, tamanho, nova);
    };
    let faixa = r.paginas(endereco, tamanho).ok_or(ERRO_ENDERECO_INVALIDO)?;
    r.atualizar(faixa.clone());
    let velha = r.trechos.em(faixa.start).1;
    let valor = r.adaptar(nova, velha);
    let valor = valor.ok_or(ERRO_PARAMETRO_INVALIDO)?;
    if r.tem_vazia(&faixa) {
        return Err(ERRO_ENDERECO_INVALIDO);
    }
    r.mudar(faixa.clone(), valor)?;
    r.intactas.trocar(faixa, 0);
    Ok(visivel(velha))
}

/// Memória que não veio de `VirtualAlloc`: heap e pilhas. A guarda não vale para ela.
fn do_hospedeiro(endereco: usize, tamanho: usize, nova: u32) -> Result<u32, u32> {
    let inicio = endereco / PAGINA * PAGINA;
    let fim = (endereco + tamanho).next_multiple_of(PAGINA);
    let achada = regiao(endereco).filter(|r| fim <= r.fim);
    let velha = achada.and_then(|r| r.permissao);
    let velha = velha.ok_or(ERRO_ENDERECO_INVALIDO)?;
    if de_copia(nova) {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    // SAFETY: o programa responde pelo efeito na memória que recebeu.
    unsafe { proteger(inicio, fim - inicio, permissao(nova & 0xff)) }
        .map_err(|_| ERRO_SEM_LIMITE)?;
    Ok(numero(velha))
}

/// Número do Windows para uma permissão do hospedeiro.
fn numero(p: Permissao) -> u32 {
    let nivel = match (p.ler, p.gravar) {
        (_, true) => 4,
        (true, _) => 2,
        _ => 1,
    };
    if p.executar {
        nivel << 4
    } else {
        nivel
    }
}

/// O que aconteceu com um acesso recusado pelo processador.
pub enum Recusa {
    /// Tocou numa página de guarda, que acaba de deixar de ser.
    Guarda,
    /// Outra thread liberou a página nesse meio tempo: basta repetir.
    Liberada,
    Valida,
}

/// `modo` é 0 para ler, 1 para gravar e 8 para executar.
pub fn recusada(endereco: usize, modo: u64) -> Recusa {
    let mut t = tabela();
    let Some(r) = achar(&mut t, endereco) else {
        return Recusa::Valida;
    };
    let pagina = (endereco - r.base) / PAGINA;
    let valor = r.trechos.em(pagina).1;
    // Medido: gravar onde nem sem a guarda poderia é falha comum, e a guarda fica. A exceção é a
    // página que está como nasceu, junto com a reserva.
    let grava = modo != 1 || permissao(valor & !GUARDA).gravar;
    if valor & GUARDA != 0 && (grava || r.intactas.em(pagina).1 == 1) {
        r.intactas.trocar(pagina..pagina + 1, 0);
        return match r.mudar(pagina..pagina + 1, valor & !GUARDA) {
            Ok(()) => Recusa::Guarda,
            Err(_) => Recusa::Valida,
        };
    }
    let p = permissao(valor);
    let pode = match modo {
        0 => p.ler,
        1 => p.gravar,
        _ => p.executar,
    };
    if pode {
        Recusa::Liberada
    } else {
        Recusa::Valida
    }
}

/// Proteção no endereço e até onde ela vale. `VAZIA` se não há memória.
fn trecho(t: &mut Tabela, endereco: usize) -> (usize, u32) {
    if let Some(r) = achar(t, endereco) {
        let (fim, valor) = r.trechos.em((endereco - r.base) / PAGINA);
        return (r.base + fim * PAGINA, valor);
    }
    if let Some(fim) = fim_da_sobra(t, endereco) {
        return (fim, VAZIA);
    }
    match regiao(endereco) {
        Some(r) if endereco <= MAIOR_ENDERECO => {
            let vizinha = t.range(endereco..).next().map_or(usize::MAX, |(b, _)| *b);
            (r.fim.min(vizinha), r.permissao.map_or(VAZIA, numero))
        }
        _ => (usize::MAX, VAZIA),
    }
}

/// Se algum byte do trecho não aceita leitura (ou gravação). Tocar numa guarda a desfaz.
pub fn ruim(endereco: usize, tamanho: usize, gravar: bool) -> bool {
    let Some(fim) = endereco.checked_add(tamanho) else {
        return true;
    };
    let mut onde = endereco;
    while onde < fim {
        let (ate, valor) = trecho(&mut tabela(), onde);
        let p = permissao(valor);
        if !(if gravar { p.gravar } else { p.ler }) {
            if valor & GUARDA != 0 {
                recusada(onde, u64::from(gravar));
            }
            return true;
        }
        onde = ate;
    }
    false
}

/// Grava em memória do programa como `WriteProcessMemory`: páginas de código também aceitam.
/// Devolve quanto gravou.
///
/// # Safety
/// O programa responde pelo efeito no destino.
pub unsafe fn gravar_por_cima(para: usize, de: usize, tamanho: usize) -> usize {
    let mut t = tabela();
    let mut feito = 0;
    while feito < tamanho {
        let onde = para + feito;
        let (ate, valor) = trecho(&mut t, onde);
        let (p, minha) = (permissao(valor), achar(&mut t, onde).is_some());
        let so_codigo = p.executar && !p.gravar;
        if !(p.gravar || so_codigo && minha) {
            break;
        }
        let quanto = (ate - onde).min(tamanho - feito);
        let paginas = onde / PAGINA * PAGINA..(onde + quanto).next_multiple_of(PAGINA);
        let com = |p| {
            // SAFETY: as páginas são de uma reserva do programa, e a tabela está travada.
            so_codigo && unsafe { proteger(paginas.start, paginas.len(), p) }.is_err()
        };
        let aberta = Permissao { gravar: true, ..p };
        // SAFETY: garantido por quem chama.
        let falhou = com(aberta) || !unsafe { paginas::copiar(de + feito, onde, quanto) };
        com(p);
        if falhou {
            break;
        }
        feito += quanto;
    }
    feito
}

/// Escreve no endereço dado pelo programa. Falso se ele não prestar.
///
/// # Safety
/// O destino precisa ser o que o programa pediu.
pub unsafe fn entregar<T>(para: *mut T, valor: &T) -> bool {
    // SAFETY: garantido por quem chama; o sistema confere o endereço.
    unsafe {
        paginas::copiar(
            std::ptr::from_ref(valor) as usize,
            para as usize,
            size_of::<T>(),
        )
    }
}

/// Permissões do handle de processo.
pub const MEXER: u32 = 8;
pub const LER: u32 = 0x10;
pub const GRAVAR: u32 = 0x20;
pub const CONSULTAR: u32 = 0x1000;

/// As funções com `Ex` só mexem no próprio processo, e se o handle permitir.
pub fn proprio(processo: usize, precisa: u32) -> Result<(), u32> {
    let (_, filho) = criacao::processo_de(processo)?;
    if filho.is_some() || canais::permitido(processo) & precisa != precisa {
        return Err(ERRO_NEGADO);
    }
    Ok(())
}

pub extern "win64" fn virtual_alloc(e: usize, tamanho: usize, tipo: u32, protecao: u32) -> usize {
    alocar(e, tamanho, tipo, protecao).unwrap_or_else(|e| falhar(e, 0))
}

pub extern "win64" fn virtual_alloc_ex(
    processo: usize,
    endereco: usize,
    tamanho: usize,
    tipo: u32,
    protecao: u32,
) -> usize {
    let r = proprio(processo, MEXER).and_then(|()| alocar(endereco, tamanho, tipo, protecao));
    r.unwrap_or_else(|e| falhar(e, 0))
}

pub extern "win64" fn virtual_free(endereco: usize, tamanho: usize, tipo: u32) -> i32 {
    verdade(soltar(endereco, tamanho, tipo))
}

pub extern "win64" fn virtual_free_ex(p: usize, endereco: usize, tamanho: usize, t: u32) -> i32 {
    verdade(proprio(p, MEXER).and_then(|()| soltar(endereco, tamanho, t)))
}

/// # Safety
/// O programa responde pelo efeito nas próprias páginas.
pub unsafe extern "win64" fn virtual_protect(
    endereco: usize,
    tamanho: usize,
    nova: u32,
    antiga: *mut u32,
) -> i32 {
    let mut velha = 0u32;
    // SAFETY: lê do endereço dado pelo programa, com conferência do sistema.
    let legivel = unsafe { paginas::copiar(antiga as usize, &raw mut velha as usize, 4) };
    // SAFETY: grava de volta o mesmo valor, só para saber se o endereço presta.
    if !legivel || !unsafe { entregar(antiga, &velha) } {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    // Dois tipos de proteção ao mesmo tempo: nem chega a olhar o resto.
    if tamanho == 0 || !(nova & 0xff).is_power_of_two() {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let forma = conferir_forma(nova);
    if forma == Err(ERRO_PARAMETRO_INVALIDO) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let r = forma.and_then(|()| trocar_protecao(endereco, tamanho, nova));
    // SAFETY: o endereço acabou de ser conferido.
    unsafe { entregar(antiga, &r.unwrap_or(SEM_ACESSO)) };
    verdade(r.map(drop))
}

/// # Safety
/// Como em `virtual_protect`.
pub unsafe extern "win64" fn virtual_protect_ex(
    processo: usize,
    endereco: usize,
    tamanho: usize,
    nova: u32,
    antiga: *mut u32,
) -> i32 {
    match proprio(processo, MEXER) {
        // SAFETY: garantido por quem chama.
        Ok(()) => unsafe { virtual_protect(endereco, tamanho, nova, antiga) },
        Err(e) => falhar(e, FALSO),
    }
}

fn prender(endereco: usize, tamanho: usize, prende: bool) -> Result<(), u32> {
    const ERRO_NAO_ESTAVA_PRESA: u32 = 158;
    if tamanho == 0 {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    if endereco < MENOR_ENDERECO {
        let e = [ERRO_NAO_ESTAVA_PRESA, ERRO_ACESSO_A_MEMORIA];
        return Err(e[usize::from(prende)]);
    }
    let mut t = tabela();
    let Some(r) = achar(&mut t, endereco) else {
        drop(t);
        let ruim = ruim(endereco, tamanho, false);
        return if ruim {
            Err(ERRO_ACESSO_A_MEMORIA)
        } else {
            Ok(())
        };
    };
    let faixa = r.paginas(endereco, tamanho).ok_or(ERRO_ACESSO_A_MEMORIA)?;
    if r.tem_vazia(&faixa) {
        return Err(ERRO_ACESSO_A_MEMORIA);
    }
    let soltas = r.presas.partes(faixa.clone());
    if !prende && soltas.iter().any(|(_, v)| *v == 0) {
        return Err(ERRO_NAO_ESTAVA_PRESA);
    }
    r.presas.trocar(faixa, u32::from(prende));
    Ok(())
}

/// Só anota: o hospedeiro decide o que fica na memória.
pub extern "win64" fn virtual_lock(endereco: usize, tamanho: usize) -> i32 {
    verdade(prender(endereco, tamanho, true))
}

pub extern "win64" fn virtual_unlock(endereco: usize, tamanho: usize) -> i32 {
    verdade(prender(endereco, tamanho, false))
}

/// Nesta arquitetura o processador já acompanha as mudanças no código.
pub extern "win64" fn flush_instruction_cache(_: usize, _: usize, _: usize) -> i32 {
    VERDADEIRO
}

/// Resposta de `VirtualQuery`, no formato documentado.
#[repr(C)]
#[derive(Default)]
pub struct Informacao {
    inicio: usize,
    dono: usize,
    protecao_original: u32,
    parte: u16,
    tamanho: usize,
    estado: u32,
    protecao: u32,
    tipo: u32,
}

const PRIVADA: u32 = 0x2_0000;

fn consultar(endereco: usize) -> Option<Informacao> {
    const LIVRE: u32 = 0x1_0000;
    let inicio = endereco / PAGINA * PAGINA;
    let mut t = tabela();
    if let Some(r) = achar(&mut t, endereco) {
        let pagina = (inicio - r.base) / PAGINA;
        let (fim, valor) = r.trechos.em(pagina);
        if de_copia(valor) {
            r.atualizar(pagina..fim);
        }
        let (fim, valor) = r.trechos.em(pagina);
        return Some(Informacao {
            inicio,
            dono: r.base,
            protecao_original: r.original,
            tamanho: (fim - pagina) * PAGINA,
            estado: if valor == VAZIA {
                RESERVAR
            } else {
                DAR_MEMORIA
            },
            protecao: visivel(valor),
            tipo: r.tipo(),
            ..Default::default()
        });
    }
    if let Some((dono, fim, valor)) = thread::trecho_da_pilha(endereco) {
        return Some(Informacao {
            inicio,
            dono,
            protecao_original: 4,
            tamanho: fim - inicio,
            estado: if valor == VAZIA {
                RESERVAR
            } else {
                DAR_MEMORIA
            },
            protecao: valor,
            tipo: PRIVADA,
            ..Default::default()
        });
    }
    let sobra = fim_da_sobra(&t, endereco);
    let mut r = regiao(sobra.unwrap_or(endereco))?;
    if let Some(fim) = sobra {
        // Livre para o programa, junto com o que houver de livre depois.
        r.fim = if r.permissao.is_none() { r.fim } else { fim };
        r.permissao = None;
    }
    let depois = t.range(endereco..).next().map_or(usize::MAX, |(b, _)| *b);
    let antes = t.range(..endereco).next_back();
    let antes = antes.map_or(0, |(_, r)| r.base + r.tamanho + r.sobra);
    let tamanho = r.fim.min(depois).min(MAIOR_ENDERECO + 1) - inicio;
    let Some(p) = r.permissao else {
        return Some(Informacao {
            inicio,
            tamanho,
            estado: LIVRE,
            protecao: SEM_ACESSO,
            ..Default::default()
        });
    };
    Some(Informacao {
        inicio,
        dono: r.inicio.max(antes),
        protecao_original: numero(p),
        tamanho,
        estado: DAR_MEMORIA,
        protecao: numero(p),
        tipo: PRIVADA,
        ..Default::default()
    })
}

/// # Safety
/// `saida` precisa ser o destino que o programa pediu.
pub unsafe extern "win64" fn virtual_query(
    endereco: usize,
    saida: *mut Informacao,
    cabe: usize,
) -> usize {
    let tamanho = size_of::<Informacao>();
    if cabe < tamanho {
        return falhar(ERRO_TAMANHO_ERRADO, 0);
    }
    if endereco > MAIOR_ENDERECO {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    let Some(i) = consultar(endereco) else {
        return falhar(ERRO_FALHA_GERAL, 0);
    };
    // SAFETY: garantido por quem chama.
    if !unsafe { entregar(saida, &i) } {
        return falhar(ERRO_ACESSO_A_MEMORIA, 0);
    }
    tamanho
}

/// # Safety
/// Como em `virtual_query`.
pub unsafe extern "win64" fn virtual_query_ex(
    processo: usize,
    endereco: usize,
    saida: *mut Informacao,
    cabe: usize,
) -> usize {
    match proprio(processo, CONSULTAR) {
        // SAFETY: garantido por quem chama.
        Ok(()) => unsafe { virtual_query(endereco, saida, cabe) },
        Err(e) => falhar(e, 0),
    }
}

/// Resposta de `GetSystemInfo`, no formato documentado.
#[repr(C)]
pub struct Maquina {
    tipo: u16,
    reservado: u16,
    pagina: u32,
    menor: usize,
    maior: usize,
    mascara: u64,
    quantos: u32,
    modelo: u32,
    passo: u32,
    nivel: u16,
    revisao: u16,
}

/// Família do processador e modelo com revisão, da assinatura que a instrução `cpuid` devolve.
fn processador(assinatura: u32) -> (u16, u16) {
    let campo = |onde: u32, bits: u32| assinatura >> onde & ((1 << bits) - 1);
    let base = campo(8, 4);
    let familia = if base == 15 {
        base + campo(20, 8)
    } else {
        base
    };
    let mut modelo = campo(4, 4);
    if matches!(base, 6 | 15) {
        modelo |= campo(16, 4) << 4;
    }
    (familia as u16, (modelo << 8 | campo(0, 4)) as u16)
}

/// # Safety
/// `saida` precisa ser gravável.
pub unsafe extern "win64" fn get_system_info(saida: *mut Maquina) {
    const X86_64: u16 = 9;
    const MODELO_X86_64: u32 = 8664;
    // Um grupo de processadores tem no máximo 64.
    let quantos = basculante_plataforma::processadores().clamp(1, 64) as u32;
    let (nivel, revisao) = processador(std::arch::x86_64::__cpuid(1).eax);
    let m = Maquina {
        tipo: X86_64,
        reservado: 0,
        pagina: PAGINA as u32,
        menor: MENOR_ENDERECO,
        maior: MAIOR_ENDERECO,
        mascara: u64::MAX >> (64 - quantos),
        quantos,
        modelo: MODELO_X86_64,
        passo: PASSO as u32,
        nivel,
        revisao,
    };
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(m) };
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Compara com uma lista simples, um valor por página.
    #[test]
    fn trechos_iguais_a_lista() {
        const N: usize = 40;
        let mut semente = 7u64;
        let mut sorte = |n: usize| {
            semente = semente.wrapping_mul(6_364_136_223_846_793_005) + 1;
            (semente >> 33) as usize % n
        };
        let (mut t, mut lista) = (Trechos::novo(N, 0), [0; N]);
        for _ in 0..5000 {
            let a = sorte(N);
            let faixa = a..a + sorte(N - a + 1);
            let valor = sorte(3) as u32;
            t.trocar(faixa.clone(), valor);
            lista[faixa].fill(valor);
            let partes = t.partes(0..N);
            let refeita: Vec<u32> = partes
                .iter()
                .flat_map(|(f, v)| f.clone().map(|_| *v))
                .collect();
            assert_eq!(refeita, lista);
            assert!(partes.windows(2).all(|p| p[0].1 != p[1].1));
            assert_eq!(t.mudancas, Trechos::de(&lista).mudancas);
        }
    }

    #[test]
    fn formas_de_protecao() {
        let ver = |p: u32| conferir_forma(p).err().unwrap_or(0);
        assert_eq!([4, 0x104, 0x210, 0x404, 0x4000_0040].map(ver), [0; 5]);
        assert_eq!([0, 3, 0x101, 0x440, 0x304, 0x4000_0004].map(ver), [87; 6]);
        assert_eq!([0x804, 0x1004, 0x1_0004].map(ver), [50; 3]);
        let p = permissao(0x10);
        assert!(p.ler && p.executar && !p.gravar);
        assert!(!permissao(0x104).ler && !permissao(1).ler && permissao(0x80).gravar);
    }

    #[test]
    fn familia_e_modelo() {
        assert_eq!(processador(0x000b_06a2), (6, 0xba02));
        assert_eq!(processador(0x00a2_0f12), (25, 0x2102));
        assert_eq!(size_of::<Informacao>(), 48);
        assert_eq!(size_of::<Maquina>(), 48);
    }
}
