//! Valores, tipos e erros da linguagem M, com comparação e conversão para texto.
use super::ler::{Assin, Nome, X};
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use std::{cell::RefCell, cmp::Ordering, rc::Rc};

pub type R<T> = Result<T, Box<E>>;
#[derive(Clone, Debug)]
pub struct E { pub razao: Nome, pub msg: String, pub det: M }
impl E {
    pub fn novo(r: &str, m: impl Into<String>) -> Box<E> { Box::new(E { razao: r.into(), msg: m.into(), det: M::Nulo }) }
    pub fn det(r: &str, m: impl Into<String>, d: M) -> Box<E> { Box::new(E { razao: r.into(), msg: m.into(), det: d }) }
}
impl std::fmt::Display for E { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}: {}", self.razao, self.msg) } }
pub fn expr<T>(m: impl Into<String>) -> R<T> { Err(E::novo("Expression.Error", m)) }
pub fn formato<T>(m: impl Into<String>, d: M) -> R<T> { Err(E::det("DataFormat.Error", m, d)) }

#[derive(Clone, Debug, Default)]
pub enum M { #[default] Nulo, Log(bool), Num(f64), Txt(Nome), Data(NaiveDate), Hora(NaiveTime), DataHora(NaiveDateTime), Fuso(NaiveDateTime, i32), Dur(Duration), Bin(Rc<Vec<u8>>), Lista(Rc<Vec<P>>), Reg(Rc<Campos>), Tab(Rc<Tb>), Fun(Rc<F>), Tipo(Ty), Meta(Rc<(M, M)>) }
pub type Campos = Vec<(Nome, P)>;
pub type Linha = Rc<Vec<P>>;
#[derive(Clone, Debug)]
pub struct Tb { pub cols: Rc<Vec<Nome>>, pub tipos: Rc<Vec<Ty>>, pub rows: Rc<Vec<Linha>>, pub chaves: Rc<Vec<(Vec<Nome>, bool)>> }
pub struct F { pub c: Corpo, pub tipo: Option<Ty> }
pub enum Corpo { Fecha(Rc<Assin>, Rc<X>, Env), Nat(&'static super::nativas::Nat), Par(&'static super::nativas::Nat, Vec<M>) }
impl std::fmt::Debug for F { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "function") } }

/// Valor adiado: só é calculado quando alguém precisa dele, e uma vez só.
#[derive(Clone)]
pub struct P(pub Rc<RefCell<Es>>);
pub enum Es { Pronto(M), Erro(Box<E>), Adiado(Rc<X>, Env), Cham(Rc<F>, Vec<P>), Rodando }
impl std::fmt::Debug for P { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { match &*self.0.borrow() { Es::Pronto(m) => write!(f, "{m:?}"), Es::Erro(e) => write!(f, "erro({e})"), _ => write!(f, "…") } } }
impl P { pub fn novo(e: Es) -> P { P(Rc::new(RefCell::new(e))) } pub fn ok(m: M) -> P { P::novo(Es::Pronto(m)) } pub fn de(r: R<M>) -> P { P::novo(match r { Ok(m) => Es::Pronto(m), Err(e) => Es::Erro(e) }) } }
pub struct Esc { pub nomes: RefCell<Vec<(Nome, P)>>, pub pai: Option<Env>, pub sem: Option<Nome> }
pub type Env = Rc<Esc>;

