//! Relógios, datas e fusos horários (parte A08). Requisitos em `specs/A08/SPEC.md`.
//!
//! Instantes são contados em intervalos de 100 ns desde 1601.

use crate::fusos::{FUSOS, NOMES};
use crate::*;
use basculante_plataforma::{espera::ligado_ha, processos::Filho, relogio};
use std::sync::{
    atomic::{AtomicUsize, Ordering::Relaxed},
    Arc, OnceLock,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// `SYSTEMTIME`: ano, mês, dia da semana, dia, hora, minuto, segundo e milissegundo.
pub type Data = [u16; 8];

const DE_1601_A_1970: u64 = 11_644_473_600;
const SEGUNDO: u64 = 10_000_000;
const MINUTO: i64 = 600_000_000;
const DIA: u64 = 864_000_000_000;

pub fn tempo_de(t: SystemTime) -> u64 {
    let desde_1970 = match t.duration_since(UNIX_EPOCH) {
        Ok(d) => (d.as_nanos() / 100) as i128,
        Err(e) => -((e.duration().as_nanos() / 100) as i128),
    };
    (i128::from(DE_1601_A_1970 * SEGUNDO) + desde_1970).max(0) as u64
}

/// O contrário de `tempo_de`.
pub fn tempo_para(t: u64) -> SystemTime {
    let desde_1601 = Duration::new(t / SEGUNDO, (t % SEGUNDO) as u32 * 100);
    UNIX_EPOCH - Duration::from_secs(DE_1601_A_1970) + desde_1601
}

pub fn agora() -> u64 {
    tempo_de(SystemTime::now())
}

fn em_centenas(d: Duration) -> u64 {
    (d.as_nanos() / 100) as u64
}

/// Dias entre 1/3/0000 e 1/1/1601.
const ATE_1601: u64 = 584_694;

fn separar(tempo: u64) -> Data {
    let ms = tempo / 10_000;
    let dias = ms / 86_400_000;
    let no_dia = ms % 86_400_000;
    // Dias desde 1/3/0000, em ciclos de 400 anos; o ano começa em março.
    let d = dias + ATE_1601;
    let ciclo = d / 146_097;
    let d = d % 146_097;
    let ano = (d - d / 1_460 + d / 36_524 - d / 146_096) / 365;
    let d = d - (365 * ano + ano / 4 - ano / 100);
    let m = (5 * d + 2) / 153;
    let dia = d - (153 * m + 2) / 5 + 1;
    let mes = if m < 10 { m + 3 } else { m - 9 };
    let ano = ano + ciclo * 400 + u64::from(mes <= 2);
    // 1/1/1601 foi segunda-feira.
    [
        ano,
        mes,
        (dias + 1) % 7,
        dia,
        no_dia / 3_600_000,
        no_dia / 60_000 % 60,
        no_dia / 1_000 % 60,
        no_dia % 1_000,
    ]
    .map(|v| v as u16)
}

/// Dias de 1/1/1601 até a data, que precisa ser válida.
fn dias_ate(ano: u16, mes: u16, dia: u16) -> u64 {
    let (a, m) = match mes {
        1 | 2 => (u64::from(ano) - 1, u64::from(mes) + 9),
        _ => (u64::from(ano), u64::from(mes) - 3),
    };
    365 * a + a / 4 - a / 100 + a / 400 + (153 * m + 2) / 5 + u64::from(dia) - 1 - ATE_1601
}

fn dias_do_mes(ano: u16, mes: u16) -> u16 {
    match mes {
        2 if ano.is_multiple_of(4) && (!ano.is_multiple_of(100) || ano.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Hora do dia em centenas de nanossegundos, se for válida.
fn hora([_, _, _, _, h, m, s, ms]: Data) -> Option<u64> {
    let certa = h < 24 && m < 60 && s < 60 && ms < 1000;
    let ms = ((u64::from(h) * 60 + u64::from(m)) * 60 + u64::from(s)) * 1000 + u64::from(ms);
    certa.then_some(ms * 10_000)
}

/// O contrário de `separar`. O dia da semana não é olhado.
fn juntar(d: Data) -> Option<u64> {
    let [ano, mes, _, dia, ..] = d;
    let certa = (1601..=30827).contains(&ano)
        && (1..=12).contains(&mes)
        && (1..=dias_do_mes(ano, mes)).contains(&dia);
    let no_dia = hora(d)?;
    certa.then(|| dias_ate(ano, mes, dia) * DIA + no_dia)
}

/// Diferenças em minutos: a do fuso e as que se somam a ela fora e dentro do horário de verão. As
/// datas são de quando se volta ao horário padrão e de quando se entra no de verão.
#[derive(Clone, Copy, PartialEq)]
pub struct Regra {
    pub dif: i32,
    pub padrao: i32,
    pub verao: i32,
    pub volta: Data,
    pub entra: Data,
}

pub struct Fuso {
    pub chave: &'static str,
    /// A que vale quando as mudanças de cada ano são ignoradas.
    pub fixa: Regra,
    /// Regras e o ano em que cada uma começa. A primeira vale também para antes.
    pub anos: &'static [(u16, Regra)],
}

impl Fuso {
    /// Sem diferença entre maiúsculas e minúsculas.
    fn achar(chave: &[u16]) -> Option<&'static Self> {
        let barras = chave.iter().rev().take_while(|c| **c == b'\\'.into());
        let chave = &chave[..chave.len() - barras.count()];
        let minuscula = |c: u16| match u8::try_from(c) {
            Ok(c) => c.to_ascii_lowercase().into(),
            _ => c,
        };
        let i = FUSOS.binary_search_by(|f| {
            let desta = f.chave.encode_utf16().map(minuscula);
            desta.cmp(chave.iter().copied().map(minuscula))
        });
        i.ok().map(|i| &FUSOS[i])
    }

    /// O deste computador; UTC se o nome não for conhecido.
    fn local() -> &'static Self {
        static LOCAL: OnceLock<&Fuso> = OnceLock::new();
        LOCAL.get_or_init(|| {
            let achar = |n: String| NOMES.binary_search_by(|(m, _)| (*m).cmp(&n)).ok();
            let i = relogio::fuso().find_map(achar);
            i.map(|i| &FUSOS[usize::from(NOMES[i].1)])
                .or_else(|| Self::achar(&[85, 84, 67]))
                .expect("UTC está na lista")
        })
    }

    fn no_ano(&self, ano: u16) -> &Regra {
        // Medido: os últimos 999 valores contam como anos muito antigos.
        let ano = if ano >= 64_537 { 0 } else { ano };
        let depois = self.anos.partition_point(|(desde, _)| *desde <= ano);
        &self.anos[depois - 1].1
    }

    /// Carregar um fuso diferente do último zera o último erro.
    fn carregar(&'static self) {
        static ULTIMO: AtomicUsize = AtomicUsize::new(0);
        let eu = std::ptr::from_ref(self) as usize;
        if ULTIMO.swap(eu, Relaxed) != eu {
            set_last_error(0);
        }
    }
}

/// Para que lado é a conversão.
#[derive(Clone, Copy, PartialEq)]
enum Para {
    Local,
    Utc,
}

/// O instante mais tantos minutos, se couber.
fn somar(t: u64, minutos: i32) -> Option<Data> {
    let r = (t as i64).checked_add(i64::from(minutos) * MINUTO)?;
    u64::try_from(r).ok().map(separar)
}

impl Regra {
    fn tem_verao(&self) -> bool {
        self.volta[1] != 0 && self.entra[1] != 0
    }

    /// Instante da mudança no ano, na hora que o relógio local marcava.
    fn mudanca(d: Data, ano: u16) -> Option<i64> {
        let [fixo, mes, semana, vez, ..] = d;
        if fixo != 0 {
            return juntar(d).map(|t| t as i64);
        }
        if !(1..=12).contains(&mes) || !(1..=5).contains(&vez) {
            return None;
        }
        let primeiro = dias_ate(ano, mes, 1);
        // 1/1/1601 foi segunda-feira.
        let ate = match (u64::from(semana), (primeiro + 1) % 7) {
            (s, p) if s < p => s + 7 - p,
            (s, p) => s - p,
        };
        let mut dia = ate + 7 * (u64::from(vez) - 1);
        let ha = u64::from(dias_do_mes(ano, mes));
        if dia >= ha {
            dia -= 7;
        }
        if dia >= ha {
            return None;
        }
        Some(((primeiro + dia) * DIA + hora(d)?) as i64)
    }

    /// Se o instante cai no horário de verão do ano. `None` se as datas não prestam.
    fn no_verao(&self, t: i64, ano: u16, para: Para) -> Option<bool> {
        if !self.tem_verao() {
            return Some(false);
        }
        let (mut volta, mut entra) = (
            Self::mudanca(self.volta, ano)?,
            Self::mudanca(self.entra, ano)?,
        );
        match para {
            Para::Local => {
                volta += i64::from(self.dif.wrapping_add(self.verao)) * MINUTO;
                entra += i64::from(self.dif.wrapping_add(self.padrao)) * MINUTO;
            }
            Para::Utc => {}
        }
        Some(if entra < volta {
            t >= entra && t < volta
        } else {
            t < volta || t >= entra
        })
    }

    /// Diferença em minutos entre UTC e a hora local.
    fn diferenca(&self, t: i64, ano: u16, para: Para) -> Option<i32> {
        Some(match self.no_verao(t, ano, para)? {
            _ if !self.tem_verao() => self.dif,
            true => self.dif.wrapping_add(self.verao),
            false => self.dif.wrapping_add(self.padrao),
        })
    }
}

/// `TIME_ZONE_INFORMATION`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ficha {
    dif: i32,
    nome: [u16; 32],
    volta: Data,
    padrao: i32,
    nome_do_verao: [u16; 32],
    entra: Data,
    verao: i32,
}

/// `DYNAMIC_TIME_ZONE_INFORMATION`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FichaDinamica {
    ficha: Ficha,
    chave: [u16; 128],
    /// Ignorar as mudanças de cada ano.
    sem_anos: u8,
}

