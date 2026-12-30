//! Percepções locais: reconhece telefone, e-mail, endereço e data/hora no texto da nota. Só regras
//! fixas nesta máquina (sem IA e sem rede); nada acontece sem um clique.

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo {
    Telefone,
    Email,
    Link,
    Data,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Achado {
    pub ini: usize,
    pub fim: usize,
    pub tipo: Tipo,
}

/// Caracteres que não cabem num achado: são marcas de formatação da nota.
fn marca(s: &str) -> bool {
    s.contains("**") || s.contains("~~") || s.contains("++") || s.contains('*')
}

/// O que há numa linha, sem sobreposição, em ordem.
pub fn acha(l: &str) -> Vec<Achado> {
    let mut v: Vec<Achado> = Vec::new();
    let mut poe = |a: Achado| {
        if a.ini < a.fim && !marca(&l[a.ini..a.fim]) && !v.iter().any(|x| a.ini < x.fim && x.ini < a.fim) {
            v.push(a);
        }
    };
    links(l).into_iter().for_each(&mut poe);
    emails(l).into_iter().for_each(&mut poe);
    datas(l).into_iter().for_each(&mut poe);
    telefones(l).into_iter().for_each(&mut poe);
    v.sort_by_key(|a| a.ini);
    v
}

fn links(l: &str) -> Vec<Achado> {
    let mut v = Vec::new();
    let baixo = l.to_ascii_lowercase();
    let mut de = 0;
    while let Some(i) = ["https://", "http://", "www."].iter().filter_map(|p| baixo[de..].find(p)).min().map(|i| de + i) {
        let antes = l[..i].chars().next_back();
        let f = l[i..].find(|c: char| c.is_whitespace() || "<>\"*".contains(c)).map_or(l.len(), |f| i + f);
        let mut t = l[i..f].trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '~']);
        // Parêntese que fecha a frase, e não o endereço.
        while t.ends_with([')', ']']) && t.matches(['(', '[']).count() < t.matches([')', ']']).count() {
            t = t[..t.len() - 1].trim_end_matches(['.', ',']);
        }
        let host = t.split("://").last().unwrap_or("").trim_start_matches("www.");
        if !antes.is_some_and(char::is_alphanumeric) && host.len() > 3 && (host.contains('.') || host.starts_with("localhost")) {
            v.push(Achado { ini: i, fim: i + t.len(), tipo: Tipo::Link });
        }
        de = f.max(i + 4).min(l.len());
        while !l.is_char_boundary(de) {
            de += 1;
        }
    }
    v
}

fn emails(l: &str) -> Vec<Achado> {
    let mut v = Vec::new();
    for (i, _) in l.match_indices('@') {
        let nome = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
        let a = l[..i].char_indices().rev().take_while(|(_, c)| nome(*c)).last().map_or(i, |(k, _)| k);
        let z = l[i + 1..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-')).map_or(l.len(), |k| i + 1 + k);
        let a = a + l[a..i].len() - l[a..i].trim_start_matches(['.', '-', '+']).len();
        let z = i + 1 + l[i + 1..z].trim_end_matches(['.', '-']).len();
        let dom = &l[i + 1..z];
        let fim_ok = dom.rsplit('.').next().is_some_and(|t| t.len() >= 2 && t.chars().all(|c| c.is_ascii_alphabetic()));
        if a < i && dom.contains('.') && !dom.contains("..") && fim_ok {
            v.push(Achado { ini: a, fim: z, tipo: Tipo::Email });
        }
    }
    v
}

fn telefones(l: &str) -> Vec<Achado> {
    let mut v = Vec::new();
    let b = l.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let comeca = b[i].is_ascii_digit() || (b[i] == b'+' || b[i] == b'(') && b.get(i + 1).is_some_and(u8::is_ascii_digit);
        if !comeca || (i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] >= 128 || b"$.,/#".contains(&b[i - 1]))) {
            i += 1;
            continue;
        }
        let mut f = i;
        let mut vazios = 0;
        while f < b.len() && (b[f].is_ascii_digit() || b" ()-.+".contains(&b[f])) {
            // Dois separadores seguidos (fora ") ") terminam o número.
            vazios = if b[f] == b' ' { vazios + 1 } else { 0 };
            if vazios > 1 || (b[f] == b'+' && f > i) {
                break;
            }
            f += 1;
        }
        let mut t = l[i..f].trim_end_matches([' ', '(', '-', '.', '+']);
        if !t.contains('(') {
            t = t.trim_end_matches(')').trim_end();
        }
        let n: String = t.chars().filter(char::is_ascii_digit).collect();
        let sep = t.chars().any(|c| "()- ".contains(c));
        let depois = l[i + t.len()..].chars().next();
        let ok = match n.len() {
            // 1234-5678, 91234-5678
            8 | 9 => t.len() == n.len() + 1 && (t.as_bytes()[n.len() - 4] == b'-') && (n.len() == 8 || n.starts_with('9')),
            // (11) 1234-5678, 11 91234-5678, 0800 123 4567
            10 | 11 => (n.starts_with("0800") || n.starts_with("0300") || (!n.starts_with('0') && n.as_bytes()[1] != b'0' && (n.len() == 10 || n.as_bytes()[2] == b'9'))) && (sep || n.len() == 11) && !t.contains('.'),
            12..=15 => t.starts_with('+') || (n.starts_with("55") && sep && !t.contains('.')),
            _ => false,
        };
        if ok && !depois.is_some_and(|c| c.is_alphanumeric() || c == '/' || c == '%') && !cpf_ou_cartao(t) {
            v.push(Achado { ini: i, fim: i + t.len(), tipo: Tipo::Telefone });
        }
        i = f.max(i + 1);
    }
    v
}

