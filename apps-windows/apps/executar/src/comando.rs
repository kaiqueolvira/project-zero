//! Entende o que a pessoa escreveu no campo "Abrir": variáveis `%VAR%`, aspas, caminhos com
//! espaço, endereços e atalhos do próprio Executar (`.`, `..`, `\`). Lógica pura: o que
//! depende do Windows entra pela trait [`Mundo`].

/// O que a interpretação precisa saber do computador.
pub trait Mundo {
    fn existe(&self, caminho: &str) -> bool;
    fn var(&self, nome: &str) -> Option<String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comando {
    pub arquivo: String,
    pub args: String,
}

impl Comando {
    fn so(arquivo: impl Into<String>) -> Self {
        Comando { arquivo: arquivo.into(), args: String::new() }
    }
}

/// Troca `%NOME%` pelo valor; nome desconhecido fica como está (igual ao Windows).
pub fn expandir(s: &str, var: &dyn Fn(&str) -> Option<String>) -> String {
    let mut saida = String::with_capacity(s.len());
    let mut resto = s;
    while let Some(i) = resto.find('%') {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 1..];
        match depois.find('%') {
            Some(f) => match (f > 0).then(|| var(&depois[..f])).flatten() {
                Some(v) => {
                    saida.push_str(&v);
                    resto = &depois[f + 1..];
                }
                None => {
                    // O segundo `%` ainda pode abrir outra variável.
                    saida.push('%');
                    saida.push_str(&depois[..f]);
                    resto = &depois[f..];
                }
            },
            None => {
                saida.push_str(&resto[i..]);
                return saida;
            }
        }
    }
    saida.push_str(resto);
    saida
}

/// Esquema do endereço (`https`, `ms-settings`, `shell`...). Letra de unidade não conta.
pub fn esquema(s: &str) -> Option<&str> {
    let i = s.find(':')?;
    let e = &s[..i];
    let ok = e.len() >= 2
        && e.starts_with(|c: char| c.is_ascii_alphabetic())
        && e.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    ok.then_some(e)
}

/// `\\servidor\pasta`: fora da máquina, então nada é consultado enquanto a pessoa digita.
pub fn de_rede(s: &str) -> bool {
    s.starts_with(r"\\") || s.starts_with("//")
}

