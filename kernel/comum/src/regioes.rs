//! Memória de um programa: o que está reservado, efetivado e com qual proteção (spec K03).
//!
//! Só decide; quem mexe nas tabelas de páginas é o kernel, avisado pelo que cada função devolve.
//! Fonte: Microsoft Learn, "Virtual Memory Functions" e "Memory Protection Constants".

use crate::imagem::Trecho;
use crate::PAGINA;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

/// Reservas começam em múltiplos disto.
pub const GRANULO: u64 = 0x1_0000;
const BLOCO: u64 = 0x20_0000;

/// Pilha de uma thread que não pede tamanho.
pub const PILHA_COMUM: u64 = 1 << 20;
const TOPO_DA_PILHA: u64 = 2;
const GUARDAS: u64 = 3;
/// Menor espaço que uma thread pode guardar para tratar o estouro da pilha.
const MENOR_GARANTIA: u64 = 2 * PAGINA;

pub const EFETIVAR: u32 = 0x1000;
pub const RESERVAR: u32 = 0x2000;
pub const DESFAZER: u32 = 0x4000;
pub const SOLTAR: u32 = 0x8000;
/// O conteúdo pode ser jogado fora; as páginas continuam valendo.
pub const DESCARTAR: u32 = 0x8_0000;
/// Tenta recuperar o que foi descartado.
pub const RECUPERAR: u32 = 0x100_0000;
pub const DO_ALTO: u32 = 0x10_0000;
/// Anota as páginas gravadas. Só junto com reserva.
pub const VIGIAR: u32 = 0x20_0000;

pub const NADA: u32 = 0x01;
pub const LEITURA: u32 = 0x02;
pub const ESCRITA: u32 = 0x04;
pub const COPIA: u32 = 0x08;
pub const EXECUCAO: u32 = 0x10;
pub const EXECUCAO_LEITURA: u32 = 0x20;
pub const EXECUCAO_ESCRITA: u32 = 0x40;
pub const EXECUCAO_COPIA: u32 = 0x80;
pub const GUARDA: u32 = 0x100;
pub const SEM_CACHE: u32 = 0x200;
pub const COMBINADA: u32 = 0x400;
/// Só faz sentido com proteção de fluxo, que não temos: aceito com execução e esquecido.
pub const SEM_ALVOS: u32 = 0x4000_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falha {
    Parametro,
    Endereco,
    NaoSuportado,
    /// O conteúdo descartado não pôde ser recuperado.
    Ocupado,
    /// A proteção pedida não cabe na da seção, ou o trecho passa do fim dela.
    Acesso,
    /// Visões começam em múltiplos do grânulo, na memória e na seção.
    Alinhamento,
    HandleInvalido,
    /// Conteúdo de um programa não se descarta.
    Mapeado,
}

