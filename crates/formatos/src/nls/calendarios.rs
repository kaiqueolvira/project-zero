//! Os calendários de cada idioma e as contas de cada um. Requisitos em `specs/A06/SPEC.md`.
//!
//! A tabela sai de `ferramentas/calendarios.py`, que pergunta ao Windows por funções públicas. Tem textos; listas de
//! textos; idiomas (nome, horas com e sem segundos, calendários na ordem da lista); um bit por ano persa, aceso se
//! ele tem 366 dias; e doze bits por ano de Umm al-Qura, acesos nos meses de 30 dias. Cada calendário diz de qual
//! outro, dos que vieram antes, ele copia o que não traz.

use super::idiomas::Idioma;
use super::Tabela;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const GREGORIANO: u8 = 1;
/// O gregoriano com os textos em inglês dos Estados Unidos.
pub const GREGORIANO_EM_INGLES: u8 = 2;
pub const JAPONES: u8 = 3;
pub const COREANO: u8 = 5;
const ISLAMICO: u8 = 6;
const TAILANDES: u8 = 7;
pub const HEBRAICO: u8 = 8;
const PERSA: u8 = 22;
const UMM_AL_QURA: u8 = 23;

/// Os tipos de dado de um calendário.
pub const NUMERO: u32 = 1;
pub const PRIMEIROS_ANOS: u32 = 3;
pub const ERAS: u32 = 4;
pub const DATAS_CURTAS: u32 = 5;
pub const DATAS_LONGAS: u32 = 6;
pub const DIAS: u32 = 7;
pub const DIAS_CURTOS: u32 = 0xe;
pub const MESES: u32 = 0x15;
pub const MESES_CURTOS: u32 = 0x22;
pub const ANO_E_MES: u32 = 0x2f;
pub const MAIOR_ANO_CURTO: u32 = 0x30;
pub const MES_E_DIA: u32 = 0x38;
pub const ULTIMO_TIPO: u32 = 0x3a;
/// Os meses no genitivo vêm depois de todos os tipos.
const MESES_NO_GENITIVO: usize = ULTIMO_TIPO as usize;
const QUANTOS: usize = MESES_NO_GENITIVO + (ANO_E_MES - MESES) as usize;

pub struct Calendario {
    pub numero: u8,
    listas: Vec<u16>,
}

pub struct DoIdioma {
    horas: [u16; 2],
    calendarios: Vec<usize>,
}

struct Calendarios {
    textos: Vec<&'static [u8]>,
    listas: Vec<Vec<u16>>,
    calendarios: Vec<Calendario>,
    idiomas: HashMap<&'static str, DoIdioma>,
    /// Dia em que começa cada ano persa, desde o 979.
    anos_persas: Vec<i32>,
    /// Dia em que começa cada mês de Umm al-Qura, desde o ano 1318, e o dia depois do último.
    meses_arabes: Vec<i32>,
}

fn tabela() -> &'static Calendarios {
    static TABELA: OnceLock<Calendarios> = OnceLock::new();
    TABELA.get_or_init(|| {
        let t = &mut Tabela(include_bytes!("calendarios.bin"));
        let textos = t.lista(|t| {
            let n = usize::from(t.u16());
            t.pegar(n * 2)
        });
        let listas = t.lista(|t| t.lista(|t| t.u16()));
        let mut calendarios: Vec<Calendario> = Vec::new();
        let idiomas = t.lista(|t| {
            let n = usize::from(t.u8());
            let nome = std::str::from_utf8(t.pegar(n)).expect("a tabela só tem nomes em ASCII");
            let horas = [t.u16(), t.u16()];
            let seus = t.lista(|t| {
                let numero = t.u8();
                let mut listas = match calendarios.get(usize::from(t.u16())) {
                    Some(base) => base.listas.clone(),
                    None => vec![0; QUANTOS],
                };
                for _ in 0..t.u16() {
                    let i = usize::from(t.u8());
                    listas[i] = t.u16();
                }
                calendarios.push(Calendario { numero, listas });
                calendarios.len() - 1
            });
            let seus = DoIdioma {
                horas,
                calendarios: seus,
            };
            (nome, seus)
        });
        let n = usize::from(t.u16());
        let bits = t.pegar(n);
        let mut anos_persas = vec![COMECO_DO_ANO_979, COMECO_DO_ANO_979 + 365];
        let mut dia = COMECO_DO_ANO_979 + 365;
        // O último ano começa antes do fim do ano 9999, que é até onde a conta vale.
        for ano in 0..ANOS_PERSAS {
            dia += 365 + i32::from(bits[ano / 8] >> (ano % 8) & 1);
            anos_persas.push(dia);
        }
        let anos: Vec<u16> = t.lista(|t| t.u16());
        let mut dia = dias(1900, 4, 30);
        let mut meses_arabes = vec![dia];
        for mes in 0..anos.len() * 12 {
            dia += 29 + i32::from(anos[mes / 12] >> (mes % 12) & 1);
            meses_arabes.push(dia);
        }
        Calendarios {
            textos,
            listas,
            calendarios,
            idiomas,
            anos_persas,
            meses_arabes,
        }
    })
}

