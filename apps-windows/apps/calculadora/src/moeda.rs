//! Conversor de moeda sem rede: as cotações são as que a pessoa digita, cada uma com a data em
//! que foi digitada. Nenhuma cotação vem pronta. Ficam em `cotacoes.txt`, uma por linha:
//! `USD<TAB>BRL<TAB>5.43<TAB>2026-12-23 14:05`.

use std::path::Path;

use chrono::NaiveDateTime;

use crate::conv::Unit;
use crate::engine::group;

const DATA: &str = "%Y-%m-%d %H:%M";

const fn m(name: &'static str) -> Unit {
    Unit { name, factor: 1.0, offset: 0.0 }
}

/// O código é o começo do nome, até o espaço.
pub static UNIDADES: &[Unit] = &[
    m("BRL · Real brasileiro"),
    m("USD · Dólar americano"),
    m("EUR · Euro"),
    m("GBP · Libra esterlina"),
    m("ARS · Peso argentino"),
    m("AUD · Dólar australiano"),
    m("BOB · Boliviano"),
    m("CAD · Dólar canadense"),
    m("CHF · Franco suíço"),
    m("CLP · Peso chileno"),
    m("CNY · Yuan chinês"),
    m("COP · Peso colombiano"),
    m("CZK · Coroa tcheca"),
    m("DKK · Coroa dinamarquesa"),
    m("EGP · Libra egípcia"),
    m("HKD · Dólar de Hong Kong"),
    m("HUF · Florim húngaro"),
    m("IDR · Rupia indonésia"),
    m("ILS · Novo shekel israelense"),
    m("INR · Rupia indiana"),
    m("JPY · Iene japonês"),
    m("KRW · Won sul-coreano"),
    m("MXN · Peso mexicano"),
    m("NOK · Coroa norueguesa"),
    m("NZD · Dólar neozelandês"),
    m("PEN · Sol peruano"),
    m("PHP · Peso filipino"),
    m("PLN · Zloty polonês"),
    m("PYG · Guarani paraguaio"),
    m("RON · Leu romeno"),
    m("RUB · Rublo russo"),
    m("SAR · Rial saudita"),
    m("SEK · Coroa sueca"),
    m("SGD · Dólar de Singapura"),
    m("THB · Baht tailandês"),
    m("TRY · Lira turca"),
    m("TWD · Novo dólar taiwanês"),
    m("UAH · Hryvnia ucraniana"),
    m("UYU · Peso uruguaio"),
    m("ZAR · Rand sul-africano"),
];

pub fn codigo(i: usize) -> &'static str {
    UNIDADES.get(i).and_then(|u| u.name.split(' ').next()).unwrap_or("")
}

pub fn indice(cod: &str) -> Option<usize> {
    (0..UNIDADES.len()).find(|i| codigo(*i) == cod)
}

/// Casas decimais usadas pela moeda.
fn casas(i: usize) -> usize {
    if matches!(codigo(i), "JPY" | "KRW" | "CLP" | "PYG") { 0 } else { 2 }
}

/// Valor em texto cru, com as casas da moeda (mais casas se o valor sumiria).
pub fn cru(v: f64, moeda: usize) -> String {
    let mut c = casas(moeda);
    if v != 0.0 && v.abs() * 10f64.powi(c as i32) < 1.0 {
        // Sumiria no arredondamento: mostra três algarismos.
        c = (2 - v.abs().log10().floor() as i32).clamp(0, 15) as usize;
    }
    format!("{v:.c$}")
}

