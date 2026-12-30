//! A lista FECHADA do que a cópia com administrador sabe fazer. Tudo é validado de novo lá.

use crate::politica::{self, Associacao, Consec, Perfil};
use crate::regra::{self, Regra};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NovaConsec {
    pub nome: String,
    pub descricao: String,
    pub ponto1: String,
    pub ponto2: String,
    /// Índice em `ACOES_CONSEC`.
    pub acao: usize,
    /// Índice em `AUTENTICACOES`.
    pub autenticacao: usize,
    pub perfis: i32,
    pub tunel_local: String,
    pub tunel_remoto: String,
}

/// Só o que mudou numa regra de conexão: o que o app não mostra (portas, certificados, criptografia)
/// fica como está.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MudaConsec {
    /// Nome de agora, que identifica a regra.
    pub nome: String,
    pub novo_nome: Option<String>,
    pub descricao: Option<String>,
    pub ponto1: Option<String>,
    pub ponto2: Option<String>,
    pub acao: Option<usize>,
    pub autenticacao: Option<usize>,
    pub perfis: Option<i32>,
    pub tunel_local: Option<String>,
    pub tunel_remoto: Option<String>,
}

/// (nome na tela, valor do netsh)
pub const ACOES_CONSEC: [(&str, &str); 5] = [
    ("Pedir na entrada e na saída", "requestinrequestout"),
    ("Exigir na entrada, pedir na saída", "requireinrequestout"),
    ("Exigir na entrada e na saída", "requireinrequireout"),
    ("Exigir na entrada, saída livre", "requireinclearout"),
    ("Não autenticar (isenção)", "noauthentication"),
];