impl Ficha {
    /// Os nomes saem da chave: os do Windows são textos traduzidos.
    fn nova(f: &Fuso, r: &Regra) -> Self {
        let texto = |s: &str| {
            let mut t = [0; 32];
            t[..31]
                .iter_mut()
                .zip(s.encode_utf16())
                .for_each(|(d, c)| *d = c);
            t
        };
        Self {
            dif: r.dif,
            nome: texto(f.chave),
            volta: r.volta,
            padrao: r.padrao,
            nome_do_verao: texto(&f.chave.replace("Standard", "Daylight")),
            entra: r.entra,
            verao: r.verao,
        }
    }

    /// Se é igual à que `GetTimeZoneInformation` devolve agora. Essa segue as regras de cada ano.
    fn e_a_daqui(&self) -> bool {
        let (f, r, _) = em_vigor();
        let nome = |n: &[u16; 32]| n.split(|c| *c == 0).next().map(<[u16]>::to_vec);
        let outra = Self::nova(f, r);
        self.regra() == outra.regra()
            && nome(&self.nome) == nome(&outra.nome)
            && nome(&self.nome_do_verao) == nome(&outra.nome_do_verao)
    }

    fn regra(&self) -> Regra {
        Regra {
            dif: self.dif,
            padrao: self.padrao,
            verao: self.verao,
            volta: self.volta,
            entra: self.entra,
        }
    }
}