/// 123.456.789-01, 1234 5678 9012 3456: não são telefone.
fn cpf_ou_cartao(t: &str) -> bool {
    t.matches('.').count() >= 2 || (!t.starts_with('+') && t.split(' ').filter(|p| p.len() == 4 && p.bytes().all(|b| b.is_ascii_digit())).count() >= 3)
}

const MESES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const DIAS: [&str; 7] = ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"];

/// Pedaço de data ou de hora já entendido.
enum Quando {
    Dia(NaiveDate),
    Hora(NaiveTime),
}

struct Palavra<'a> {
    t: &'a str,
    ini: usize,
    fim: usize,
}

fn palavras(l: &str) -> Vec<Palavra<'_>> {
    let mut v = Vec::new();
    let mut ini = None;
    for (i, c) in l.char_indices().chain([(l.len(), ' ')]) {
        let dentro = c.is_alphanumeric() || (matches!(c, '/' | ':' | '-' | 'º' | '.') && ini.is_some());
        match (dentro, ini) {
            (true, None) => ini = Some(i),
            (false, Some(a)) => {
                let t = l[a..i].trim_end_matches(['/', ':', '-', '.']);
                v.push(Palavra { t, ini: a, fim: a + t.len() });
                ini = None;
            }
            _ => {}
        }
    }
    v
}

fn hora(t: &str) -> Option<NaiveTime> {
    let t = t.to_lowercase();
    let (h, m) = if let Some((h, m)) = t.split_once(':') {
        (h.to_string(), m.trim_end_matches('h').to_string())
    } else {
        let (h, m) = t.split_once('h')?;
        (h.to_string(), if m.is_empty() || m == "s" { "0".into() } else { m.trim_end_matches("min").to_string() })
    };
    if h.is_empty() || h.len() > 2 || m.len() > 2 || (t.contains(':') && m.len() != 2) || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    NaiveTime::from_hms_opt(h.parse().ok()?, m.parse().ok()?, 0)
}

fn dia_numerico(t: &str, hoje: NaiveDate) -> Option<NaiveDate> {
    let p: Vec<&str> = t.split(['/', '-']).collect();
    if t.contains('.') || !p.iter().all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    match p.as_slice() {
        // 2030-05-01
        [a, m, d] if a.len() == 4 => NaiveDate::from_ymd_opt(a.parse().ok()?, m.parse().ok()?, d.parse().ok()?),
        [d, m, a] if d.len() <= 2 && m.len() <= 2 && (a.len() == 4 || a.len() == 2) => {
            let a: i32 = a.parse().ok()?;
            NaiveDate::from_ymd_opt(if a < 100 { 2000 + a } else { a }, m.parse().ok()?, d.parse().ok()?).filter(|d| (1900..2200).contains(&d.year()))
        }
        // Sem ano vale "25/12"; "1/2" pode ser fração, então os dois lados precisam de dois dígitos.
        [d, m] if t.contains('/') && d.len() == 2 && m.len() == 2 => proximo(hoje, d.parse().ok()?, m.parse().ok()?),
        _ => None,
    }
}

/// Dia e mês sem ano: a próxima vez que acontece.
fn proximo(hoje: NaiveDate, d: u32, m: u32) -> Option<NaiveDate> {
    (0..5).filter_map(|k| NaiveDate::from_ymd_opt(hoje.year() + k, m, d)).find(|x| *x >= hoje)
}