/// Separa o que abrir dos argumentos. `None` só quando não há nada escrito.
pub fn interpretar(linha: &str, m: &dyn Mundo) -> Option<Comando> {
    let linha = expandir(linha.trim(), &|n| m.var(n));
    let linha = linha.trim();
    if linha.is_empty() {
        return None;
    }
    let perfil = m.var("USERPROFILE").unwrap_or_else(|| r"C:\".into());
    match linha {
        "." => return Some(Comando::so(perfil)),
        ".." => {
            let pai = perfil.trim_end_matches('\\').rsplit_once('\\').map_or(perfil.as_str(), |(p, _)| p);
            return Some(Comando::so(if pai.ends_with(':') { format!("{pai}\\") } else { pai.to_string() }));
        }
        "\\" | "/" => return Some(Comando::so(format!("{}\\", m.var("SystemDrive").unwrap_or_else(|| "C:".into())))),
        _ => {}
    }
    if let Some(r) = linha.strip_prefix('"') {
        let (a, b) = r.split_once('"').unwrap_or((r, ""));
        if a.trim().is_empty() {
            return None;
        }
        return Some(Comando { arquivo: a.trim().to_string(), args: b.trim().to_string() });
    }
    if esquema(linha).is_some() {
        return Some(Comando::so(linha));
    }
    let min = linha.to_ascii_lowercase();
    if min.starts_with("www.") {
        return Some(Comando::so(format!("http://{linha}")));
    }
    if min.starts_with("ftp.") {
        return Some(Comando::so(format!("ftp://{linha}")));
    }
    if !linha.contains(' ') || m.existe(linha) {
        return Some(Comando::so(linha));
    }
    // Caminho com espaço e sem aspas: vale o maior começo que existe de verdade.
    if linha.contains('\\') || linha.contains('/') {
        let cortes: Vec<usize> = linha.match_indices(' ').map(|(i, _)| i).collect();
        for &i in cortes.iter().rev() {
            let a = &linha[..i];
            if m.existe(a) || m.existe(&format!("{a}.exe")) {
                return Some(Comando { arquivo: a.to_string(), args: linha[i..].trim().to_string() });
            }
        }
    }
    let (a, b) = linha.split_once(' ').unwrap_or((linha, ""));
    Some(Comando { arquivo: a.to_string(), args: b.trim().to_string() })
}

/// Põe aspas quando o caminho escolhido em "Procurar" tem espaço.
pub fn com_aspas(caminho: &str) -> String {
    if caminho.contains(' ') { format!("\"{caminho}\"") } else { caminho.to_string() }
}

/// Mensagem do Windows quando o nome não existe.
pub fn nao_encontrado(nome: &str) -> String {
    format!("O Windows não pode encontrar '{nome}'. Certifique-se de que o nome foi digitado corretamente e tente novamente.")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Falso(&'static [&'static str]);
    impl Mundo for Falso {
        fn existe(&self, c: &str) -> bool {
            self.0.iter().any(|x| x.eq_ignore_ascii_case(c))
        }
        fn var(&self, n: &str) -> Option<String> {
            match n.to_ascii_uppercase().as_str() {
                "WINDIR" => Some(r"C:\Windows".into()),
                "USERPROFILE" => Some(r"C:\Users\Ana".into()),
                "SYSTEMDRIVE" => Some("C:".into()),
                _ => None,
            }
        }
    }
    fn i(s: &str) -> (String, String) {
        let c = interpretar(s, &Falso(&[r"C:\Program Files\App\meu app.exe", r"C:\Meus Textos"])).unwrap();
        (c.arquivo, c.args)
    }
    fn p(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn variaveis() {
        let v = |n: &str| (n == "A").then(|| "x".to_string());
        assert_eq!(expandir("%A%/%B%/%A%", &v), "x/%B%/x");
        assert_eq!(expandir("100% %A%", &v), "100% x");
        assert_eq!(expandir("%%", &v), "%%");
        assert_eq!(expandir("50%", &v), "50%");
        assert_eq!(i(r"%windir%\notepad.exe a.txt"), p(r"C:\Windows\notepad.exe", "a.txt"));
    }

    #[test]
    fn aspas_e_argumentos() {
        assert_eq!(i(r#""C:\Program Files\App\meu app.exe" /x "a b""#), p(r"C:\Program Files\App\meu app.exe", r#"/x "a b""#));
        assert_eq!(i(r"C:\Program Files\App\meu app /x"), p(r"C:\Program Files\App\meu app", "/x"));
        assert_eq!(i(r"C:\Meus Textos"), p(r"C:\Meus Textos", ""));
        assert_eq!(i("notepad C:\\a.txt"), p("notepad", "C:\\a.txt"));
        assert_eq!(i("\"sem fim"), p("sem fim", ""));
        assert!(interpretar("  ", &Falso(&[])).is_none());
        assert!(interpretar("\"\"", &Falso(&[])).is_none());
    }

    #[test]
    fn enderecos_e_atalhos() {
        assert_eq!(i("ms-settings:display"), p("ms-settings:display", ""));
        assert_eq!(i("shell:startup"), p("shell:startup", ""));
        assert_eq!(i("https://a.com/b c"), p("https://a.com/b c", ""));
        assert_eq!(i("www.exemplo.com"), p("http://www.exemplo.com", ""));
        assert_eq!(i("."), p(r"C:\Users\Ana", ""));
        assert_eq!(i(".."), p(r"C:\Users", ""));
        assert_eq!(i("\\"), p("C:\\", ""));
        assert_eq!(esquema(r"C:\x"), None);
        assert_eq!(esquema("mailto:a@b"), Some("mailto"));
        assert!(de_rede(r"\\srv\x"));
    }

    #[test]
    fn aspas_do_procurar() {
        assert_eq!(com_aspas(r"C:\a b\c.exe"), "\"C:\\a b\\c.exe\"");
        assert_eq!(com_aspas(r"C:\c.exe"), r"C:\c.exe");
    }
}
