# localidade, escala automática, unidade personalizada, tipos ao carregar. Depois de p13.
import sys
B='C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice/crates/power/'; T={}
def r(p,a,b,n=1):
    if p not in T: T[p]=open(B+p,encoding='utf8',newline='').read()
    s=T[p]; nl='\r\n' if '\r\n' in s else '\n'; a=a.replace('\n',nl); b=b.replace('\n',nl)
    if s.count(a)!=n: print('NÃO ACHEI',s.count(a),p,a[:110]); global ruim; ruim=1; return
    T[p]=s.replace(a,b)
ruim=0; F='src/fmt.rs'; X='src/bi/eixos.rs'; Mo='src/bi/modelo.rs'; M='src/bi/mod.rs'; J='ui/bi/formatar.js'
r(F,'''use chrono::{Datelike, Timelike};
''','''use chrono::{Datelike, Timelike};

/// Como um idioma escreve números e datas. Vale enquanto a `Guarda` existir; fora dela, pt-BR.
struct Loc { id: &'static str, dec: &'static str, mil: &'static str, curto: [&'static str; 4], data: &'static str, longa: &'static str, meses: &'static str, dias: &'static str, sim: [&'static str; 2] }
const LOCS: [Loc; 8] = [
    Loc { id: "pt-BR", dec: ",", mil: ".", curto: [" mil", " mi", " bi", " tri"], data: "dd/MM/yyyy", longa: "dddd, d 'de' MMMM 'de' yyyy", meses: "", dias: "", sim: ["Sim", "Não"] },
    Loc { id: "pt-PT", dec: ",", mil: "\\u{a0}", curto: [" mil", " M", " mM", " B"], data: "dd/MM/yyyy", longa: "dddd, d 'de' MMMM 'de' yyyy", meses: "", dias: "", sim: ["Sim", "Não"] },
    Loc { id: "en-US", dec: ".", mil: ",", curto: ["K", "M", "bn", "T"], data: "M/d/yyyy", longa: "dddd, MMMM d, yyyy", meses: "January February March April May June July August September October November December", dias: "Sunday Monday Tuesday Wednesday Thursday Friday Saturday", sim: ["Yes", "No"] },
    Loc { id: "en-GB", dec: ".", mil: ",", curto: ["K", "M", "bn", "T"], data: "dd/MM/yyyy", longa: "d MMMM yyyy", meses: "January February March April May June July August September October November December", dias: "Sunday Monday Tuesday Wednesday Thursday Friday Saturday", sim: ["Yes", "No"] },
    Loc { id: "es-ES", dec: ",", mil: ".", curto: [" mil", " M", " mil M", " B"], data: "dd/MM/yyyy", longa: "dddd, d 'de' MMMM 'de' yyyy", meses: "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre", dias: "domingo lunes martes miércoles jueves viernes sábado", sim: ["Sí", "No"] },
    Loc { id: "fr-FR", dec: ",", mil: "\\u{a0}", curto: [" k", " M", " Md", " Bn"], data: "dd/MM/yyyy", longa: "dddd d MMMM yyyy", meses: "janvier février mars avril mai juin juillet août septembre octobre novembre décembre", dias: "dimanche lundi mardi mercredi jeudi vendredi samedi", sim: ["Oui", "Non"] },
    Loc { id: "de-DE", dec: ",", mil: ".", curto: [" Tsd.", " Mio.", " Mrd.", " Bio."], data: "dd.MM.yyyy", longa: "dddd, d. MMMM yyyy", meses: "Januar Februar März April Mai Juni Juli August September Oktober November Dezember", dias: "Sonntag Montag Dienstag Mittwoch Donnerstag Freitag Samstag", sim: ["Ja", "Nein"] },
    Loc { id: "it-IT", dec: ",", mil: ".", curto: [" mila", " Mln", " Mrd", " Bln"], data: "dd/MM/yyyy", longa: "dddd d MMMM yyyy", meses: "gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre", dias: "domenica lunedì martedì mercoledì giovedì venerdì sabato", sim: ["Sì", "No"] },
];
thread_local! { static JEITO: std::cell::Cell<(usize, bool)> = const { std::cell::Cell::new((0, false)) }; }
fn loc() -> &'static Loc { &LOCS[JEITO.get().0] }
/// Escala automática desligada: valores inteiros em vez de "12,9 mil".
pub fn sem_escala() -> bool { JEITO.get().1 }
pub fn idiomas() -> Vec<&'static str> { LOCS.iter().map(|l| l.id).collect() }
/// Volta ao jeito anterior quando sai de cena.
pub struct Guarda((usize, bool));
impl Drop for Guarda { fn drop(&mut self) { JEITO.set(self.0) } }
pub fn jeito(idioma: &str, sem_escala: bool) -> Guarda { let g = Guarda(JEITO.get()); JEITO.set((LOCS.iter().position(|l| l.id.eq_ignore_ascii_case(idioma)).unwrap_or(0), sem_escala)); g }
/// "1.234,5" escrito no idioma em uso.
pub fn troca(s: String) -> String { let l = loc(); if l.dec == "," && l.mil == "." { return s } s.chars().map(|c| match c { ',' => l.dec.to_owned(), '.' => l.mil.to_owned(), c => c.to_string() }).collect() }
/// Sufixo de mil, milhão, bilhão ou trilhão.
pub fn sufixo(k: usize) -> &'static str { loc().curto[k.min(3)] }
pub fn data_curta(n: f64) -> String { data(n, &if n.fract() == 0.0 { loc().data.to_owned() } else { format!("{} HH:mm:ss", loc().data) }) }
''')
r(F,'pub fn numero(n: f64, dec: usize, mil: bool) -> String {','pub fn numero(n: f64, dec: usize, mil: bool) -> String { troca(cru(n, dec, mil)) }\nfn cru(n: f64, dec: usize, mil: bool) -> String {')
r(F,'let (k, s) = if a >= 999.5e9 { (1e12, " tri") } else if a >= 999.5e6 { (1e9, " bi") } else if a >= 999.5e3 { (1e6, " mi") } else if a >= 10e3 { (1e3, " mil") } else { return if n.fract() == 0.0 { numero(n, 0, true) } else { trim0(numero(n, if a < 1.0 { 3 } else { 2 }, true)) } };','let (k, s) = if a >= 999.5e9 { (1e12, sufixo(3)) } else if a >= 999.5e6 { (1e9, sufixo(2)) } else if a >= 999.5e3 { (1e6, sufixo(1)) } else if a >= 10e3 { (1e3, sufixo(0)) } else { return if n.fract() == 0.0 { numero(n, 0, true) } else { troca(trim0(cru(n, if a < 1.0 { 3 } else { 2 }, true))) } };')
r(F,'format!("{}{s}", trim0(numero(n / k, if a / k >= 100.0 { 0 } else { 1 }, true)))','format!("{}{s}", troca(trim0(cru(n / k, if a / k >= 100.0 { 0 } else { 1 }, true))))')
r(F,'let (mes, dia) = (MESES[d.month0() as usize], DIAS[d.weekday().num_days_from_sunday() as usize]);','let l = loc(); let (mes, dia) = (l.meses.split(\' \').nth(d.month0() as usize).filter(|x| !x.is_empty()).unwrap_or(MESES[d.month0() as usize]), l.dias.split(\' \').nth(d.weekday().num_days_from_sunday() as usize).filter(|x| !x.is_empty()).unwrap_or(DIAS[d.weekday().num_days_from_sunday() as usize]));')
r(F,'let s = numero(v.abs(), hd as usize, false);','let s = cru(v.abs(), hd as usize, false);')
r(F,'format!("{}{pre}{int}{}{dec}{pos}", if v < 0.0 { "-" } else { "" }, if dec.is_empty() { "" } else { "," })','format!("{}{pre}{}{}{dec}{pos}", if v < 0.0 { "-" } else { "" }, int.replace(\'.\', loc().mil), if dec.is_empty() { "" } else { loc().dec })')
r(F,'format!("{n:.2E}").replace(\'.\', ",")','format!("{n:.2E}").replace(\'.\', loc().dec)')
r(F,'"short date" | "shortdate" | "data" => "dd/MM/yyyy", "long date" | "longdate" => "dddd, d \'de\' MMMM \'de\' yyyy",','"short date" | "shortdate" | "data" => loc().data, "long date" | "longdate" => loc().longa,')
r(F,'"general date" | "datahora" | "shortdatetime" => "dd/MM/yyyy HH:mm",','"general date" | "datahora" | "shortdatetime" => &format!("{} HH:mm", loc().data),')
r(F,'{ "Sim".into() } else { "Não".into() }','{ loc().sim[0].into() } else { loc().sim[1].into() }')
r(F,'if tem_data(f) { f } else { "dd/MM/yyyy" })','if tem_data(f) { f } else { loc().data })')
r(F,'let f = match f.to_lowercase().as_str() {','let geral; let f = match f.to_lowercase().as_str() {')
T[F]=T[F].replace('=> &format!("{} HH:mm", loc().data),','=> { geral = format!("{} HH:mm", loc().data); &geral }')
i=T[F].rindex('}\n}') if '}\n}' in T[F] else -1
r(F,'''    #[test]
    fn mascaras() {''','''    #[test]
    fn idiomas_e_escala() {
        let d = V::Date(crate::bi::tabela::ymd(2025, 3, 7)); let tudo = |l: &str| { let _g = jeito(l, false); [formatar(&V::Num(1234567.5), "#,##0.00"), curto(12900.0), formatar(&d, "short date"), formatar(&d, "long date"), V::Num(1.5).txt(), d.txt()] };
        assert_eq!(tudo("en-US"), ["1,234,567.50", "12.9K", "3/7/2025", "Friday, March 7, 2025", "1.5", "3/7/2025"]); assert_eq!(tudo("de-DE"), ["1.234.567,50", "12,9 Tsd.", "07.03.2025", "Freitag, 7. März 2025", "1,5", "07.03.2025"]); assert_eq!(tudo("fr-FR")[0], "1\\u{a0}234\\u{a0}567,50"); assert_eq!(tudo("es-ES")[3], "viernes, 7 de marzo de 2025"); assert_eq!(tudo("it-IT")[3], "venerdì 7 marzo 2025"); assert_eq!(tudo("en-GB")[2], "07/03/2025"); assert_eq!(tudo("xx"), tudo("pt-BR"));
        assert_eq!(formatar(&V::Num(1234.5), "#,##0.00"), "1.234,50", "volta ao português"); { let _g = jeito("pt-BR", true); assert!(sem_escala()); } assert!(!sem_escala());
        // máscaras de hora, com minuto escrito como n ou m, e datas de um e de dois dígitos
        let h = V::Date(crate::bi::tabela::ymd(2025, 3, 7) + (15.0 * 3600.0 + 4.0 * 60.0 + 9.0) / 86400.0); for (m, r) in [("h:n:s", "15:4:9"), ("hh:nn:ss", "15:04:09"), ("hh:nn AM/PM", "03:04 PM"), ("HH:mm", "15:04"), ("d ddd dddd yy", "7 sex sexta-feira 25"), ("long time", "15:04:09"), ("short time", "15:04"), ("general date", "07/03/2025 15:04"), ("medium date", "07-mar-25"), ("short date", "07/03/2025")] { assert_eq!(formatar(&h, m), r, "{m}") }
        assert_eq!(formatar(&V::Num(12345.678), "0.00E+00"), "1,23E+04"); assert_eq!(formatar(&V::Num(12345.678), "scientific"), "1,23E4");
    }
    #[test]
    fn mascaras() {''')