fn le_datas(l: &str, hoje: NaiveDate) -> Vec<(usize, usize, Quando)> {
    let p = palavras(l);
    let mut v = Vec::new();
    let mut i = 0;
    while i < p.len() {
        let b = p[i].t.to_lowercase();
        let mut fim = i;
        let q = if let Some(h) = hora(&b) {
            Some(Quando::Hora(h))
        } else if let Some(d) = dia_numerico(&b, hoje) {
            Some(Quando::Dia(d))
        } else if b == "hoje" {
            Some(Quando::Dia(hoje))
        } else if b == "amanhã" || b == "amanha" {
            Some(Quando::Dia(hoje + Duration::days(1)))
        } else if let Some(k) = DIAS.iter().position(|d| b == *d || b == format!("{d}-feira")) {
            let falta = (k as i64 - hoje.weekday().num_days_from_monday() as i64).rem_euclid(7);
            Some(Quando::Dia(hoje + Duration::days(if falta == 0 { 7 } else { falta })))
        } else if let (Ok(d), Some(de), Some(m)) = (b.trim_end_matches('º').parse::<u32>(), p.get(i + 1), p.get(i + 2)) {
            // "5 de maio", "5 de maio de 2031"
            let mes = MESES.iter().position(|x| *x == m.t.to_lowercase()).filter(|_| de.t.eq_ignore_ascii_case("de"));
            mes.and_then(|m| {
                fim = i + 2;
                let ano = p.get(i + 3).filter(|x| x.t.eq_ignore_ascii_case("de")).and(p.get(i + 4)).and_then(|a| a.t.parse::<i32>().ok()).filter(|a| (1900..2200).contains(a));
                if let Some(a) = ano {
                    fim = i + 4;
                    return NaiveDate::from_ymd_opt(a, m as u32 + 1, d);
                }
                proximo(hoje, d, m as u32 + 1)
            })
            .map(Quando::Dia)
        } else {
            None
        };
        match q {
            Some(q) => {
                v.push((p[i].ini, p[fim].fim, q));
                i = fim + 1;
            }
            None => i += 1,
        }
    }
    v
}

fn datas(l: &str) -> Vec<Achado> {
    junta(l, Local::now().date_naive()).into_iter().map(|(ini, fim, _, _)| Achado { ini, fim, tipo: Tipo::Data }).collect()
}

/// Une "amanhã às 15h", "25/12 10:00" num achado só: (começo, fim, dia, hora).
fn junta(l: &str, hoje: NaiveDate) -> Vec<(usize, usize, Option<NaiveDate>, Option<NaiveTime>)> {
    let mut v: Vec<(usize, usize, Option<NaiveDate>, Option<NaiveTime>)> = Vec::new();
    for (a, z, q) in le_datas(l, hoje) {
        let (d, h) = match q {
            Quando::Dia(d) => (Some(d), None),
            Quando::Hora(h) => (None, Some(h)),
        };
        if let Some(u) = v.last_mut() {
            let meio = l[u.1..a].trim_matches([' ', ',']).to_lowercase();
            if matches!(meio.as_str(), "" | "às" | "as" | "à" | "a" | "-" | "de") && (u.2.is_none() != d.is_none()) && (u.3.is_none() != h.is_none()) {
                *u = (u.0, z, u.2.or(d), u.3.or(h));
                continue;
            }
        }
        v.push((a, z, d, h));
    }
    v
}

/// Data e hora de um achado: (quando, se tem hora). Só hora: a próxima vez que ela chega.
pub fn quando(t: &str, agora: DateTime<Local>) -> Option<(DateTime<Local>, bool)> {
    let (_, _, d, h) = junta(t, agora.date_naive()).into_iter().next()?;
    let faz = |d: NaiveDate, h: NaiveTime| Local.from_local_datetime(&d.and_time(h)).earliest();
    match (d, h) {
        (Some(d), Some(h)) => Some((faz(d, h)?, true)),
        (Some(d), None) => Some((faz(d, NaiveTime::MIN)?, false)),
        (None, Some(h)) => {
            let x = faz(agora.date_naive(), h)?;
            Some((if x < agora { faz(agora.date_naive() + Duration::days(1), h)? } else { x }, true))
        }
        _ => None,
    }
}

/// Endereço que o Windows abre para o achado. Data não tem: vira arquivo de evento.
pub fn endereco(t: Tipo, s: &str) -> Option<String> {
    match t {
        Tipo::Telefone => Some(format!("tel:{}", s.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect::<String>())),
        Tipo::Email => Some(format!("mailto:{s}")),
        Tipo::Link => {
            let b = s.to_ascii_lowercase();
            let u = if b.starts_with("http://") || b.starts_with("https://") { s.to_string() } else { format!("https://{s}") };
            (!u.chars().any(|c| c.is_control() || c.is_whitespace() || c == '"')).then_some(u)
        }
        Tipo::Data => None,
    }
}

