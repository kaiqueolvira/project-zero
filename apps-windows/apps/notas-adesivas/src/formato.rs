//! Formatação das notas.
//!
//! O texto é guardado com marcas leves, no estilo Markdown:
//! `**negrito**`, `*itálico*`, `++sublinhado++`, `~~tachado~~` e `- ` no início
//! da linha para lista. Ao editar, as marcas aparecem; fora da edição a nota é
//! mostrada já formatada (ver [`para_exibir`]).

/// Liga/desliga uma marca em volta da seleção `[a, b)` (bytes).
/// Devolve o texto novo e a seleção nova.
pub fn alternar(texto: &str, a: usize, b: usize, marca: &str) -> (String, usize, usize) {
    let (mut a, mut b) = (a.min(b).min(texto.len()), a.max(b).min(texto.len()));
    while !texto.is_char_boundary(a) {
        a -= 1;
    }
    while !texto.is_char_boundary(b) {
        b += 1;
    }
    let m = marca.len();
    // Seleção já envolvida pelas marcas (marcas fora dela): tira.
    if a >= m && texto.get(a - m..a) == Some(marca) && texto.get(b..b + m) == Some(marca) {
        let novo = format!("{}{}{}", &texto[..a - m], &texto[a..b], &texto[b + m..]);
        return (novo, a - m, b - m);
    }
    // Marcas dentro da seleção: tira também.
    let sel = &texto[a..b];
    if sel.len() >= 2 * m && sel.starts_with(marca) && sel.ends_with(marca) {
        let novo = format!("{}{}{}", &texto[..a], &sel[m..sel.len() - m], &texto[b..]);
        return (novo, a, b - 2 * m);
    }
    // Sem seleção: formata a palavra em volta do cursor, se houver.
    if a == b {
        let (pa, pb) = palavra(texto, a);
        if pa < pb {
            return alternar(texto, pa, pb, marca);
        }
    }
    let novo = format!("{}{marca}{sel}{marca}{}", &texto[..a], &texto[b..]);
    (novo, a + m, b + m)
}

fn palavra(texto: &str, pos: usize) -> (usize, usize) {
    let letra = |c: char| c.is_alphanumeric() || c == '_';
    let ini = texto[..pos].char_indices().rev().take_while(|(_, c)| letra(*c)).last().map(|(i, _)| i).unwrap_or(pos);
    let fim = texto[pos..].char_indices().find(|(_, c)| !letra(*c)).map(|(i, _)| pos + i).unwrap_or(texto.len());
    (ini, fim)
}

/// `true` quando a marca já envolve a seleção `[a, b)` (ou a palavra do cursor): é quando o
/// botão dela aparece ligado, porque apertar de novo tira a marca (ver [`alternar`]).
pub fn ativa(texto: &str, a: usize, b: usize, marca: &str) -> bool {
    let (mut a, mut b) = (a.min(b).min(texto.len()), a.max(b).min(texto.len()));
    while !texto.is_char_boundary(a) {
        a -= 1;
    }
    while !texto.is_char_boundary(b) {
        b += 1;
    }
    if a == b {
        let (pa, pb) = palavra(texto, a);
        if pa < pb {
            a = pa;
            b = pb;
        }
    }
    let envolve = |m: &str| {
        let n = m.len();
        let fora = a >= n && texto.get(a - n..a) == Some(m) && texto.get(b..b + n) == Some(m);
        let sel = &texto[a..b];
        fora || (sel.len() >= 2 * n && sel.starts_with(m) && sel.ends_with(m))
    };
    if !envolve(marca) {
        return false;
    }
    // "*" dentro de "**" é negrito, não itálico (a não ser que seja "***").
    marca != "*" || !envolve("**") || envolve("***")
}

/// `true` quando todas as linhas tocadas pela seleção já são itens de lista.
pub fn lista_ativa(texto: &str, a: usize, b: usize) -> bool {
    let (a, b) = (a.min(b).min(texto.len()), a.max(b).min(texto.len()));
    if !texto.is_char_boundary(a) || !texto.is_char_boundary(b) {
        return false;
    }
    let ini = texto[..a].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let fim = texto[b..].find('\n').map(|i| b + i).unwrap_or(texto.len());
    texto[ini..fim].split('\n').all(|l| l.starts_with("- "))
}

/// Palavras da nota (sem contar as marcas de formatação).
pub fn palavras(texto: &str) -> usize {
    sem_marcas(texto).split_whitespace().filter(|p| p.chars().any(|c| c.is_alphanumeric())).count()
}

