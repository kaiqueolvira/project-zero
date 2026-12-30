//! O que mandar ao componente do Windows, em dados simples. Dá para conferir sem conectar.

use crate::Op;
use crate::rdp;

#[derive(Clone, Debug, PartialEq)]
pub enum V {
    I(i32),
    B(bool),
    T(String),
}

/// Em qual parte do componente a propriedade mora.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Onde {
    Raiz,
    Avancado,
    Seguro,
    Transporte,
    /// `IMsRdpExtendedSettings::Property`: varia com a versão do Windows.
    Extra,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Passo {
    pub onde: Onde,
    pub nome: &'static str,
    pub valor: V,
    /// Se falhar, a conexão não deve seguir (segurança ou destino).
    pub vital: bool,
}

pub struct Pedido {
    pub computador: String,
    pub porta: u16,
    pub op: Op,
    pub letras: Vec<char>,
    pub publico: bool,
    pub restrito: bool,
    pub guarda: bool,
    pub titulo: String,
    pub escala: i32,
    /// "loadbalanceinfo" do arquivo, para grupos de servidores.
    pub balanceador: String,
}

pub fn desempenho(o: &Op) -> i32 {
    [(!o.papel, 1), (!o.arrastar, 2), (!o.animacoes, 4), (!o.temas, 8), (o.suavizar, 0x80), (o.composicao, 0x100)].iter().filter(|x| x.0).map(|x| x.1).sum()
}

pub fn plano(p: &Pedido) -> Vec<Passo> {
    use Onde::*;
    let o = &p.op;
    let mut v = Vec::new();
    let mut por = |onde, nome, valor, vital| v.push(Passo { onde, nome, valor, vital });
    por(Raiz, "Server", V::T(p.computador.clone()), true);
    por(Avancado, "RDPPort", V::I(p.porta as i32), true);
    let usuario = o.usuario.trim();
    if !usuario.is_empty() {
        por(Raiz, "UserName", V::T(usuario.into()), false);
    }
    let (l, a) = rdp::tamanho(o);
    por(Raiz, "DesktopWidth", V::I(l), false);
    por(Raiz, "DesktopHeight", V::I(a), false);
    por(Raiz, "ColorDepth", V::I(rdp::profundidade(o)), false);
    por(Raiz, "FullScreenTitle", V::T(p.titulo.clone()), false);
    por(Avancado, "ContainerHandledFullScreen", V::I(0), false);

    // Segurança: sempre com autenticação de rede; quem recusa isso é o servidor, nunca este app.
    por(Avancado, "EnableCredSspSupport", V::B(true), true);
    por(Avancado, "AuthenticationLevel", V::I(o.autenticacao), true);
    por(Avancado, "ConnectToAdministerServer", V::B(o.admin), true);
    por(Avancado, "PublicMode", V::B(p.publico), true);

    por(Avancado, "SmartSizing", V::B(o.ajuste), false);
    por(Avancado, "DisplayConnectionBar", V::B(o.barra), false);
    por(Avancado, "PinConnectionBar", V::B(o.barra && o.barra_fixa), false);
    por(Avancado, "GrabFocusOnConnect", V::B(true), false);

    por(Seguro, "AudioRedirectionMode", V::I(o.audio), false);
    por(Seguro, "KeyboardHookMode", V::I(o.teclas), false);
    por(Avancado, "AudioCaptureRedirectionMode", V::B(o.microfone), true);
    // O que é compartilhado com o outro computador é vital: nunca compartilhar mais do que se pediu.
    por(Avancado, "RedirectPrinters", V::B(o.impressoras), true);
    por(Avancado, "RedirectClipboard", V::B(o.clipboard), true);
    por(Avancado, "RedirectSmartCards", V::B(o.cartoes), true);
    por(Avancado, "RedirectPorts", V::B(o.portas), true);
    por(Avancado, "RedirectPOSDevices", V::B(o.pos), true);
    por(Avancado, "RedirectDrives", V::B(!p.letras.is_empty() || o.futuras), true);
    por(Avancado, "RedirectDevices", V::B(o.dispositivos), true);
    por(Extra, "EnableLocationRedirection", V::B(o.local), false);
    por(Avancado, "VideoPlaybackMode", V::I(o.video as i32), false);

    por(Avancado, "NetworkConnectionType", V::I(o.conexao + 1), false);
    por(Avancado, "BandwidthDetection", V::B(o.conexao == 6), false);
    por(Avancado, "PerformanceFlags", V::I(desempenho(o)), false);
    por(Avancado, "BitmapPersistence", V::I((o.cache && !p.publico) as i32), false);
    por(Avancado, "Compress", V::I(o.comprimir as i32), false);
    por(Avancado, "EnableAutoReconnect", V::B(o.reconectar), false);

    por(Transporte, "GatewayProfileUsageMethod", V::I((o.gateway_modo != 0) as i32), true);
    por(Transporte, "GatewayUsageMethod", V::I(rdp::gateway_uso(o)), true);
    if o.gateway_modo == 1 {
        por(Transporte, "GatewayHostname", V::T(o.gateway.trim().into()), true);
        por(Transporte, "GatewayCredsSource", V::I(rdp::gateway_fonte(o)), false);
        por(Transporte, "GatewayCredSharing", V::I(o.gateway_mesma as i32), false);
    }
    if !p.balanceador.is_empty() {
        por(Avancado, "LoadBalanceInfo", V::T(p.balanceador.clone()), false);
    }
    if !o.programa.trim().is_empty() {
        por(Seguro, "StartProgram", V::T(o.programa.trim().into()), false);
        por(Seguro, "WorkDir", V::T(o.pasta.trim().into()), false);
    }
    if o.tela_cheia && !o.monitores.trim().is_empty() {
        por(Extra, "SelectedMonitors", V::T(o.monitores.trim().into()), false);
    }
    // Modos que não mandam a credencial: se o Windows não aceitar, não conecta.
    if p.restrito {
        por(Extra, "DisableCredentialsDelegation", V::B(true), true);
        por(Extra, "RestrictedLogon", V::B(true), true);
    }
    if p.guarda {
        por(Extra, "DisableCredentialsDelegation", V::B(true), true);
        por(Extra, "RedirectedAuthentication", V::B(true), true);
    }
    v
}

