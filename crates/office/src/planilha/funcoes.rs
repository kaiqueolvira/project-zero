//! Catálogo de funções: nome em inglês e em português. Cada categoria fica num arquivo.
use super::{avalia::{Amb, R}, formula::{Ex, V}};
use std::{collections::HashMap, sync::OnceLock};
pub enum X { E(fn(&[V]) -> R), G(fn(&mut Amb, &[Ex]) -> R) }
pub struct F { pub en: &'static str, pub pt: &'static str, pub min: u16, pub max: u16, pub novo: bool, pub x: X }
impl std::fmt::Debug for F { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(self.en) } }
/// Função escalar: matrizes são percorridas sozinhas.
pub const fn e(en: &'static str, pt: &'static str, min: u16, max: u16, f: fn(&[V]) -> R) -> F { F { en, pt, min, max, novo: false, x: X::E(f) } }
/// Função que recebe os argumentos sem avaliar.
pub const fn g(en: &'static str, pt: &'static str, min: u16, max: u16, f: fn(&mut Amb, &[Ex]) -> R) -> F { F { en, pt, min, max, novo: false, x: X::G(f) } }
impl F { pub const fn n(mut self) -> F { self.novo = true; self } }
pub const CAT: [(&str, &[F]); 13] = [("Matemática", super::f_mat::FS), ("Estatística", super::f_est::FS), ("Texto", super::f_txt::FS), ("Lógica", super::f_log::FS), ("Data e hora", super::f_dat::FS), ("Procura e referência", super::f_ref::FS), ("Financeira", super::f_fin::FS), ("Engenharia e banco de dados", super::f_eng::FS), ("Títulos e cupons", super::f_mais::TITULOS), ("Números complexos", super::f_mais::COMPLEXOS), ("Compatibilidade", super::f_mais::COMPAT), ("Agrupamento, previsão, web e suplementos", super::f_novas::FS), ("Cubo", super::f_novas::CUBO)];
/// Nomes alternativos aceitos na digitação.
const ALT: &[(&str, &str)] = &[("RESTO", "MOD"), ("PRODUTO", "PRODUCT"), ("CONT.NUM", "COUNT"), ("MEDIA", "AVERAGE"), ("MAXIMO", "MAX"), ("MINIMO", "MIN"), ("MÊS", "MONTH"), ("SEN", "SIN"), ("FIMMES", "EOMONTH"), ("NUM.CARACT", "LEN"), ("INDICE", "INDEX"), ("UNICO", "UNIQUE"), ("ALEATORIO", "RAND"), ("ALEATORIOENTRE", "RANDBETWEEN"), ("SEQUENCIA", "SEQUENCE"), ("MES", "MONTH"), ("NAO", "NOT"), ("ANCHORARRAY", "ANCHORARRAY"), ("PIVOTBY", "PIVOTBY"), ("GROUPBY", "GROUPBY")];
pub fn acha(n: &str) -> Option<&'static F> {
    static M: OnceLock<HashMap<String, &'static F>> = OnceLock::new();
    let m = M.get_or_init(|| { let mut m = HashMap::new(); for (_, fs) in CAT { for f in fs { m.insert(f.en.to_string(), f); } } for (_, fs) in CAT { for f in fs { m.entry(f.pt.to_string()).or_insert(f); } } for (a, b) in ALT { if let Some(f) = m.get(*b).copied() { m.entry(a.to_string()).or_insert(f); } } m });
    m.get(&n.to_uppercase()).copied()
}
/// Recalculadas sempre.
pub fn volatil(n: &str) -> bool { matches!(n, "NOW" | "TODAY" | "RAND" | "RANDBETWEEN" | "RANDARRAY" | "OFFSET" | "INDIRECT" | "INFO" | "CELL") }