/// O fuso pedido e se as mudanças de cada ano valem. Nulo é o deste computador.
///
/// # Safety
/// `qual` precisa ser nulo ou legível.
unsafe fn escolher(qual: *const FichaDinamica) -> Result<Escolha, u32> {
    let (f, anos) = if qual.is_null() {
        (Fuso::local(), true)
    } else {
        // SAFETY: não é nulo, e quem chama garante que é legível.
        let q = unsafe { qual.read_unaligned() };
        let n = q.chave.iter().take_while(|c| **c != 0).count();
        let f = (n > 0).then(|| Fuso::achar(&q.chave[..n])).flatten();
        (f.ok_or(ERRO_ARQUIVO_NAO_ACHADO)?, q.sem_anos == 0)
    };
    Ok((f, anos))
}

fn regra_de((f, anos): Escolha, ano: u16) -> &'static Regra {
    if anos {
        f.no_ano(ano)
    } else {
        &f.fixa
    }
}

type Escolha = (&'static Fuso, bool);

/// O ano novo, na hora que o relógio local marca.
fn ano_novo(ano: u16) -> i64 {
    (dias_ate(ano, 1, 1) * DIA) as i64
}

/// Ano local e diferença em minutos num instante, numa linha do tempo sem buracos: cada ano começa à
/// meia-noite do relógio que valia no ano anterior.
fn em(f: Escolha, t: u64) -> Option<(u16, i32)> {
    let t = t as i64;
    let mut ano = separar(t as u64)[0];
    if ano > 1601 && t < ano_novo(ano) + i64::from(no_fim(f, ano - 1)?) * MINUTO {
        ano -= 1;
    } else if t >= ano_novo(ano + 1) + i64::from(no_fim(f, ano)?) * MINUTO {
        ano += 1;
    }
    let r = sem_buracos(f, ano);
    // Mudança na virada do ano já aconteceu quando ele começa; só a outra conta.
    if r.tem_verao() {
        let (sem, com) = (r.dif + r.padrao, r.dif + r.verao);
        let (entra, volta) = (Regra::mudanca(r.entra, ano)?, Regra::mudanca(r.volta, ano)?);
        if entra == ano_novo(ano) {
            let ja = t >= volta + i64::from(com) * MINUTO;
            return Some((ano, if ja { sem } else { com }));
        }
        if volta == ano_novo(ano) {
            let ja = t >= entra + i64::from(sem) * MINUTO;
            return Some((ano, if ja { com } else { sem }));
        }
    }
    Some((ano, r.diferenca(t, ano, Para::Local)?))
}

/// A regra do ano, com a mudança da primeira semana de janeiro, à meia-noite, trazida para o dia 1:
/// é assim que se escreve que o ano já começa mudado, seja qual for o dia da semana.
fn sem_buracos(f: Escolha, ano: u16) -> Regra {
    let mut r = *regra_de(f, ano);
    for d in [&mut r.volta, &mut r.entra] {
        if matches!(d, [0, 1, _, 1, 0, 0, 0, 0]) {
            d[2] = separar(ano_novo(ano) as u64)[2];
        }
    }
    r
}

/// Diferença no fim do ano.
fn no_fim(f: Escolha, ano: u16) -> Option<i32> {
    sem_buracos(f, ano).diferenca(ano_novo(ano + 1) - 1, ano, Para::Utc)
}

/// Último ano com que as funções que seguem as regras de cada ano trabalham.
const ULTIMO_ANO: u16 = 30_826;

fn para_local(f: Escolha, t: u64) -> Option<Data> {
    // Perto da virada do ano o vizinho também conta, e precisa existir.
    let antes = t < DIA && regra_de(f, 1601).tem_verao();
    if antes || separar(t + DIA)[0] > ULTIMO_ANO {
        return None;
    }
    somar(t, -em(f, t)?.1)
}

fn para_utc(f: Escolha, t: u64) -> Option<Data> {
    let ano = separar(t)[0];
    if ano > ULTIMO_ANO {
        return None;
    }
    let r = sem_buracos(f, ano);
    let local = t as i64;
    let mut d = r.diferenca(local, ano, Para::Utc)?;
    // Hora que o relógio pulou: segue a diferença que valia antes dela.
    let mut pulos = Vec::with_capacity(3);
    if r.tem_verao() {
        let (sem, com) = (r.dif + r.padrao, r.dif + r.verao);
        pulos.push((Regra::mudanca(r.entra, ano)?, sem, com));
        pulos.push((Regra::mudanca(r.volta, ano)?, com, sem));
    }
    pulos.retain(|(quando, ..)| *quando != ano_novo(ano));
    let mudou_na_virada = pulos.len() == 1;
    if ano > 1601 && !mudou_na_virada {
        let comeco = r.diferenca(ano_novo(ano), ano, Para::Utc)?;
        pulos.push((ano_novo(ano), no_fim(f, ano - 1)?, comeco));
    }
    for (quando, antes, depois) in pulos {
        let ate = quando + i64::from(antes - depois) * MINUTO;
        if (quando..ate).contains(&local) {
            d = antes;
        }
    }
    somar(t, d)
}

/// Regra em vigor neste computador e a diferença de agora, em minutos.
fn em_vigor() -> (&'static Fuso, &'static Regra, i32) {
    let (f, t) = (Fuso::local(), agora());
    let (ano, d) = em((f, true), t).unwrap_or((separar(t)[0], f.fixa.dif));
    let r = f.no_ano(ano);
    (f, r, d)
}

/// # Safety
/// `quando` precisa ser gravável.
pub unsafe extern "win64" fn get_system_time_as_file_time(quando: *mut u64) {
    // SAFETY: garantido por quem chama.
    unsafe { quando.write_unaligned(agora()) };
}

/// # Safety
/// `saida` precisa apontar para 16 bytes graváveis.
pub unsafe extern "win64" fn get_system_time(saida: *mut Data) {
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(separar(agora())) };
}

