//! Uma regra do firewall em dados simples, com a validação do que a pessoa digita.

use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};

pub const DOMINIO: i32 = 1;
pub const PARTICULAR: i32 = 2;
pub const PUBLICO: i32 = 4;
pub const TODOS: i32 = 0x7FFF_FFFF;

pub const TCP: i32 = 6;
pub const UDP: i32 = 17;
pub const ICMP4: i32 = 1;
pub const ICMP6: i32 = 58;
pub const QUALQUER: i32 = 256;

/// Os protocolos da lista do Windows, na mesma ordem. O último ("Personalizado") usa o número.
pub const PROTOCOLOS: [(&str, i32); 16] = [
    ("Qualquer", QUALQUER),
    ("HOPOPT", 0),
    ("ICMPv4", ICMP4),
    ("IGMP", 2),
    ("TCP", TCP),
    ("UDP", UDP),
    ("IPv6", 41),
    ("IPv6-Route", 43),
    ("IPv6-Frag", 44),
    ("GRE", 47),
    ("ICMPv6", ICMP6),
    ("IPv6-NoNxt", 59),
    ("IPv6-Opts", 60),
    ("VRRP", 112),
    ("PGM", 113),
    ("L2TP", 115),
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Regra {
    pub nome: String,
    pub descricao: String,
    pub grupo: String,
    pub entrada: bool,
    pub ligada: bool,
    pub permitir: bool,
    pub perfis: i32,
    pub programa: String,
    pub servico: String,
    pub pacote: String,
    pub protocolo: i32,
    pub portas_locais: String,
    pub portas_remotas: String,
    pub icmp: String,
    pub locais: String,
    pub remotos: String,
    pub tipos_interface: String,
    pub interfaces: Vec<String>,
    /// 0 bloquear, 1 permitir, 2 o aplicativo decide, 3 o usuário decide.
    pub borda: i32,
    /// 0 nenhuma, 1 sem encapsular, 2 integridade, 3 negociar criptografia, 4 exigir criptografia.
    pub seguranca: i32,
    pub dono: String,
    /// Listas em SDDL, como o Windows guarda.
    pub usuarios_locais: String,
    pub usuarios_remotos: String,
    pub computadores: String,
}

impl Regra {
    pub fn nova(entrada: bool) -> Self {
        Regra {
            entrada,
            ligada: true,
            permitir: true,
            perfis: TODOS,
            protocolo: QUALQUER,
            portas_locais: "*".into(),
            portas_remotas: "*".into(),
            icmp: "*".into(),
            locais: "*".into(),
            remotos: "*".into(),
            tipos_interface: "All".into(),
            ..Default::default()
        }
    }

    /// Impressão digital (FNV-1a 64) do conteúdo: identifica a regra mesmo com nomes repetidos.
    pub fn id(&self) -> String {
        let b = serde_json::to_vec(self).unwrap_or_default();
        let h = b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3));
        format!("{h:016x}")
    }

    pub fn tem_portas(&self) -> bool {
        matches!(self.protocolo, TCP | UDP)
    }

    pub fn tem_icmp(&self) -> bool {
        matches!(self.protocolo, ICMP4 | ICMP6)
    }

    /// Confere e arruma os campos digitados. O erro diz qual campo e por quê.
    pub fn validar(mut self) -> Result<Regra, String> {
        self.nome = self.nome.trim().to_string();
        if self.nome.is_empty() {
            return Err("Dê um nome para a regra".into());
        }
        if self.nome.contains('|') || self.nome.eq_ignore_ascii_case("all") {
            return Err("O nome não pode ter \"|\" nem ser \"all\"".into());
        }
        if [&self.nome, &self.descricao, &self.programa, &self.servico].iter().any(|t| t.len() > 4096 || t.chars().any(char::is_control)) {
            return Err("Há texto longo demais ou com caracteres inválidos".into());
        }
        let p = self.programa.trim().trim_matches('"').to_string();
        if !p.is_empty() && !p.eq_ignore_ascii_case("system") && !caminho_completo(&p) {
            return Err("Use o caminho completo do programa".into());
        }
        self.programa = p;
        if !(0..=256).contains(&self.protocolo) {
            return Err("O número do protocolo vai de 0 a 255".into());
        }
        if self.tem_portas() {
            self.portas_locais = portas(&self.portas_locais, if self.entrada { &NOMES_PORTA } else { &[] }, self.protocolo).map_err(|e| format!("Porta local: {e}"))?;
            self.portas_remotas = portas(&self.portas_remotas, if self.entrada { &[] } else { &["IPHTTPS"] }, self.protocolo).map_err(|e| format!("Porta remota: {e}"))?;
        } else {
            self.portas_locais.clear();
            self.portas_remotas.clear();
        }
        self.icmp = if self.tem_icmp() { icmp(&self.icmp)? } else { String::new() };
        self.locais = enderecos(&self.locais, false).map_err(|e| format!("Endereço local: {e}"))?;
        self.remotos = enderecos(&self.remotos, true).map_err(|e| format!("Endereço remoto: {e}"))?;
        if self.perfis != TODOS {
            self.perfis &= 7;
            if self.perfis == 0 {
                return Err("Escolha ao menos um perfil".into());
            }
            if self.perfis == 7 {
                self.perfis = TODOS;
            }
        }
        if !(0..=4).contains(&self.seguranca) || !(0..=3).contains(&self.borda) {
            return Err("Opção de segurança desconhecida".into());
        }
        if !self.permitir {
            self.seguranca = 0;
        }
        if !self.entrada {
            self.borda = 0;
        }
        let tipos = ["Lan", "Wireless", "RemoteAccess"];
        if self.tipos_interface != "All" && !self.tipos_interface.split(',').all(|t| tipos.contains(&t)) {
            return Err("Tipo de interface desconhecido".into());
        }
        if self.usa_autorizacao() && self.seguranca == 0 {
            return Err("Autorizar usuários ou computadores remotos exige \"permitir se for segura\"".into());
        }
        Ok(self)
    }

    fn usa_autorizacao(&self) -> bool {
        !self.usuarios_remotos.is_empty() || !self.computadores.is_empty()
    }
}