pub fn formatar(v: f64, moeda: usize) -> String {
    group(&cru(v, moeda))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cotacao {
    pub de: String,
    pub para: String,
    /// 1 `de` = `valor` `para`.
    pub valor: f64,
    pub quando: NaiveDateTime,
}

#[derive(Default)]
pub struct Cotacoes(pub Vec<Cotacao>);

/// Cotação pronta para usar num par: direta, invertida ou passando por outras moedas.
#[derive(Debug, PartialEq)]
pub struct Achada {
    pub taxa: f64,
    /// A mais antiga das cotações usadas.
    pub quando: NaiveDateTime,
    /// Moedas do caminho (["EUR", "USD", "BRL"]).
    pub via: Vec<String>,
}

impl Cotacoes {
    pub fn ler(texto: &str) -> Self {
        let linha = |l: &str| {
            let mut c = l.split('\t');
            let (de, para) = (c.next()?.to_string(), c.next()?.to_string());
            let valor: f64 = c.next()?.trim().parse().ok()?;
            let quando = NaiveDateTime::parse_from_str(c.next()?.trim(), DATA).ok()?;
            (valor.is_finite() && valor > 0.0 && indice(&de).is_some() && indice(&para).is_some())
                .then_some(Cotacao { de, para, valor, quando })
        };
        Cotacoes(texto.lines().filter_map(linha).collect())
    }

    pub fn texto(&self) -> String {
        self.0.iter().map(|c| format!("{}\t{}\t{}\t{}\n", c.de, c.para, c.valor, c.quando.format(DATA))).collect()
    }

    fn mesmo_par(c: &Cotacao, a: &str, b: &str) -> bool {
        (c.de == a && c.para == b) || (c.de == b && c.para == a)
    }

    /// Guarda "1 de = valor para", no lugar da que houver para esse par.
    pub fn guardar(&mut self, de: &str, para: &str, valor: f64, quando: NaiveDateTime) -> Result<(), &'static str> {
        if de == para {
            return Err("Escolha duas moedas diferentes.");
        }
        if !valor.is_finite() || valor <= 0.0 {
            return Err("Digite um valor maior que zero.");
        }
        self.0.retain(|c| !Self::mesmo_par(c, de, para));
        self.0.push(Cotacao { de: de.into(), para: para.into(), valor, quando });
        Ok(())
    }

    pub fn apagar(&mut self, a: &str, b: &str) {
        self.0.retain(|c| !Self::mesmo_par(c, a, b));
    }

    pub fn tem(&self, a: &str, b: &str) -> bool {
        self.0.iter().any(|c| Self::mesmo_par(c, a, b))
    }

    /// Caminho mais curto entre as duas moedas usando o que foi digitado.
    pub fn achar(&self, de: &str, para: &str) -> Option<Achada> {
        let mut vistos = vec![de.to_string()];
        let mut fila = std::collections::VecDeque::from([(1.0, NaiveDateTime::MAX, vec![de.to_string()])]);
        while let Some((taxa, quando, via)) = fila.pop_front() {
            let aqui = via.last()?.clone();
            if aqui == para {
                return Some(Achada { taxa, quando, via });
            }
            for c in &self.0 {
                let (prox, t) = if c.de == aqui {
                    (&c.para, c.valor)
                } else if c.para == aqui {
                    (&c.de, 1.0 / c.valor)
                } else {
                    continue;
                };
                if !vistos.contains(prox) {
                    vistos.push(prox.clone());
                    let mut v = via.clone();
                    v.push(prox.clone());
                    fila.push_back((taxa * t, quando.min(c.quando), v));
                }
            }
        }
        None
    }
}

/// Lê o que a pessoa digitou: "5,43", "1.234,5" ou "5.43".
pub fn ler_valor(t: &str) -> Option<f64> {
    let t = t.trim();
    let t = if t.contains(',') { t.replace('.', "").replace(',', ".") } else { t.to_string() };
    t.parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0)
}

/// Grava num arquivo temporário e troca: uma queda no meio não perde o que já existia.
pub fn gravar(caminho: &Path, texto: &str) -> std::io::Result<()> {
    let tmp = caminho.with_extension("tmp");
    std::fs::write(&tmp, texto)?;
    std::fs::rename(&tmp, caminho)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dia(d: u32) -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(14, 5, 0).unwrap()
    }

    #[test]
    fn guarda_acha_e_apaga() {
        let mut c = Cotacoes::default();
        assert_eq!(c.achar("USD", "BRL"), None);
        c.guardar("USD", "BRL", 5.0, dia(20)).unwrap();
        c.guardar("EUR", "USD", 1.2, dia(10)).unwrap();
        assert_eq!(c.achar("BRL", "USD").unwrap().taxa, 0.2);
        let a = c.achar("EUR", "BRL").unwrap();
        assert_eq!((a.taxa, a.quando, a.via.len()), (6.0, dia(10), 3));
        // O mesmo par ao contrário substitui.
        c.guardar("BRL", "USD", 0.25, dia(21)).unwrap();
        assert_eq!(c.0.len(), 2);
        assert_eq!(c.achar("USD", "BRL").unwrap().taxa, 4.0);
        c.apagar("USD", "BRL");
        assert_eq!(c.achar("EUR", "BRL"), None);
        assert!(c.guardar("USD", "USD", 1.0, dia(1)).is_err());
        assert!(c.guardar("USD", "BRL", 0.0, dia(1)).is_err());
    }

    #[test]
    fn arquivo_ida_e_volta_e_linhas_ruins() {
        let mut c = Cotacoes::default();
        c.guardar("USD", "BRL", 5.4321, dia(20)).unwrap();
        let t = c.texto();
        assert_eq!(Cotacoes::ler(&t).0, c.0);
        assert_eq!(Cotacoes::ler(&format!("lixo\nUSD\tBRL\tx\t2026\nXXX\tBRL\t1\t2026-12-20 10:00\n{t}")).0, c.0);
    }

    #[test]
    fn valores() {
        assert_eq!(ler_valor("5,43"), Some(5.43));
        assert_eq!(ler_valor("1.234,5"), Some(1234.5));
        assert_eq!(ler_valor("5.43"), Some(5.43));
        assert_eq!(ler_valor("abc"), None);
        assert_eq!(formatar(1234.5, 0), "1.234,50");
        assert_eq!(formatar(1234.5, indice("JPY").unwrap()), "1.234");
        assert_eq!(formatar(0.0012, 0), "0,00120");
    }
}