pub const AUTENTICACOES: [(&str, &str); 3] =
    [("Computador, Kerberos", "computerkerb"), ("Computador, NTLM", "computerntlm"), ("Anônima", "anonymous")];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Acao {
    Perfil(Perfil),
    Criar(Regra),
    Salvar { id: String, regra: Regra },
    Ligar { ids: Vec<String>, sim: bool },
    Excluir { ids: Vec<String> },
    /// Liga as regras de um recurso do Windows e define se permitem ou bloqueiam.
    Predefinidas { ids: Vec<String>, permitir: bool },
    Exportar(String),
    Importar(String),
    Restaurar,
    ConsecCriar(NovaConsec),
    ConsecMudar(MudaConsec),
    ConsecLigar { nome: String, sim: bool },
    ConsecExcluir(String),
    /// Lê o que o Windows só mostra a administradores.
    LerReservado,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reservado {
    pub consec: Vec<Consec>,
    pub associacoes: Vec<Associacao>,
}

fn ids_validos(v: &[String]) -> bool {
    !v.is_empty() && v.len() <= 1000 && v.iter().all(|i| i.len() == 16 && i.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Texto que vira argumento do netsh: sem aspas nem controle, e sem palavras especiais dele.
fn texto_netsh(t: &str, o_que: &str) -> Result<(), String> {
    if t.trim().is_empty() || t.len() > 512 || t.contains(['"', '|']) || t.chars().any(char::is_control) || t.trim().eq_ignore_ascii_case("all") {
        return Err(format!("{o_que}: texto vazio, longo ou com caracteres que o Windows não aceita"));
    }
    Ok(())
}

fn arquivo_wfw(c: &str) -> Result<(), String> {
    let p = std::path::Path::new(c);
    let ext = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wfw"));
    if !p.is_absolute() || !ext || c.contains(['"', '|', '<', '>', '*', '?']) || c.chars().any(char::is_control) {
        return Err("Use o caminho completo de um arquivo .wfw".into());
    }
    Ok(())
}

impl Acao {
    pub fn validar(self) -> Result<Acao, String> {
        let erro = |t: &str| Err(t.to_string());
        Ok(match self {
            Acao::Perfil(p) => {
                if ![1, 2, 4].contains(&p.id) || !(0..=2).contains(&p.entrada) || p.excluidas.len() > 64 {
                    return erro("Opção de perfil desconhecida");
                }
                if p.excluidas.iter().any(|n| n.is_empty() || n.len() > 256 || n.chars().any(char::is_control)) {
                    return erro("Nome de placa de rede inválido");
                }
                if !p.log.arquivo.is_empty() {
                    texto_netsh(&p.log.arquivo, "Arquivo do registro")?;
                    if !(1..=32767).contains(&p.log.limite_kb) {
                        return erro("O limite do registro vai de 1 a 32.767 KB");
                    }
                }
                Acao::Perfil(p)
            }
            Acao::Criar(r) => Acao::Criar(r.validar()?),
            Acao::Salvar { id, regra } => {
                if !ids_validos(std::slice::from_ref(&id)) {
                    return erro("Regra desconhecida");
                }
                Acao::Salvar { id, regra: regra.validar()? }
            }
            Acao::Ligar { ref ids, .. } | Acao::Excluir { ref ids } | Acao::Predefinidas { ref ids, .. } if !ids_validos(ids) => return erro("Regra desconhecida"),
            Acao::Exportar(c) => {
                arquivo_wfw(&c)?;
                Acao::Exportar(c)
            }
            Acao::Importar(c) => {
                arquivo_wfw(&c)?;
                if !std::path::Path::new(&c).is_file() {
                    return erro("O arquivo não existe");
                }
                Acao::Importar(c)
            }
            Acao::ConsecCriar(mut n) => {
                texto_netsh(&n.nome, "Nome")?;
                if !n.descricao.is_empty() {
                    texto_netsh(&n.descricao, "Descrição")?;
                }
                if n.acao >= ACOES_CONSEC.len() || n.autenticacao >= AUTENTICACOES.len() {
                    return erro("Opção desconhecida");
                }
                n.ponto1 = regra::enderecos(&n.ponto1, true).map_err(|e| format!("Ponto 1: {e}"))?;
                n.ponto2 = regra::enderecos(&n.ponto2, true).map_err(|e| format!("Ponto 2: {e}"))?;
                if n.tunel_local.is_empty() != n.tunel_remoto.is_empty() {
                    return erro("O túnel precisa dos dois endereços");
                }
                for t in [&n.tunel_local, &n.tunel_remoto] {
                    if !t.is_empty() && t.parse::<std::net::IpAddr>().is_err() {
                        return erro("Endereço do túnel inválido");
                    }
                }
                if n.perfis != regra::TODOS && !(1..=7).contains(&n.perfis) {
                    return erro("Escolha ao menos um perfil");
                }
                Acao::ConsecCriar(n)
            }
            Acao::ConsecMudar(mut n) => {
                texto_netsh(&n.nome, "Nome")?;
                if let Some(t) = &n.novo_nome {
                    texto_netsh(t, "Nome")?;
                }
                if let Some(t) = &n.descricao {
                    texto_netsh(t, "Descrição")?;
                }
                for (campo, o_que) in [(&mut n.ponto1, "Ponto 1"), (&mut n.ponto2, "Ponto 2")] {
                    if let Some(t) = campo {
                        *t = regra::enderecos(t, true).map_err(|e| format!("{o_que}: {e}"))?;
                    }
                }
                // "Não autenticar" muda o tipo da regra: isso é outra regra.
                if n.acao.is_some_and(|a| a + 1 >= ACOES_CONSEC.len()) || n.autenticacao.is_some_and(|a| a >= AUTENTICACOES.len()) {
                    return erro("Opção desconhecida");
                }
                if n.perfis.is_some_and(|p| p != regra::TODOS && !(1..=7).contains(&p)) {
                    return erro("Escolha ao menos um perfil");
                }
                for t in [&n.tunel_local, &n.tunel_remoto].into_iter().flatten() {
                    if t.parse::<std::net::IpAddr>().is_err() {
                        return erro("Endereço do túnel inválido");
                    }
                }
                if n == (MudaConsec { nome: n.nome.clone(), ..Default::default() }) {
                    return erro("Nada foi alterado na regra");
                }
                Acao::ConsecMudar(n)
            }
            Acao::ConsecLigar { nome, sim } => {
                texto_netsh(&nome, "Nome")?;
                Acao::ConsecLigar { nome, sim }
            }
            Acao::ConsecExcluir(nome) => {
                texto_netsh(&nome, "Nome")?;
                Acao::ConsecExcluir(nome)
            }
            a => a,
        })
    }

    /// O que contar à pessoa quando der certo.
    pub fn feito(&self) -> &'static str {
        match self {
            Acao::Perfil(_) => "Perfil atualizado",
            Acao::Criar(_) | Acao::ConsecCriar(_) => "Regra criada",
            Acao::Salvar { .. } | Acao::ConsecMudar(_) => "Regra salva",
            Acao::Ligar { sim, .. } | Acao::ConsecLigar { sim, .. } => {
                if *sim { "Regra ativada" } else { "Regra desativada" }
            }
            Acao::Predefinidas { .. } => "Regras do recurso ativadas",
            Acao::Excluir { .. } | Acao::ConsecExcluir(_) => "Regra excluída",
            Acao::Exportar(_) => "Política exportada",
            Acao::Importar(_) => "Política importada",
            Acao::Restaurar => "Política padrão restaurada",
            Acao::LerReservado => "Lista atualizada",
        }
    }
}

fn nomes_perfis(p: i32) -> String {
    if p == regra::TODOS || p & 7 == 7 {
        return "any".into();
    }
    [(1, "domain"), (2, "private"), (4, "public")].iter().filter(|x| p & x.0 != 0).map(|x| x.1).collect::<Vec<_>>().join(",")
}

fn ou_any(t: &str) -> &str {
    if t == "*" { "any" } else { t }
}

/// Argumentos do netsh para cada ação que a API não cobre.
fn argumentos(a: &Acao) -> Vec<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    match a {
        Acao::Exportar(c) => vec![s(&["advfirewall", "export", c])],
        Acao::Importar(c) => vec![s(&["advfirewall", "import", c])],
        Acao::Perfil(p) if !p.log.arquivo.is_empty() => {
            let alvo = match p.id {
                1 => "domainprofile",
                2 => "privateprofile",
                _ => "publicprofile",
            };
            let ou = |b: bool| if b { "enable" } else { "disable" };
            [
                ("filename", p.log.arquivo.as_str()),
                ("maxfilesize", &p.log.limite_kb.to_string()),
                ("droppedconnections", ou(p.log.descartados)),
                ("allowedconnections", ou(p.log.aceitos)),
            ]
            .map(|(k, v)| s(&["advfirewall", "set", alvo, "logging", k, v]))
            .to_vec()
        }
        Acao::ConsecCriar(n) => {
            let mut v = s(&["advfirewall", "consec", "add", "rule"]);
            v.push(format!("name={}", n.nome.trim()));
            if !n.descricao.is_empty() {
                v.push(format!("description={}", n.descricao));
            }
            v.push(format!("endpoint1={}", ou_any(&n.ponto1)));
            v.push(format!("endpoint2={}", ou_any(&n.ponto2)));
            v.push(format!("action={}", ACOES_CONSEC[n.acao].1));
            v.push(format!("profile={}", nomes_perfis(n.perfis)));
            if ACOES_CONSEC[n.acao].1 != "noauthentication" {
                v.push(format!("auth1={}", AUTENTICACOES[n.autenticacao].1));
            }
            if !n.tunel_local.is_empty() {
                v.push("mode=tunnel".into());
                v.push(format!("localtunnelendpoint={}", n.tunel_local));
                v.push(format!("remotetunnelendpoint={}", n.tunel_remoto));
            }
            vec![v]
        }
        Acao::ConsecMudar(n) => {
            let mut v = s(&["advfirewall", "consec", "set", "rule"]);
            v.push(format!("name={}", n.nome));
            v.push("new".into());
            let mut poe = |k: &str, x: Option<String>| v.extend(x.map(|x| format!("{k}={x}")));
            poe("name", n.novo_nome.as_ref().map(|t| t.trim().to_string()));
            poe("description", n.descricao.clone());
            poe("endpoint1", n.ponto1.as_deref().map(|t| ou_any(t).into()));
            poe("endpoint2", n.ponto2.as_deref().map(|t| ou_any(t).into()));
            poe("action", n.acao.map(|a| ACOES_CONSEC[a].1.into()));
            poe("profile", n.perfis.map(nomes_perfis));
            poe("auth1", n.autenticacao.map(|a| AUTENTICACOES[a].1.into()));
            poe("localtunnelendpoint", n.tunel_local.clone());
            poe("remotetunnelendpoint", n.tunel_remoto.clone());
            vec![v]
        }
        Acao::ConsecLigar { nome, sim } => {
            vec![[s(&["advfirewall", "consec", "set", "rule"]), vec![format!("name={nome}"), "new".into(), format!("enable={}", if *sim { "yes" } else { "no" })]].concat()]
        }
        Acao::ConsecExcluir(nome) => vec![[s(&["advfirewall", "consec", "delete", "rule"]), vec![format!("name={nome}")]].concat()],
        _ => Vec::new(),
    }
}

fn netsh(args: &[String]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    if crate::travado() {
        return Err("em teste, o firewall não é mudado".into());
    }
    // Caminho fixo do sistema: nada de procurar o netsh por aí.
    let mut b = [0u16; 260];
    let n = unsafe { windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut b)) } as usize;
    let exe = std::path::PathBuf::from(String::from_utf16_lossy(&b[..n])).join("netsh.exe");
    let s = std::process::Command::new(exe).args(args).creation_flags(0x0800_0000).output().map_err(|e| format!("netsh: {e}"))?;
    if s.status.success() {
        return Ok(());
    }
    let t = String::from_utf8_lossy(&s.stdout).split_whitespace().collect::<Vec<_>>().join(" ");
    Err(if t.is_empty() { "o Windows recusou a mudança".into() } else { t })
}

