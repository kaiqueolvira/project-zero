//! Lista de sugestões enquanto a pessoa digita: histórico, pastas e arquivos locais, comandos
//! do PATH e do App Paths, `shell:`, `ms-settings:` e variáveis. Tudo local.

use crate::comando::{de_rede, expandir};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Historico,
    Pasta,
    Arquivo,
    Comando,
    Endereco,
    Variavel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sugestao {
    pub texto: String,
    pub tipo: Tipo,
}

pub struct Item {
    pub nome: String,
    pub pasta: bool,
}

const SHELL: &[&str] = &[
    "shell:AppsFolder", "shell:Common Startup", "shell:ConnectionsFolder", "shell:ControlPanelFolder", "shell:Desktop",
    "shell:Downloads", "shell:Fonts", "shell:Links", "shell:My Music", "shell:My Pictures", "shell:My Video", "shell:MyComputerFolder",
    "shell:Personal", "shell:PrintersFolder", "shell:Profile", "shell:ProgramFiles", "shell:Programs", "shell:Public", "shell:Recent",
    "shell:RecycleBinFolder", "shell:SendTo", "shell:Start Menu", "shell:Startup", "shell:System", "shell:Templates", "shell:Windows",
];

const AJUSTES: &[&str] = &[
    "ms-settings:", "ms-settings:about", "ms-settings:appsfeatures", "ms-settings:backup", "ms-settings:batterysaver",
    "ms-settings:bluetooth", "ms-settings:clipboard", "ms-settings:colors", "ms-settings:connecteddevices",
    "ms-settings:dateandtime", "ms-settings:defaultapps", "ms-settings:display", "ms-settings:easeofaccess-keyboard",
    "ms-settings:keyboard", "ms-settings:lockscreen", "ms-settings:mousetouchpad", "ms-settings:multitasking",
    "ms-settings:network-status", "ms-settings:network-wifi", "ms-settings:nightlight", "ms-settings:notifications",
    "ms-settings:personalization", "ms-settings:powersleep", "ms-settings:printers", "ms-settings:privacy",
    "ms-settings:recovery", "ms-settings:regionlanguage", "ms-settings:signinoptions", "ms-settings:sound",
    "ms-settings:startupapps", "ms-settings:storagesense", "ms-settings:taskbar", "ms-settings:themes",
    "ms-settings:troubleshoot", "ms-settings:windowsupdate", "ms-settings:yourinfo",
];

pub const MAXIMO: usize = 40;

pub struct Fontes<'a> {
    pub historico: &'a [String],
    /// Nomes executáveis do PATH e do App Paths, já em ordem.
    pub comandos: &'a [String],
    pub var: &'a dyn Fn(&str) -> Option<String>,
    pub variaveis: &'a [String],
    /// Lista uma pasta local (vazia quando não dá para ler).
    pub listar: &'a dyn Fn(&str) -> Vec<Item>,
}

fn comeca(s: &str, p: &str) -> bool {
    let mut a = s.chars().flat_map(char::to_lowercase);
    p.chars().flat_map(char::to_lowercase).all(|c| a.next() == Some(c))
}

pub fn sugerir(texto: &str, f: &Fontes) -> Vec<Sugestao> {
    let t = texto.trim_start();
    if t.trim().is_empty() {
        return Vec::new();
    }
    let mut v: Vec<Sugestao> = Vec::new();
    let mut por = |texto: String, tipo: Tipo| {
        let l = texto.to_lowercase();
        if v.len() < MAXIMO && l != t.to_lowercase() && !v.iter().any(|s| s.texto.to_lowercase() == l) {
            v.push(Sugestao { texto, tipo });
        }
    };
    for h in f.historico.iter().filter(|h| comeca(h, t)) {
        por(h.clone(), Tipo::Historico);
    }

    let (aspas, sem) = t.strip_prefix('"').map_or(("", t), |s| ("\"", s));
    if let Some(i) = sem.rfind(['\\', '/']) {
        let (base, pre) = sem.split_at(i + 1);
        let pasta = expandir(base, f.var);
        // Rede fica de fora: consultar mandaria o login da pessoa para o servidor.
        let local = !de_rede(&pasta) && pasta.as_bytes().get(1) == Some(&b':') && !sem.contains('"');
        if local {
            let mut itens = (f.listar)(&pasta);
            itens.retain(|x| comeca(&x.nome, pre));
            itens.sort_by_key(|x| (!x.pasta, x.nome.to_lowercase()));
            for x in itens.into_iter().take(MAXIMO) {
                let fim = if x.pasta { "\\" } else { "" };
                por(format!("{aspas}{base}{}{fim}", x.nome), if x.pasta { Tipo::Pasta } else { Tipo::Arquivo });
            }
        }
        return v;
    }
    if let Some(p) = sem.strip_prefix('%') {
        if !p.contains('%') {
            for n in f.variaveis.iter().filter(|n| comeca(n, p)) {
                por(format!("{aspas}%{n}%"), Tipo::Variavel);
            }
        }
        return v;
    }
    for e in SHELL.iter().chain(AJUSTES).filter(|e| t.len() >= 2 && comeca(e, t)) {
        por(e.to_string(), Tipo::Endereco);
    }
    for c in f.comandos.iter().filter(|c| comeca(c, t)) {
        por(c.clone(), Tipo::Comando);
    }
    if t.chars().count() >= 2 {
        let l = t.to_lowercase();
        for h in f.historico.iter().filter(|h| h.to_lowercase().contains(&l)) {
            por(h.clone(), Tipo::Historico);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: &str) -> Vec<String> {
        let hist = vec!["notepad C:\\a.txt".to_string(), "regedit".into()];
        let cmds = vec!["net".to_string(), "notepad".into(), "regsvr32".into()];
        let vars = vec!["APPDATA".to_string(), "WINDIR".into()];
        sugerir(
            t,
            &Fontes {
                historico: &hist,
                comandos: &cmds,
                var: &|n| n.eq_ignore_ascii_case("windir").then(|| r"C:\Windows".into()),
                variaveis: &vars,
                listar: &|p| {
                    assert!(p.eq_ignore_ascii_case(r"C:\Windows\"), "{p}");
                    vec![
                        Item { nome: "system.ini".into(), pasta: false },
                        Item { nome: "System32".into(), pasta: true },
                        Item { nome: "Web".into(), pasta: true },
                    ]
                },
            },
        )
        .into_iter()
        .map(|x| x.texto)
        .collect()
    }

    #[test]
    fn historico_vem_antes_dos_comandos() {
        assert_eq!(s("no"), ["notepad C:\\a.txt", "notepad"]);
        assert_eq!(s("pad"), ["notepad C:\\a.txt"]);
        assert!(s("").is_empty());
        // O que já está escrito inteiro não vira sugestão.
        assert!(!s("regedit").contains(&"regedit".to_string()));
    }

    #[test]
    fn caminhos() {
        assert_eq!(s(r"C:\Windows\sys"), [r"C:\Windows\System32\", r"C:\Windows\system.ini"]);
        assert_eq!(s(r"%windir%\w"), [r"%windir%\Web\"]);
        assert_eq!(s("\"C:\\Windows\\we"), ["\"C:\\Windows\\Web\\"]);
        assert!(s(r"\\servidor\pasta\x").is_empty());
    }

    #[test]
    fn variaveis_e_enderecos() {
        assert_eq!(s("%win"), ["%WINDIR%"]);
        assert!(s("shell:st").contains(&"shell:Startup".to_string()));
        assert!(s("ms-settings:d").contains(&"ms-settings:display".to_string()));
    }
}
