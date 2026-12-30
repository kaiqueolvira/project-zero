//! Calendário da Agenda: repetição (RRULE), .ics e .vcf.
use crate::base::*;
use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, Days, Duration, Local, NaiveDateTime, TimeZone};
use serde_json::{json, Value};

pub const F: &str = "%Y-%m-%dT%H:%M";
pub fn dt(x: &Value, k: &str) -> Result<NaiveDateTime> { datahora(txt(x, k)) }
fn z(d: NaiveDateTime) -> String { d.format("%Y%m%dT%H%M%SZ").to_string() }
fn conjunto(e: &Value) -> Result<rrule::RRuleSet> {
    let mut r = txt(e, "repete").trim_start_matches("RRULE:").to_uppercase();
    if let Some(i) = r.find("UNTIL=") { let f = r[i..].find(';').map_or(r.len(), |j| i + j); let u = r[i + 6..f].trim_end_matches('Z').to_owned(); let u = if u.len() == 8 { format!("{u}T235959Z") } else { format!("{u}Z") }; r.replace_range(i + 6..f, &u); }
    let mut t = format!("DTSTART:{}\nRRULE:{r}", z(dt(e, "inicio")?));
    for x in linhas(e, "exceto").iter().filter_map(Value::as_str) { t += &format!("\nEXDATE:{}", z(datahora(x)?)); }
    t.parse().map_err(|e| anyhow!("repetição inválida: {e}"))
}
/// Confere início, fim e repetição, e arruma o dia inteiro (fim sempre 23:59 do último dia).
pub fn confere(e: &mut Value) -> Result<()> {
    if e["inicio"].is_null() { bail!("informe 'inicio'") } let i = dt(e, "inicio")?;
    if e["fim"].is_null() { e["fim"] = json!((i + Duration::minutes(30)).format(F).to_string()) }
    if sim(e, "diatodo") { e["inicio"] = json!(format!("{}T00:00", i.date())); e["fim"] = json!(format!("{}T23:59", dt(e, "fim")?.date())); }
    if dt(e, "fim")? < dt(e, "inicio")? { bail!("o fim não pode ser antes do início") }
    if !txt(e, "repete").is_empty() { conjunto(e)?; } Ok(())
}
/// Inícios das ocorrências que tocam o intervalo [de, ate].
pub fn ocorrencias(e: &Value, de: NaiveDateTime, ate: NaiveDateTime) -> Result<Vec<NaiveDateTime>> {
    let i = dt(e, "inicio")?; let dur = dt(e, "fim")? - i;
    if txt(e, "repete").is_empty() { return Ok(if i <= ate && i + dur >= de { vec![i] } else { vec![] }) }
    let u = |d: NaiveDateTime| rrule::Tz::UTC.from_utc_datetime(&d);
    Ok(conjunto(e)?.after(u(de - dur - Duration::seconds(1))).before(u(ate)).all(2000).dates.iter().map(|d| d.naive_utc()).filter(|d| *d + dur >= de && *d <= ate).collect())
}
/// Evento com início e fim de uma ocorrência; `ocorrencia` identifica qual.
pub fn vez(e: &Value, i: NaiveDateTime) -> Value { let mut x = e.clone(); let d = dt(e, "fim").unwrap() - dt(e, "inicio").unwrap(); x["ocorrencia"] = json!(i.format(F).to_string()); x["inicio"] = x["ocorrencia"].clone(); x["fim"] = json!((i + d).format(F).to_string()); x }
fn sem(r: &str, chaves: &[&str]) -> String { r.split(';').filter(|p| !p.is_empty() && !chaves.iter().any(|c| p.to_uppercase().starts_with(&format!("{c}=")))).collect::<Vec<_>>().join(";") }
/// Encerra a série antes de `oc` e devolve a repetição que vale daí em diante.
pub fn cortar(e: &mut Value, oc: NaiveDateTime) -> Result<String> {
    let r = txt(e, "repete").to_owned(); let i = dt(e, "inicio")?; let mut resto = r.clone();
    if let Some(n) = r.split(';').find_map(|p| p.strip_prefix("COUNT=")) { let mut limpo = e.clone(); limpo["exceto"] = json!([]); let antes = ocorrencias(&limpo, i, oc - Duration::minutes(1))?.iter().filter(|d| **d < oc).count() as i64; resto = format!("{};COUNT={}", sem(&r, &["COUNT"]), (n.parse::<i64>()? - antes).max(1)); }
    e["repete"] = json!(format!("{};UNTIL={}", sem(&r, &["COUNT", "UNTIL"]), z(oc - Duration::minutes(1)))); Ok(resto)
}
/// Se a série toda muda de dia, os dias da semana da regra acompanham.
pub fn girar(r: &str, dias: i64) -> String { const D: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"]; if dias % 7 == 0 { return r.into() } r.split(';').map(|p| match p.strip_prefix("BYDAY=") { Some(v) => format!("BYDAY={}", v.split(',').map(|x| D.iter().position(|d| *d == x).map_or(x.to_owned(), |i| D[(i as i64 + dias).rem_euclid(7) as usize].to_owned())).collect::<Vec<_>>().join(",")), None => p.to_owned() }).collect::<Vec<_>>().join(";") }

// ---------- .ics e .vcf ----------
pub struct Linha { pub nome: String, pub par: Vec<(String, String)>, pub valor: String }
/// Desdobra as linhas e separa nome, parâmetros e valor, respeitando aspas.
pub fn conteudo(t: &str) -> Vec<Linha> {
    let t = t.replace("\r\n", "\n").replace('\r', "\n"); let mut ls: Vec<String> = vec![];
    for l in t.split('\n') { if let (Some(r), Some(u)) = (l.strip_prefix([' ', '\t']), ls.last_mut()) { u.push_str(r) } else if ls.last().is_some_and(|u| u.ends_with('=') && u.to_uppercase().contains("QUOTED-PRINTABLE")) { let u = ls.last_mut().unwrap(); u.pop(); u.push_str(l) } else if !l.trim().is_empty() { ls.push(l.into()) } }
    ls.iter().filter_map(|l| {
        let (mut asp, mut fim) = (false, None); for (i, c) in l.char_indices() { if c == '"' { asp = !asp } else if c == ':' && !asp { fim = Some(i); break } } let f = fim?;
        let (mut ps, mut at, mut asp) = (vec![], String::new(), false); for c in l[..f].chars() { if c == '"' { asp = !asp } else if c == ';' && !asp { ps.push(std::mem::take(&mut at)) } else { at.push(c) } } ps.push(at);
        let nome = ps.remove(0).to_uppercase(); let nome = nome.rsplit('.').next()?.to_owned(); let par: Vec<(String, String)> = ps.iter().map(|p| p.split_once('=').map_or(("TYPE".into(), p.clone()), |(a, b)| (a.to_uppercase(), b.into()))).collect();
        let mut valor = l[f + 1..].to_owned(); if par.iter().any(|p| p.1.eq_ignore_ascii_case("QUOTED-PRINTABLE")) { valor = qp(&valor) } Some(Linha { nome, par, valor })
    }).collect()
}
fn qp(t: &str) -> String { let b = t.as_bytes(); let (mut o, mut i) = (vec![], 0); while i < b.len() { if let Some(h) = (b[i] == b'=').then(|| t.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(h); i += 3 } else { o.push(b[i]); i += 1 } } para_texto(&o) }
pub fn solta(t: &str) -> String { let (mut o, mut e) = (String::new(), false); for c in t.chars() { if e { o.push(if c == 'n' || c == 'N' { '\n' } else { c }); e = false } else if c == '\\' { e = true } else { o.push(c) } } o }
pub fn prende(t: &str) -> String { t.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace("\r\n", "\\n").replace('\n', "\\n") }
/// Divide em `sep` sem quebrar os escapados.
pub fn partes(t: &str, sep: char) -> Vec<String> { let (mut v, mut a, mut e) = (vec![], String::new(), false); for c in t.chars() { if e { a.push('\\'); a.push(c); e = false } else if c == '\\' { e = true } else if c == sep { v.push(solta(&std::mem::take(&mut a))) } else { a.push(c) } } v.push(solta(&a)); v }
/// Linha com no máximo 75 bytes, dobrada como manda o formato.
pub fn dobra(o: &mut String, l: &str) { let mut n = 0; for c in l.chars() { if n + c.len_utf8() > 74 { o.push_str("\r\n "); n = 1 } o.push(c); n += c.len_utf8() } o.push_str("\r\n") }
/// Nomes de fuso do Windows e o nome comum de cada um.
const FUSOS: &str = "Dateline Standard Time=Etc/GMT+12;UTC-11=Etc/GMT+11;Aleutian Standard Time=America/Adak;Hawaiian Standard Time=Pacific/Honolulu;Marquesas Standard Time=Pacific/Marquesas;Alaskan Standard Time=America/Anchorage;UTC-09=Etc/GMT+9;Pacific Standard Time (Mexico)=America/Tijuana;UTC-08=Etc/GMT+8;Pacific Standard Time=America/Los_Angeles;US Mountain Standard Time=America/Phoenix;Mountain Standard Time (Mexico)=America/Mazatlan;Mountain Standard Time=America/Denver;Yukon Standard Time=America/Whitehorse;Central America Standard Time=America/Guatemala;Central Standard Time=America/Chicago;Easter Island Standard Time=Pacific/Easter;Central Standard Time (Mexico)=America/Mexico_City;Canada Central Standard Time=America/Regina;SA Pacific Standard Time=America/Bogota;Eastern Standard Time (Mexico)=America/Cancun;Eastern Standard Time=America/New_York;Haiti Standard Time=America/Port-au-Prince;Cuba Standard Time=America/Havana;US Eastern Standard Time=America/Indianapolis;Turks And Caicos Standard Time=America/Grand_Turk;Paraguay Standard Time=America/Asuncion;Atlantic Standard Time=America/Halifax;Venezuela Standard Time=America/Caracas;Central Brazilian Standard Time=America/Cuiaba;SA Western Standard Time=America/La_Paz;Pacific SA Standard Time=America/Santiago;Newfoundland Standard Time=America/St_Johns;Tocantins Standard Time=America/Araguaina;E. South America Standard Time=America/Sao_Paulo;SA Eastern Standard Time=America/Cayenne;Argentina Standard Time=America/Buenos_Aires;Greenland Standard Time=America/Godthab;Montevideo Standard Time=America/Montevideo;Magallanes Standard Time=America/Punta_Arenas;Saint Pierre Standard Time=America/Miquelon;Bahia Standard Time=America/Bahia;UTC-02=Etc/GMT+2;Azores Standard Time=Atlantic/Azores;Cape Verde Standard Time=Atlantic/Cape_Verde;UTC=Etc/UTC;GMT Standard Time=Europe/London;Greenwich Standard Time=Atlantic/Reykjavik;Sao Tome Standard Time=Africa/Sao_Tome;Morocco Standard Time=Africa/Casablanca;W. Europe Standard Time=Europe/Berlin;Central Europe Standard Time=Europe/Budapest;Romance Standard Time=Europe/Paris;Central European Standard Time=Europe/Warsaw;W. Central Africa Standard Time=Africa/Lagos;Jordan Standard Time=Asia/Amman;GTB Standard Time=Europe/Bucharest;Middle East Standard Time=Asia/Beirut;Egypt Standard Time=Africa/Cairo;E. Europe Standard Time=Europe/Chisinau;Syria Standard Time=Asia/Damascus;West Bank Standard Time=Asia/Hebron;South Africa Standard Time=Africa/Johannesburg;FLE Standard Time=Europe/Kiev;Israel Standard Time=Asia/Jerusalem;South Sudan Standard Time=Africa/Juba;Kaliningrad Standard Time=Europe/Kaliningrad;Sudan Standard Time=Africa/Khartoum;Libya Standard Time=Africa/Tripoli;Namibia Standard Time=Africa/Windhoek;Arabic Standard Time=Asia/Baghdad;Turkey Standard Time=Europe/Istanbul;Arab Standard Time=Asia/Riyadh;Belarus Standard Time=Europe/Minsk;Russian Standard Time=Europe/Moscow;E. Africa Standard Time=Africa/Nairobi;Iran Standard Time=Asia/Tehran;Arabian Standard Time=Asia/Dubai;Astrakhan Standard Time=Europe/Astrakhan;Azerbaijan Standard Time=Asia/Baku;Russia Time Zone 3=Europe/Samara;Mauritius Standard Time=Indian/Mauritius;Saratov Standard Time=Europe/Saratov;Georgian Standard Time=Asia/Tbilisi;Volgograd Standard Time=Europe/Volgograd;Caucasus Standard Time=Asia/Yerevan;Afghanistan Standard Time=Asia/Kabul;West Asia Standard Time=Asia/Tashkent;Ekaterinburg Standard Time=Asia/Yekaterinburg;Pakistan Standard Time=Asia/Karachi;Qyzylorda Standard Time=Asia/Qyzylorda;India Standard Time=Asia/Calcutta;Sri Lanka Standard Time=Asia/Colombo;Nepal Standard Time=Asia/Katmandu;Central Asia Standard Time=Asia/Almaty;Bangladesh Standard Time=Asia/Dhaka;Omsk Standard Time=Asia/Omsk;Myanmar Standard Time=Asia/Rangoon;SE Asia Standard Time=Asia/Bangkok;Altai Standard Time=Asia/Barnaul;W. Mongolia Standard Time=Asia/Hovd;North Asia Standard Time=Asia/Krasnoyarsk;N. Central Asia Standard Time=Asia/Novosibirsk;Tomsk Standard Time=Asia/Tomsk;China Standard Time=Asia/Shanghai;North Asia East Standard Time=Asia/Irkutsk;Singapore Standard Time=Asia/Singapore;W. Australia Standard Time=Australia/Perth;Taipei Standard Time=Asia/Taipei;Ulaanbaatar Standard Time=Asia/Ulaanbaatar;Aus Central W. Standard Time=Australia/Eucla;Transbaikal Standard Time=Asia/Chita;Tokyo Standard Time=Asia/Tokyo;North Korea Standard Time=Asia/Pyongyang;Korea Standard Time=Asia/Seoul;Yakutsk Standard Time=Asia/Yakutsk;Cen. Australia Standard Time=Australia/Adelaide;AUS Central Standard Time=Australia/Darwin;E. Australia Standard Time=Australia/Brisbane;AUS Eastern Standard Time=Australia/Sydney;West Pacific Standard Time=Pacific/Port_Moresby;Tasmania Standard Time=Australia/Hobart;Vladivostok Standard Time=Asia/Vladivostok;Lord Howe Standard Time=Australia/Lord_Howe;Bougainville Standard Time=Pacific/Bougainville;Russia Time Zone 10=Asia/Srednekolymsk;Magadan Standard Time=Asia/Magadan;Norfolk Standard Time=Pacific/Norfolk;Sakhalin Standard Time=Asia/Sakhalin;Central Pacific Standard Time=Pacific/Guadalcanal;Russia Time Zone 11=Asia/Kamchatka;New Zealand Standard Time=Pacific/Auckland;UTC+12=Etc/GMT-12;Fiji Standard Time=Pacific/Fiji;Chatham Islands Standard Time=Pacific/Chatham;UTC+13=Etc/GMT-13;Tonga Standard Time=Pacific/Tongatapu;Samoa Standard Time=Pacific/Apia;Line Islands Standard Time=Pacific/Kiritimati";
fn zona(id: &str) -> Option<chrono_tz::Tz> { let i = id.trim().trim_start_matches('/'); FUSOS.split(';').filter_map(|x| x.split_once('=')).find(|x| x.0.eq_ignore_ascii_case(i)).map_or(i, |x| x.1).parse().ok().or_else(|| { let p: Vec<&str> = i.rsplitn(3, '/').collect(); if p.len() < 3 { return None } format!("{}/{}", p[1], p[0]).parse().ok() }) }
/// Minutos de cada fuso descrito no próprio arquivo: (nome, horário padrão).
fn desvios(ls: &[Linha]) -> Vec<(String, i64)> { let (mut o, mut id, mut pad) = (vec![], String::new(), false); for l in ls { match (l.nome.as_str(), l.valor.trim()) { ("BEGIN", x) => pad = x == "STANDARD", ("TZID", x) => id = x.into(), ("TZOFFSETTO", x) if pad => { let d = x.trim_start_matches(['+', '-']); if let (Some(Ok(h)), Some(Ok(m))) = (d.get(..2).map(str::parse::<i64>), d.get(2..4).map(str::parse::<i64>)) { let t = h * 60 + m; o.push((id.clone(), if x.starts_with('-') { -t } else { t })) } } _ => {} } } o }
/// Data do .ics para hora local. O bool diz se é dia inteiro.
fn quando(l: &Linha) -> Option<(NaiveDateTime, bool)> {
    let v = l.valor.trim(); if v.len() == 8 { return Some((chrono::NaiveDate::parse_from_str(v, "%Y%m%d").ok()?.and_hms_opt(0, 0, 0)?, true)) }
    let n = NaiveDateTime::parse_from_str(v.trim_end_matches('Z'), "%Y%m%dT%H%M%S").ok()?;
    if v.ends_with('Z') { return Some((chrono::Utc.from_utc_datetime(&n).with_timezone(&Local).naive_local(), false)) }
    let id = l.par.iter().find(|p| p.0 == "TZID").map(|p| p.1.as_str()).unwrap_or(""); if id.is_empty() { return Some((n, false)) }
    if let Some(d) = zona(id).and_then(|tz| tz.from_local_datetime(&n).earliest()) { return Some((d.with_timezone(&Local).naive_local(), false)) }
    // Fuso com nome próprio: vale o deslocamento que o arquivo trouxe (`X-DESVIO`, posto por `ler_ics`).
    if let Some(m) = l.par.iter().find(|p| p.0 == "X-DESVIO").and_then(|p| p.1.parse::<i64>().ok()) { return Some((chrono::Utc.from_utc_datetime(&(n - Duration::minutes(m))).with_timezone(&Local).naive_local(), false)) }
    Some((n, false))
}
fn duracao(t: &str) -> Option<Duration> { let neg = t.starts_with('-'); let mut s = 0i64; let mut n = String::new(); let mut hora = false; for c in t.chars() { match c { '0'..='9' => n.push(c), 'T' => hora = true, 'W' | 'D' | 'H' | 'M' | 'S' => { let k: i64 = n.parse().ok()?; n.clear(); s += k * match c { 'W' => 604800, 'D' => 86400, 'H' => 3600, 'M' if hora => 60, 'S' => 1, _ => return None } } _ => {} } } Some(Duration::seconds(if neg { -s } else { s })) }
/// Eventos do arquivo, prontos para gravar (sem id nem calendário). O segundo valor conta os ignorados.
pub fn ler_ics(t: &str) -> Result<(Vec<Value>, usize)> {
    let mut ls = conteudo(t); let ds = desvios(&ls); for l in &mut ls { if let Some(d) = l.par.iter().find(|p| p.0 == "TZID").and_then(|p| ds.iter().find(|d| d.0 == p.1)) { l.par.push(("X-DESVIO".into(), d.1.to_string())) } } if !ls.iter().any(|l| l.nome == "BEGIN" && l.valor.trim() == "VCALENDAR") { bail!("isto não é um arquivo .ics") }
    let (mut o, mut ruins) = (vec![], 0); let mut e: Option<Value> = None; let mut alarme = false; let mut mudadas: Vec<(String, String)> = vec![];
    for l in &ls { match (l.nome.as_str(), l.valor.trim()) {
        ("BEGIN", "VEVENT") => e = Some(json!({"titulo":"(sem título)","exceto":[],"convidados":[],"categorias_nomes":[]})),
        ("BEGIN", "VALARM") => alarme = true, ("END", "VALARM") => alarme = false,
        ("END", "VEVENT") => if let Some(mut x) = e.take() {
            if x["fim"].is_null() && !x["inicio"].is_null() { let i = dt(&x, "inicio")?; x["fim"] = json!((match x["dura"].as_i64() { Some(s) => i + Duration::seconds(s) - if sim(&x, "diatodo") { Duration::minutes(1) } else { Duration::zero() }, None if sim(&x, "diatodo") => i + Duration::minutes(1439), None => i }).format(F).to_string()) }
            // Alarme com hora fixa ou contado do fim vira minutos antes do começo; "até" em hora universal vira hora local.
            let al = x["alarme"].take(); if let Some(o) = x.as_object_mut() { o.remove("alarme"); } if !al.is_null() && !x["inicio"].is_null() { let i = dt(&x, "inicio")?; let q = match al["hora"].as_str() { Some(h) => datahora(h)?, None => (if sim(&al, "fim") { dt(&x, "fim")? } else { i }) + Duration::minutes(al["min"].as_i64().unwrap_or(0)) }; x["lembrete"] = json!((i - q).num_minutes().max(0)) }
            if !sim(&x, "diatodo") { let r = txt(&x, "repete").to_uppercase(); if let Some(i) = r.find("UNTIL=") { let u = &r[i + 6..r[i..].find(';').map_or(r.len(), |j| i + j)]; if u.ends_with('Z') { if let Some((d, _)) = quando(&Linha { nome: String::new(), par: vec![], valor: u.into() }) { x["repete"] = json!(r.replace(u, &d.format("%Y%m%dT%H%M%S").to_string())) } } } }
            if let (Some(r), Some(u)) = (x["rec"].as_str(), x["uid"].as_str()) { mudadas.push((u.into(), r.into())); x["repete"] = json!(""); }
            if confere(&mut x).is_ok() { o.push(x) } else { ruins += 1 } },
        (n, v) => if let Some(x) = e.as_mut() { match n {
            "TRIGGER" if alarme => { let par = |n: &str, q: &str| l.par.iter().any(|p| p.0 == n && p.1.eq_ignore_ascii_case(q)); x["alarme"] = if par("VALUE", "DATE-TIME") { quando(l).map_or(Value::Null, |d| json!({"hora":d.0.format(F).to_string()})) } else { duracao(v).map_or(Value::Null, |d| json!({"min":d.num_minutes(),"fim":par("RELATED", "END")})) } }, _ if alarme => {}
            "SUMMARY" => x["titulo"] = json!(solta(v)), "LOCATION" => x["local"] = json!(solta(v)), "DESCRIPTION" => x["nota"] = json!(solta(v)), "UID" => x["uid"] = json!(v), "RRULE" => x["repete"] = json!(v),
            "DTSTART" => if let Some((d, t)) = quando(l) { x["inicio"] = json!(d.format(F).to_string()); x["diatodo"] = json!(t) },
            "DTEND" => if let Some((d, t)) = quando(l) { x["fim"] = json!((if t { d - Duration::minutes(1) } else { d }).format(F).to_string()) },
            "DURATION" => if let Some(d) = duracao(v) { x["dura"] = json!(d.num_seconds()) },
            "EXDATE" => for p in v.split(',') { if let Some((d, _)) = quando(&Linha { nome: String::new(), par: l.par.clone(), valor: p.into() }) { tab(x, "exceto").push(json!(d.format(F).to_string())) } },
            "RECURRENCE-ID" => if let Some((d, _)) = quando(l) { x["rec"] = json!(d.format(F).to_string()) },
            "ATTENDEE" => { let n = l.par.iter().find(|p| p.0 == "CN").map(|p| p.1.clone()).unwrap_or_else(|| v.trim_start_matches("mailto:").trim_start_matches("MAILTO:").into()); tab(x, "convidados").push(json!(n)) }
            "CATEGORIES" => for c in partes(v, ',') { tab(x, "categorias_nomes").push(json!(c.trim())) },
            "TRANSP" if v == "TRANSPARENT" => x["mostrar"] = json!("livre"), "CLASS" if v == "PRIVATE" || v == "CONFIDENTIAL" => x["privado"] = json!(true), _ => {} } } } }
    for (u, r) in mudadas { if let Some(x) = o.iter_mut().find(|x| x["uid"] == u.as_str() && x["rec"].is_null()) { tab(x, "exceto").push(json!(r)) } }
    Ok((o, ruins))
}
pub fn gerar_ics(nome: &str, es: &[&Value], cats: &[Value]) -> Result<Vec<u8>> {
    let mut o = String::new(); for l in ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//SuperOffice//Agenda//PT", "CALSCALE:GREGORIAN"] { dobra(&mut o, l) } dobra(&mut o, &format!("X-WR-CALNAME:{}", prende(nome)));
    for e in es { let (i, f) = (dt(e, "inicio")?, dt(e, "fim")?); let tudo = sim(e, "diatodo"); let q = |d: NaiveDateTime| if tudo { format!(";VALUE=DATE:{}", d.format("%Y%m%d")) } else { format!(":{}", d.format("%Y%m%dT%H%M%S")) };
        let mut l = vec!["BEGIN:VEVENT".to_owned(), format!("UID:{}@superoffice", txt(e, "id")), format!("DTSTAMP:{}", chrono::Utc::now().format("%Y%m%dT%H%M%SZ")), format!("DTSTART{}", q(i)), format!("DTEND{}", q(if tudo { f.date().and_hms_opt(0, 0, 0).unwrap() + Days::new(1) } else { f })), format!("SUMMARY:{}", prende(txt(e, "titulo")))];
        for (k, n) in [("local", "LOCATION"), ("nota", "DESCRIPTION")] { if !txt(e, k).is_empty() { l.push(format!("{n}:{}", prende(txt(e, k)))) } }
        if !txt(e, "repete").is_empty() { let r = txt(e, "repete"); l.push(format!("RRULE:{}", if tudo { r.split(';').map(|p| if p.starts_with("UNTIL=") { p.chars().take(14).collect() } else { p.to_owned() }).collect::<Vec<_>>().join(";") } else { r.trim_end_matches('Z').replace("Z;", ";") })) }
        for x in linhas(e, "exceto") { l.push(format!("EXDATE{}", q(datahora(x.as_str().unwrap_or(""))?))) }
        for c in linhas(e, "convidados").iter().filter_map(Value::as_str) { l.push(if c.contains('@') { format!("ATTENDEE:mailto:{c}") } else { format!("ATTENDEE;CN=\"{}\":invalid:nomail", c.replace('"', "'")) }) }
        let cs: Vec<String> = linhas(e, "categorias").iter().filter_map(|c| cats.iter().find(|x| x["id"] == *c)).map(|x| prende(txt(x, "nome"))).collect(); if !cs.is_empty() { l.push(format!("CATEGORIES:{}", cs.join(","))) }
        if txt(e, "mostrar") == "livre" { l.push("TRANSP:TRANSPARENT".into()) } if sim(e, "privado") { l.push("CLASS:PRIVATE".into()) }
        if let Some(m) = e["lembrete"].as_f64() { l.extend(["BEGIN:VALARM".into(), "ACTION:DISPLAY".into(), format!("DESCRIPTION:{}", prende(txt(e, "titulo"))), format!("TRIGGER:-PT{m}M"), "END:VALARM".into()]) }
        l.push("END:VEVENT".into()); for x in l { dobra(&mut o, &x) } }
    dobra(&mut o, "END:VCALENDAR"); Ok(o.into_bytes())
}
pub fn ler_vcf(t: &str) -> Result<Vec<Value>> {
    let mut o = vec![]; let mut x: Option<Value> = None;
    for l in conteudo(t) { let v = l.valor.trim(); match l.nome.as_str() { "BEGIN" if v.eq_ignore_ascii_case("VCARD") => x = Some(json!({"nome":"","emails":[],"telefones":[]})), "END" if v.eq_ignore_ascii_case("VCARD") => if let Some(mut c) = x.take() { if txt(&c, "nome").is_empty() { c["nome"] = c["n"].as_str().or(c["emails"][0].as_str()).unwrap_or("(sem nome)").into() } c.as_object_mut().unwrap().remove("n"); o.push(c) },
        n => if let Some(c) = x.as_mut() { match n { "FN" => c["nome"] = json!(solta(v)), "N" => { let p = partes(v, ';'); let g = |i: usize| p.get(i).map(|s| s.trim()).unwrap_or(""); if !g(3).is_empty() { c["tratamento"] = json!(g(3)) } c["n"] = json!(format!("{} {} {}", g(1), g(2), g(0)).split_whitespace().collect::<Vec<_>>().join(" ")) } "EMAIL" => tab(c, "emails").push(json!(solta(v))), "TEL" => { let tp = l.par.iter().filter(|p| p.0 == "TYPE").map(|p| p.1.to_uppercase()).collect::<Vec<_>>().join(","); let n = linhas(c, "telefones").len(); let q = tab(c, "tipos_tel"); q.resize(n, json!("")); q.push(json!(if tp.contains("CELL") { "celular" } else if tp.contains("FAX") { "fax" } else if tp.contains("HOME") { "residencial" } else if tp.contains("WORK") { "comercial" } else { "" })); tab(c, "telefones").push(json!(solta(v).trim_start_matches("tel:"))) } "NICKNAME" => c["apelido"] = json!(solta(v)), "ORG" => { let p = partes(v, ';'); c["empresa"] = json!(p.first().cloned().unwrap_or_default()); let d = p.into_iter().skip(1).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(", "); if !d.is_empty() { c["departamento"] = json!(d) } } "TITLE" => c["cargo"] = json!(solta(v)), "NOTE" => c["nota"] = json!(solta(v)), "URL" => c["site"] = json!(solta(v)),
            "ADR" => { let e = partes(v, ';').into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(", "); let tp = l.par.iter().filter(|p| p.0 == "TYPE").map(|p| p.1.to_uppercase()).collect::<Vec<_>>().join(","); if txt(c, "endereco").is_empty() { c["endereco"] = json!(e) } tab(c, "enderecos").push(json!({"tipo": if tp.contains("HOME") { "residencial" } else if tp.contains("WORK") { "comercial" } else { "outro" }, "texto": e})) }
            "ROLE" => c["profissao"] = json!(solta(v)), "X-MS-SPOUSE" | "X-SPOUSE" => c["conjuge"] = json!(solta(v)), "X-MS-MANAGER" | "X-MANAGER" => c["gerente"] = json!(solta(v)), "X-MS-ASSISTANT" | "X-ASSISTANT" => c["assistente"] = json!(solta(v)), "X-MS-CHILD" => c["filhos"] = json!(solta(v)), "X-MS-IMADDRESS" | "IMPP" => c["mensageiro"] = json!(solta(v)),
            "ANNIVERSARY" | "X-ANNIVERSARY" | "X-MS-ANNIVERSARY" => { let d: String = v.chars().filter(char::is_ascii_digit).take(8).collect(); if let Ok(d) = chrono::NaiveDate::parse_from_str(&d, "%Y%m%d") { c["bodas"] = json!(d.to_string()) } } "BDAY" => { let d: String = v.chars().filter(char::is_ascii_digit).take(8).collect(); if let Ok(d) = chrono::NaiveDate::parse_from_str(&d, "%Y%m%d") { c["aniversario"] = json!(d.to_string()) } } _ => {} } } } }
    if o.is_empty() { bail!("nenhum contato encontrado no .vcf") } Ok(o)
}
pub fn gerar_vcf(cs: &[&Value]) -> Vec<u8> {
    let mut o = String::new(); for c in cs { let n = txt(c, "nome"); let (a, b) = n.rsplit_once(' ').unwrap_or((n, "")); let mut l = vec!["BEGIN:VCARD".to_owned(), "VERSION:3.0".into(), format!("FN:{}", prende(n)), format!("N:{};{};;{};", prende(b), prende(a), prende(txt(c, "tratamento")))];
        for x in linhas(c, "emails").iter().filter_map(Value::as_str) { l.push(format!("EMAIL;TYPE=INTERNET:{}", prende(x))) } for (i, x) in linhas(c, "telefones").iter().filter_map(Value::as_str).enumerate() { l.push(format!("TEL;TYPE={}:{}", match c["tipos_tel"][i].as_str().unwrap_or("") { "celular" => "CELL", "comercial" => "WORK,VOICE", "residencial" => "HOME,VOICE", "fax" => "FAX", _ => "VOICE" }, prende(x))) }
        for (k, p) in [("apelido", "NICKNAME"), ("cargo", "TITLE"), ("nota", "NOTE"), ("aniversario", "BDAY"), ("site", "URL"), ("profissao", "ROLE"), ("conjuge", "X-MS-SPOUSE"), ("gerente", "X-MS-MANAGER"), ("assistente", "X-MS-ASSISTANT"), ("filhos", "X-MS-CHILD"), ("mensageiro", "X-MS-IMADDRESS"), ("bodas", "X-MS-ANNIVERSARY")] { if !txt(c, k).is_empty() { l.push(format!("{p}:{}", prende(txt(c, k)))) } } if !txt(c, "empresa").is_empty() || !txt(c, "departamento").is_empty() { let d = txt(c, "departamento"); l.push(format!("ORG:{}{}", prende(txt(c, "empresa")), if d.is_empty() { String::new() } else { format!(";{}", prende(d)) })) } let es = linhas(c, "enderecos"); if es.is_empty() { if !txt(c, "endereco").is_empty() { l.push(format!("ADR;TYPE=WORK:;;{};;;;", prende(txt(c, "endereco")))) } } else { for e in es { l.push(format!("ADR;TYPE={}:;;{};;;;", match txt(e, "tipo") { "residencial" => "HOME", "comercial" => "WORK", _ => "OTHER" }, prende(txt(e, "texto")))) } } l.push("END:VCARD".into()); for x in l { dobra(&mut o, &x) } } o.into_bytes()
}
/// Aniversário do contato no ano de `d`, como evento de dia inteiro.
/// `k`: "aniversario" ou "bodas" (aniversário de casamento).
pub fn aniversario(c: &Value, k: &str, ano: i32) -> Option<Value> { let n = data(txt(c, k)).ok()?; let (pre, tit) = if k == "bodas" { ("bodas", "Aniversário de casamento de") } else { ("aniv", "Aniversário de") }; let d = n.with_year(ano).or_else(|| chrono::NaiveDate::from_ymd_opt(ano, 2, 28))?; Some(json!({"id":format!("{pre}-{}", txt(c, "id")),"cal":"aniversarios","titulo":format!("{tit} {}", txt(c, "nome")),"diatodo":true,"inicio":format!("{d}T00:00"),"fim":format!("{d}T23:59"),"ocorrencia":format!("{d}T00:00"),"fixo":true,"categorias":[],"convidados":[],"local":"","nota":"","repete":"","mostrar":"livre"})) }
#[cfg(test)]
mod testes { use super::*;
    fn um(corpo: &str) -> Value { ler_ics(&format!("BEGIN:VCALENDAR\r\n{corpo}\r\nEND:VCALENDAR")).unwrap().0.remove(0) }
    fn local(u: &str) -> String { chrono::Utc.from_utc_datetime(&NaiveDateTime::parse_from_str(u, F).unwrap()).with_timezone(&Local).naive_local().format(F).to_string() }
    #[test] fn todo_fuso_existe() { for x in FUSOS.split(';') { let (w, i) = x.split_once('=').unwrap(); assert!(i.parse::<chrono_tz::Tz>().is_ok(), "{x}"); assert!(zona(w).is_some()) } }
    #[test] fn fusos() {
        let e = um("BEGIN:VEVENT\r\nDTSTART;TZID=Tokyo Standard Time:20260310T090000\r\nEND:VEVENT"); assert_eq!(e["inicio"], local("2026-03-10T00:00"));
        let e = um("BEGIN:VEVENT\r\nDTSTART;TZID=/mozilla.org/2005/Asia/Tokyo:20260310T090000\r\nEND:VEVENT"); assert_eq!(e["inicio"], local("2026-03-10T00:00"));
        let e = um("BEGIN:VTIMEZONE\r\nTZID:Meu fuso\r\nBEGIN:STANDARD\r\nDTSTART:16010101T000000\r\nTZOFFSETFROM:+0530\r\nTZOFFSETTO:+0530\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nDTSTART;TZID=Meu fuso:20260310T093000\r\nEND:VEVENT"); assert_eq!(e["inicio"], local("2026-03-10T04:00"));
    }
    #[test] fn alarmes_e_fim() {
        let b = "BEGIN:VEVENT\r\nDTSTART:20260310T100000\r\nDTEND:20260310T110000\r\n"; let al = |t: &str| um(&format!("{b}BEGIN:VALARM\r\n{t}\r\nEND:VALARM\r\nEND:VEVENT"))["lembrete"].clone();
        assert_eq!(al("TRIGGER:-PT15M"), 15); assert_eq!(al("TRIGGER;RELATED=END:-PT90M"), 30); assert_eq!(al("TRIGGER;VALUE=DATE-TIME:20260310T093000"), 30);
        let e = um("BEGIN:VEVENT\r\nDTSTART:20260310T100000\r\nRRULE:FREQ=DAILY;UNTIL=20260320T130000Z\r\nEND:VEVENT"); assert_eq!(e["repete"], format!("FREQ=DAILY;UNTIL={}00", local("2026-03-20T13:00").replace(['-', ':'], "")));
    }
}