fn caminho_completo(p: &str) -> bool {
    let b = p.as_bytes();
    let unidade = b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
    let variavel = p.starts_with('%') && p[1..].contains("%\\");
    (unidade || variavel || p.starts_with(r"\\")) && !p.contains(['<', '>', '"', '|', '?', '*'])
}

fn itens(t: &str) -> Vec<&str> {
    t.split([',', ';']).map(str::trim).filter(|x| !x.is_empty()).collect()
}

fn todos(t: &str) -> bool {
    let t = t.trim();
    t.is_empty() || t == "*" || t.eq_ignore_ascii_case("any") || t.eq_ignore_ascii_case("qualquer")
}

const NOMES_PORTA: [&str; 5] = ["RPC", "RPC-EPMap", "IPHTTPS", "Teredo", "Ply2Disc"];

/// "80, 443, 5000-5010" → "80,443,5000-5010". `nomes`: palavras do Windows que valem neste campo.
pub fn portas(t: &str, nomes: &[&str], protocolo: i32) -> Result<String, String> {
    if todos(t) {
        return Ok("*".into());
    }
    let mut v = Vec::new();
    for i in itens(t) {
        let especial = [("RPC", TCP), ("RPC-EPMap", TCP), ("IPHTTPS", TCP), ("Teredo", UDP), ("Ply2Disc", UDP)]
            .iter()
            .find(|(n, p)| n.eq_ignore_ascii_case(i) && *p == protocolo);
        if let Some((n, _)) = especial {
            if !nomes.contains(n) {
                return Err(format!("{n} não vale neste campo"));
            }
            v.push(n.to_string());
            continue;
        }
        let n = |x: &str| x.trim().parse::<u16>().map_err(|_| format!("\"{i}\" não é porta (0 a 65535)"));
        match i.split_once('-') {
            Some((a, b)) => {
                let (a, b) = (n(a)?, n(b)?);
                if a >= b {
                    return Err(format!("o intervalo \"{i}\" está invertido"));
                }
                v.push(format!("{a}-{b}"));
            }
            None => v.push(n(i)?.to_string()),
        }
    }
    Ok(v.join(","))
}