/// Pedaço de uma seção que um processo enxerga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visao {
    pub secao: u32,
    /// Onde o pedaço começa dentro da seção.
    pub de: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacao {
    Livre,
    Reservada,
    Efetivada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Consulta {
    pub inicio: u64,
    pub reserva: u64,
    pub protecao_reserva: u32,
    pub tamanho: u64,
    pub situacao: Situacao,
    pub protecao: u32,
    pub visao: Option<Visao>,
    /// A visão é de uma seção de programa.
    pub imagem: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acesso {
    Ler,
    Gravar,
    Executar,
}

/// O que acontece ao tocar em um endereço.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toque {
    Certo,
    Violacao,
    /// Primeira vez em uma página de guarda, que deixa de ser de guarda.
    Guarda,
    /// Primeira gravação em página de cópia: a página passa a ser só deste processo.
    Copia,
}

/// Páginas de uma reserva criada com `VIGIAR`.
#[derive(Default)]
struct Vigia {
    /// As que estão prontas para uso. Tirar o acesso ou pôr a guarda desfaz isso.
    usadas: BTreeSet<u64>,
    /// As gravadas desde a última vez que o programa mandou esquecer. Desfazer ou descartar a
    /// página ainda tira daqui.
    novas: BTreeSet<u64>,
    /// As gravadas antes de uma troca de proteção: só saem quando o programa manda esquecer.
    gravadas: BTreeSet<u64>,
}

impl Vigia {
    fn tem(&self, p: u64) -> bool {
        self.novas.contains(&p) || self.gravadas.contains(&p)
    }
}

struct Reserva {
    fim: u64,
    protecao: u32,
    /// Trechos seguidos com a mesma proteção: início e valor. Zero é só reservado.
    trechos: BTreeMap<u64, u32>,
    /// Páginas usadas ou com proteção escolhida depois da reserva. O Windows as trata diferente
    /// das que ninguém mexeu ainda.
    mexidas: BTreeSet<u64>,
    /// Blocos de 2 MiB em que alguma página desta reserva já foi mexida, mesmo que desfeita depois.
    blocos: BTreeSet<u64>,
    visao: Option<Visao>,
    imagem: bool,
    /// Páginas da visão que já foram copiadas e são só deste processo.
    particulares: BTreeSet<u64>,
    /// Só em pilhas: bytes que a thread pediu para tratar o estouro, ou zero.
    garantia: u64,
    /// Só em pilhas: até onde a thread já desceu.
    limite: u64,
    vigia: Option<Vigia>,
}

impl Reserva {
    /// Páginas de guarda da pilha: as da garantia e a que dá o aviso.
    fn guardas(&self) -> u64 {
        if self.garantia == 0 { GUARDAS } else { self.garantia / PAGINA + 1 }
    }

    /// Uma página vigiada foi usada. A primeira leitura só conta com a proteção comum de gravação.
    fn anotar(&mut self, p: u64, a: Acesso) {
        let comum = self.em(p) & 0xff == ESCRITA;
        if let Some(v) = &mut self.vigia {
            if v.usadas.insert(p) && comum || a == Acesso::Gravar {
                v.novas.insert(p);
            }
        }
    }

    /// O tipo de cache é da reserva inteira; o pedido para uma parte dela não muda isso.
    fn com_cache(&self, p: u32) -> u32 {
        if self.imagem {
            // Pedir gravação em um programa sempre dá uma cópia, até na parte compartilhada (medido).
            let grava = p & (ESCRITA | EXECUCAO_ESCRITA);
            return p & !grava | grava << 1;
        }
        const CACHE: u32 = SEM_CACHE | COMBINADA;
        match self.protecao & CACHE {
            0 => p & !CACHE,
            _ if p == NADA => p,
            // Com cache especial não há guarda.
            c => p & 0xff | c,
        }
    }

    /// Memória comum não tem página de cópia. Visão só aceita o que o acesso pedido permitia.
    fn aceita(&self, protecao: u32) -> bool {
        let (basica, extra) = (protecao & 0xff, protecao & !0xff);
        if self.imagem {
            // Tudo cabe, menos executar em uma imagem mapeada só como dados.
            return extra & !GUARDA == 0 && (basica < EXECUCAO || self.protecao >= EXECUCAO);
        }
        if self.visao.is_none() {
            return !matches!(basica, COPIA | EXECUCAO_COPIA);
        }
        let grava = self.protecao & (ESCRITA | EXECUCAO_ESCRITA) != 0;
        let executa = self.protecao & 0xff >= EXECUCAO;
        extra & !GUARDA == 0
            && (basica == NADA || self.protecao != NADA)
            && (grava || !matches!(basica, ESCRITA | EXECUCAO_ESCRITA))
            && (executa || basica < EXECUCAO)
    }

    fn em(&self, e: u64) -> u32 {
        *self.trechos.range(..=e).next_back().expect("há trecho no início").1
    }

    /// Fim do trecho que contém `e`.
    fn ate(&self, e: u64) -> u64 {
        self.trechos.range(e + 1..).next().map_or(self.fim, |(i, _)| *i)
    }

    fn cortar(&mut self, e: u64) {
        if e < self.fim {
            let v = self.em(e);
            self.trechos.entry(e).or_insert(v);
        }
    }

    fn por(&mut self, inicio: u64, fim: u64, v: u32) {
        self.cortar(inicio);
        self.cortar(fim);
        let dentro: Vec<u64> = self.trechos.range(inicio..fim).map(|(i, _)| *i).collect();
        dentro.iter().for_each(|i| _ = self.trechos.remove(i));
        self.trechos.insert(inicio, v);
        // Junta vizinhos iguais, para a consulta ver um trecho só.
        for i in [fim, inicio] {
            if self.trechos.get(&i).is_some_and(|v| {
                self.trechos.range(..i).next_back().is_some_and(|(_, a)| a == v)
            }) {
                self.trechos.remove(&i);
            }
        }
    }

    fn usar_blocos(&mut self, inicio: u64, fim: u64) {
        self.blocos.extend(inicio / BLOCO..fim.div_ceil(BLOCO));
    }

    /// `igual` diz que nada muda no trecho; então a vigia continua como está.
    fn trocar_protecao(&mut self, inicio: u64, fim: u64, protecao: u32, igual: bool) {
        self.por(inicio, fim, self.com_cache(protecao));
        self.mexidas.extend((inicio..fim).step_by(PAGINA as usize));
        self.usar_blocos(inicio, fim);
        // Com cache especial não há guarda, e tirar o acesso não desfaz o primeiro uso.
        let comum = self.protecao & (SEM_CACHE | COMBINADA) == 0;
        if let Some(v) = &mut self.vigia {
            if !igual {
                let ficam: Vec<u64> = v.novas.range(inicio..fim).copied().collect();
                ficam.iter().for_each(|p| _ = v.novas.remove(p));
                v.gravadas.extend(ficam);
            }
            if comum && (protecao & 0xff == NADA || protecao & GUARDA != 0) {
                v.usadas.retain(|p| !(inicio..fim).contains(p));
            }
        }
        // Em um programa, pedir gravação também vira cópia.
        let copia = if self.imagem { protecao | protecao << 1 } else { protecao } & (COPIA | EXECUCAO_COPIA);
        if copia != 0 {
            // O que já foi copiado não precisa ser copiado de novo.
            let ja: Vec<u64> = self.particulares.range(inicio..fim).copied().collect();
            ja.into_iter().for_each(|p| self.por(p, p + PAGINA, de_copia(protecao)));
        }
    }

    fn pedacos(&self, inicio: u64, fim: u64) -> Vec<(u64, u64, u32)> {
        let mut r = Vec::new();
        let mut e = inicio;
        while e < fim {
            let f = self.ate(e).min(fim);
            r.push((e, f, self.em(e)));
            e = f;
        }
        r
    }
}

/// Memória de um processo, entre `inicio` e `fim`.
pub struct Regioes {
    inicio: u64,
    fim: u64,
    reservas: BTreeMap<u64, Reserva>,
}

/// A proteção de cópia, depois da cópia: escrita da mesma família, que tem metade do número.
fn de_copia(p: u32) -> u32 {
    let copia = p & (COPIA | EXECUCAO_COPIA);
    p & !copia | copia >> 1
}

fn baixo(e: u64, m: u64) -> u64 {
    e / m * m
}

/// Confere uma proteção básica, talvez com guarda ou tipo de cache, e tira o que não se guarda.
pub fn conferir(p: u32) -> Result<u32, Falha> {
    let basica = p & 0xff;
    let executa = basica >= EXECUCAO;
    let extra = p & !0xff & !if executa { SEM_ALVOS } else { 0 };
    if p & !0xc000_07ff != 0 {
        return Err(Falha::NaoSuportado);
    }
    if !basica.is_power_of_two() {
        return Err(Falha::Parametro);
    }
    match extra {
        0 => Ok(basica),
        _ if basica == NADA => Err(Falha::Parametro),
        GUARDA | SEM_CACHE => Ok(basica | extra),
        COMBINADA if !executa => Ok(basica | extra),
        _ => Err(Falha::Parametro),
    }
}

pub fn permite(protecao: u32, a: Acesso) -> bool {
    let p = protecao & 0xff;
    match a {
        // O x86-64 não separa executar de ler.
        Acesso::Ler => p & !NADA != 0,
        Acesso::Gravar => p & (ESCRITA | COPIA | EXECUCAO_ESCRITA | EXECUCAO_COPIA) != 0,
        Acesso::Executar => p >= EXECUCAO,
    }
}

impl Regioes {
    pub fn nova(inicio: u64, fim: u64) -> Self {
        Regioes { inicio, fim, reservas: BTreeMap::new() }
    }

    fn dona(&self, e: u64) -> Option<(u64, &Reserva)> {
        self.reservas.range(..=e).next_back().filter(|(_, r)| e < r.fim).map(|(i, r)| (*i, r))
    }

    /// Páginas tocadas pelo trecho.
    fn paginas(&self, e: u64, tamanho: u64) -> Result<(u64, u64), Falha> {
        let fim = e.checked_add(tamanho).filter(|f| *f <= self.fim).ok_or(Falha::Parametro)?;
        if e < self.inicio {
            return Err(Falha::Parametro);
        }
        Ok((baixo(e, PAGINA), fim.next_multiple_of(PAGINA)))
    }

    fn livre(&self, inicio: u64, fim: u64) -> bool {
        self.reservas.range(..fim).next_back().is_none_or(|(_, r)| r.fim <= inicio)
    }

    /// Lugar para uma reserva sem endereço pedido.
    fn achar(&self, tamanho: u64, do_alto: bool) -> Option<u64> {
        let mut vaos = Vec::new();
        let mut de = self.inicio.next_multiple_of(GRANULO);
        for (i, r) in &self.reservas {
            vaos.push((de, *i));
            de = r.fim.next_multiple_of(GRANULO);
        }
        vaos.push((de, self.fim));
        let mut servem = vaos.into_iter().filter(|(i, f)| i.checked_add(tamanho).is_some_and(|x| x <= *f));
        if do_alto {
            servem.next_back().map(|(_, f)| baixo(f - tamanho, GRANULO))
        } else {
            servem.next().map(|(i, _)| i)
        }
    }

    /// Reserva e efetiva memória. Devolve o início e o fim, já em páginas inteiras.
    pub fn alocar(
        &mut self,
        endereco: Option<u64>,
        tamanho: u64,
        tipo: u32,
        protecao: u32,
    ) -> Result<(u64, u64), Falha> {
        let descarta = matches!(tipo, DESCARTAR | RECUPERAR);
        if (tipo & (EFETIVAR | RESERVAR) == 0 && !descarta)
            || (!descarta && tipo & !(EFETIVAR | RESERVAR | DO_ALTO | VIGIAR) != 0)
            || (tipo & VIGIAR != 0 && tipo & RESERVAR == 0)
            || tamanho == 0
        {
            return Err(Falha::Parametro);
        }
        let protecao = conferir(protecao)?;
        // Página de cópia só existe em visão, e quem confere isso ao efetivar é `aceita`.
        // Ao descartar, a proteção pedida só precisa existir.
        let na_reserva = tipo & RESERVAR == 0 && endereco.is_some();
        if protecao & (COPIA | EXECUCAO_COPIA) != 0 && !na_reserva {
            return Err(Falha::Parametro);
        }
        if descarta {
            let (inicio, fim) = self.paginas(endereco.unwrap_or(0), tamanho)?;
            // Em um bloco de 2 MiB sem nenhuma página em uso, descartar não mexe em nada (medido).
            let blocos = inicio / BLOCO..fim.div_ceil(BLOCO);
            let usados: BTreeSet<u64> =
                self.reservas.values().flat_map(|r| r.blocos.range(blocos.clone())).copied().collect();
            let r = self.da_reserva(inicio, fim)?;
            if r.imagem {
                return Err(Falha::Mapeado);
            }
            if r.visao.is_some() {
                // Só se descarta o que se poderia mudar; aqui a página reservada também vale.
                let muda = r.protecao & (ESCRITA | COPIA | EXECUCAO_ESCRITA | EXECUCAO_COPIA) != 0;
                return match (muda, tipo) {
                    (false, _) => Err(Falha::Parametro),
                    (_, RECUPERAR) => Err(Falha::Ocupado),
                    _ => Ok((inicio, fim)),
                };
            }
            let pedacos = r.pedacos(inicio, fim);
            if let Some(v) = r.vigia.as_mut().filter(|_| tipo == DESCARTAR) {
                v.novas.retain(|p| !(inicio..fim).contains(p));
                for (i, f, _) in pedacos.iter().filter(|p| p.2 != 0) {
                    r.mexidas.extend((*i..*f).step_by(PAGINA as usize).filter(|p| usados.contains(&(p / BLOCO))));
                }
            }
            // Nunca guardamos o que foi descartado.
            return if tipo == RECUPERAR { Err(Falha::Ocupado) } else { Ok((inicio, fim)) };
        }
        let efetivada = if tipo & EFETIVAR != 0 { protecao } else { 0 };
        if tipo & RESERVAR != 0 || endereco.is_none() {
            let (inicio, fim) = match endereco {
                Some(e) => {
                    let (_, fim) = self.paginas(e, tamanho)?;
                    (baixo(e, GRANULO), fim)
                }
                None => {
                    let n = tamanho.checked_next_multiple_of(PAGINA).ok_or(Falha::Parametro)?;
                    let i = self.achar(n, tipo & DO_ALTO != 0).ok_or(Falha::Endereco)?;
                    (i, i + n)
                }
            };
            if !self.livre(inicio, fim) {
                return Err(Falha::Endereco);
            }
            self.reservas.insert(
                inicio,
                Reserva { fim, protecao, trechos: [(inicio, efetivada)].into(), mexidas: BTreeSet::new(), blocos: BTreeSet::new(), visao: None, imagem: false, particulares: BTreeSet::new(), garantia: 0, limite: 0, vigia: (tipo & VIGIAR != 0).then(Vigia::default) },
            );
            return Ok((inicio, fim));
        }
        let (inicio, fim) = self.paginas(endereco.unwrap_or(0), tamanho)?;
        let r = self.da_reserva(inicio, fim)?;
        if r.imagem {
            // A imagem já tem as páginas que vai ter.
            return Err(if protecao & !0xff & !GUARDA == 0 { Falha::Acesso } else { Falha::Parametro });
        }
        if !r.aceita(protecao) {
            return Err(Falha::Parametro);
        }
        let nova = r.com_cache(protecao);
        // A página efetivada com a reserva e nunca mexida não conta como mudança (medido).
        let muda = |p: &(u64, u64, u32)| p.2 != 0 && p.2 != nova && r.mexidas.range(p.0..p.1).next().is_some();
        let igual = !r.pedacos(inicio, fim).iter().any(muda);
        r.trocar_protecao(inicio, fim, protecao, igual);
        Ok((inicio, fim))
    }

    /// Reserva única que contém o trecho inteiro.
    fn da_reserva(&mut self, inicio: u64, fim: u64) -> Result<&mut Reserva, Falha> {
        let (i, _) = self.dona(inicio).filter(|(_, r)| fim <= r.fim).ok_or(Falha::Endereco)?;
        Ok(self.reservas.get_mut(&i).expect("achada"))
    }

    /// Desfaz páginas ou solta a reserva inteira. Devolve o trecho que deixou de valer.
    pub fn liberar(&mut self, endereco: u64, tamanho: u64, tipo: u32) -> Result<(u64, u64), Falha> {
        if !matches!(tipo, DESFAZER | SOLTAR) {
            return Err(Falha::Parametro);
        }
        if tipo == SOLTAR && tamanho != 0 {
            return Err(Falha::Parametro);
        }
        let (inicio, mut fim) = self.paginas(endereco, tamanho)?;
        let (base, r) = self.dona(inicio).ok_or(Falha::Endereco)?;
        if tamanho == 0 {
            if inicio != base && (r.visao.is_none() || tipo == SOLTAR) {
                return Err(Falha::Endereco);
            }
            fim = r.fim;
        }
        if r.visao.is_some() {
            return Err(Falha::Parametro);
        }
        if tipo == SOLTAR {
            self.reservas.remove(&base);
        } else {
            let r = self.da_reserva(inicio, fim).map_err(|_| Falha::Parametro)?;
            // Só o que estava efetivado, para um trecho enorme e vazio não custar nada.
            for (i, f, _) in r.pedacos(inicio, fim).into_iter().filter(|p| p.2 != 0) {
                r.usar_blocos(i, f);
            }
            r.por(inicio, fim, 0);
            r.mexidas.retain(|p| !(inicio..fim).contains(p));
            if let Some(v) = &mut r.vigia {
                v.usadas.retain(|p| !(inicio..fim).contains(p));
                v.novas.retain(|p| !(inicio..fim).contains(p));
            }
        }
        Ok((inicio, fim))
    }

    /// Troca a proteção e devolve a anterior da primeira página, mais o trecho mudado.
    pub fn proteger(
        &mut self,
        endereco: u64,
        tamanho: u64,
        protecao: u32,
    ) -> Result<(u32, u64, u64), Falha> {
        let protecao = conferir(protecao)?;
        if tamanho == 0 {
            return Err(Falha::Parametro);
        }
        let (inicio, fim) = self.paginas(endereco, tamanho)?;
        let r = self.da_reserva(inicio, fim)?;
        if !r.aceita(protecao) {
            return Err(Falha::Parametro);
        }
        if r.pedacos(inicio, fim).iter().any(|p| p.2 == 0) {
            return Err(Falha::Endereco);
        }
        let antes = r.em(inicio);
        r.trocar_protecao(inicio, fim, protecao, false);
        Ok((antes, inicio, fim))
    }

    pub fn consultar(&self, endereco: u64) -> Result<Consulta, Falha> {
        if endereco >= self.fim {
            return Err(Falha::Parametro);
        }
        let inicio = baixo(endereco, PAGINA);
        let Some((base, r)) = self.dona(inicio) else {
            let fim = self.reservas.range(inicio..).next().map_or(self.fim, |(i, _)| *i);
            return Ok(Consulta {
                inicio,
                reserva: 0,
                protecao_reserva: 0,
                tamanho: fim - inicio,
                situacao: Situacao::Livre,
                protecao: NADA,
                visao: None,
                imagem: false,
            });
        };
        let protecao = r.em(inicio);
        Ok(Consulta {
            inicio,
            reserva: base,
            protecao_reserva: r.protecao,
            tamanho: r.ate(inicio) - inicio,
            situacao: if protecao == 0 { Situacao::Reservada } else { Situacao::Efetivada },
            protecao,
            visao: r.visao,
            imagem: r.imagem,
        })
    }

    /// Proteção que a página deve ter na tabela agora. Página vigiada fica sem acesso até ser usada
    /// e sem gravação até ser anotada, para o primeiro uso e a primeira gravação serem percebidos.
    pub fn na_tabela(&self, endereco: u64) -> u32 {
        let p = baixo(endereco, PAGINA);
        let Some((_, r)) = self.dona(p) else { return 0 };
        let protecao = r.em(p);
        let grava = protecao & (ESCRITA | EXECUCAO_ESCRITA);
        match &r.vigia {
            Some(v) if protecao != 0 && !v.usadas.contains(&p) => NADA,
            Some(v) if !v.tem(p) => protecao & !grava | grava >> 1,
            _ => protecao,
        }
    }

    fn vigia(&mut self, endereco: u64, tamanho: u64) -> Result<(u64, u64, &mut Vigia), Falha> {
        if tamanho == 0 {
            return Err(Falha::Parametro);
        }
        let (inicio, fim) = self.paginas(endereco, tamanho)?;
        let r = self.da_reserva(inicio, fim).map_err(|_| Falha::Parametro)?;
        Ok((inicio, fim, r.vigia.as_mut().ok_or(Falha::Parametro)?))
    }

    /// Páginas gravadas no trecho, em ordem, até `cabem`. Com `esquecer`, as devolvidas deixam de
    /// contar. Devolve também o trecho mudado.
    pub fn gravadas(
        &mut self,
        endereco: u64,
        tamanho: u64,
        cabem: u64,
        esquecer: bool,
    ) -> Result<(Vec<u64>, u64, u64), Falha> {
        let (inicio, fim, v) = self.vigia(endereco, tamanho)?;
        if cabem == 0 {
            return Err(Falha::Parametro);
        }
        let n = usize::try_from(cabem).unwrap_or(usize::MAX);
        let todas: BTreeSet<u64> = v.gravadas.range(inicio..fim).chain(v.novas.range(inicio..fim)).copied().collect();
        let r: Vec<u64> = todas.into_iter().take(n).collect();
        if esquecer {
            for p in &r {
                v.gravadas.remove(p);
                v.novas.remove(p);
            }
        }
        Ok((r, inicio, fim))
    }

    /// Nenhuma página do trecho conta mais como gravada. Devolve o trecho.
    pub fn esquecer_gravadas(&mut self, endereco: u64, tamanho: u64) -> Result<(u64, u64), Falha> {
        let (inicio, fim, v) = self.vigia(endereco, tamanho)?;
        v.gravadas.retain(|p| !(inicio..fim).contains(p));
        v.novas.retain(|p| !(inicio..fim).contains(p));
        Ok((inicio, fim))
    }

    /// `virgem` diz se a página da seção, na posição dada, ainda não existe e nunca poderá ser
    /// escrita por ninguém. Nesse caso uma visão de cópia já recebe a sua no primeiro toque.
    pub fn tocar(
        &mut self,
        endereco: u64,
        a: Acesso,
        virgem: impl Fn(Visao) -> bool,
    ) -> Toque {
        let p = baixo(endereco, PAGINA);
        let Some((base, _)) = self.dona(p) else { return Toque::Violacao };
        let r = self.reservas.get_mut(&base).expect("achada");
        let protecao = r.em(p);
        if protecao == 0 {
            return Toque::Violacao;
        }
        r.usar_blocos(p, p + PAGINA);
        // Em página já mexida, gravar onde não pode é percebido antes da guarda. No resto, a
        // guarda vem primeiro.
        let certo = permite(protecao, a);
        if protecao & GUARDA != 0 && (certo || a != Acesso::Gravar || !r.mexidas.contains(&p)) {
            r.por(p, p + PAGINA, protecao & !GUARDA);
            if !r.mexidas.insert(p) {
                r.anotar(p, Acesso::Ler);
            }
            return Toque::Guarda;
        }
        let copia = protecao & (COPIA | EXECUCAO_COPIA) != 0 && !r.particulares.contains(&p);
        let nova = r.visao.is_some_and(|v| virgem(Visao { de: v.de + p - base, ..v }));
        // Uma execução proibida também traz a página, antes de o processador recusar.
        let copiou = copia && (nova || a == Acesso::Gravar);
        if copiou {
            r.particulares.insert(p);
            r.por(p, p + PAGINA, de_copia(protecao));
        }
        if !certo {
            match (a, &mut r.vigia) {
                _ if protecao & 0xff == NADA => {}
                (Acesso::Executar, _) => r.anotar(p, a),
                // Em página nunca mexida, a gravação recusada também vale como primeiro uso.
                (Acesso::Gravar, Some(v)) if !r.mexidas.contains(&p) => _ = v.usadas.insert(p),
                _ => {}
            }
            return Toque::Violacao;
        }
        r.mexidas.insert(p);
        r.anotar(p, a);
        if copiou { Toque::Copia } else { Toque::Certo }
    }

    /// Posição na seção da página que contém o endereço, se ela ainda é compartilhada.
    pub fn compartilhada(&self, endereco: u64) -> Option<Visao> {
        let p = baixo(endereco, PAGINA);
        let (base, r) = self.dona(p)?;
        let v = r.visao.filter(|_| !r.particulares.contains(&p))?;
        Some(Visao { de: v.de + p - base, ..v })
    }

    // --- contas, para o kernel ---

    /// Páginas que uma alocação passaria a efetivar.
    pub fn novas(&self, endereco: Option<u64>, tamanho: u64, tipo: u32) -> u64 {
        let Ok((inicio, fim)) = self.paginas(endereco.unwrap_or(self.inicio), tamanho) else {
            return 0;
        };
        if tipo & EFETIVAR == 0 {
            return 0;
        }
        let ja = if tipo & RESERVAR != 0 || endereco.is_none() { 0 } else { self.cobradas(inicio, fim) };
        (fim - inicio) / PAGINA - ja
    }

    /// Páginas do trecho que podem precisar de memória só deste processo.
    pub fn cobradas(&self, inicio: u64, fim: u64) -> u64 {
        let Some((_, r)) = self.dona(inicio).filter(|(_, r)| fim <= r.fim) else { return 0 };
        if r.visao.is_some() {
            return if r.imagem || r.protecao & (COPIA | EXECUCAO_COPIA) != 0 { (fim - inicio) / PAGINA } else { 0 };
        }
        r.pedacos(inicio, fim).iter().filter(|p| p.2 != 0).map(|p| (p.1 - p.0) / PAGINA).sum()
    }

    pub fn total_cobradas(&self) -> u64 {
        self.reservas.iter().map(|(i, r)| self.cobradas(*i, r.fim)).sum()
    }

    /// Reservas e visões: início e fim de cada uma.
    pub fn reservas(&self) -> Vec<(u64, u64, Option<Visao>)> {
        self.reservas.iter().map(|(i, r)| (*i, r.fim, r.visao)).collect()
    }

    /// Se alguma visão desta seção foi pedida para gravar nela. A de cópia não grava.
    pub fn grava_na(&self, secao: u32) -> bool {
        self.reservas.values().any(|r| {
            r.visao.is_some_and(|v| v.secao == secao) && r.protecao & (ESCRITA | EXECUCAO_ESCRITA) != 0
        })
    }

    /// Endereços em que a página `de` de uma seção aparece e ainda é compartilhada.
    pub fn onde(&self, secao: u32, de: u64) -> Vec<u64> {
        self.reservas
            .iter()
            .filter_map(|(i, r)| {
                let v = r.visao.filter(|v| v.secao == secao)?;
                let e = i + de.checked_sub(v.de)?;
                (e < r.fim && !r.particulares.contains(&e)).then_some(e)
            })
            .collect()
    }

    // --- pilhas ---

    /// Pilha de uma thread: reservada inteira, com o topo efetivado e a guarda logo abaixo.
    pub fn nova_pilha(&mut self, tamanho: u64) -> Result<(u64, u64), Falha> {
        // Medido no Windows: pedido que cabe em uma página recebe o tamanho comum.
        let n = if tamanho <= PAGINA {
            PILHA_COMUM
        } else {
            tamanho.checked_next_multiple_of(GRANULO).ok_or(Falha::Parametro)?
        };
        let (base, topo) = self.alocar(None, n, RESERVAR, ESCRITA)?;
        let guarda = topo - (TOPO_DA_PILHA + GUARDAS) * PAGINA;
        self.alocar(Some(guarda), (TOPO_DA_PILHA + GUARDAS) * PAGINA, EFETIVAR, ESCRITA)?;
        self.proteger(guarda, GUARDAS * PAGINA, ESCRITA | GUARDA)?;
        self.reservas.get_mut(&base).expect("criada").limite = guarda + GUARDAS * PAGINA;
        Ok((base, topo))
    }

    /// Páginas de guarda da pilha que começa em `base`.
    pub fn guardas(&self, base: u64) -> u64 {
        self.reservas.get(&base).map_or(GUARDAS, Reserva::guardas)
    }

    /// A thread dona da pilha tocou em `pagina`, que era de guarda. A guarda desce; falso quer
    /// dizer que não cabe mais e a pilha estourou, com o que restava já liberado para uso.
    pub fn descer_pilha(&mut self, base: u64, pagina: u64) -> bool {
        // A última página nunca é efetivada.
        let ultima = base + PAGINA;
        let n = self.guardas(base) * PAGINA;
        let de = pagina.saturating_sub(n);
        if let Some(r) = self.reservas.get_mut(&base) {
            r.limite = pagina;
        }
        if de >= ultima {
            return self.alocar(Some(de), n, EFETIVAR, ESCRITA | GUARDA).is_ok();
        }
        // Só com a guarda já no fim é que ela inteira vira espaço de uso. Tocar fora de ordem pode
        // estourar antes disso, e então nada mais muda.
        if self.reservas.get(&base).is_some_and(|r| r.em(ultima) != 0) {
            _ = self.alocar(Some(ultima), n, EFETIVAR, ESCRITA);
        }
        false
    }

    /// Muda o espaço que a thread terá para tratar o estouro da pilha. `atual` é onde ela está
    /// agora. Devolve o valor anterior e o trecho mudado. Pedir zero só consulta.
    pub fn garantir_pilha(
        &mut self,
        base: u64,
        atual: u64,
        pedido: u64,
    ) -> Result<(u64, u64, u64), Falha> {
        let r = self.reservas.get_mut(&base).ok_or(Falha::Endereco)?;
        let antes = r.garantia;
        let pedido = pedido.next_multiple_of(PAGINA).max(MENOR_GARANTIA) * u64::from(pedido != 0);
        if pedido <= antes {
            return Ok((antes, base, base));
        }
        let n = (pedido / PAGINA + 1) * PAGINA;
        let de = r.limite.saturating_sub(n).max(base + PAGINA);
        // A página em uso agora não pode virar guarda.
        if de + n > baixo(atual, PAGINA) {
            return Err(Falha::Parametro);
        }
        r.garantia = pedido;
        r.limite = de + n;
        self.alocar(Some(de), n, EFETIVAR, ESCRITA | GUARDA)?;
        Ok((antes, de, de + n))
    }

    // --- visões de seções ---

    /// Põe uma visão na memória e devolve o endereço.
    pub fn mapear(
        &mut self,
        endereco: Option<u64>,
        visao: Visao,
        tamanho: u64,
        protecao: u32,
    ) -> Result<u64, Falha> {
        let n = tamanho.checked_next_multiple_of(PAGINA).ok_or(Falha::Parametro)?;
        let inicio = match endereco {
            Some(e) if !e.is_multiple_of(GRANULO) => return Err(Falha::Alinhamento),
            Some(e) => {
                let (_, fim) = self.paginas(e, n)?;
                if !self.livre(e, fim) {
                    return Err(Falha::Endereco);
                }
                e
            }
            None => self.achar(n, false).ok_or(Falha::Endereco)?,
        };
        self.reservas.insert(
            inicio,
            Reserva {
                fim: inicio + n,
                protecao,
                trechos: [(inicio, protecao)].into(),
                mexidas: BTreeSet::new(),
                blocos: BTreeSet::new(),
                visao: Some(visao),
                imagem: false,
                particulares: BTreeSet::new(),
                garantia: 0,
                limite: 0,
                vigia: None,
            },
        );
        Ok(inicio)
    }

    /// Uma visão recém-criada de um programa. `so_dados` dá a ela toda a mesma proteção, sem execução;
    /// senão, cada trecho tem a sua, e o que não é de nenhum fica só reservado.
    pub fn e_imagem(&mut self, base: u64, trechos: &[Trecho], so_dados: bool) {
        let r = self.reservas.get_mut(&base).expect("criada agora");
        r.imagem = true;
        let (fim, de) = (r.fim, r.visao.expect("é uma visão").de);
        r.por(base, fim, 0);
        for t in trechos.iter().filter(|t| t.ate > de && base + t.de.max(de) - de < fim) {
            r.por(base + t.de.max(de) - de, (base + t.ate - de).min(fim), if so_dados { LEITURA } else { t.protecao });
        }
    }

    /// Uma visão recém-criada de uma seção que só reserva: valem apenas as páginas já efetivadas,
    /// dadas pela posição na seção.
    pub fn so_reservar(&mut self, base: u64, efetivadas: &BTreeSet<u64>) {
        let r = self.reservas.get_mut(&base).expect("criada agora");
        let v = r.visao.expect("é uma visão");
        r.por(base, r.fim, 0);
        for de in efetivadas.range(v.de..v.de + (r.fim - base)) {
            r.por(base + de - v.de, base + de - v.de + PAGINA, r.protecao);
        }
    }

    /// Alguém efetivou páginas de uma seção que só reserva: elas passam a valer em todas as visões,
    /// com a proteção de cada uma.
    pub fn efetivou(&mut self, secao: u32, de: u64, ate: u64) {
        for (base, r) in &mut self.reservas {
            let Some(v) = r.visao.filter(|v| v.secao == secao) else { continue };
            let (i, f) = (de.max(v.de), ate.min(v.de + (r.fim - base)));
            for e in (i..f).step_by(PAGINA as usize).map(|p| base + p - v.de) {
                if r.em(e) == 0 {
                    r.por(e, e + PAGINA, r.protecao);
                }
            }
        }
    }

    /// Seção e posições, nela, de um trecho dentro de uma visão.
    pub fn trecho_da_secao(&self, endereco: u64, tamanho: u64) -> Option<(u32, u64, u64)> {
        let (inicio, fim) = self.paginas(endereco, tamanho).ok()?;
        let (base, r) = self.dona(inicio).filter(|(_, r)| fim <= r.fim)?;
        let v = r.visao?;
        Some((v.secao, v.de + inicio - base, v.de + fim - base))
    }

    /// Tira a visão que contém o endereço. Devolve o trecho e a visão.
    pub fn desmapear(&mut self, endereco: u64) -> Result<(u64, u64, Visao), Falha> {
        let (base, r) = self.dona(endereco).ok_or(Falha::Endereco)?;
        let (fim, visao) = (r.fim, r.visao.ok_or(Falha::Endereco)?);
        self.reservas.remove(&base);
        Ok((base, fim, visao))
    }
}

pub const VER_COPIA: u32 = 1;
pub const VER_GRAVAR: u32 = 2;
pub const VER_LER: u32 = 4;
pub const VER_EXECUTAR: u32 = 0x20;

/// O mesmo direito, no número que o handle guarda.
const EXECUTAR_NO_HANDLE: u32 = 8;

/// Direitos que o pedido de abrir pelo nome quer do objeto.
pub fn acesso_aberto(pedido: u32) -> u32 {
    // Copiar só exige ler, mas o Windows só troca um pelo outro se nada mais foi pedido.
    if pedido == VER_COPIA {
        return VER_LER;
    }
    pedido & !VER_EXECUTAR | if pedido & VER_EXECUTAR != 0 { EXECUTAR_NO_HANDLE } else { 0 }
}

/// Memória que vários processos podem enxergar. Aqui só ficam o tamanho e o que ela permite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Secao {
    pub tamanho: u64,
    pub protecao: u32,
    /// Objeto com o conteúdo, quando ele é de um arquivo e pode servir a várias seções; senão, zero.
    pub dados: u32,
    /// As páginas nascem só reservadas, e quem as quiser precisa efetivar.
    pub reserva: bool,
    /// Tipo de cache das visões, somado à proteção delas; zero é o comum.
    pub cache: u32,
    /// É de um programa, e `Some(true)` não deixa executar.
    pub imagem: Option<bool>,
}