/// Liga/desliga a lista (`- `) nas linhas tocadas pela seleção.
pub fn alternar_lista(texto: &str, a: usize, b: usize) -> (String, usize, usize) {
    let (a, b) = (a.min(b).min(texto.len()), a.max(b).min(texto.len()));
    let ini = texto[..a].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let fim = texto[b..].find('\n').map(|i| b + i).unwrap_or(texto.len());
    let linhas: Vec<&str> = texto[ini..fim].split('\n').collect();
    let todas = linhas.iter().all(|l| l.starts_with("- "));
    let mut novo_bloco = String::new();
    let mut delta_a: isize = 0;
    let mut delta_b: isize = 0;
    let mut pos = ini;
    for (i, l) in linhas.iter().enumerate() {
        if i > 0 {
            novo_bloco.push('\n');
        }
        let d: isize = if todas {
            novo_bloco.push_str(&l[2..]);
            -2
        } else if l.starts_with("- ") {
            novo_bloco.push_str(l);
            0
        } else {
            novo_bloco.push_str("- ");
            novo_bloco.push_str(l);
            2
        };
        if pos <= a {
            delta_a += d;
        }
        if pos <= b {
            delta_b += d;
        }
        pos += l.len() + 1;
    }
    let novo = format!("{}{}{}", &texto[..ini], novo_bloco, &texto[fim..]);
    let ajusta = |p: usize, d: isize| (p as isize + d).clamp(ini as isize, (ini + novo_bloco.len()) as isize) as usize;
    (novo, ajusta(a, delta_a), ajusta(b, delta_b))
}

/// Tira a formatação da seleção (ou da palavra do cursor): marcas dentro dela e em volta.
pub fn limpar(texto: &str, a: usize, b: usize) -> (String, usize, usize) {
    let so_cursor = a == b;
    let (mut a, mut b) = (a.min(b).min(texto.len()), a.max(b).min(texto.len()));
    while !texto.is_char_boundary(a) {
        a -= 1;
    }
    while !texto.is_char_boundary(b) {
        b += 1;
    }
    if so_cursor {
        (a, b) = palavra(texto, a);
    }
    // Marcas encostadas dos dois lados, de fora para dentro.
    let (mut ia, mut fb) = (a, b);
    loop {
        let m = ["**", "++", "~~", "*"].iter().find(|m| texto[..ia].ends_with(**m) && texto[fb..].starts_with(**m));
        let Some(m) = m else { break };
        ia -= m.len();
        fb += m.len();
    }
    let miolo = texto[a..b].replace("**", "").replace("++", "").replace("~~", "").replace('*', "");
    let fim = ia + miolo.len();
    (format!("{}{miolo}{}", &texto[..ia], &texto[fb..]), ia, fim)
}

/// Enter dentro de uma lista: a linha nova já é um item; num item vazio, sai da lista.
pub fn enter(texto: &str, a: usize, b: usize) -> Option<(String, usize)> {
    let (a, b) = (a.min(b).min(texto.len()), a.max(b).min(texto.len()));
    if !texto.is_char_boundary(a) || !texto.is_char_boundary(b) {
        return None;
    }
    let ini = texto[..a].rfind('\n').map_or(0, |i| i + 1);
    let fim = texto[b..].find('\n').map_or(texto.len(), |i| b + i);
    if !texto[ini..].starts_with("- ") || a < ini + 2 {
        return None;
    }
    if texto[ini + 2..a].trim().is_empty() && texto[b..fim].trim().is_empty() {
        return Some((format!("{}{}", &texto[..ini], &texto[fim..]), ini));
    }
    Some((format!("{}\n- {}", &texto[..a], &texto[b..]), a + 3))
}

/// Parte da linha que é texto: sem o marcador de lista e sem o recuo.
fn corpo(linha: &str) -> &str {
    let l = linha.trim_end_matches('\r');
    l.strip_prefix("- ").unwrap_or(l).trim_start()
}

/// O achado por trás de um link da visão formatada ("nota:linha-ordem").
pub fn achado(texto: &str, url: &str) -> Option<(crate::percebe::Tipo, String, String)> {
    let (l, k) = url.strip_prefix("nota:")?.split_once('-')?;
    let c = corpo(texto.split('\n').nth(l.parse().ok()?)?);
    let a = crate::percebe::acha(c).into_iter().nth(k.parse().ok()?)?;
    Some((a.tipo, c[a.ini..a.fim].to_string(), sem_marcas(c)))
}