/// # Safety
/// `saida` precisa apontar para 16 bytes graváveis.
pub unsafe extern "win64" fn get_local_time(saida: *mut Data) {
    let t = agora() as i64 - i64::from(em_vigor().2) * MINUTO;
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(separar(t as u64)) };
}

/// Acertar o relógio exige um privilégio que programas comuns não têm.
///
/// # Safety
/// `data` precisa apontar para 16 bytes.
pub unsafe extern "win64" fn set_system_time(data: *const Data) -> i32 {
    // SAFETY: garantido por quem chama.
    let certa = juntar(unsafe { data.read_unaligned() }).is_some();
    let erro = if certa {
        ERRO_SEM_PRIVILEGIO
    } else {
        ERRO_PARAMETRO_INVALIDO
    };
    falhar(erro, FALSO)
}

pub extern "win64" fn set_time_zone_information(_fuso: usize) -> i32 {
    falhar(ERRO_SEM_PRIVILEGIO, FALSO)
}

/// # Safety
/// `tempo` precisa apontar para 8 bytes e `saida` para 16 graváveis.
pub unsafe extern "win64" fn file_time_to_system_time(tempo: *const u64, saida: *mut Data) -> i32 {
    // SAFETY: garantido por quem chama.
    let tempo = unsafe { tempo.read_unaligned() };
    if tempo > i64::MAX as u64 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(separar(tempo)) };
    VERDADEIRO
}