/// Confere tudo antes de abrir qualquer janela.
pub fn pedir(op: Op, letras: Vec<char>, titulo: String, balanceador: String) -> Result<Pedido, String> {
    let (computador, porta) = rdp::separar(&op.endereco)?;
    if op.gateway_modo == 1 {
        rdp::separar(&op.gateway).map_err(|e| format!("Gateway: {e}"))?;
    }
    if !op.monitores.trim().is_empty() && !op.monitores.split(',').all(|m| m.trim().parse::<u8>().is_ok()) {
        return Err("Monitores: use números separados por vírgula, como 0,1".into());
    }
    Ok(Pedido { computador, porta, op, letras, publico: false, restrito: false, guarda: false, titulo, escala: 100, balanceador })
}

#[cfg(test)]
pub mod testes {
    use super::*;

    pub fn exemplo() -> Pedido {
        let mut o = rdp::de_arquivo(&Default::default());
        o.endereco = "servidor.exemplo:3390".into();
        pedir(o, vec!['C'], "servidor".into(), String::new()).unwrap()
    }

    fn valor(v: &[Passo], n: &str) -> Option<V> {
        v.iter().find(|p| p.nome == n).map(|p| p.valor.clone())
    }

    #[test]
    fn destino_e_seguranca() {
        let v = plano(&exemplo());
        assert_eq!(valor(&v, "Server"), Some(V::T("servidor.exemplo".into())));
        assert_eq!(valor(&v, "RDPPort"), Some(V::I(3390)));
        assert_eq!(valor(&v, "EnableCredSspSupport"), Some(V::B(true)));
        assert!(v.iter().all(|p| !p.nome.to_lowercase().contains("password")));
        assert!(v.iter().filter(|p| p.nome.starts_with("Redirect") && p.onde == Onde::Avancado).all(|p| p.vital));
    }

    #[test]
    fn modos_sem_credencial_sao_vitais() {
        let v = plano(&Pedido { restrito: true, guarda: true, ..exemplo() });
        for n in ["RestrictedLogon", "RedirectedAuthentication", "DisableCredentialsDelegation"] {
            assert!(v.iter().any(|p| p.nome == n && p.vital), "{n}");
        }
    }

    #[test]
    fn publico_nao_guarda_imagens() {
        assert_eq!(valor(&plano(&Pedido { publico: true, ..exemplo() }), "BitmapPersistence"), Some(V::I(0)));
    }

    #[test]
    fn desempenho_em_bits() {
        let mut o = exemplo().op;
        assert_eq!(desempenho(&o), 0x180);
        [o.papel, o.suavizar, o.composicao, o.arrastar, o.animacoes, o.temas] = rdp::velocidade(0);
        assert_eq!(desempenho(&o), 0xF);
    }

    #[test]
    fn gateway_e_monitores_conferidos() {
        let mut o = exemplo().op;
        (o.gateway_modo, o.gateway) = (1, "".into());
        assert!(pedir(o.clone(), vec![], "".into(), "".into()).is_err());
        o.gateway = "gw.exemplo".into();
        o.monitores = "0,x".into();
        assert!(pedir(o, vec![], "".into(), "".into()).is_err());
    }
}