/// Seção de programa, e o que se soma a ela para não executar.
pub const SECAO_IMAGEM: u32 = 0x100_0000;
pub const SECAO_SO_DADOS: u32 = 0x1100_0000;

/// Indicadores que podem vir junto com a proteção de uma seção.
pub const SECAO_RESERVA: u32 = 0x400_0000;
pub const SECAO_EFETIVA: u32 = 0x800_0000;
pub const SECAO_SEM_CACHE: u32 = 0x1000_0000;
pub const SECAO_COMBINADA: u32 = 0x4000_0000;

impl Secao {
    pub fn nova(protecao: u32, tamanho: u64) -> Result<Self, Falha> {
        let aceitas = [LEITURA, ESCRITA, COPIA, EXECUCAO_LEITURA, EXECUCAO_ESCRITA, EXECUCAO_COPIA];
        const TODOS: u32 = SECAO_RESERVA | SECAO_EFETIVA | SECAO_SEM_CACHE | SECAO_COMBINADA;
        let (protecao, extra) = (protecao & !TODOS, protecao & TODOS);
        let situacao = extra & (SECAO_RESERVA | SECAO_EFETIVA);
        // Sem cache vale mais que combinada, e só a combinada não deixa executar (medido).
        let cache = if extra & SECAO_SEM_CACHE != 0 {
            SEM_CACHE
        } else if extra & SECAO_COMBINADA != 0 {
            COMBINADA
        } else {
            0
        };
        if !aceitas.contains(&protecao)
            || tamanho == 0
            || situacao == SECAO_RESERVA | SECAO_EFETIVA
            || cache != 0 && situacao == 0
            || cache == COMBINADA && protecao >= EXECUCAO
        {
            return Err(Falha::Parametro);
        }
        Ok(Secao { tamanho, protecao, dados: 0, reserva: situacao == SECAO_RESERVA, cache, imagem: None })
    }