/// Endereços: IP, sub-rede (/24 ou /máscara), intervalo e as palavras do Windows.
pub fn enderecos(t: &str, remoto: bool) -> Result<String, String> {
    if todos(t) {
        return Ok("*".into());
    }
    let mut v = Vec::new();
    for i in itens(t) {
        let palavras = ["LocalSubnet", "LocalSubnet4", "LocalSubnet6", "DNS", "DHCP", "WINS", "DefaultGateway", "LocalIntranet", "RemoteIntranet", "Internet", "Ply2Renders", "RmtIntranet"];
        if let Some(p) = palavras.iter().find(|p| p.eq_ignore_ascii_case(i)) {
            if !remoto {
                return Err(format!("{p} só vale como endereço remoto"));
            }
            v.push(p.to_string());
            continue;
        }
        let ruim = || format!("\"{i}\" não é um endereço válido");
        let ip = |x: &str| x.trim().parse::<IpAddr>().map_err(|_| ruim());
        if let Some((a, b)) = i.split_once('-') {
            let (a, b) = (ip(a)?, ip(b)?);
            if a.is_ipv4() != b.is_ipv4() || a > b {
                return Err(format!("o intervalo \"{i}\" está invertido ou mistura IPv4 e IPv6"));
            }
            v.push(format!("{a}-{b}"));
        } else if let Some((a, m)) = i.split_once('/') {
            let a = ip(a)?;
            let max = if a.is_ipv4() { 32 } else { 128 };
            let certo = match m.parse::<u8>() {
                Ok(n) => n <= max,
                Err(_) => a.is_ipv4() && m.parse::<Ipv4Addr>().is_ok_and(|m| (!u32::from(m)).wrapping_add(1) & !u32::from(m) == 0),
            };
            if !certo {
                return Err(ruim());
            }
            v.push(format!("{a}/{m}"));
        } else {
            v.push(ip(i)?.to_string());
        }
    }
    Ok(v.join(","))
}

/// "8:0, 3:*" → "8:0,3:*".
pub fn icmp(t: &str) -> Result<String, String> {
    if todos(t) {
        return Ok("*".into());
    }
    let mut v = Vec::new();
    for i in itens(t) {
        let (a, b) = i.split_once(':').unwrap_or((i, "*"));
        let (a, b) = (a.trim(), b.trim());
        if a.parse::<u8>().is_err() || (b != "*" && b.parse::<u8>().is_err()) {
            return Err(format!("ICMP: \"{i}\" não está no formato tipo:código"));
        }
        v.push(format!("{a}:{b}"));
    }
    Ok(v.join(","))
}

pub fn protocolo(n: i32) -> String {
    PROTOCOLOS.iter().find(|p| p.1 == n).map_or_else(|| n.to_string(), |p| p.0.to_string())
}

pub fn perfis(p: i32) -> String {
    if p == TODOS || p & 7 == 7 {
        return "Todos".into();
    }
    let v: Vec<&str> = [(DOMINIO, "Domínio"), (PARTICULAR, "Particular"), (PUBLICO, "Público")].iter().filter(|x| p & x.0 != 0).map(|x| x.1).collect();
    v.join(", ")
}

pub fn ou_qualquer(t: &str) -> &str {
    if todos(t) { "Qualquer" } else { t }
}