# notação científica na máscara
r(F,'''fn mascara(n: f64, f: &str) -> String {
''','''fn mascara(n: f64, f: &str) -> String {
    if let Some(i) = f.find("E+").or(f.find("E-")) { let casas = f[..i].split_once('.').map_or(0, |x| x.1.chars().filter(|c| "0#".contains(*c)).count()); let ex = f[i + 2..].chars().take_while(|c| *c == '0').count().max(1); if f[..i].contains(['0', '#']) { let s = format!("{n:.casas$E}"); if let Some((a, e)) = s.split_once('E') { let (sg, e) = e.strip_prefix('-').map_or((if f[i..].starts_with("E+") { "+" } else { "" }, e), |x| ("-", x)); return format!("{}E{sg}{e:0>ex$}{}", a.replace('.', loc().dec), &f[i + 2 + ex..]) } } }
''')
r('src/bi/tabela.rs','.replace(\'.\', ",") } }\nimpl V {','.replace(\'.\', ",") } }\nimpl V {')
r('src/bi/tabela.rs','V::Null => String::new(), V::Num(n) => num_txt(*n),','V::Null => String::new(), V::Num(n) => { let s = num_txt(*n); if s.contains(\',\') { crate::fmt::troca(s) } else { s } }')
r('src/bi/tabela.rs','V::Date(d) => { let x = date(*d); if d.fract() == 0.0 { x.format("%d/%m/%Y").to_string() } else { x.format("%d/%m/%Y %H:%M:%S").to_string() } }','V::Date(d) => crate::fmt::data_curta(*d),')
# unidade
r(X,'''    let a = n.abs();
    let (k, s) = match un {
        "nenhuma" => (1.0, ""), "mil" => (1e3, " mil"), "milhao" => (1e6, " mi"), "bilhao" => (1e9, " bi"), "trilhao" => (1e12, " tri"),
        _ if a >= 999.5e9 => (1e12, " tri"), _ if a >= 999.5e6 => (1e9, " bi"), _ if a >= 999.5e3 => (1e6, " mi"), _ if a >= 10e3 => (1e3, " mil"), _ => (1.0, ""),
    };''','''    let a = n.abs(); let x = fmt::sufixo;
    let (k, s) = match un {
        "nenhuma" => (1.0, ""), "mil" => (1e3, x(0)), "milhao" => (1e6, x(1)), "bilhao" => (1e9, x(2)), "trilhao" => (1e12, x(3)), _ if fmt::sem_escala() => (1.0, ""),
        _ if a >= 999.5e9 => (1e12, x(3)), _ if a >= 999.5e6 => (1e9, x(2)), _ if a >= 999.5e3 => (1e6, x(1)), _ if a >= 10e3 => (1e3, x(0)), _ => (1.0, ""),
    };''')
