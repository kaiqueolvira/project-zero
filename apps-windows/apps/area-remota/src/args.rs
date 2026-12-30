//! Linha de comando do mstsc: `area-remota [arquivo.rdp] [/v:pc] [/f] [/w:1280 /h:720] …`.

#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub arquivo: Option<String>,
    pub computador: Option<String>,
    pub gateway: Option<String>,
    pub admin: bool,
    pub cheia: bool,
    pub largura: Option<i32>,
    pub altura: Option<i32>,
    pub publico: bool,
    pub monitores: bool,
    pub editar: bool,
    pub restrito: bool,
    pub guarda: bool,
    pub pedir: bool,
    /// Opção que existe no Windows e aqui não.
    pub recusadas: Vec<String>,
}

pub fn ler(v: &[String]) -> Args {
    let mut a = Args::default();
    for t in v {
        let Some(o) = t.strip_prefix(['/', '-']) else {
            a.arquivo.get_or_insert_with(|| t.clone());
            continue;
        };
        let (n, valor) = o.split_once(':').map_or((o, ""), |(n, v)| (n, v));
        let texto = || Some(valor.trim_matches('"').to_string()).filter(|v| !v.is_empty());
        match n.to_ascii_lowercase().as_str() {
            "v" => a.computador = texto(),
            "g" => a.gateway = texto(),
            "admin" | "console" => a.admin = true,
            "f" => a.cheia = true,
            "w" => a.largura = valor.parse().ok(),
            "h" => a.altura = valor.parse().ok(),
            "public" => a.publico = true,
            "multimon" | "span" => a.monitores = true,
            "edit" => {
                a.editar = true;
                if a.arquivo.is_none() {
                    a.arquivo = texto();
                }
            }
            "restrictedadmin" => a.restrito = true,
            "remoteguard" => a.guarda = true,
            "prompt" => a.pedir = true,
            _ => a.recusadas.push(t.clone()),
        }
    }
    a
}

#[cfg(test)]
mod testes {
    use super::*;

    fn l(t: &str) -> Args {
        ler(&t.split(' ').map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn comandos_do_mstsc() {
        let a = l("/v:srv:3390 /f /admin /prompt");
        assert_eq!(a.computador.as_deref(), Some("srv:3390"));
        assert!(a.cheia && a.admin && a.pedir && !a.editar);
        let a = l("casa.rdp /w:1280 /H:720 /edit");
        assert_eq!((a.arquivo.as_deref(), a.largura, a.altura, a.editar), (Some("casa.rdp"), Some(1280), Some(720), true));
        assert_eq!(l("/shadow:2").recusadas, ["/shadow:2"]);
    }
}