/// # Safety
/// `data` precisa apontar para 16 bytes e `saida` para 8 graváveis.
pub unsafe extern "win64" fn system_time_to_file_time(data: *const Data, saida: *mut u64) -> i32 {
    // SAFETY: garantido por quem chama.
    let t = juntar(unsafe { data.read_unaligned() }).ok_or(ERRO_PARAMETRO_INVALIDO);
    // SAFETY: garantido por quem chama.
    verdade(t.map(|t| unsafe { saida.write_unaligned(t) }))
}

/// # Safety
/// Os dois precisam apontar para 8 bytes.
pub unsafe extern "win64" fn compare_file_time(a: *const u64, b: *const u64) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { a.read_unaligned().cmp(&b.read_unaligned()) as i32 }
}

/// Usa a diferença de agora, seja qual for a data, e dá a volta nos extremos.
///
/// # Safety
/// `de` precisa apontar para 8 bytes, e `para`, para 8 graváveis.
pub unsafe extern "win64" fn file_time_to_local_file_time(de: *const u64, para: *mut u64) -> i32 {
    let d = i64::from(em_vigor().2) * MINUTO;
    // SAFETY: garantido por quem chama.
    unsafe { para.write_unaligned(de.read_unaligned().wrapping_sub(d as u64)) };
    VERDADEIRO
}

/// O contrário de `file_time_to_local_file_time`.
///
/// # Safety
/// Como `file_time_to_local_file_time`.
pub unsafe extern "win64" fn local_file_time_to_file_time(de: *const u64, para: *mut u64) -> i32 {
    let d = i64::from(em_vigor().2) * MINUTO;
    // SAFETY: garantido por quem chama.
    unsafe { para.write_unaligned(de.read_unaligned().wrapping_add(d as u64)) };
    VERDADEIRO
}

/// Arredonda para cima, de dois em dois segundos.
///
/// # Safety
/// `tempo` precisa apontar para 8 bytes; `data` e `horario`, para 2 graváveis.
pub unsafe extern "win64" fn file_time_to_dos_date_time(
    tempo: *const u64,
    data: *mut u16,
    horario: *mut u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let t = unsafe { tempo.read_unaligned() }.div_ceil(2 * SEGUNDO) * 2;
    let [ano, mes, _, dia, h, m, s, _] = separar(t.saturating_mul(SEGUNDO));
    if t > i64::MAX as u64 / SEGUNDO || !(1980..2108).contains(&ano) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        data.write_unaligned((ano - 1980) << 9 | mes << 5 | dia);
        horario.write_unaligned(h << 11 | m << 5 | (s / 2));
    }
    VERDADEIRO
}