/// Evento de calendário (iCalendar) que o programa padrão abre e a pessoa confirma lá.
pub fn evento(titulo: &str, q: DateTime<Local>, com_hora: bool) -> String {
    let limpa: String = titulo.chars().filter(|c| !c.is_control()).take(200).flat_map(|c| if matches!(c, '\\' | ',' | ';') { vec!['\\', c] } else { vec![c] }).collect();
    let agora = chrono::Utc::now().format("%Y%m%dT%H%M%SZ");
    let (a, z) = if com_hora {
        let u = q.with_timezone(&chrono::Utc);
        (format!("DTSTART:{}", u.format("%Y%m%dT%H%M%SZ")), format!("DTEND:{}", (u + Duration::hours(1)).format("%Y%m%dT%H%M%SZ")))
    } else {
        (format!("DTSTART;VALUE=DATE:{}", q.format("%Y%m%d")), format!("DTEND;VALUE=DATE:{}", (q.date_naive() + Duration::days(1)).format("%Y%m%d")))
    };
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Notas Autoadesivas Limpo//PT\r\nBEGIN:VEVENT\r\nUID:{agora}-{}@notas\r\nDTSTAMP:{agora}\r\n{a}\r\n{z}\r\nSUMMARY:{limpa}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n", std::process::id())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn em(l: &str) -> Vec<(Tipo, &str)> {
        acha(l).iter().map(|a| (a.tipo, &l[a.ini..a.fim])).collect()
    }

    #[test]
    fn reconhece() {
        use Tipo::*;
        assert_eq!(em("ligar (11) 91234-5678 ou 1234-5678"), [(Telefone, "(11) 91234-5678"), (Telefone, "1234-5678")]);
        assert_eq!(em("+55 11 91234-5678, 0800 123 4567"), [(Telefone, "+55 11 91234-5678"), (Telefone, "0800 123 4567")]);
        assert_eq!(em("escreva a fulano.tal@exemplo.com.br."), [(Email, "fulano.tal@exemplo.com.br")]);
        assert_eq!(em("veja https://a.com/x_(y)?q=1, e (www.b.org)."), [(Link, "https://a.com/x_(y)?q=1"), (Link, "www.b.org")]);
        assert_eq!(em("reunião amanhã às 15h30 e 25/12/2030"), [(Data, "amanhã às 15h30"), (Data, "25/12/2030")]);
        assert_eq!(em("dia 5 de maio de 2031, 10:00"), [(Data, "5 de maio de 2031, 10:00")]);
        assert_eq!(em("**https://a.com** fim"), [(Link, "https://a.com")]);
    }

    #[test]
    fn nao_inventa() {
        for t in ["1/2 xícara", "R$ 1.234,56", "123.456.789-01", "1234 5678 9012 3456", "versão 1.2.3", "a@b", "12:75", "99/99/2030", "12345678", "proporção 16:9", "2+2", "h", "10x20", "áé@é.com ñ"] {
            assert_eq!(em(t), [], "{t}");
        }
    }

    #[test]
    fn datas_e_eventos() {
        let agora = Local.with_ymd_and_hms(2030, 1, 9, 12, 0, 0).unwrap(); // quarta
        let q = |t: &str| quando(t, agora).map(|(d, h)| (d.format("%Y-%m-%d %H:%M").to_string(), h));
        assert_eq!(q("amanhã às 15h"), Some(("2030-01-10 15:00".into(), true)));
        assert_eq!(q("08:00"), Some(("2030-01-10 08:00".into(), true)));
        assert_eq!(q("08/01"), Some(("2031-01-08 00:00".into(), false)));
        assert_eq!(q("quarta-feira"), Some(("2030-01-16 00:00".into(), false)));
        assert_eq!(q("sexta 9h"), Some(("2030-01-11 09:00".into(), true)));
        let e = evento("Dentista; levar\nexame", agora, false);
        assert!(e.contains("SUMMARY:Dentista\\; levarexame\r\n") && e.contains("DTSTART;VALUE=DATE:20300109"));
        assert_eq!(endereco(Tipo::Telefone, "(11) 91234-5678").unwrap(), "tel:11912345678");
        assert_eq!(endereco(Tipo::Link, "www.b.org").unwrap(), "https://www.b.org");
    }
}