/// Só a cópia elevada chama.
pub fn executar(a: &Acao) -> Result<Reservado, String> {
    if crate::travado() {
        return Err("em teste, o firewall não é mudado".into());
    }
    let e = |r: windows::core::Result<()>| r.map_err(|e| format!("{} ({:#010x})", e.message(), e.code().0));
    match a {
        Acao::Perfil(p) => e(politica::perfil(p))?,
        Acao::Criar(r) => e(politica::criar(r))?,
        Acao::Salvar { id, regra } => e(politica::salvar(id, regra))?,
        Acao::Ligar { ids, sim } => e(politica::ligar(ids, *sim))?,
        Acao::Excluir { ids } => e(politica::excluir(ids))?,
        Acao::Predefinidas { ids, permitir } => e(politica::predefinidas(ids, *permitir))?,
        Acao::Restaurar => e(politica::restaurar())?,
        _ => {}
    }
    for v in argumentos(a) {
        netsh(&v)?;
    }
    Ok(Reservado { consec: politica::consec().unwrap_or_default(), associacoes: politica::associacoes().unwrap_or_default() })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn consec() -> NovaConsec {
        NovaConsec {
            nome: "Servidores".into(),
            descricao: String::new(),
            ponto1: "10.0.0.0/24".into(),
            ponto2: "".into(),
            acao: 1,
            autenticacao: 0,
            perfis: 3,
            tunel_local: String::new(),
            tunel_remoto: String::new(),
        }
    }

    #[test]
    fn json_estranho_nao_passa() {
        for t in [r#"{"Rodar":"calc.exe"}"#, r#"{"Exportar":"C:\\x.exe"}"#, r#"{"Ligar":{"ids":["*"],"sim":true}}"#, r#"{"Excluir":{"ids":[]}}"#, r#"{"ConsecExcluir":"all"}"#, r#"{"ConsecExcluir":"a\" b"}"#] {
            let r = serde_json::from_str::<Acao>(t).map_err(|e| e.to_string()).and_then(Acao::validar);
            assert!(r.is_err(), "{t}");
        }
    }

    #[test]
    fn campo_a_mais_na_regra_e_recusado() {
        assert!(serde_json::from_str::<Acao>(r#"{"Criar":{"nome":"a","surpresa":1}}"#).is_err());
    }

    #[test]
    fn ida_e_volta() {
        let a = Acao::Criar(Regra { nome: "a".into(), ..Regra::nova(true) }).validar().unwrap();
        assert_eq!(serde_json::from_str::<Acao>(&serde_json::to_string(&a).unwrap()).unwrap(), a);
        assert_eq!(serde_json::to_string(&Acao::Restaurar).unwrap(), "\"Restaurar\"");
    }

    #[test]
    fn argumentos_do_consec() {
        let a = Acao::ConsecCriar(consec()).validar().unwrap();
        assert_eq!(
            argumentos(&a)[0][4..],
            ["name=Servidores", "endpoint1=10.0.0.0/24", "endpoint2=any", "action=requireinrequestout", "profile=domain,private", "auth1=computerkerb"]
        );
        assert!(Acao::ConsecCriar(NovaConsec { tunel_local: "1.1.1.1".into(), ..consec() }).validar().is_err());
        assert!(Acao::ConsecCriar(NovaConsec { acao: 9, ..consec() }).validar().is_err());
    }

    #[test]
    fn mudar_manda_so_o_que_mudou() {
        let base = MudaConsec { nome: "Servidores".into(), ..Default::default() };
        assert!(Acao::ConsecMudar(base.clone()).validar().is_err());
        let m = MudaConsec { ponto2: Some("qualquer".into()), autenticacao: Some(1), novo_nome: Some("Outro".into()), ..base.clone() };
        let a = Acao::ConsecMudar(m).validar().unwrap();
        assert_eq!(argumentos(&a), [["advfirewall", "consec", "set", "rule", "name=Servidores", "new", "name=Outro", "endpoint2=any", "auth1=computerntlm"]]);
        for ruim in [
            MudaConsec { acao: Some(4), ..base.clone() },
            MudaConsec { autenticacao: Some(3), ..base.clone() },
            MudaConsec { perfis: Some(0), ..base.clone() },
            MudaConsec { tunel_local: Some("x".into()), ..base.clone() },
            MudaConsec { descricao: Some(String::new()), ..base.clone() },
            MudaConsec { novo_nome: Some("a\" b".into()), ..base.clone() },
            MudaConsec { ponto1: Some("999.1.1.1".into()), ..base.clone() },
            MudaConsec { nome: "all".into(), perfis: Some(1), ..base },
        ] {
            assert!(Acao::ConsecMudar(ruim.clone()).validar().is_err(), "{ruim:?}");
        }
    }

    #[test]
    fn registro_em_arquivo() {
        let p = Perfil { id: 4, log: politica::Log { arquivo: r"%systemroot%\x.log".into(), limite_kb: 4096, descartados: true, aceitos: false }, ..Default::default() };
        let v = argumentos(&Acao::Perfil(p.clone()));
        assert_eq!(v.len(), 4);
        assert_eq!(v[2], ["advfirewall", "set", "publicprofile", "logging", "droppedconnections", "enable"]);
        assert!(Acao::Perfil(Perfil { id: 3, ..p }).validar().is_err());
    }

    #[test]
    fn em_teste_nao_executa() {
        assert!(executar(&Acao::Restaurar).is_err());
        assert!(netsh(&["advfirewall".into()]).is_err());
    }
}
