//! Regras locais de gramática, clareza, concisão e formalidade (pt-BR), sem internet, e a senha da edição restrita.
use crate::comum::*;
use anyhow::{bail, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;

/// (tipo, regra, expressão, explicação, trocas separadas por | com $1 dos grupos)
const REGRAS: &[(&str, &str, &str, &str, &str)] = &[
    ("gramatica", "espaco-duplo", r"\S( {2,})\S", "Espaços demais entre as palavras.", " "),
    ("gramatica", "espaco-pontuacao", r"[\p{L}\d]( +[,;:!?.])(?:\s|$)", "Não há espaço antes da pontuação.", "~junta"),
    ("gramatica", "falta-espaco", r"\p{L}{2}([,;!?])\p{L}", "Falta um espaço depois da pontuação.", "$1 "),
    ("gramatica", "mim-verbo", r"(?i)\b(para mim) (?:fazer|ver|ler|ir|ter|ser|dizer|poder|levar|pegar|comprar|usar|falar|saber|escrever|entregar|resolver|assinar|enviar|decidir)\b", "Antes de verbo no infinitivo usa-se \"eu\".", "para eu"),
    ("gramatica", "haver-existir", r"(?i)\b(houveram|haviam|haverão)\s+(?:muit\w+|vári\w+|algum\w+|problemas|pessoas|casos|erros|dúvidas|dois|duas|três)\b", "\"Haver\" no sentido de existir fica no singular.", "~haver"),
    ("gramatica", "fazer-tempo", r"(?i)\b(fazem|faziam)\s+(?:\d+|um|uma|dois|duas|três|quatro|cinco|seis|sete|oito|nove|dez|muitos|alguns|vários)\s+(?:anos?|meses|mês|dias?|semanas?|horas?|minutos?|séculos?|décadas?)\b", "\"Fazer\" indicando tempo fica no singular.", "~fazer"),
    ("gramatica", "ha-atras", r"(?i)\bhá\s+[\p{L}\d]+\s+(?:\p{L}+\s+)?\p{L}+(\s+atrás)\b", "\"Há\" já indica passado; \"atrás\" sobra.", ""),
    ("gramatica", "menas", r"(?i)\b(menas)\b", "\"Menos\" não varia.", "menos"),
    ("gramatica", "a-partir", r"(?i)\b(à partir)\b", "Não há crase antes de verbo.", "a partir"),
    ("gramatica", "crase-verbo", r"(?i)(?:^|\s)(à) (?:fazer|ver|ler|ser|dizer|pagar|receber|comprar|vender|enviar|combinar|definir|decidir|entregar|começar)\b", "Não há crase antes de verbo.", "a"),
    ("gramatica", "crase-masculino", r"(?i)(?:^|\s)(à) (?:prazo|pé|cavalo|lápis|bordo|todos|partir|ele|eles|você|vocês|esse|este|cada|qualquer|Deus)\b", "Não há crase antes desta palavra.", "a"),
    ("gramatica", "crase-locucao", r"(?i)(?:^|\s)(as) (?:vezes|pressas|cegas|claras|escuras)\b", "Esta locução leva crase.", "às"),
    ("gramatica", "afim", r"(?i)\b(afim de) (?:que|\p{L}+[aei]r)\b", "Para indicar finalidade escreve-se separado.", "a fim de"),
    ("gramatica", "meio-dia", r"(?i)\b(meio[- ]dia e meio)\b", "A metade é da hora: \"meia\".", "meio-dia e meia"),
    ("gramatica", "meia-adverbio", r"(?i)\b(meia) (?:cansada|triste|tonta|perdida|chateada|nervosa|confusa|atrasada|doente)\b", "Como advérbio, \"meio\" não varia.", "meio"),
    ("gramatica", "seje", r"(?i)\b(seje|esteje)\b", "Forma verbal inexistente.", "~seje"),
    ("gramatica", "mal-mau", r"(?i)\b(mau) (?:feito|feita|educado|educada|entendido|estar|humorado|humorada|sucedido|sucedida)\b", "O contrário de \"bem\" é \"mal\".", "mal"),
    ("gramatica", "de-encontro", r"(?i)\b(em vez de que)\b", "Forma inadequada.", "em vez de"),
    ("gramatica", "perca", r"(?i)\b(?:a|uma|grande|de) (perca)\b", "O substantivo é \"perda\".", "perda"),
    ("gramatica", "com-certeza", r"(?i)\b(concerteza|com certesa)\b", "Escreve-se separado.", "com certeza"),
    ("gramatica", "de-repente", r"(?i)\b(derrepente|de repende)\b", "Escreve-se separado.", "de repente"),
    ("gramatica", "por-isso", r"(?i)\b(porisso)\b", "Escreve-se separado.", "por isso"),
    ("gramatica", "a-gente-vamos", r"(?i)\ba gente (vamos|fomos|somos|estamos|temos|podemos|queremos)\b", "\"A gente\" leva o verbo no singular.", "~gente"),
    ("gramatica", "nos-vai", r"(?i)\bnós (vai|foi|é|está|tem|pode|quer)\b", "\"Nós\" leva o verbo no plural.", "~nos"),
    ("gramatica", "plural", r"(?i)\b(?:os|as|uns|umas|meus|minhas|seus|suas|nossos|nossas|estes|estas|esses|essas|aqueles|aquelas|muitos|muitas|vários|várias) (\p{L}{2,}[aeo])\b", "O substantivo deve concordar com o plural.", "$1s"),
    ("gramatica", "implicar-em", r"(?i)\b(implica em|implicam em|implicou em)\b", "No sentido de acarretar, \"implicar\" não pede \"em\".", "~sem-em"),
    ("gramatica", "onde", r"(?i)\b(aonde) (?:está|estão|fica|ficam|mora|moram|estava|trabalha)\b", "Com verbo parado usa-se \"onde\".", "onde"),
    ("concisao", "objetivo", r"(?i)\b(com o objetivo de|com a finalidade de|no sentido de|com o intuito de)\s+\p{L}+r\b", "Dá para dizer com menos palavras.", "para"),
    ("concisao", "devido", r"(?i)\b(devido ao fato de que|em virtude do fato de que|pelo fato de que|tendo em vista que)\b", "Dá para dizer com menos palavras.", "porque"),
    ("concisao", "momento", r"(?i)\b(no presente momento|neste exato momento|no momento atual|neste momento atual)\b", "Dá para dizer com menos palavras.", "agora"),
    ("concisao", "caso", r"(?i)\b(na eventualidade de|no caso de que)\b", "Dá para dizer com menos palavras.", "se"),
    ("concisao", "maioria", r"(?i)\b(a grande maioria d)[aeo]s?\b", "\"Maioria\" já basta.", "a maioria d"),
    ("concisao", "realizar", r"(?i)\b(realizar a compra|efetuar a compra)\b", "Um verbo direto deixa a frase mais curta.", "comprar"),
    ("concisao", "efetuar-pag", r"(?i)\b(efetuar o pagamento|realizar o pagamento)\b", "Um verbo direto deixa a frase mais curta.", "pagar"),
    ("concisao", "analise", r"(?i)\b(fazer a análise d|realizar a análise d)[aeo]s?\b", "Um verbo direto deixa a frase mais curta.", ""),
    ("concisao", "pleonasmo", r"(?i)\b(subir para cima|descer para baixo|entrar para dentro|sair para fora|elo de ligação|surpresa inesperada|conclusão final|acabamento final|encarar de frente|há muitos anos atrás|planejar antecipadamente|repetir de novo|outra alternativa|todos foram unânimes|metades iguais|certeza absoluta|criar novos)\b", "Repete a mesma ideia.", "~pleo"),
    ("clareza", "nivel", r"(?i)\b(a nível de|em nível de)\b", "Expressão vaga.", "em"),
    ("clareza", "sendo-que", r"(?i)\b(sendo que)\b", "Liga as ideias sem dizer como.", "e|mas|porque"),
    ("clareza", "mesmo", r"(?i)\b(o mesmo|a mesma)(?:[.,;]| (?:foi|é|está|será|deve|deverá|não)\b)", "\"O mesmo\" no lugar do nome confunde; use ele, ela ou repita o nome.", "ele|ela"),
    ("clareza", "passiva", r"(?i)\b(?:foi|foram|será|serão|é|são) (\p{L}+[ai]d[oa]s?) (?:pelo|pela|pelos|pelas|por)\b", "Voz passiva: dizer quem fez primeiro costuma ficar mais claro.", ""),
    ("clareza", "negacao-dupla", r"(?i)\b(não (?:é )?(?:impossível|improvável|incomum|desnecessário))\b", "Negação dupla pede releitura.", ""),
    ("formalidade", "pra", r"(?i)\b(pra)\b", "Forma da fala.", "para"), ("formalidade", "pro", r"(?i)\b(pro)\b", "Forma da fala.", "para o"), ("formalidade", "pros", r"(?i)\b(pros)\b", "Forma da fala.", "para os"),
    ("formalidade", "ta", r"(?i)(?:^|\s)(tá)\b", "Forma da fala.", "está"), ("formalidade", "to", r"(?i)(?:^|\s)(tô)\b", "Forma da fala.", "estou"), ("formalidade", "ne", r"(?i)(,? né)\b", "Forma da fala.", ""),
    ("formalidade", "vc", r"(?i)\b(vc|vcs)\b", "Abreviação de mensagem.", "~vc"), ("formalidade", "abrev", r"(?i)\b(tb|tbm)\b", "Abreviação de mensagem.", "também"), ("formalidade", "pq", r"(?i)\b(pq)\b", "Abreviação de mensagem.", "porque|por que"),
    ("formalidade", "a-gente", r"(?i)\b(a gente) \p{L}+\b", "Em texto formal, prefira \"nós\".", "nós"), ("formalidade", "giria", r"(?i)\b(tipo assim|um monte de|bacana|show de bola|beleza)\b", "Expressão informal.", ""), ("formalidade", "exclamacao", r"([!?]{2,})", "Uma pontuação basta em texto formal.", "!|?"),
];
fn regras() -> &'static Vec<Regex> { static R: OnceLock<Vec<Regex>> = OnceLock::new(); R.get_or_init(|| REGRAS.iter().map(|r| Regex::new(r.2).expect(r.1)).collect()) }
fn caixa(de: &str, para: &str) -> String { let mut c = de.chars(); if c.next().is_some_and(char::is_uppercase) { let mut p = para.chars(); p.next().map(|x| x.to_uppercase().collect::<String>() + p.as_str()).unwrap_or_default() } else { para.to_owned() } }
fn trocas(regra: &str, achado: &str) -> Vec<String> {
    let m = achado.to_lowercase(); let v: Vec<String> = match regra {
        "~junta" => vec![achado.trim_start().to_owned()], "~haver" => vec![match m.as_str() { "houveram" => "houve", "haviam" => "havia", _ => "haverá" }.into()], "~fazer" => vec![if m == "fazem" { "faz" } else { "fazia" }.into()], "~seje" => vec![if m == "seje" { "seja" } else { "esteja" }.into()],
        "~gente" => vec![match m.as_str() { "vamos" => "vai", "fomos" => "foi", "somos" => "é", "estamos" => "está", "temos" => "tem", "podemos" => "pode", _ => "quer" }.into()], "~nos" => vec![match m.as_str() { "vai" => "vamos", "foi" => "fomos", "é" => "somos", "está" => "estamos", "tem" => "temos", "pode" => "podemos", _ => "queremos" }.into()],
        "~vc" => vec![if m == "vc" { "você" } else { "vocês" }.into()], "~sem-em" => vec![m.trim_end_matches(" em").to_owned()],
        "~pleo" => vec![match m.as_str() { "subir para cima" => "subir", "descer para baixo" => "descer", "entrar para dentro" => "entrar", "sair para fora" => "sair", "elo de ligação" => "elo", "surpresa inesperada" => "surpresa", "conclusão final" => "conclusão", "acabamento final" => "acabamento", "encarar de frente" => "encarar", "há muitos anos atrás" => "há muitos anos", "planejar antecipadamente" => "planejar", "repetir de novo" => "repetir", "outra alternativa" => "alternativa", "todos foram unânimes" => "houve unanimidade", "metades iguais" => "metades", "certeza absoluta" => "certeza", _ => "criar" }.into()],
        "" => vec![], x => x.split('|').map(|p| p.replace("$1", achado)).collect() };
    v.into_iter().map(|p| caixa(achado, &p)).collect()
}
/// Posições em unidades UTF-16, como a tela conta.
pub fn revisar(tx: &str, tipos: &[&str]) -> Vec<Value> {
    let u16 = |b: usize| tx[..b].encode_utf16().count(); let quer = |t: &str| tipos.is_empty() || tipos.contains(&t); let mut o: Vec<(usize, Value)> = vec![];
    let mut poe = |a: usize, b: usize, tp: &str, regra: &str, msg: &str, su: Vec<String>| { let i = u16(a); o.push((i, json!({"inicio":i,"tam":u16(b) - i,"tipo":tp,"regra":regra,"trecho":&tx[a..b],"motivo":msg,"sugestoes":su}))) };
    for (r, re) in REGRAS.iter().zip(regras()) { if !quer(r.0) { continue } for c in re.captures_iter(tx) { let Some(m) = c.get(1) else { continue }; let ac = m.as_str(); if r.1 == "plural" && matches!(ac.to_lowercase().as_str(), "que" | "de" | "se" | "me" | "te" | "e" | "o" | "a" | "para" | "como" | "sobre" | "cujo" | "onde" | "ele" | "ela" | "este" | "duas" | "sempre" | "quase" | "hoje") { continue }
            let su = if r.4 == " " && r.1 == "espaco-duplo" { vec![" ".to_owned()] } else if matches!(r.1, "ha-atras" | "ne") { vec![String::new()] } else { trocas(r.4, ac) }; poe(m.start(), m.end(), r.0, r.1, r.3, su) } }
    if quer("gramatica") {
        static P: OnceLock<Regex> = OnceLock::new(); let re = P.get_or_init(|| Regex::new(r"[\p{L}\d]+(?:-\p{L}+)*").expect("palavras")); let ps: Vec<_> = re.find_iter(tx).collect();
        for w in ps.windows(2) { let vao = &tx[w[0].end()..w[1].start()]; if !vao.is_empty() && vao.chars().all(|c| c == ' ') && w[0].as_str().to_lowercase() == w[1].as_str().to_lowercase() && w[0].as_str().chars().all(char::is_alphabetic) && !matches!(w[0].as_str().to_lowercase().as_str(), "nos" | "vos" | "se" | "muito" | "bem" | "logo") { poe(w[0].end(), w[1].end(), "gramatica", "repetida", "Palavra repetida.", vec![String::new()]) } }
        static F: OnceLock<Regex> = OnceLock::new(); for c in F.get_or_init(|| Regex::new(r"\p{Ll}{3,}[.!?]\s+(\p{Ll})\p{Ll}+").expect("frase")).captures_iter(tx) { if let Some(m) = c.get(1) { poe(m.start(), m.end(), "gramatica", "maiuscula", "A frase começa com letra maiúscula.", vec![m.as_str().to_uppercase()]) } }
        for (a, f) in [('(', ')'), ('[', ']'), ('“', '”')] { let mut p = vec![]; for (i, c) in tx.char_indices() { if c == a { p.push(i) } else if c == f && p.pop().is_none() { poe(i, i + c.len_utf8(), "gramatica", "par", "Falta abrir o par.", vec![]) } } for i in p { poe(i, i + a.len_utf8(), "gramatica", "par", "Falta fechar o par.", vec![]) } }
    }
    if quer("clareza") { let mut ini = 0; for (i, c) in tx.char_indices().chain([(tx.len(), '.')]) { if matches!(c, '.' | '!' | '?' | '\n') { let f = &tx[ini..i]; let q = f.split_whitespace().count(); if q > 40 { let a = ini + (f.len() - f.trim_start().len()); poe(a, i, "clareza", "frase-longa", &format!("Frase com {q} palavras; dividir em duas ajuda a leitura."), vec![]) } ini = (i + c.len_utf8()).min(tx.len()) } } }
    o.sort_by_key(|x| x.0); o.into_iter().map(|x| x.1).collect()
}
/// Idioma mais provável pelas palavras curtas: devolve (código, certeza de 0 a 1).
pub fn idioma_de(tx: &str) -> (&'static str, f64) {
    const L: [(&str, &str); 6] = [("pt-BR", "de a o que e do da em um para com não uma os no se na por mais as dos como mas ao ele das à seu sua ou quando muito nos já eu também só pelo pela até isso são está você foi"), ("en-US", "the be to of and a in that have it for not on with he as you do at this but his by from they we say her she or an will my one all would there their is are was were"), ("es-ES", "de la que el en y a los se del las un por con no una su para es al lo como más o pero sus le ha me si sin sobre este ya entre cuando todo esta ser son dos también fue había muy años hasta desde está"), ("fr-FR", "de la le et les des en un du une que est pour qui dans a par plus pas au sur ne se ce il sont la mais comme ou si leur y dont aux avec cette ces ses être fait elle vous nous je"), ("it-IT", "di a da in con su per tra fra il lo la i gli le un uno una e è che non si come ma anche se più ha sono del della dei delle nel nella al alla questo questa essere io"), ("de-DE", "der die und in den von zu das mit sich des auf für ist im dem nicht ein eine als auch es an werden aus er hat dass sie nach wird bei einer um am sind noch wie einem über")];
    let ps: Vec<String> = tx.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).map(str::to_lowercase).collect(); if ps.is_empty() { return ("pt-BR", 0.) }
    let mut v: Vec<(f64, &str)> = L.iter().map(|(k, w)| { let w: Vec<&str> = w.split(' ').collect(); (ps.iter().filter(|p| w.contains(&p.as_str())).map(|p| 1. / L.iter().filter(|(_, o)| o.split(' ').any(|x| x == p)).count().max(1) as f64).sum::<f64>(), *k) }).collect(); let ac = |s: &str| ps.iter().filter(|p| p.contains(|c| s.contains(c))).count() as f64 * 0.8; v[0].0 += ac("ãõ"); v[2].0 += ac("ñ") + ps.iter().filter(|p| p.ends_with("ción")).count() as f64; v[5].0 += ac("ßü");
    v.sort_by(|a, b| b.0.total_cmp(&a.0)); let s = v[0].0 + v[1].0; (v[0].1, if s > 0. { v[0].0 / s } else { 0. })
}
/// Resumo antigo de 32 bits que o Word aplica à senha antes do SHA (parte 4 do ECMA-376, documentProtection).
fn senha_velha(s: &str) -> String {
    const INI: [u16; 15] = [0xE1F0, 0x1D0F, 0xCC9C, 0x84C0, 0x110C, 0x0E10, 0xF1CE, 0x313E, 0x1872, 0xE139, 0xD40F, 0x84F9, 0x280C, 0xA96A, 0x4EC3];
    const M: [[u16; 7]; 15] = [[0xAEFC, 0x4DD9, 0x9BB2, 0x2745, 0x4E8A, 0x9D14, 0x2A09], [0x7B61, 0xF6C2, 0xFDA5, 0xEB6B, 0xC6F7, 0x9DCF, 0x2BBF], [0x4563, 0x8AC6, 0x05AD, 0x0B5A, 0x16B4, 0x2D68, 0x5AD0], [0x0375, 0x06EA, 0x0DD4, 0x1BA8, 0x3750, 0x6EA0, 0xDD40], [0xD849, 0xA0B3, 0x5147, 0xA28E, 0x553D, 0xAA7A, 0x44D5], [0x6F45, 0xDE8A, 0xAD35, 0x4A4B, 0x9496, 0x390D, 0x721A], [0xEB23, 0xC667, 0x9CEF, 0x29FF, 0x53FE, 0xA7FC, 0x5FD9], [0x47D3, 0x8FA6, 0x0F6D, 0x1EDA, 0x3DB4, 0x7B68, 0xF6D0], [0xB861, 0x60E3, 0xC1C6, 0x93AD, 0x377B, 0x6EF6, 0xDDEC], [0x45A0, 0x8B40, 0x06A1, 0x0D42, 0x1A84, 0x3508, 0x6A10], [0xAA51, 0x4483, 0x8906, 0x022D, 0x045A, 0x08B4, 0x1168], [0x76B4, 0xED68, 0xCAF1, 0x85C3, 0x1BA7, 0x374E, 0x6E9C], [0x3730, 0x6E60, 0xDCC0, 0xA9A1, 0x4363, 0x86C6, 0x1DAD], [0x3331, 0x6662, 0xCCC4, 0x89A9, 0x0373, 0x06E6, 0x0DCC], [0x1021, 0x2042, 0x4084, 0x8108, 0x1231, 0x2462, 0x48C4]];
    let p: Vec<u8> = s.encode_utf16().take(15).map(|c| if c & 0xFF != 0 { c as u8 } else { (c >> 8) as u8 }).collect(); if p.is_empty() { return "00000000".into() } let n = p.len(); let mut alto = INI[n - 1]; for (i, c) in p.iter().enumerate() { for (b, x) in M[15 - n + i].iter().enumerate() { if c & (1 << b) != 0 { alto ^= x } } }
    let gira = |v: u16| ((v >> 14) & 1) | ((v << 1) & 0x7FFF); let mut baixo = 0u16; for c in p.iter().rev() { baixo = gira(baixo) ^ *c as u16 } baixo = gira(baixo) ^ n as u16 ^ 0xCE4B; let v = ((alto as u32) << 16) | baixo as u32; v.to_le_bytes().iter().map(|b| format!("{b:02X}")).collect()
}
/// Resumo com sal da senha de proteção. alg: SHA-512 (14) ou SHA-256 (12).
pub fn protege(senha: &str, sal: &[u8], voltas: u32, alg: &str) -> Result<String> {
    use sha2::{Digest, Sha256, Sha512}; let p: Vec<u8> = senha_velha(senha).encode_utf16().flat_map(|c| c.to_le_bytes()).collect(); if voltas > 10_000_000 { bail!("proteção com voltas demais") }
    macro_rules! f { ($t:ty) => {{ let mut h = <$t>::new().chain_update(sal).chain_update(&p).finalize(); for i in 0..voltas { h = <$t>::new().chain_update(&h).chain_update(i.to_le_bytes()).finalize() } para_b64(&h) }} }
    Ok(match alg { "" | "14" | "SHA-512" => f!(Sha512), "12" | "SHA-256" => f!(Sha256), x => bail!("a senha foi gravada num formato que o app não confere ({x})") })
}
pub fn sal() -> Vec<u8> { use std::hash::{BuildHasher, Hasher}; (0..2).flat_map(|i| { let mut h = std::collections::hash_map::RandomState::new().build_hasher(); h.write_u64(i); h.finish().to_le_bytes() }).collect() }
#[cfg(test)]
mod testes { use super::*;
    fn r(t: &str) -> Vec<(String, String)> { revisar(t, &[]).iter().map(|e| (e["regra"].as_str().unwrap_or("").into(), e["sugestoes"][0].as_str().unwrap_or("-").into())).collect() }
    #[test] fn regras_pegam_o_erro() { for (t, q, s) in [("Isto é para mim fazer hoje.", "mim-verbo", "para eu"), ("Houveram muitos casos.", "haver-existir", "Houve"), ("Fazem dois anos.", "fazer-tempo", "Faz"), ("Isso foi há dois anos atrás.", "ha-atras", ""), ("Vi os menino na rua.", "plural", "meninos"), ("O o carro parou.", "repetida", ""), ("Vai pra casa.", "pra", "para"), ("Isso é certo , sim.", "espaco-pontuacao", ",")] { let v = r(t); assert!(v.iter().any(|x| x.0 == q && x.1 == s), "{t}: {v:?}"); } }
    #[test] fn texto_certo_passa() { assert_eq!(r("O relatório ficou pronto ontem. As equipes revisaram os números e enviaram tudo ao cliente."), vec![]); }
    #[test] fn idiomas() { for (t, q) in [("O gato não está na casa, mas você já foi até lá.", "pt-BR"), ("The cat is not in the house but they will be there.", "en-US"), ("El gato no está en la casa pero los niños sí.", "es-ES")] { assert_eq!(idioma_de(t).0, q) } }
    #[test] fn senha_confere() { let s = [7u8; 16]; assert_eq!(protege("abc", &s, 1000, "").unwrap(), protege("abc", &s, 1000, "14").unwrap()); assert_ne!(protege("abc", &s, 1000, "").unwrap(), protege("abd", &s, 1000, "").unwrap()); }
}