#[derive(Clone, Debug, PartialEq)]
pub enum Ty { Any, NaoNulo, Nada, Nulo, Log, Num(&'static str), Txt, Data, Hora, DataHora, Fuso, Dur, Bin, Tipo, Fun, FunT(Rc<(Vec<(Nome, Ty, bool)>, Ty)>), Lista(Rc<Ty>), Reg(Rc<Vec<(Nome, Ty, bool)>>, bool), Tab(Rc<Vec<(Nome, Ty)>>), Nul(Rc<Ty>) }
impl Ty {
    pub fn nome(&self) -> String { match self { Ty::Any => "any", Ty::NaoNulo => "anynonnull", Ty::Nada => "none", Ty::Nulo => "null", Ty::Log => "logical", Ty::Num(_) => "number", Ty::Txt => "text", Ty::Data => "date", Ty::Hora => "time", Ty::DataHora => "datetime", Ty::Fuso => "datetimezone", Ty::Dur => "duration", Ty::Bin => "binary", Ty::Tipo => "type", Ty::Fun | Ty::FunT(_) => "function", Ty::Lista(_) => "list", Ty::Reg(..) => "record", Ty::Tab(_) => "table", Ty::Nul(t) => return format!("nullable {}", t.nome()) }.into() }
    /// Nome completo, como em `Table.Schema`.
    pub fn longo(&self) -> String { match self.base() { Ty::Num(n) => (*n).into(), Ty::Any => "Any.Type".into(), Ty::Log => "Logical.Type".into(), Ty::DataHora => "DateTime.Type".into(), Ty::Fuso => "DateTimeZone.Type".into(), t => { let n = t.nome(); format!("{}{}.Type", n[..1].to_uppercase(), &n[1..]) } } }
    pub fn base(&self) -> &Ty { match self { Ty::Nul(t) => t.base(), t => t } }
    pub fn aceita(&self, m: &M) -> bool { match (self, m.nu()) { (Ty::Any, _) => true, (Ty::Nada, _) => false, (Ty::Nul(t), m) => matches!(m, M::Nulo) || t.aceita(m), (Ty::Nulo, M::Nulo) => true, (_, M::Nulo) => false, (Ty::NaoNulo, _) => true, (Ty::Log, M::Log(_)) | (Ty::Num(_), M::Num(_)) | (Ty::Txt, M::Txt(_)) | (Ty::Data, M::Data(_)) | (Ty::Hora, M::Hora(_)) | (Ty::DataHora, M::DataHora(_)) | (Ty::Fuso, M::Fuso(..)) | (Ty::Dur, M::Dur(_)) | (Ty::Bin, M::Bin(_)) | (Ty::Tipo, M::Tipo(_)) | (Ty::Fun | Ty::FunT(_), M::Fun(_)) | (Ty::Lista(_), M::Lista(_)) | (Ty::Reg(..), M::Reg(_)) | (Ty::Tab(_), M::Tab(_)) => true, _ => false } }
    pub fn cabe(&self, o: &Ty) -> bool { match (self, o) { (_, Ty::Any) | (Ty::Nada, _) => true, (a, Ty::Nul(b)) => match a { Ty::Nul(a) => a.cabe(b), Ty::Nulo => true, a => a.cabe(b) }, (Ty::Nul(_) | Ty::Any | Ty::Nulo, _) => self == o, (_, Ty::NaoNulo) => true, (Ty::Num(a), Ty::Num(b)) => *b == "Number.Type" || a == b, (Ty::FunT(_), Ty::Fun) => true, (Ty::Lista(a), Ty::Lista(b)) => a.cabe(b), (Ty::Reg(a, x), Ty::Reg(b, y)) => b.iter().all(|k| a.iter().find(|z| z.0 == k.0).map_or(k.2, |z| z.1.cabe(&k.1))) && (*y || !x && a.iter().all(|k| b.iter().any(|z| z.0 == k.0))), (Ty::Tab(a), Ty::Tab(b)) => b.is_empty() || a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.0 == y.0 && x.1.cabe(&y.1)), _ => self == o } }
}
pub fn t(s: impl AsRef<str>) -> M { M::Txt(s.as_ref().into()) }
pub fn n(x: impl Into<f64>) -> M { M::Num(x.into()) }
pub fn lista(v: Vec<M>) -> M { M::Lista(Rc::new(v.into_iter().map(P::ok).collect())) }
pub fn reg(v: Vec<(&str, M)>) -> M { M::Reg(Rc::new(v.into_iter().map(|(k, v)| (k.into(), P::ok(v))).collect())) }
impl M {
    /// Sem os metadados.
    pub fn nu(&self) -> &M { match self { M::Meta(x) => x.0.nu(), m => m } }
    pub fn ty(&self) -> Ty { match self.nu() { M::Nulo => Ty::Nulo, M::Log(_) => Ty::Log, M::Num(_) => Ty::Num("Number.Type"), M::Txt(_) => Ty::Txt, M::Data(_) => Ty::Data, M::Hora(_) => Ty::Hora, M::DataHora(_) => Ty::DataHora, M::Fuso(..) => Ty::Fuso, M::Dur(_) => Ty::Dur, M::Bin(_) => Ty::Bin, M::Tipo(_) => Ty::Tipo, M::Fun(f) => f.tipo.clone().unwrap_or(Ty::Fun), M::Lista(_) => Ty::Lista(Rc::new(Ty::Any)), M::Reg(r) => Ty::Reg(Rc::new(r.iter().map(|c| (c.0.clone(), Ty::Any, false)).collect()), false), M::Tab(t) => Ty::Tab(Rc::new(t.cols.iter().cloned().zip(t.tipos.iter().cloned()).collect())), M::Meta(_) => Ty::Any } }
    pub fn nome_t(&self) -> &'static str { match self.nu() { M::Nulo => "nulo", M::Log(_) => "lógico", M::Num(_) => "número", M::Txt(_) => "texto", M::Data(_) => "data", M::Hora(_) => "hora", M::DataHora(_) => "data e hora", M::Fuso(..) => "data, hora e fuso", M::Dur(_) => "duração", M::Bin(_) => "binário", M::Lista(_) => "lista", M::Reg(_) => "registro", M::Tab(_) => "tabela", M::Fun(_) => "função", _ => "tipo" } }
    pub fn nulo(&self) -> bool { matches!(self.nu(), M::Nulo) }
    pub fn num(&self) -> R<f64> { match self.nu() { M::Num(n) => Ok(*n), m => m.nao("número") } }
    pub fn int(&self) -> R<i64> { let x = self.num()?; if x.fract() != 0.0 || !x.is_finite() || x.abs() > 9e15 { return expr(format!("esperava um número inteiro, veio {x}")) } Ok(x as i64) }
    /// Inteiro que não pode ser negativo (posição ou quantidade).
    pub fn pos(&self) -> R<usize> { let x = self.int()?; if x < 0 { return expr("o número não pode ser negativo") } Ok(x as usize) }
    pub fn txt(&self) -> R<Nome> { match self.nu() { M::Txt(s) => Ok(s.clone()), m => m.nao("texto") } }
    pub fn log(&self) -> R<bool> { match self.nu() { M::Log(b) => Ok(*b), m => m.nao("lógico") } }
    pub fn lis(&self) -> R<Rc<Vec<P>>> { match self.nu() { M::Lista(l) => Ok(l.clone()), m => m.nao("lista") } }
    pub fn reg(&self) -> R<Rc<Campos>> { match self.nu() { M::Reg(l) => Ok(l.clone()), m => m.nao("registro") } }
    pub fn tab(&self) -> R<Rc<Tb>> { match self.nu() { M::Tab(l) => Ok(l.clone()), m => m.nao("tabela") } }
    pub fn fun(&self) -> R<Rc<F>> { match self.nu() { M::Fun(l) => Ok(l.clone()), m => m.nao("função") } }
    pub fn bin(&self) -> R<Rc<Vec<u8>>> { match self.nu() { M::Bin(l) => Ok(l.clone()), m => m.nao("binário") } }
    pub fn tip(&self) -> R<Ty> { match self.nu() { M::Tipo(l) => Ok(l.clone()), m => m.nao("tipo") } }
    pub fn nao<T>(&self, q: &str) -> R<T> { Err(E::det("Expression.Error", format!("não dá para usar {} onde se espera {q}", match self.nome_t() { "nulo" => "nulo".to_owned(), x => format!("um valor do tipo {x}") }), self.clone())) }
    /// Data e hora de qualquer valor de data.
    pub fn quando(&self) -> Option<NaiveDateTime> { match self.nu() { M::Data(d) => d.and_hms_opt(0, 0, 0), M::DataHora(d) | M::Fuso(d, _) => Some(*d), _ => None } }
}
pub fn meia(d: NaiveDate) -> NaiveDateTime { d.and_time(NaiveTime::MIN) }
fn ordem_t(m: &M) -> u8 { match m { M::Nulo => 0, M::Log(_) => 1, M::Num(_) => 2, M::Hora(_) => 3, M::Data(_) => 4, M::DataHora(_) => 5, M::Fuso(..) => 6, M::Dur(_) => 7, M::Txt(_) => 8, M::Bin(_) => 9, M::Lista(_) => 10, M::Reg(_) => 11, M::Tab(_) => 12, M::Fun(_) => 13, _ => 14 } }
/// Comparação entre valores simples do mesmo tipo.
pub fn mesma(a: &M, b: &M) -> Option<Ordering> { Some(match (a.nu(), b.nu()) { (M::Log(a), M::Log(b)) => a.cmp(b), (M::Num(a), M::Num(b)) => return a.partial_cmp(b), (M::Txt(a), M::Txt(b)) => a.cmp(b), (M::Data(a), M::Data(b)) => a.cmp(b), (M::Hora(a), M::Hora(b)) => a.cmp(b), (M::DataHora(a), M::DataHora(b)) => a.cmp(b), (M::Fuso(a, x), M::Fuso(b, y)) => (*a - Duration::minutes(*x as i64)).cmp(&(*b - Duration::minutes(*y as i64))), (M::Dur(a), M::Dur(b)) => a.cmp(b), (M::Bin(a), M::Bin(b)) => a.cmp(b), _ => return None }) }
/// Ordem total, usada para classificar: tipos diferentes ficam em blocos.
pub fn ordem(a: &M, b: &M) -> Ordering { mesma(a, b).unwrap_or_else(|| ordem_t(a.nu()).cmp(&ordem_t(b.nu()))) }

pub struct Cul { pub nome: &'static str, pub dec: char, pub mil: char, pub data: &'static str, pub longa: &'static str, pub hora: &'static str, pub moeda: &'static str, pub meses: [&'static str; 12], pub dias: [&'static str; 7], pub am: [&'static str; 2], pub sim: [&'static str; 2] }
const CULS: &[Cul] = &[
    Cul { nome: "pt-BR", dec: ',', mil: '.', data: "dd/MM/yyyy", longa: "dddd, d 'de' MMMM 'de' yyyy", hora: "HH:mm:ss", moeda: "R$ ", meses: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"], dias: ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"], am: ["AM", "PM"], sim: ["true", "false"] },
    Cul { nome: "en-US", dec: '.', mil: ',', data: "M/d/yyyy", longa: "dddd, MMMM d, yyyy", hora: "h:mm:ss tt", moeda: "$", meses: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"], dias: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"], am: ["AM", "PM"], sim: ["true", "false"] },
    Cul { nome: "en-GB", dec: '.', mil: ',', data: "dd/MM/yyyy", longa: "dd MMMM yyyy", hora: "HH:mm:ss", moeda: "£", meses: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"], dias: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"], am: ["am", "pm"], sim: ["true", "false"] },
    Cul { nome: "es-ES", dec: ',', mil: '.', data: "dd/MM/yyyy", longa: "dddd, d 'de' MMMM 'de' yyyy", hora: "H:mm:ss", moeda: "€", meses: ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"], dias: ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"], am: ["a. m.", "p. m."], sim: ["true", "false"] },
    Cul { nome: "fr-FR", dec: ',', mil: '\u{202f}', data: "dd/MM/yyyy", longa: "dddd d MMMM yyyy", hora: "HH:mm:ss", moeda: "€", meses: ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"], dias: ["dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"], am: ["AM", "PM"], sim: ["true", "false"] },
    Cul { nome: "de-DE", dec: ',', mil: '.', data: "dd.MM.yyyy", longa: "dddd, d. MMMM yyyy", hora: "HH:mm:ss", moeda: "€", meses: ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"], dias: ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"], am: ["AM", "PM"], sim: ["true", "false"] },
    Cul { nome: "it-IT", dec: ',', mil: '.', data: "dd/MM/yyyy", longa: "dddd d MMMM yyyy", hora: "HH:mm:ss", moeda: "€", meses: ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"], dias: ["domenica", "lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato"], am: ["AM", "PM"], sim: ["true", "false"] },
];
/// Cultura pelo código; o que não estiver na lista cai na do mesmo idioma ou na neutra (inglês).
pub fn cul(s: &str) -> &'static Cul { let s = s.trim(); if s.is_empty() { return &CULS[1] } CULS.iter().find(|c| c.nome.eq_ignore_ascii_case(s)).or_else(|| CULS.iter().find(|c| s.len() >= 2 && s.is_char_boundary(2) && c.nome[..2].eq_ignore_ascii_case(&s[..2]))).unwrap_or(&CULS[1]) }