/// Converte o texto da nota para o Markdown que o `StyledText` do Slint entende:
/// cada linha vira um parágrafo, linhas em branco são mantidas, e caracteres que o
/// Markdown trataria como estrutura (títulos, citações, HTML) são escapados.
///
/// Com `percebe`, telefone, e-mail, endereço e data viram links "nota:linha-ordem".
pub fn para_exibir(texto: &str, percebe: bool) -> String {
    let mut out = String::with_capacity(texto.len() + 16);
    for (i, linha) in texto.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let linha = linha.trim_end_matches('\r');
        let (prefixo, resto) = match linha.strip_prefix("- ") {
            Some(r) => ("- ", r),
            None => ("", linha),
        };
        out.push_str(prefixo);
        if resto.trim().is_empty() {
            // Linha vazia: um espaço inquebrável mantém a linha em branco.
            out.push('\u{a0}');
            continue;
        }
        let corpo = resto.trim_start();
        // Recuo (4 espaços viraria bloco de código).
        for _ in 0..(resto.len() - corpo.len()) {
            out.push('\u{a0}');
        }
        let achados = if percebe { crate::percebe::acha(corpo) } else { Vec::new() };
        let mut k = 0;
        let mut aberto = false;
        let mut chars = corpo.chars().peekable();
        let mut primeiro = true;
        loop {
            let pos = corpo.len() - chars.clone().map(char::len_utf8).sum::<usize>();
            if aberto && pos >= achados[k].fim {
                out.push_str(&format!("](nota:{i}-{k})"));
                aberto = false;
                k += 1;
            }
            if !aberto && achados.get(k).is_some_and(|a| pos >= a.ini) {
                out.push('[');
                aberto = true;
            }
            let Some(c) = chars.next() else { break };
            match c {
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '&' => out.push_str("&amp;"),
                '\\' | '`' | '[' | ']' | '_' => {
                    out.push('\\');
                    out.push(c);
                }
                '#' | '=' | '|' if primeiro => {
                    out.push('\\');
                    out.push(c);
                }
                '+' if chars.peek() == Some(&'+') => {
                    chars.next();
                    // ++sublinhado++ → <u>…</u> (abre e fecha alternadamente)
                    out.push_str("\u{1}");
                }
                '-' | '*' | '+' if primeiro && prefixo.is_empty() && chars.peek() == Some(&' ') => {
                    out.push('\\');
                    out.push(c);
                }
                d if primeiro && d.is_ascii_digit() => {
                    // "1. texto" viraria lista numerada: escapa o ponto depois dos dígitos.
                    out.push(d);
                    while let Some(&n) = chars.peek() {
                        if n.is_ascii_digit() {
                            out.push(n);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    if matches!(chars.peek(), Some('.') | Some(')')) {
                        out.push('\\');
                    }
                }
                _ => out.push(c),
            }
            primeiro = false;
        }
    }
    // Troca os marcadores de sublinhado por tags, em pares, por linha.
    let mut final_ = String::with_capacity(out.len());
    for (i, linha) in out.split('\n').enumerate() {
        if i > 0 {
            final_.push('\n');
        }
        // Só marcas em par viram tag; uma sobrando fica como "++" mesmo.
        let pares = linha.matches('\u{1}').count() / 2 * 2;
        let mut k = 0;
        for c in linha.chars() {
            if c == '\u{1}' {
                final_.push_str(if k >= pares { "++" } else if k % 2 == 0 { "<u>" } else { "</u>" });
                k += 1;
            } else {
                final_.push(c);
            }
        }
    }
    final_
}

/// Texto sem as marcas, para a prévia na lista de notas.
pub fn sem_marcas(texto: &str) -> String {
    texto
        .split('\n')
        .map(|l| {
            let l = match l.strip_prefix("- ") {
                Some(r) => format!("• {r}"),
                None => l.to_string(),
            };
            l.replace("**", "").replace("~~", "").replace("++", "")
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replace('*', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negrito_liga_e_desliga() {
        let (t, a, b) = alternar("ola mundo", 4, 9, "**");
        assert_eq!((t.as_str(), a, b), ("ola **mundo**", 6, 11));
        let (t, a, b) = alternar(&t, a, b, "**");
        assert_eq!((t.as_str(), a, b), ("ola mundo", 4, 9));
        // marcas dentro da seleção
        let (t, _, _) = alternar("**x**", 0, 5, "**");
        assert_eq!(t, "x");
    }

    #[test]
    fn sem_selecao_pega_a_palavra() {
        let (t, a, b) = alternar("café com leite", 7, 7, "*");
        assert_eq!((t.as_str(), a, b), ("café *com* leite", 7, 10));
        let (t, a, b) = alternar("a  b", 2, 2, "~~");
        assert_eq!((t.as_str(), a, b), ("a ~~~~ b", 4, 4));
    }

    #[test]
    fn lista() {
        let (t, a, b) = alternar_lista("pão\nleite\novos", 0, 6);
        assert_eq!(t, "- pão\n- leite\novos");
        assert_eq!((a, b), (2, 10));
        let (t, _, _) = alternar_lista(&t, 3, 3);
        assert_eq!(t, "pão\n- leite\novos");
    }

    #[test]
    fn exibicao_converte_para_styledtext() {
        assert_eq!(para_exibir("**a**\n\n++b++", true), "**a**\n\u{a0}\n<u>b</u>");
        assert_eq!(para_exibir("# não é título", true), "\\# não é título");
        assert_eq!(para_exibir("1. ok <tag>", true), "1\\. ok &lt;tag&gt;");
        assert_eq!(para_exibir("- item", true), "- item");
        assert_eq!(para_exibir("só ++ um", true), "só ++ um");
        for t in ["**a**\n\n++b++", "# x", "- a\n- b\n\nfim", "a_b [c] `d`", "  recuo", "1) x", "> citação", "c++ e c#"] {
            assert!(slint::StyledText::from_markdown(&para_exibir(t, true)).is_ok(), "falhou: {t:?} -> {:?}", para_exibir(t, true));
        }
    }

    #[test]
    fn previa_sem_marcas() {
        assert_eq!(sem_marcas("- **pão**\n~~x~~ *y*"), "• pão\nx y");
    }

    #[test]
    fn marca_ativa_na_selecao() {
        assert!(ativa("ola **mundo**", 6, 11, "**"));
        assert!(ativa("ola **mundo**", 8, 8, "**"));
        assert!(!ativa("ola **mundo**", 8, 8, "*"));
        assert!(ativa("café *com* leite", 7, 7, "*"));
        assert!(!ativa("café com leite", 6, 6, "*"));
        assert!(lista_ativa("- pão\n- leite", 0, 10));
        assert!(!lista_ativa("- pão\nleite", 0, 9));
        assert_eq!(palavras("- **pão**\n~~x~~ *y*"), 3);
    }

    #[test]
    fn links_das_percepcoes() {
        let t = "oi\n- ligar 1234-5678 e a_b@c.com hoje\n2030-01-02 ok";
        let m = para_exibir(t, true);
        assert_eq!(m, "oi\n- ligar [1234-5678](nota:1-0) e [a\\_b@c.com](nota:1-1) [hoje](nota:1-2)\n[2030-01-02](nota:2-0) ok");
        assert!(slint::StyledText::from_markdown(&m).is_ok());
        assert_eq!(achado(t, "nota:1-1").unwrap().1, "a_b@c.com");
        assert_eq!(achado(t, "nota:2-0").unwrap().1, "2030-01-02");
        assert!(achado(t, "nota:9-0").is_none() && achado(t, "http://x").is_none());
        assert!(!para_exibir(t, false).contains("nota:"));
        for t in ["1234-5678", "**www.a.com/x** e *a@b.com*", "- 10:00", "https://a.com/a_b*c", "(11) 91234-5678)"] {
            assert!(slint::StyledText::from_markdown(&para_exibir(t, true)).is_ok(), "{t}");
        }
    }

    #[test]
    fn limpar_e_enter() {
        assert_eq!(limpar("a ***b c*** d", 5, 8), ("a b c d".into(), 2, 5));
        assert_eq!(limpar("a **b ~~c~~**", 0, 13), ("a b c".into(), 0, 5));
        assert_eq!(limpar("++ação++", 4, 4).0, "ação");
        assert_eq!(enter("- pão", 6, 6), Some(("- pão\n- ".into(), 9)));
        assert_eq!(enter("- a\n- \nb", 6, 6), Some(("- a\n\nb".into(), 4)));
        assert_eq!(enter("pão", 1, 1), None);
        assert_eq!(enter("- ab", 1, 1), None);
    }
}