/// O 980 começa em 21 de março de 1601, e o anterior tem 365 dias.
const COMECO_DO_ANO_979: i32 = 79 - 365;
const ANOS_PERSAS: usize = 8398;

fn textos(lista: u16) -> impl Iterator<Item = Vec<u16>> {
    let tabela = tabela();
    tabela.listas[usize::from(lista)].iter().map(|i| {
        let (pares, _) = tabela.textos[usize::from(*i)].as_chunks();
        pares.iter().map(|p| u16::from_le_bytes(*p)).collect()
    })
}

impl Idioma {
    fn seus_calendarios(&self) -> &'static DoIdioma {
        // Todo idioma da outra tabela está nesta; há um teste para isso.
        &tabela().idiomas[self.nome_da_base()]
    }

    /// Os calendários do idioma; o primeiro é o padrão.
    pub fn calendarios(&self) -> impl Iterator<Item = &'static Calendario> {
        let seus = self.seus_calendarios().calendarios.iter();
        seus.map(|i| &tabela().calendarios[*i])
    }

    pub fn calendario(&self, numero: u32) -> Option<&'static Calendario> {
        self.calendarios().find(|c| u32::from(c.numero) == numero)
    }

    /// Os jeitos de escrever a hora; o primeiro é o padrão.
    pub fn horas(&self, sem_segundos: bool) -> impl Iterator<Item = Vec<u16>> {
        textos(self.seus_calendarios().horas[usize::from(sem_segundos)])
    }
}

impl Calendario {
    /// Todos os valores de um tipo, de 1 a [`ULTIMO_TIPO`]. O genitivo só muda os meses.
    pub fn valores(&self, tipo: u32, genitivo: bool) -> impl Iterator<Item = Vec<u16>> {
        let coluna = if genitivo && (MESES..ANO_E_MES).contains(&tipo) {
            MESES_NO_GENITIVO + (tipo - MESES) as usize
        } else {
            tipo as usize - 1
        };
        // Um mês que não existe vem vazio, menos no genitivo, em que nem vem.
        textos(self.listas[coluna]).filter(move |t| !(genitivo && t.is_empty()))
    }

    /// O primeiro valor. Vazio, se não há nenhum.
    pub fn valor(&self, tipo: u32, genitivo: bool) -> Vec<u16> {
        self.valores(tipo, genitivo).next().unwrap_or_default()
    }
}

/// Os nomes das eras japonesas em inglês, da mais nova para a mais velha.
pub const ERAS_EM_INGLES: u32 = 0x3b;
/// Os mesmos nomes, só com a primeira letra.
pub const ERAS_CURTAS_EM_INGLES: u32 = 0x3c;
/// Como se escreve o primeiro ano de uma era japonesa.
pub const PRIMEIRO_ANO_DA_ERA: u32 = 0x3d;

/// Medido: só o calendário japonês tem estes tipos, e com os mesmos textos em todo idioma que o usa.
pub fn das_eras(tipo: u32) -> Option<&'static [&'static str]> {
    Some(match tipo {
        ERAS_EM_INGLES => &["Reiwa", "Heisei", "Showa", "Taisho", "Meiji"],
        ERAS_CURTAS_EM_INGLES => &["R", "H", "S", "T", "M"],
        PRIMEIRO_ANO_DA_ERA => &["元年"],
        _ => return None,
    })
}

/// O maior ano que se escreve com dois algarismos. Vale para todo número de calendário, mesmo sem uso no idioma.
pub fn maior_ano_curto(calendario: u32) -> Option<&'static str> {
    Some(match calendario {
        1 | 2 | 9..=13 => "2049",
        5 => "4382",
        6 | 23 => "1451",
        7 => "2592",
        8 => "5810",
        22 => "1429",
        1..=24 => "99",
        _ => return None,
    })
}

/// Dias desde 1º de janeiro de 1601, que foi uma segunda-feira.
pub fn dias(ano: i32, mes: i32, dia: i32) -> i32 {
    let anos = ano - 1601;
    let bissextos = anos / 4 - anos / 100 + anos / 400;
    let antes: i32 = (1..mes).map(|m| dias_do_mes(ano, m)).sum();
    anos * 365 + bissextos + antes + dia - 1
}