/// Lista em texto separado por tabulações, como "Exportar lista" do Windows.
pub fn tabela<'a>(r: impl Iterator<Item = (&'a Regra, String)>) -> String {
    let mut s = String::from("Nome\tGrupo\tPerfil\tHabilitada\tAção\tPrograma\tEndereço local\tEndereço remoto\tProtocolo\tPorta local\tPorta remota\r\n");
    for (r, grupo) in r {
        let c = [
            r.nome.as_str(),
            &grupo,
            &perfis(r.perfis),
            if r.ligada { "Sim" } else { "Não" },
            if !r.permitir { "Bloquear" } else if r.seguranca > 0 { "Permitir se segura" } else { "Permitir" },
            ou_qualquer(&r.programa),
            ou_qualquer(&r.locais),
            ou_qualquer(&r.remotos),
            &protocolo(r.protocolo),
            ou_qualquer(&r.portas_locais),
            ou_qualquer(&r.portas_remotas),
        ]
        .map(|x| x.replace(['\t', '\r', '\n'], " "));
        s += &c.join("\t");
        s += "\r\n";
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn portas_validas() {
        assert_eq!(portas("80, 443;5000-5010", &NOMES_PORTA, TCP).unwrap(), "80,443,5000-5010");
        assert_eq!(portas("", &NOMES_PORTA, TCP).unwrap(), "*");
        assert_eq!(portas("rpc", &NOMES_PORTA, TCP).unwrap(), "RPC");
        assert!(portas("rpc", &["IPHTTPS"], TCP).is_err());
        assert!(portas("rpc", &NOMES_PORTA, UDP).is_err());
        for ruim in ["70000", "10-5", "abc", "80-", "-1"] {
            assert!(portas(ruim, &NOMES_PORTA, TCP).is_err(), "{ruim}");
        }
    }

    #[test]
    fn enderecos_validos() {
        assert_eq!(enderecos("192.168.0.0/24, 10.0.0.1-10.0.0.9", false).unwrap(), "192.168.0.0/24,10.0.0.1-10.0.0.9");
        assert_eq!(enderecos("localsubnet, 2001:db8::/32", true).unwrap(), "LocalSubnet,2001:db8::/32");
        assert_eq!(enderecos("10.0.0.0/255.0.0.0", true).unwrap(), "10.0.0.0/255.0.0.0");
        assert!(enderecos("LocalSubnet", false).is_err());
        for ruim in ["300.1.1.1", "10.0.0.0/33", "10.0.0.9-10.0.0.1", "10.0.0.0/255.0.255.0", "x"] {
            assert!(enderecos(ruim, true).is_err(), "{ruim}");
        }
    }

    #[test]
    fn icmp_tipo_e_codigo() {
        assert_eq!(icmp("8:0, 3").unwrap(), "8:0,3:*");
        assert!(icmp("300:0").is_err());
    }

    #[test]
    fn regra_arrumada() {
        let mut r = Regra::nova(true);
        assert!(r.clone().validar().is_err());
        r.nome = " Meu servidor ".into();
        r.programa = "servidor.exe".into();
        assert!(r.clone().validar().is_err());
        r.programa = r"%ProgramFiles%\X\servidor.exe".into();
        r.portas_locais = "80".into();
        r.perfis = 7;
        let v = r.clone().validar().unwrap();
        assert_eq!((v.nome.as_str(), v.perfis), ("Meu servidor", TODOS));
        // Porta só existe em TCP e UDP.
        assert_eq!(v.portas_locais, "");
        r.usuarios_remotos = "O:LSD:(A;;CC;;;WD)".into();
        assert!(r.validar().is_err());
    }

    #[test]
    fn impressao_digital_muda_com_o_conteudo() {
        let a = Regra { nome: "a".into(), ..Regra::nova(true) };
        let b = Regra { ligada: false, ..a.clone() };
        assert_eq!(a.id(), a.clone().id());
        assert_ne!(a.id(), b.id());
        assert_eq!(a.id().len(), 16);
    }

    #[test]
    fn lista_exportada_tem_uma_linha_por_regra() {
        let r = Regra { nome: "a\tb".into(), ..Regra::nova(true) };
        let t = tabela([(&r, String::new())].into_iter());
        assert_eq!(t.lines().count(), 2);
        assert!(t.lines().all(|l| l.split('\t').count() == 11));
    }
}