/// # Safety
/// `tempo` precisa apontar para 8 bytes graváveis.
pub unsafe extern "win64" fn dos_date_time_to_file_time(
    data: u16,
    horario: u16,
    tempo: *mut u64,
) -> i32 {
    let (ano, mes, dia) = ((data >> 9) + 1980, data >> 5 & 15, data & 31);
    let (h, m, s) = (horario >> 11, horario >> 5 & 63, (horario & 31) * 2);
    let t = juntar([ano, mes, 0, dia, h, m, s, 0]).ok_or(ERRO_PARAMETRO_INVALIDO);
    // SAFETY: garantido por quem chama.
    verdade(t.map(|t| unsafe { tempo.write_unaligned(t) }))
}

/// Devolve 0 se o fuso não tem horário de verão, 1 fora dele e 2 dentro.
///
/// # Safety
/// `info` precisa apontar para 172 bytes graváveis.
pub unsafe extern "win64" fn get_time_zone_information(info: *mut Ficha) -> u32 {
    let (f, r, d) = em_vigor();
    f.carregar();
    // SAFETY: garantido por quem chama.
    unsafe { info.write_unaligned(Ficha::nova(f, r)) };
    match r.tem_verao() {
        false => 0,
        true if d == r.dif + r.verao => 2,
        true => 1,
    }
}

/// # Safety
/// `info` precisa apontar para 432 bytes graváveis.
pub unsafe extern "win64" fn get_dynamic_time_zone_information(info: *mut FichaDinamica) -> u32 {
    let mut chave = [0; 128];
    let nome = Fuso::local().chave.encode_utf16();
    chave.iter_mut().zip(nome).for_each(|(d, c)| *d = c);
    // SAFETY: garantido por quem chama; a ficha comum é o começo da dinâmica.
    unsafe {
        (&raw mut (*info).chave).write_unaligned(chave);
        (&raw mut (*info).sem_anos).write(0);
        get_time_zone_information(info.cast())
    }
}

/// # Safety
/// `qual` precisa ser nulo ou legível, e `info`, gravável.
pub unsafe extern "win64" fn get_time_zone_information_for_year(
    ano: u16,
    qual: *const FichaDinamica,
    info: *mut Ficha,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let f = unsafe { escolher(qual) };
    verdade(f.map(|f| {
        f.0.carregar();
        // SAFETY: garantido por quem chama.
        unsafe { info.write_unaligned(Ficha::nova(f.0, regra_de(f, ano))) }
    }))
}

/// # Safety
/// `fuso` precisa ser nulo ou legível; `de`, apontar para 16 bytes, e `para`, para 16 graváveis.
unsafe fn com_ficha(fuso: *const Ficha, de: *const Data, para: *mut Data, lado: Para) -> i32 {
    // SAFETY: garantido por quem chama.
    let de = unsafe { de.read_unaligned() };
    // SAFETY: não é nulo, e quem chama garante que é legível.
    let ficha = (!fuso.is_null()).then(|| unsafe { fuso.read_unaligned() });
    let regra = match ficha.filter(|f| !f.e_a_daqui()) {
        Some(f) => f.regra(),
        // Segue as regras de cada ano, mas sem emendar um ano no outro.
        None => *Fuso::local().no_ano(de[0]),
    };
    let r = juntar(de).and_then(|t| {
        let d = regra.diferenca(t as i64, de[0], lado)?;
        somar(
            t,
            if lado == Para::Local {
                d.checked_neg()?
            } else {
                d
            },
        )
    });
    let r = r.ok_or(ERRO_PARAMETRO_INVALIDO);
    // SAFETY: garantido por quem chama.
    verdade(r.map(|d| unsafe { para.write_unaligned(d) }))
}

/// # Safety
/// Como `com_ficha`.
unsafe fn com_fuso(
    fuso: *const FichaDinamica,
    de: *const Data,
    para: *mut Data,
    lado: Para,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let (f, de) = unsafe { (escolher(fuso), de.read_unaligned()) };
    let r = f.and_then(|f| {
        let r = juntar(de).and_then(|t| match lado {
            Para::Local => para_local(f, t),
            Para::Utc => para_utc(f, t),
        });
        r.ok_or(ERRO_PARAMETRO_INVALIDO)
    });
    // SAFETY: garantido por quem chama.
    verdade(r.map(|d| unsafe { para.write_unaligned(d) }))
}

/// # Safety
/// Como `com_ficha`.
pub unsafe extern "win64" fn system_time_to_tz_specific_local_time(
    fuso: *const Ficha,
    de: *const Data,
    para: *mut Data,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { com_ficha(fuso, de, para, Para::Local) }
}