pub fn dias_do_mes(ano: i32, mes: i32) -> i32 {
    match mes {
        2 if ano % 4 == 0 && (ano % 100 != 0 || ano % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Uma data já no calendário pedido.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Data {
    pub ano: i32,
    pub mes: i32,
    pub dia: i32,
    /// Posição do nome do mês e da era nas listas do calendário.
    pub nome_do_mes: u32,
    pub era: usize,
}

/// Primeiro dia de cada era japonesa, da mais nova para a mais antiga.
const ERAS_JAPONESAS: [(i32, i32, i32); 5] = [
    (2019, 5, 1),
    (1989, 1, 8),
    (1926, 12, 25),
    (1912, 7, 30),
    (1868, 1, 1),
];

/// A data em outro calendário. Nada, se ele não chega lá.
pub fn converter(calendario: u8, ano: i32, mes: i32, dia: i32) -> Option<Data> {
    let data = |ano, mes, dia| Data {
        ano,
        mes,
        dia,
        nome_do_mes: mes as u32 - 1,
        era: 0,
    };
    let hoje = dias(ano, mes, dia);
    let por_dia = matches!(calendario, ISLAMICO | HEBRAICO | PERSA | UMM_AL_QURA);
    if por_dia && ano > 9999 {
        return None;
    }
    Some(match calendario {
        COREANO => data(ano + 2333, mes, dia),
        TAILANDES => data(ano + 543, mes, dia),
        JAPONES => {
            let achada = |inicio: &(i32, i32, i32)| (ano, mes, dia) >= *inicio;
            let era = ERAS_JAPONESAS.iter().position(achada);
            // Antes da primeira era vale o nome dela, com o ano comum.
            let ano = era.map_or(ano, |e| ano - ERAS_JAPONESAS[e].0 + 1);
            Data {
                era: era.unwrap_or(ERAS_JAPONESAS.len() - 1),
                ..data(ano, mes, dia)
            }
        }
        ISLAMICO => {
            let (ano, mes, dia) = islamica(hoje);
            data(ano, mes, dia)
        }
        HEBRAICO => return hebraica(hoje).filter(|_| hoje <= dias(2239, 9, 29)),
        PERSA => {
            let comecos = &tabela().anos_persas;
            let i = comecos.partition_point(|c| *c <= hoje) - 1;
            let resto = hoje - comecos[i];
            // Seis meses de 31 dias, cinco de 30 e o resto.
            let (mes, dia) = if resto < 186 {
                (resto / 31, resto % 31)
            } else {
                (6 + (resto - 186) / 30, (resto - 186) % 30)
            };
            data(979 + i as i32, mes + 1, dia + 1)
        }
        UMM_AL_QURA => {
            let comecos = &tabela().meses_arabes;
            let i = comecos.partition_point(|c| *c <= hoje);
            if i == 0 || i == comecos.len() {
                return None;
            }
            let meses = i as i32 - 1;
            data(1318 + meses / 12, meses % 12 + 1, hoje - comecos[i - 1] + 1)
        }
        _ => data(ano, mes, dia),
    })
}

/// O islâmico de contas: ciclos de 30 anos, com 11 de um dia a mais.
fn islamica(hoje: i32) -> (i32, i32, i32) {
    const LONGOS: [i32; 11] = [2, 5, 7, 10, 13, 16, 18, 21, 24, 26, 29];
    const DIAS_DO_CICLO: i32 = 10631;
    let desde_o_comeco = hoje + 357_375;
    let mut ano = desde_o_comeco / DIAS_DO_CICLO * 30 + 1;
    let mut resto = desde_o_comeco % DIAS_DO_CICLO;
    loop {
        let do_ano = 354 + i32::from(LONGOS.contains(&(ano % 30)));
        if resto < do_ano {
            break;
        }
        resto -= do_ano;
        ano += 1;
    }
    // Meses de 30 e 29 dias, um sim, outro não; o dia a mais fica no último.
    let mes = (resto * 2 / 59).min(11);
    (ano, mes + 1, resto - (mes * 59 + 1) / 2 + 1)
}

/// Dia em que o ano hebraico começa, contado do começo do calendário: a lua nova média de cada mês, com os
/// adiamentos de sempre.
fn ano_novo_hebraico(ano: i32) -> i32 {
    let lua = |ano: i32| {
        let meses = (235 * ano - 234).div_euclid(19);
        let partes = 12084 + 13753 * i64::from(meses);
        let dia = meses * 29 + (partes / 25920) as i32;
        dia + i32::from(3 * (dia + 1) % 7 < 3)
    };
    let (antes, este, depois) = (lua(ano - 1), lua(ano), lua(ano + 1));
    let adiado = match (depois - este, este - antes) {
        (356, _) => 2,
        (_, 382) => 1,
        _ => 0,
    };
    este + adiado
}

fn hebraica(hoje: i32) -> Option<Data> {
    let hoje = hoje + 1_957_816;
    // O ano começa entre setembro e outubro; o palpite nunca passa de um.
    let mut ano = (f64::from(hoje) / 365.2468) as i32 + 2;
    while ano_novo_hebraico(ano) > hoje {
        ano -= 1;
    }
    let comeco = ano_novo_hebraico(ano);
    let tamanho = ano_novo_hebraico(ano + 1) - comeco;
    let longo = tamanho > 380;
    let meses = [
        30,
        29 + i32::from(tamanho % 10 == 5),
        30 - i32::from(tamanho % 10 == 3),
        29,
        30,
        if longo { 30 } else { 29 },
        // Só os anos longos têm o segundo adar.
        if longo { 29 } else { 0 },
        30,
        29,
        30,
        29,
        30,
        29,
    ];
    let mut dia = hoje - comeco;
    for (nome, tamanho) in (0u32..).zip(meses) {
        if dia < tamanho {
            let pulou = !longo && nome > 6;
            return Some(Data {
                ano,
                mes: nome as i32 + 1 - i32::from(pulou),
                dia: dia + 1,
                nome_do_mes: nome,
                era: 0,
            });
        }
        dia -= tamanho;
    }
    None
}

#[cfg(test)]
mod testes {
    use super::super::idiomas::idiomas;
    use super::*;

    fn em(calendario: u8, ano: i32, mes: i32, dia: i32) -> Option<(i32, i32, i32)> {
        converter(calendario, ano, mes, dia).map(|d| (d.ano, d.mes, d.dia))
    }

    #[test]
    fn contas_medidas() {
        assert_eq!(em(PERSA, 1601, 1, 1), Some((979, 10, 11)));
        assert_eq!(em(PERSA, 1601, 3, 20), Some((979, 12, 29)));
        assert_eq!(em(PERSA, 2026, 12, 4), Some((1405, 9, 13)));
        assert!(em(PERSA, 9999, 12, 31).is_some() && em(PERSA, 10000, 1, 1).is_none());
        assert_eq!(em(ISLAMICO, 1601, 1, 1), Some((1009, 6, 26)));
        assert_eq!(em(ISLAMICO, 2077, 11, 17), Some((1501, 1, 2)));
        assert_eq!(em(UMM_AL_QURA, 1900, 4, 30), Some((1318, 1, 1)));
        assert_eq!(em(UMM_AL_QURA, 2077, 11, 16), Some((1500, 12, 30)));
        assert_eq!(em(UMM_AL_QURA, 1900, 4, 29), None);
        assert_eq!(em(UMM_AL_QURA, 2077, 11, 17), None);
        assert_eq!(em(HEBRAICO, 1601, 3, 21), Some((5361, 7, 17)));
        assert_eq!(em(HEBRAICO, 2026, 12, 4), Some((5787, 3, 24)));
        assert_eq!(em(HEBRAICO, 2239, 9, 30), None);
        assert_eq!(em(JAPONES, 1867, 12, 31), Some((1867, 12, 31)));
        assert_eq!(em(JAPONES, 2019, 5, 1), Some((1, 5, 1)));
    }

    #[test]
    fn um_dia_depois_do_outro() {
        for calendario in [ISLAMICO, PERSA, UMM_AL_QURA, HEBRAICO] {
            let mut antes = None;
            for ano in 1905..2070 {
                for mes in 1..=12 {
                    for dia in 1..=dias_do_mes(ano, mes) {
                        let hoje = em(calendario, ano, mes, dia).expect("está na faixa");
                        let (a, m, d) = antes.unwrap_or(hoje);
                        let seguiu = hoje == (a, m, d + 1)
                            || hoje.2 == 1 && (hoje == (a, m + 1, 1) || hoje == (a + 1, 1, 1));
                        assert!(
                            antes.is_none() || seguiu,
                            "{calendario}: {antes:?} {hoje:?}"
                        );
                        antes = Some(hoje);
                    }
                }
            }
        }
    }

    #[test]
    fn todo_idioma_tem_calendario() {
        for nome in idiomas().nomes() {
            let idioma = idiomas().do_nome(nome);
            let padrao = idioma.calendarios().next().expect("tem ao menos um");
            assert_eq!(Some(u32::from(padrao.numero)), idioma.numero(0x1009));
            assert!(idioma.horas(false).next().is_some());
        }
    }
}