r(X,'    if un.is_empty() && casas.is_none() { return None }\n','    if un.is_empty() && casas.is_none() { return None }\n    if un.contains([\'0\', \'#\']) || un.contains(\'"\') { return Some(fmt::formatar(&V::Num(n), un)) }\n')
r('src/bi/grafico.rs','pub fn nf(n: f64, f: &str) -> String { if f.contains(\'%\')','pub fn nf(n: f64, f: &str) -> String { if fmt::sem_escala() { return fmt::formatar(&V::Num(n), if f.is_empty() { "#,##0.##" } else { f }) } if f.contains(\'%\')')
r(M,'''fn calcular(d: &Value, m: &Modelo, v: &Value, fora: &[Value], sel: &[Value], a: &Value, w: f64, h: f64, rola: bool) -> Result<Desenho> {
''','''fn calcular(d: &Value, m: &Modelo, v: &Value, fora: &[Value], sel: &[Value], a: &Value, w: f64, h: f64, rola: bool) -> Result<Desenho> {
    let _jeito = crate::fmt::jeito(txt(&d["opcoes"], "localidade"), d["opcoes"]["sem_escala"] == true); let vu; let v = if v["formato"].is_object() { let mut x = v.clone(); unidade_propria(&mut x["formato"]); vu = x; &vu } else { v };
''')
r(M,'struct Desenho { svg: String, w: f64, h: f64, dados: Value }','''struct Desenho { svg: String, w: f64, h: f64, dados: Value }
/// "Unidade personalizada" vira a própria máscara escrita ao lado.
fn unidade_propria(f: &mut Value) { match f { Value::Object(o) => { let l: Vec<(String, Value)> = o.iter().filter(|(k, x)| k.ends_with("unidade") && *x == "codigo").map(|(k, _)| (k.clone(), o.get(&format!("{k}_codigo")).cloned().unwrap_or_default())).collect(); for (k, x) in l { o.insert(k, if x.is_string() { x } else { json!("") }); } o.values_mut().for_each(unidade_propria) } Value::Array(l) => l.iter_mut().for_each(unidade_propria), _ => {} } }''')
# tipos ao carregar
r(Mo,'''let cols = t.cols.iter().zip(&t.tipos).enumerate().map(|(c, (n, tp))| Coluna::de(''','''let horas: Vec<bool> = hs; let cols = t.cols.iter().zip(&t.tipos).enumerate().map(|(c, (n, tp))| { let mut k = Coluna::de(''')
r(Mo,'''t.rows.iter().map(|r| r[c].clone()))).collect();
        Tabela { nome''','''t.rows.iter().map(|r| if tp == "moeda" { match &r[c] { V::Num(x) => { let y = (x * 1e4).round() / 1e4; if y.abs() > 922_337_203_685_477.6 { V::Null } else { V::Num(y) } } x => x.clone() } } else { r[c].clone() })); if horas[c] { k.formato = "HH:mm:ss".into() } k }).collect();
        Tabela { nome''')