/// # Safety
/// Como `com_ficha`.
pub unsafe extern "win64" fn tz_specific_local_time_to_system_time(
    fuso: *const Ficha,
    de: *const Data,
    para: *mut Data,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { com_ficha(fuso, de, para, Para::Utc) }
}

/// # Safety
/// Como `com_ficha`.
pub unsafe extern "win64" fn system_time_to_tz_specific_local_time_ex(
    fuso: *const FichaDinamica,
    de: *const Data,
    para: *mut Data,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { com_fuso(fuso, de, para, Para::Local) }
}

/// # Safety
/// Como `com_ficha`.
pub unsafe extern "win64" fn tz_specific_local_time_to_system_time_ex(
    fuso: *const FichaDinamica,
    de: *const Data,
    para: *mut Data,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { com_fuso(fuso, de, para, Para::Utc) }
}

pub extern "win64" fn get_tick_count64() -> u64 {
    ligado_ha().as_millis() as u64
}

pub extern "win64" fn get_tick_count() -> u32 {
    get_tick_count64() as u32
}

/// # Safety
/// `valor` precisa ser gravável.
pub unsafe extern "win64" fn query_performance_counter(valor: *mut u64) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { valor.write_unaligned(em_centenas(ligado_ha())) };
    VERDADEIRO
}

/// # Safety
/// `valor` precisa ser gravável.
pub unsafe extern "win64" fn query_performance_frequency(valor: *mut u64) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { valor.write_unaligned(SEGUNDO) };
    VERDADEIRO
}

/// # Safety
/// `valor` precisa ser gravável.
pub unsafe extern "win64" fn query_unbiased_interrupt_time(valor: *mut u64) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { valor.write_unaligned(em_centenas(relogio::acordado_ha())) };
    VERDADEIRO
}

/// O relógio anda 15,625 ms a cada 15,625 ms: quem o acerta é o hospedeiro.
///
/// # Safety
/// Os três precisam ser graváveis.
pub unsafe extern "win64" fn get_system_time_adjustment(
    soma: *mut u32,
    intervalo: *mut u32,
    desligado: *mut i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        soma.write_unaligned(156_250);
        intervalo.write_unaligned(156_250);
        desligado.write_unaligned(FALSO);
    }
    VERDADEIRO
}

/// Criação, fim, tempo no núcleo e tempo no programa.
pub type Tempos = [u64; 4];

/// Ainda sem o fim. A criação fica guardada, para ser sempre a mesma.
fn montar(o: &objetos::Objeto, (comecou, g): relogio::Tempos) -> Tempos {
    let criado = o.criado.get_or_init(|| {
        let idade = em_centenas(ligado_ha().saturating_sub(comecou));
        agora().saturating_sub(idade)
    });
    [*criado, 0, em_centenas(g.nucleo), em_centenas(g.programa)]
}

fn tempos(o: &Arc<objetos::Objeto>, id: u32, e_thread: bool, eu: bool) -> Result<Tempos, u32> {
    if let Some(t) = o.fim.get() {
        return Ok(*t);
    }
    let mut t = relogio::de_outro(id, e_thread).ok_or(ERRO_NEGADO)?;
    if eu {
        t.1 = relogio::gasto(e_thread);
    }
    Ok(montar(o, t))
}

/// Guarda os tempos finais de quem terminou.
pub fn terminou<const N: usize>(quem: [&Arc<objetos::Objeto>; N], t: Option<relogio::Tempos>) {
    for (o, t) in quem.into_iter().zip(std::iter::repeat(t)) {
        if let Some(t) = t {
            let mut t = montar(o, t);
            t[1] = agora();
            let _ = o.fim.set(t);
        }
    }
}

/// # Safety
/// Os quatro ponteiros precisam ser graváveis.
unsafe fn entregar(r: Result<Tempos, u32>, para: [*mut u64; 4]) -> i32 {
    verdade(r.map(|t| {
        for (p, t) in para.into_iter().zip(t) {
            // SAFETY: garantido por quem chama.
            unsafe { p.write_unaligned(t) };
        }
    }))
}

/// # Safety
/// Os quatro ponteiros precisam ser graváveis.
pub unsafe extern "win64" fn get_process_times(
    handle: usize,
    criado: *mut u64,
    fim: *mut u64,
    nucleo: *mut u64,
    programa: *mut u64,
) -> i32 {
    let r = criacao::processo_de(handle).and_then(|(o, f): (_, Option<Arc<Filho>>)| {
        let eu = f.is_none();
        tempos(&o, f.map_or_else(std::process::id, |f| f.id), false, eu)
    });
    // SAFETY: garantido por quem chama.
    unsafe { entregar(r, [criado, fim, nucleo, programa]) }
}