    /// Seção de programa. O conteúdo e o tamanho vêm do arquivo.
    pub fn de_programa(protecao: u32) -> Result<Self, Falha> {
        let so_dados = protecao & !0xff == SECAO_SO_DADOS;
        let basica = protecao & 0xff;
        if !so_dados && protecao & !0xff != SECAO_IMAGEM || so_dados && basica != LEITURA {
            return Err(Falha::Parametro);
        }
        Ok(Secao { imagem: Some(so_dados), ..Self::nova(basica, 1)? })
    }

    /// Direitos de um handle que nasce com esta proteção: consultar, ler e os comuns a todo objeto.
    pub fn acesso(&self) -> u32 {
        0xf_0001 | VER_LER
            | if self.gravavel() { VER_GRAVAR } else { 0 }
            | if self.protecao >= EXECUCAO { EXECUTAR_NO_HANDLE } else { 0 }
    }

    pub fn gravavel(&self) -> bool {
        self.protecao & (ESCRITA | EXECUCAO_ESCRITA) != 0
    }

    /// Proteção e tamanho da visão pedida por um handle com as permissões dadas. `n` zero vai até
    /// o fim da seção.
    pub fn visao(&self, permitido: u32, acesso: u32, de: u64, n: u64) -> Result<(u32, u64), Falha> {
        if acesso & !0xf_003f != 0 {
            return Err(Falha::Parametro);
        }
        let grava = acesso & VER_GRAVAR != 0;
        let basica = if grava {
            ESCRITA
        } else if acesso & VER_LER != 0 {
            LEITURA
        } else if acesso & VER_COPIA != 0 {
            COPIA
        } else {
            NADA
        };
        // Só executar, sem mais nada, dá uma visão sem acesso algum.
        let executa = acesso & VER_EXECUTAR != 0 && basica != NADA;
        let p = if executa { basica << 4 } else { basica };
        let precisa = if grava { VER_GRAVAR } else { VER_LER } | if executa { EXECUTAR_NO_HANDLE } else { 0 };
        if precisa & !(permitido & self.acesso()) != 0 {
            return Err(Falha::Acesso);
        }
        if !de.is_multiple_of(GRANULO) {
            return Err(Falha::Alinhamento);
        }
        // A seção ocupa páginas inteiras.
        let total = self.tamanho.next_multiple_of(PAGINA);
        let resto = total.checked_sub(de).filter(|r| *r > 0 && n <= *r).ok_or(Falha::Acesso)?;
        if p == NADA && self.cache != 0 || matches!(p, NADA | COPIA) && self.imagem == Some(true) {
            return Err(Falha::Parametro);
        }
        // Um programa tem as proteções dele, seja qual for o acesso pedido.
        let p = match self.imagem {
            Some(true) => LEITURA,
            Some(false) => EXECUCAO_COPIA,
            None => p | self.cache,
        };
        Ok((p, if n == 0 { resto } else { n }))
    }
}