r(Mo,'''        let t = &if t.tipos.iter().any(|x| fora(x) || ajuste(x))''','''        let hs: Vec<bool> = t.tipos.iter().filter(|x| !fora(x)).map(|x| x == "hora").collect();
        let t = &if t.tipos.iter().any(|x| fora(x) || ajuste(x))''')
# tela
r(J,"['trilhao', 'Trilhão']], TR","['trilhao', 'Trilhão'], ['codigo', 'Personalizada']], TR")
r(J,"const linhas = l.map(([k, rot, t, d]) =>","const linhas = l.flatMap(p => p[2] === UN && f[p[0]] === 'codigo' ? [p, [p[0] + '_codigo', 'Código: ' + p[1].toLowerCase(), 'texto', '#,##0.0,\" mil\"']] : [p]).map(([k, rot, t, d]) =>")
G='ui/bi/grade.js'
r(G,"['trilhao', 'Trilhão']]) }","['trilhao', 'Trilhão'], ['codigo', 'Personalizada']]) }, { nome: 'unidade_codigo', rotulo: 'Código da unidade', valor: c.unidade_codigo, dica: '#,##0.0,\" mil\"', se: v => v.unidade === 'codigo' }")
r(J,"(pc ? x * 100 : x).toLocaleString('pt-BR',","(pc ? x * 100 : x).toLocaleString(E.doc.opcoes?.localidade || 'pt-BR',")
r('ui/bi/bi.js',"import './incremental.js';","import './incremental.js';\nimport './regional.js';")
r('ui/bi/bi.js',"'ver_idioma', 'incremental')","'ver_idioma', 'incremental', 'regional')")
r(M,'#[cfg(test)]\nmod provas15;','#[cfg(test)]\nmod provas15;\n#[cfg(test)]\nmod provas16;')
r('src/bi/filtro.rs','if !o.is_object() { bail!("\'opcoes\' é um objeto") }','if !o.is_object() { bail!("\'opcoes\' é um objeto") } if let Some(l) = o["localidade"].as_str() { let k = crate::fmt::idiomas(); if !k.contains(&l) { bail!("localidade desconhecida: {l}. Use {}", k.join(", ")) } }')
r(M,'filtros_travar_tipo, guardar_leitor, personalizar,','filtros_travar_tipo, guardar_leitor, personalizar, localidade (pt-BR, pt-PT, en-US, en-GB, es-ES, fr-FR, de-DE, it-IT: como números e datas aparecem para todos), sem_escala (não abrevia para mil, mi, bi),')
if ruim: sys.exit('nada gravado')
if '--faz' in sys.argv:
    for p,s in T.items(): open(B+p,'w',encoding='utf8',newline='').write(s)
    print('gravado',len(T))
else: print('conferido')