/// # Safety
/// Os quatro ponteiros precisam ser graváveis.
pub unsafe extern "win64" fn get_thread_times(
    handle: usize,
    criado: *mut u64,
    fim: *mut u64,
    nucleo: *mut u64,
    programa: *mut u64,
) -> i32 {
    let r = thread::identificar(handle).and_then(|(o, id, daqui)| {
        // De outro processo, só a principal, que tem o número do processo.
        tempos(&o, id, daqui, id == basculante_plataforma::id_da_thread())
    });
    // SAFETY: garantido por quem chama.
    unsafe { entregar(r, [criado, fim, nucleo, programa]) }
}

/// O tempo do núcleo inclui o tempo parado.
///
/// # Safety
/// Cada ponteiro precisa ser nulo ou gravável.
pub unsafe extern "win64" fn get_system_times(
    parado: *mut u64,
    nucleo: *mut u64,
    programas: *mut u64,
) -> i32 {
    let Some([p, n, u]) = relogio::do_sistema() else {
        return falhar(ERRO_FALHA_GERAL, FALSO);
    };
    for (onde, t) in [(parado, p), (nucleo, n + p), (programas, u)] {
        if !onde.is_null() {
            // SAFETY: não é nulo, e quem chama garante que é gravável.
            unsafe { onde.write_unaligned(em_centenas(t)) };
        }
    }
    VERDADEIRO
}

/// A unidade não é prometida a ninguém; aqui são nanossegundos de processador.
///
/// # Safety
/// `ciclos` precisa ser gravável.
pub unsafe extern "win64" fn query_process_cycle_time(handle: usize, ciclos: *mut u64) -> i32 {
    let r = criacao::processo_de(handle).and_then(|(o, f)| match f {
        None => Ok(relogio::ciclos_do_processo().as_nanos() as u64),
        Some(f) => tempos(&o, f.id, false, false).map(|t| (t[2] + t[3]) * 100),
    });
    // SAFETY: garantido por quem chama.
    verdade(r.map(|n| unsafe { ciclos.write_unaligned(n) }))
}

/// # Safety
/// `ciclos` precisa ser gravável.
pub unsafe extern "win64" fn query_thread_cycle_time(handle: usize, ciclos: *mut u64) -> i32 {
    let eu = basculante_plataforma::id_da_thread();
    let r = thread::identificar(handle).and_then(|(o, id, daqui)| match id == eu {
        true => Ok(relogio::ciclos_da_thread().as_nanos() as u64),
        false => tempos(&o, id, daqui, false).map(|t| (t[2] + t[3]) * 100),
    });
    // SAFETY: garantido por quem chama.
    verdade(r.map(|n| unsafe { ciclos.write_unaligned(n) }))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn separa_e_junta_datas() {
        assert_eq!(separar(0), [1601, 1, 1, 1, 0, 0, 0, 0]);
        // 1/1/1970, quinta-feira
        assert_eq!(separar(134_774 * DIA), [1970, 1, 4, 1, 0, 0, 0, 0]);
        // 29/2/2000, terça-feira, 23:59:59,999
        let fim = 145_790 * DIA + DIA - 10_000;
        assert_eq!(separar(fim), [2000, 2, 2, 29, 23, 59, 59, 999]);
        for d in (0..10_674_000).step_by(13) {
            let t = d * DIA + d * 977_777 % DIA / 10_000 * 10_000;
            assert_eq!(juntar(separar(t)), Some(t));
        }
    }

    #[test]
    fn listas_em_ordem() {
        let chave = |i: usize| FUSOS[i].chave.to_ascii_lowercase();
        assert!((1..FUSOS.len()).all(|i| chave(i - 1) < chave(i)));
        assert!(NOMES.windows(2).all(|n| n[0].0 < n[1].0));
        assert!(NOMES.iter().all(|n| usize::from(n.1) < FUSOS.len()));
        let anos = |f: &Fuso| f.anos[0].0 == 0 && f.anos.windows(2).all(|a| a[0].0 < a[1].0);
        assert!(FUSOS.iter().all(anos));
    }
}
