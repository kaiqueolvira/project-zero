//! Arquivos .rdp: ler e gravar sem perder nenhuma linha, e traduzir para as opções da tela.

use crate::Op;

/// Uma linha `chave:tipo:valor`.
#[derive(Clone, Debug, PartialEq)]
struct Linha {
    chave: String,
    tipo: char,
    valor: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arquivo(Vec<Linha>);

const LIMITE: usize = 1 << 20;

impl Arquivo {
    /// Aceita UTF-16 (o que o Windows grava), UTF-8 e ANSI simples.
    pub fn ler(b: &[u8]) -> Result<Arquivo, String> {
        if b.len() > LIMITE {
            return Err("O arquivo é grande demais para ser uma conexão".into());
        }
        let t = match b {
            [0xFF, 0xFE, r @ ..] => String::from_utf16_lossy(&r.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
            [0xFE, 0xFF, r @ ..] => String::from_utf16_lossy(&r.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()),
            _ => {
                let b = b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(b);
                String::from_utf8(b.to_vec()).unwrap_or_else(|_| b.iter().map(|c| *c as char).collect())
            }
        };
        let v: Vec<Linha> = t
            .lines()
            .filter_map(|l| {
                let mut p = l.trim_end().splitn(3, ':');
                let (chave, tipo, valor) = (p.next()?.trim(), p.next()?.trim(), p.next()?);
                let tipo = tipo.chars().next().filter(|_| tipo.len() == 1)?.to_ascii_lowercase();
                (!chave.is_empty() && matches!(tipo, 'i' | 's' | 'b')).then(|| Linha { chave: chave.to_string(), tipo, valor: valor.to_string() })
            })
            .collect();
        if v.is_empty() { Err("O arquivo não é uma conexão de Área de Trabalho Remota".into()) } else { Ok(Arquivo(v)) }
    }

    /// UTF-16 com marca, como o Windows grava.
    pub fn gravar(&self) -> Vec<u8> {
        let mut b = vec![0xFF, 0xFE];
        for l in &self.0 {
            b.extend(format!("{}:{}:{}\r\n", l.chave, l.tipo, l.valor).encode_utf16().flat_map(u16::to_le_bytes));
        }
        b
    }

    pub fn texto(&self, chave: &str) -> Option<&str> {
        self.0.iter().find(|l| l.chave.eq_ignore_ascii_case(chave)).map(|l| l.valor.as_str())
    }

    pub fn numero(&self, chave: &str) -> Option<i32> {
        self.texto(chave)?.trim().parse().ok()
    }

    fn por(&mut self, chave: &str, tipo: char, valor: String) {
        // Quebra de linha dentro de um valor criaria outra opção no arquivo.
        let valor: String = valor.chars().filter(|c| !c.is_control()).collect();
        match self.0.iter_mut().find(|l| l.chave.eq_ignore_ascii_case(chave)) {
            Some(l) => (l.tipo, l.valor) = (tipo, valor),
            None => self.0.push(Linha { chave: chave.into(), tipo, valor }),
        }
    }

    pub fn por_numero(&mut self, chave: &str, v: i32) {
        self.por(chave, 'i', v.to_string());
    }

    pub fn por_texto(&mut self, chave: &str, v: &str) {
        self.por(chave, 's', v.trim().to_string());
    }

    /// A assinatura só vale para o conteúdo original: ao mudar, ela sai.
    pub fn assinado(&self) -> bool {
        self.texto("signature").is_some_and(|s| !s.is_empty())
    }

    fn tirar_assinatura(&mut self) {
        self.0.retain(|l| !l.chave.eq_ignore_ascii_case("signature") && !l.chave.eq_ignore_ascii_case("signscope"));
    }

    pub fn tem_senha(&self) -> bool {
        self.0.iter().any(|l| l.chave.to_ascii_lowercase().starts_with("password 51") && !l.valor.is_empty())
    }
}

/// Tamanhos oferecidos. O último da lista na tela é "Personalizado".
pub const TAMANHOS: [(i32, i32); 13] = [
    (800, 600),
    (1024, 768),
    (1280, 720),
    (1280, 800),
    (1366, 768),
    (1440, 900),
    (1600, 900),
    (1680, 1050),
    (1920, 1080),
    (1920, 1200),
    (2560, 1440),
    (3440, 1440),
    (3840, 2160),
];

const CORES: [i32; 4] = [32, 24, 16, 15];

/// O que cada velocidade de conexão liga: papel, suavização, composição, arrastar, animações, temas.
pub fn velocidade(tipo: i32) -> [bool; 6] {
    match tipo {
        0 => [false; 6],
        1 => [false, false, false, false, false, true],
        2 | 3 => [false, false, true, false, false, true],
        _ => [true; 6],
    }
}

/// Liga e desliga simples: (campo, chave no arquivo, valor padrão, invertido no arquivo).
macro_rules! simples {
    ($m:ident) => {
        $m! {
            barra "displayconnectionbar" true false;
            barra_fixa "pinconnectionbar" true false;
            ajuste "smart sizing" false false;
            dinamica "dynamic resolution" true false;
            monitores_todos "use multimon" false false;
            microfone "audiocapturemode" false false;
            impressoras "redirectprinters" true false;
            clipboard "redirectclipboard" true false;
            cartoes "redirectsmartcards" true false;
            webauthn "redirectwebauthn" true false;
            portas "redirectcomports" false false;
            local "redirectlocation" false false;
            pos "redirectposdevices" false false;
            video "videoplaybackmode" true false;
            papel "disable wallpaper" true true;
            suavizar "allow font smoothing" true false;
            composicao "allow desktop composition" true false;
            arrastar "disable full window drag" true true;
            animacoes "disable menu anims" true true;
            temas "disable themes" true true;
            cache "bitmapcachepersistenable" true false;
            reconectar "autoreconnection enabled" true false;
            pedir "prompt for credentials" false false;
            admin "administrative session" false false;
            comprimir "compression" true false;
        }
    };
}

/// Unidades marcadas e se as que forem conectadas depois também entram.
pub fn unidades(a: &Arquivo) -> (Vec<char>, bool, bool) {
    let t = a.texto("drivestoredirect").unwrap_or_default();
    let mut letras = Vec::new();
    let (mut todas, mut futuras) = (false, false);
    for i in t.split(';').map(str::trim).filter(|i| !i.is_empty()) {
        if i == "*" {
            (todas, futuras) = (true, true);
        } else if i.eq_ignore_ascii_case("DynamicDrives") {
            futuras = true;
        } else {
            // "C:\" ou "Disco (C:)", como o Windows grava em versões diferentes.
            let b: Vec<char> = i.chars().collect();
            if let Some(p) = b.iter().rposition(|c| *c == ':').filter(|p| *p > 0 && b[p - 1].is_ascii_alphabetic()) {
                letras.push(b[p - 1].to_ascii_uppercase());
            }
        }
    }
    (letras, todas, futuras)
}

pub fn de_arquivo(a: &Arquivo) -> Op {
    let n = |c: &str, p: i32| a.numero(c).unwrap_or(p);
    let t = |c: &str| slint::SharedString::from(a.texto(c).unwrap_or_default());
    let mut o = Op::default();
    macro_rules! ler { ($($campo:ident $chave:literal $padrao:literal $inv:literal;)*) => { $( o.$campo = a.numero($chave).map_or($padrao, |v| (v != 0) != $inv); )* } }
    simples!(ler);
    // "full address" pode vir com a porta separada.
    let mut endereco = a.texto("full address").unwrap_or_default().trim().to_string();
    if let Some(p) = a.numero("server port").filter(|p| *p != 3389 && separar(&endereco).is_ok_and(|e| e.1 == 3389)) {
        endereco = juntar(&separar(&endereco).unwrap_or_default().0, p as u16);
    }
    o.endereco = endereco.into();
    o.usuario = match (a.texto("username"), a.texto("domain")) {
        (Some(u), Some(d)) if !d.is_empty() && !u.contains(['\\', '@']) => format!("{d}\\{u}").into(),
        (u, _) => u.unwrap_or_default().into(),
    };
    o.tela_cheia = n("screen mode id", 2) == 2;
    let (l, h) = (n("desktopwidth", 1920), n("desktopheight", 1080));
    o.tamanho = TAMANHOS.iter().position(|x| *x == (l, h)).unwrap_or(TAMANHOS.len()) as i32;
    (o.largura, o.altura) = (l.to_string().into(), h.to_string().into());
    o.monitores = t("selectedmonitors");
    o.cores = CORES.iter().position(|c| *c == n("session bpp", 32)).unwrap_or(0) as i32;
    o.audio = n("audiomode", 0).clamp(0, 2);
    o.teclas = n("keyboardhook", 2).clamp(0, 2);
    o.cameras = !a.texto("camerastoredirect").unwrap_or_default().is_empty();
    o.dispositivos = !a.texto("devicestoredirect").unwrap_or_default().is_empty();
    o.futuras = unidades(a).2;
    o.conexao = (n("connection type", 7) - 1).clamp(0, 6);
    o.autenticacao = n("authentication level", 2).clamp(0, 2);
    o.gateway = t("gatewayhostname");
    (o.gateway_modo, o.gateway_fora) = match (n("gatewayprofileusagemethod", 0), n("gatewayusagemethod", 4)) {
        (0, _) => (0, true),
        (_, 1) => (1, false),
        (_, 2) => (1, true),
        _ => (2, true),
    };
    o.gateway_login = match n("gatewaycredentialssource", 4) {
        0 => 1,
        1 => 2,
        _ => 0,
    };
    o.gateway_mesma = n("promptcredentialonce", 1) != 0;
    o.programa = t("alternate shell");
    o.pasta = t("shell working directory");
    o
}

/// Grava as opções por cima do arquivo, deixando em paz o que a tela não conhece.
pub fn para_arquivo(o: &Op, letras: &[char], todas: bool, base: &Arquivo) -> Arquivo {
    let mut a = base.clone();
    macro_rules! gravar { ($($campo:ident $chave:literal $padrao:literal $inv:literal;)*) => { $( a.por_numero($chave, (o.$campo != $inv) as i32); )* } }
    simples!(gravar);
    a.por_texto("full address", &o.endereco);
    a.0.retain(|l| !["server port", "domain"].contains(&l.chave.to_ascii_lowercase().as_str()));
    a.por_texto("username", &o.usuario);
    a.por_numero("screen mode id", if o.tela_cheia { 2 } else { 1 });
    let (l, h) = tamanho(o);
    a.por_numero("desktopwidth", l);
    a.por_numero("desktopheight", h);
    a.por_texto("selectedmonitors", &o.monitores);
    a.por_numero("session bpp", CORES[o.cores.clamp(0, 3) as usize]);
    a.por_numero("audiomode", o.audio);
    a.por_numero("keyboardhook", o.teclas);
    // Escolhas finas (uma câmera só, um aparelho só) feitas em outro programa continuam.
    for (sim, chave) in [(o.cameras, "camerastoredirect"), (o.dispositivos, "devicestoredirect")] {
        if !sim || a.texto(chave).unwrap_or_default().is_empty() {
            a.por_texto(chave, if sim { "*" } else { "" });
        }
    }
    let mut d: Vec<String> = letras.iter().map(|c| format!("{c}:\\")).collect();
    if o.futuras {
        d.push("DynamicDrives".into());
    }
    a.por_texto("drivestoredirect", &if todas && o.futuras { "*".to_string() } else { d.join(";") });
    a.por_numero("connection type", o.conexao + 1);
    let auto = (o.conexao == 6) as i32;
    a.por_numero("networkautodetect", auto);
    a.por_numero("bandwidthautodetect", 1);
    a.por_numero("authentication level", o.autenticacao);
    a.por_texto("gatewayhostname", &o.gateway);
    a.por_numero("gatewayprofileusagemethod", (o.gateway_modo != 0) as i32);
    a.por_numero("gatewayusagemethod", gateway_uso(o));
    a.por_numero("gatewaycredentialssource", gateway_fonte(o));
    a.por_numero("promptcredentialonce", o.gateway_mesma as i32);
    a.por_texto("alternate shell", &o.programa);
    a.por_texto("shell working directory", &o.pasta);
    if a != *base {
        a.tirar_assinatura();
    }
    a
}

pub fn gateway_uso(o: &Op) -> i32 {
    match (o.gateway_modo, o.gateway_fora) {
        (0, _) => 4,
        (1, false) => 1,
        (1, true) => 2,
        _ => 0,
    }
}

pub fn gateway_fonte(o: &Op) -> i32 {
    [4, 0, 1][o.gateway_login.clamp(0, 2) as usize]
}

/// Largura e altura pedidas (o Windows aceita de 200 a 8192; largura par).
pub fn tamanho(o: &Op) -> (i32, i32) {
    let livre = |t: &str, p: i32| t.trim().parse::<i32>().unwrap_or(p).clamp(200, 8192);
    TAMANHOS.get(o.tamanho.max(0) as usize).copied().unwrap_or((livre(&o.largura, 1920) & !1, livre(&o.altura, 1080)))
}

pub fn profundidade(o: &Op) -> i32 {
    CORES[o.cores.clamp(0, 3) as usize]
}

/// "servidor:3390" → ("servidor", 3390). Recusa o que não é nome nem endereço.
pub fn separar(t: &str) -> Result<(String, u16), String> {
    let t = t.trim();
    if t.is_empty() {
        return Err("Escreva o nome ou o endereço do computador".into());
    }
    let ruim = || format!("\"{t}\" não é um computador válido");
    let porta = |p: &str| p.parse::<u16>().ok().filter(|p| *p > 0).ok_or("A porta vai de 1 a 65535".to_string());
    let (nome, p) = if let Some(r) = t.strip_prefix('[') {
        let (ip, resto) = r.split_once(']').ok_or_else(ruim)?;
        ip.parse::<std::net::Ipv6Addr>().map_err(|_| ruim())?;
        (ip.to_string(), if resto.is_empty() { 3389 } else { porta(resto.strip_prefix(':').ok_or_else(ruim)?)? })
    } else if t.parse::<std::net::Ipv6Addr>().is_ok() {
        (t.to_string(), 3389)
    } else {
        match t.split_once(':') {
            Some((n, p)) => (n.to_string(), porta(p)?),
            None => (t.to_string(), 3389),
        }
    };
    let ipv6 = nome.contains(':');
    if nome.is_empty() || nome.len() > 255 || (!ipv6 && !nome.chars().all(|c| c.is_alphanumeric() || "-._".contains(c))) {
        return Err(ruim());
    }
    Ok((nome, p))
}

fn juntar(nome: &str, porta: u16) -> String {
    match (nome.contains(':'), porta) {
        (_, 3389) => nome.to_string(),
        (true, p) => format!("[{nome}]:{p}"),
        (false, p) => format!("{nome}:{p}"),
    }
}

/// O que o outro computador vai poder usar: aparece antes de conectar.
pub fn compartilha(o: &Op, letras: &[char]) -> Vec<String> {
    let mut v: Vec<String> = [
        (o.clipboard, "área de transferência"),
        (o.impressoras, "impressoras"),
        (o.microfone, "microfone"),
        (o.cameras, "câmeras"),
        (o.cartoes, "cartões inteligentes"),
        (o.portas, "portas seriais"),
        (o.local, "localização"),
        (o.dispositivos, "outros aparelhos"),
        (o.pos, "ponto de venda"),
    ]
    .iter()
    .filter(|x| x.0)
    .map(|x| x.1.to_string())
    .collect();
    if !letras.is_empty() {
        v.push(format!("unidades {}", letras.iter().map(|c| format!("{c}:")).collect::<Vec<_>>().join(" ")));
    }
    if o.futuras {
        v.push("unidades conectadas depois".into());
    }
    // O componente não deixa ligar, desligar nem consultar isto: dizer sempre é o seguro.
    v.push("talvez chaves de segurança e Windows Hello".into());
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    fn arq(t: &str) -> Arquivo {
        Arquivo::ler(t.as_bytes()).unwrap()
    }

    #[test]
    fn aviso_nunca_esconde_o_que_nao_da_para_controlar() {
        let v = compartilha(&Op { clipboard: true, webauthn: false, ..Default::default() }, &['D']);
        assert!(v.contains(&"área de transferência".to_string()) && v.contains(&"unidades D:".to_string()));
        assert!(v.last().unwrap().starts_with("talvez"));
    }

    #[test]
    fn le_utf16_utf8_e_recusa_lixo() {
        let t = "full address:s:pc:3390\r\nscreen mode id:i:1\r\n";
        let mut b = vec![0xFF, 0xFE];
        b.extend(t.encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(Arquivo::ler(&b).unwrap(), arq(t));
        assert_eq!(Arquivo::ler(&arq(t).gravar()).unwrap(), arq(t));
        assert!(Arquivo::ler(b"MZ\x90\0 nada aqui").is_err());
        assert!(Arquivo::ler(b"").is_err());
    }

    #[test]
    fn opcoes_vao_e_voltam() {
        let a = arq("full address:s:srv:3390\nusername:s:EMP\\ana\nscreen mode id:i:1\ndesktopwidth:i:1280\ndesktopheight:i:720\nsession bpp:i:16\naudiomode:i:2\nkeyboardhook:i:1\ndisable wallpaper:i:1\nconnection type:i:3\ngatewayhostname:s:gw.exemplo\ngatewayusagemethod:i:2\ngatewayprofileusagemethod:i:1\ngatewaycredentialssource:i:1\nauthentication level:i:1\nadministrative session:i:1\ndrivestoredirect:s:C:\\;DynamicDrives\n");
        let o = de_arquivo(&a);
        assert_eq!((o.endereco.as_str(), o.usuario.as_str()), ("srv:3390", "EMP\\ana"));
        assert!(!o.tela_cheia && !o.papel && o.admin && o.futuras && o.temas);
        assert_eq!((tamanho(&o), profundidade(&o)), ((1280, 720), 16));
        assert_eq!((o.gateway_modo, o.gateway_fora, o.gateway_login), (1, true, 2));
        let (l, todas, _) = unidades(&a);
        assert_eq!(l, ['C']);
        let volta = para_arquivo(&o, &l, todas, &a);
        assert_eq!(de_arquivo(&volta), o);
        assert_eq!(volta.texto("drivestoredirect"), Some("C:\\;DynamicDrives"));
    }

    #[test]
    fn padroes_do_windows() {
        let o = de_arquivo(&Arquivo::default());
        assert!(o.tela_cheia && o.clipboard && o.impressoras && o.reconectar && o.papel && o.temas);
        assert!(!o.microfone && !o.portas && !o.pedir && !o.admin);
        assert_eq!((o.conexao, o.autenticacao, o.gateway_modo), (6, 2, 0));
    }

    #[test]
    fn linha_desconhecida_fica_e_assinatura_sai() {
        let a = arq("full address:s:a\nworkspace id:s:abc\nsignature:s:XYZ\nsignscope:s:Full Address\n");
        assert!(a.assinado());
        let mut o = de_arquivo(&a);
        o.endereco = "b".into();
        let n = para_arquivo(&o, &[], false, &a);
        assert_eq!(n.texto("workspace id"), Some("abc"));
        assert!(!n.assinado() && n.texto("signscope").is_none());
    }

    #[test]
    fn valor_nao_cria_outra_linha() {
        let mut a = Arquivo::default();
        a.por_texto("alternate shell", "x\r\nfull address:s:mau");
        assert_eq!(Arquivo::ler(&a.gravar()).unwrap().texto("full address"), None);
    }

    #[test]
    fn camera_escolhida_em_outro_programa_continua() {
        let a = arq("camerastoredirect:s:\\\\?\\usb#1\n");
        let n = para_arquivo(&de_arquivo(&a), &[], false, &a);
        assert_eq!(n.texto("camerastoredirect"), Some("\\\\?\\usb#1"));
    }

    #[test]
    fn enderecos() {
        assert_eq!(separar(" srv.local:3390 ").unwrap(), ("srv.local".into(), 3390));
        assert_eq!(separar("10.0.0.5").unwrap().1, 3389);
        assert_eq!(separar("[fe80::1]:99").unwrap(), ("fe80::1".into(), 99));
        assert_eq!(separar("::1").unwrap(), ("::1".into(), 3389));
        for r in ["", "a b", "srv:0", "srv:70000", "srv/x", "a\"b", "[x]:1", ":3389"] {
            assert!(separar(r).is_err(), "{r}");
        }
        assert_eq!(de_arquivo(&arq("full address:s:pc\nserver port:i:4000\n")).endereco, "pc:4000");
        assert_eq!(de_arquivo(&arq("full address:s:pc\nusername:s:ana\ndomain:s:EMP\n")).usuario, "EMP\\ana");
    }

    #[test]
    fn nomes_antigos_de_unidade() {
        assert_eq!(unidades(&arq("drivestoredirect:s:Windows (C:);D:;")).0, ['C', 'D']);
        assert_eq!(unidades(&arq("drivestoredirect:s:*")), (vec![], true, true));
    }
}
