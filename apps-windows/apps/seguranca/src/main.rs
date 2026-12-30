//! Segurança do Windows: painel em Rust sobre o Microsoft Defender, o firewall e as proteções do
//! próprio Windows. O app não tem motor de antivírus e não usa a internet.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod acoes;
mod dados;
mod demo;
mod elevado;
mod eventos;
mod exploracao;
mod firewall;
mod leitura;
mod mitiga;
mod reg;
mod tela;
mod wmi;

use acoes::{Acao, Falha};
use dados::{Estado, Reservado, negado};
use fluent::tema::{Evento, evento};
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tela::{Comando, Escolha, Linha, Vista};

slint::include_modules!();

/// Trava única: no palco e no `cargo test` nada do Windows muda, abre ou pede administrador.
pub fn travado() -> bool {
    cfg!(test) || fluent::em_teste()
}

/// Os únicos lugares do Windows que o app abre.
pub fn destino(d: &str) -> Option<&'static str> {
    Some(match d {
        "original" => "windowsdefender://",
        "ameacas-config" => "windowsdefender://threatsettings/",
        "historico" => "windowsdefender://history",
        "quarentena" => "windowsdefender://quarantinehistory/",
        "nucleo" => "windowsdefender://coreisolation/",
        "tpm" => "windowsdefender://securityprocessor/",
        "controle" => "windowsdefender://smartapp/",
        "reputacao" => "windowsdefender://smartscreenpua/",
        "familia" => "windowsdefender://family/",
        "familia-config" => "ms-settings:family-group",
        "criptografia" => "ms-settings:deviceencryption",
        "entrada" => "ms-settings:signinoptions",
        "dinamico" => "ms-settings:signinoptions-dynamiclock",
        "sua-conta" => "ms-settings:yourinfo",
        "rede" => "ms-settings:network-status",
        "recursos" => "ms-settings:optionalfeatures",
        "update" => "ms-settings:windowsupdate",
        "hora" => "ms-settings:dateandtime",
        "recuperacao" => "ms-settings:recovery",
        "armazenamento" => "ms-settings:storagesense",
        "firewall-avancado" => "wf.msc",
        _ => return None,
    })
}

fn icone(n: &str) -> &'static str {
    ICONES.iter().find(|i| i.0 == n).map_or("", |i| i.1)
}

include!("icones.rs");

/// O que acontece quando a pessoa confirma o diálogo.
enum Pendente {
    Fazer(Acao),
    Abrir(&'static str),
}

struct Nucleo {
    ui: slint::Weak<App>,
    estado: Estado,
    vista: Vista,
    /// Áreas que ainda faltam chegar da leitura atual.
    faltam: usize,
    reler: bool,
    ocupado: bool,
    pendente: Option<Pendente>,
    /// Mudança feita à espera da releitura que confirma.
    conferir: Option<Acao>,
    verificacao: Option<(Acao, Instant)>,
    cancelada: bool,
    linhas: Rc<VecModel<Item>>,
    cartoes: Rc<VecModel<Item>>,
    visto: (Vec<Linha>, Vec<Linha>),
    toast: Timer,
    relogio: Timer,
    espera: Timer,
}

thread_local! {
    static NUCLEO: RefCell<Option<Nucleo>> = const { RefCell::new(None) };
}

fn com<R>(f: impl FnOnce(&mut Nucleo) -> R) -> Option<R> {
    NUCLEO.with(|n| n.borrow_mut().as_mut().map(f))
}

fn na_tela(f: impl FnOnce(&mut Nucleo) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        com(f);
    });
}

fn item(l: &Linha) -> Item {
    let textos: Vec<SharedString> = l.opcoes.iter().map(SharedString::from).collect();
    let seg: Vec<MkOpcao> = if l.tipo == "segmento" { textos.iter().map(|t| MkOpcao { icone: "".into(), texto: t.clone() }).collect() } else { Vec::new() };
    Item {
        tipo: l.tipo.into(),
        id: l.id.as_str().into(),
        id2: l.id2.as_str().into(),
        icone: icone(l.icone).into(),
        titulo: l.titulo.as_str().into(),
        texto: l.texto.as_str().into(),
        etiqueta: l.etiqueta.as_str().into(),
        tom: l.tom.into(),
        ligado: l.ligado,
        ligado2: l.ligado2,
        travada: l.travada,
        opcoes: ModelRc::new(VecModel::from(textos)),
        segmentos: ModelRc::new(VecModel::from(seg)),
        atual: l.atual,
        botao: l.botao.as_str().into(),
        botao2: l.botao2.as_str().into(),
        perigo: l.perigo,
    }
}

/// Atualiza só o que mudou, para não perder a rolagem, o foco nem o texto de um campo.
fn sincronizar(m: &VecModel<Item>, antes: &mut Vec<Linha>, novas: Vec<Linha>) {
    for (i, l) in novas.iter().enumerate() {
        match antes.get(i) {
            Some(a) if a == l => {}
            Some(_) => m.set_row_data(i, item(l)),
            None => m.push(item(l)),
        }
    }
    while m.row_count() > novas.len() {
        m.remove(m.row_count() - 1);
    }
    *antes = novas;
}

impl Nucleo {
    fn mostrar(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        self.vista.verificando = self.verificacao.as_ref().map(|(a, t)| {
            let n = match a {
                Acao::VerificarCompleta => "Verificação completa em andamento",
                Acao::VerificarPasta(_) => "Verificação personalizada em andamento",
                _ => "Verificação rápida em andamento",
            };
            (n.to_string(), t.elapsed().as_secs())
        });
        let p = tela::montar(&self.vista, &self.estado);
        ui.set_indice(tela::indice(&self.vista.rota));
        ui.set_titulo(p.titulo.into());
        ui.set_descricao(p.texto.into());
        ui.set_volta(p.volta.into());
        sincronizar(&self.cartoes, &mut self.visto.1, p.cartoes);
        sincronizar(&self.linhas, &mut self.visto.0, p.linhas);
        let (tom, t) = tela::geral(&self.estado);
        ui.set_estado(t.into());
        ui.set_estado_tipo(tom.into());
        ui.set_lido_em(self.estado.lido_em.as_str().into());
        ui.set_lendo(self.faltam > 0);
        ui.set_modo(if self.verificacao.is_some() { "VERIFICANDO" } else if self.ocupado { "APLICANDO" } else if self.faltam > 0 { "LENDO" } else { "NORMAL" }.into());
    }

    fn ir(&mut self, rota: &str) {
        if self.vista.rota == rota {
            return;
        }
        let (rota, filtro) = if rota == "historico/bloqueios" { ("historico", 2) } else { (rota, 0) };
        self.vista = Vista { rota: rota.into(), filtro, irmao_firewall: self.vista.irmao_firewall, aba: if rota.starts_with("navegador/ex") { self.vista.aba } else { 0 }, fw_para: 0, ..Default::default() };
        // Página nova: refaz as linhas para as marcas e campos começarem limpos.
        self.linhas.set_vec(Vec::new());
        self.cartoes.set_vec(Vec::new());
        self.visto = Default::default();
        self.mostrar();
        if let Some(ui) = self.ui.upgrade() {
            ui.invoke_ao_topo();
        }
        if rota.starts_with("navegador/exe/") && !fluent::em_teste() {
            std::thread::spawn(|| {
                let l = politica_lida();
                na_tela(|n| {
                    n.estado.mit_extras = l;
                    n.mostrar();
                });
            });
        }
    }

    fn avisar(&mut self, tipo: Evento, titulo: &str, texto: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.set_toast_icone(icone(match tipo {
            Evento::Ok => "check-circle",
            Evento::Erro => "x-circle",
            Evento::Atencao => "warning",
        }).into());
        ui.set_toast_titulo(titulo.into());
        ui.set_toast_texto(texto.into());
        ui.set_toast(true);
        evento(tipo);
        let w = self.ui.clone();
        self.toast.start(TimerMode::SingleShot, Duration::from_secs(6), move || {
            if let Some(ui) = w.upgrade() {
                ui.set_toast(false);
            }
        });
    }

    // ------------------------------------------------------------ leitura

    fn ler(&mut self) {
        if fluent::em_teste() {
            self.estado.lido_em = "exemplo".into();
            return self.mostrar();
        }
        if self.faltam > 0 {
            self.reler = true;
            return;
        }
        self.faltam = leitura::PARTES;
        leitura::ler_tudo(|parte| na_tela(move |n| n.chegou(parte)));
        self.mostrar();
    }

    fn chegou(&mut self, parte: leitura::Parte) {
        parte(&mut self.estado);
        self.faltam = self.faltam.saturating_sub(1);
        if self.faltam == 0 {
            if std::mem::take(&mut self.reler) {
                return self.ler();
            }
            self.estado.lido_em = chrono::Local::now().format("%H:%M:%S").to_string();
            if let Some(a) = self.conferir.take() {
                self.resultado(&a);
            }
        }
        self.mostrar();
    }

    /// Compara o pedido com o estado relido e conta o que aconteceu de verdade.
    fn resultado(&mut self, a: &Acao) {
        match acoes::confirmada(a, &self.estado) {
            Some(true) => self.avisar(Evento::Ok, tela::feito(a), "O Windows confirma o novo estado."),
            Some(false) => self.avisar(Evento::Atencao, "O Windows não aplicou a mudança", "O pedido foi aceito, mas o estado lido continua o mesmo. Pode ser a proteção contra adulteração ou uma política."),
            None => self.avisar(Evento::Ok, tela::feito(a), ""),
        }
    }

    // ------------------------------------------------------------ mudanças

    fn dialogo(&mut self, a: tela::Aviso, p: Pendente) {
        let Some(ui) = self.ui.upgrade() else { return };
        self.pendente = Some(p);
        ui.set_dialogo_titulo(a.titulo.into());
        ui.set_dialogo_texto(a.texto.into());
        ui.set_dialogo_ok(a.confirmar.into());
        ui.set_dialogo_perigo(a.perigo);
        ui.set_dialogo(true);
        ui.invoke_focar();
    }

    fn pedir(&mut self, a: Acao) {
        let livre = if a.e_verificacao() { self.verificacao.is_none() } else { !self.ocupado };
        if !livre && a != Acao::Cancelar {
            return self.avisar(Evento::Atencao, "Espere a ação atual terminar", "");
        }
        if a.barrada_por_adulteracao() && self.estado.av.valor().and_then(|v| v.adulteracao) == Some(true) {
            return self.dialogo(
                tela::Aviso {
                    titulo: "O Windows não deixa".into(),
                    texto: "A Proteção contra Adulteração impede que programas desliguem esta proteção, e este app não tenta contornar. Se quiser mesmo, faça na Segurança do Windows original.".into(),
                    confirmar: "Abrir no original".into(),
                    perigo: false,
                },
                Pendente::Abrir("ameacas-config"),
            );
        }
        match tela::aviso(&a) {
            Some(d) => self.dialogo(d, Pendente::Fazer(a)),
            None => self.fazer(a),
        }
    }

    fn fazer(&mut self, a: Acao) {
        if a.e_verificacao() {
            self.verificacao = Some((a.clone(), Instant::now()));
            self.cancelada = false;
            self.relogio.start(TimerMode::Repeated, Duration::from_secs(1), || {
                com(Nucleo::mostrar);
            });
        } else {
            self.ocupado = true;
        }
        if fluent::em_teste() {
            // No palco a mudança acontece só nos dados de exemplo.
            demo::simular(&mut self.estado, &a);
            let espera = if a.e_verificacao() { 4000 } else { 0 };
            if a == Acao::Cancelar {
                self.cancelada = true;
                self.verificacao = None;
            }
            self.mostrar();
            Timer::single_shot(Duration::from_millis(espera), move || {
                com(|n| {
                    n.soltar(&a);
                    if !(a.e_verificacao() && n.cancelada) {
                        n.resultado(&a);
                    }
                    n.mostrar();
                });
            });
            return;
        }
        self.mostrar();
        std::thread::spawn(move || {
            let r = executar_ou_elevar(&a);
            let politica = a.mexe_na_politica().then(politica_lida);
            na_tela(move |n| {
                if let Some(l) = politica {
                    n.estado.mit_extras = l;
                }
                n.terminou(a, r)
            });
        });
    }

    fn soltar(&mut self, a: &Acao) {
        if a.e_verificacao() {
            self.verificacao = None;
            self.relogio.stop();
        } else {
            self.ocupado = false;
        }
    }

    fn terminou(&mut self, a: Acao, (r, reservado): (Result<(), Falha>, Option<Reservado>)) {
        self.soltar(&a);
        if let Some(x) = reservado {
            self.estado.reservado.trocar(x);
        }
        let mut conferir = None;
        match r {
            Ok(()) if a == Acao::LerAdmin => {
                self.avisar(Evento::Ok, tela::feito(&a), "");
                return self.mostrar();
            }
            Ok(()) => {
                self.cancelada |= a == Acao::Cancelar;
                conferir = Some(a);
            }
            Err(_) if a.e_verificacao() && self.cancelada => self.avisar(Evento::Atencao, "Verificação cancelada", ""),
            Err(f) if f.codigo == 1223 => {
                self.avisar(Evento::Atencao, "Nada mudou", &f.texto);
                return self.mostrar();
            }
            Err(f) => self.avisar(Evento::Erro, "Não deu certo", &f.texto),
        }
        self.mostrar();
        // O Defender leva um instante para refletir a mudança: relê logo depois e só então responde.
        let mut conferir = conferir;
        self.espera.start(TimerMode::SingleShot, Duration::from_millis(900), move || {
            let c = conferir.take();
            com(|n| {
                if c.is_some() {
                    n.conferir = c;
                }
                n.ler();
            });
        });
    }

    fn abrir(&mut self, d: &str) {
        let Some(alvo) = destino(d) else { return };
        if travado() {
            return self.avisar(Evento::Atencao, "Em teste, nada é aberto", alvo);
        }
        let r = match caminho_firewall().filter(|p| d == "firewall-avancado" && p.exists()) {
            Some(p) => std::process::Command::new(p).spawn().map(|_| ()).map_err(|e| e.to_string()),
            None => abrir_no_windows(alvo),
        };
        if let Err(e) = r {
            self.avisar(Evento::Erro, "Não consegui abrir", &e);
        }
    }

    fn comando(&mut self, id: &str, valor: Option<&str>) {
        let aberto = self.ui.upgrade().is_some_and(|u| u.get_dialogo());
        let Some(c) = tela::comando(id, valor).filter(|_| !aberto) else { return };
        match c {
            Comando::Ir(r) => self.ir(&r),
            Comando::Abrir(d) => self.abrir(&d),
            Comando::Pedir(a) => self.pedir(a),
            Comando::Filtro(i) => {
                self.vista.filtro = i;
                self.mostrar();
            }
            Comando::Aba(i) => {
                self.vista.aba = i;
                self.mostrar();
            }
            Comando::FwPara(i) => {
                self.vista.fw_para = i;
                self.mostrar();
            }
            Comando::Campo(t, v) => match acoes::validar_exclusao(t, &v) {
                Ok(()) => {
                    self.vista.erro_campo.clear();
                    self.mostrar();
                    self.pedir(Acao::Exclusao(t, v, true));
                }
                Err(e) => {
                    self.vista.erro_campo = format!("{}:{e}", if t == dados::TipoExclusao::Extensao { "extensao" } else { "processo" });
                    self.mostrar();
                }
            },
            Comando::CampoExe(v) if acoes::exe_valido(&v) => self.ir(&format!("navegador/exe/{v}")),
            Comando::CampoExe(_) => {
                self.vista.erro_campo = "exe:Use só o nome, como programa.exe".into();
                self.mostrar();
            }
            Comando::Escolher(e) => {
                let w = self.ui.clone();
                // Fora do empréstimo do núcleo: o seletor roda um laço de mensagens próprio.
                Timer::single_shot(Duration::ZERO, move || {
                    let Some(ui) = w.upgrade() else { return };
                    if let Some(p) = seletor(&ui, e) {
                        com(|n| n.escolhido(e, p));
                    }
                });
            }
        }
    }

    fn escolhido(&mut self, e: Escolha, p: String) {
        let a = match e {
            Escolha::PastaVerificar => Acao::VerificarPasta(p),
            Escolha::PastaExcluida => Acao::Exclusao(dados::TipoExclusao::Pasta, p, true),
            Escolha::PastaProtegida => Acao::PastaProtegida(p, true),
            Escolha::AppPermitido => Acao::AppPermitido(p, true),
            Escolha::PoliticaAbrir => Acao::MitImportar(p),
            Escolha::PoliticaSalvar => return self.exportar(p),
            Escolha::AppFirewall => Acao::FwPermitirApp(p, self.vista.fw_para != 1, self.vista.fw_para != 0),
        };
        // Mesma validação da cópia elevada, já aqui.
        match Acao::ler(&a.args()) {
            Some(a) => self.pedir(a),
            None => self.avisar(Evento::Erro, "Este caminho não serve", "Escolha uma pasta, programa ou arquivo .xml com caminho completo."),
        }
    }

    fn exportar(&mut self, p: String) {
        if travado() {
            return self.avisar(Evento::Atencao, "Em teste, nada é gravado", "");
        }
        std::thread::spawn(move || {
            let r = mitiga::exportar(&p);
            na_tela(move |n| match r {
                Ok(()) => n.avisar(Evento::Ok, "Configuração exportada", &p),
                Err(e) => n.avisar(Evento::Erro, "Não consegui exportar", &e.texto),
            });
        });
    }
}

/// As proteções extras, relidas do Windows. Demora um pouco: nunca na thread da interface.
fn politica_lida() -> dados::Lido<mitiga::Programas> {
    mitiga::ler().map_or_else(|f| dados::Lido::Erro(f.texto), dados::Lido::Valor)
}

fn seletor(ui: &App, e: Escolha) -> Option<String> {
    let app = matches!(e, Escolha::AppPermitido | Escolha::AppFirewall);
    if travado() {
        if matches!(e, Escolha::PoliticaAbrir | Escolha::PoliticaSalvar) {
            return Some(r"C:\Exemplo\política.xml".into());
        }
        return Some(if app { r"C:\Exemplo\novo.exe" } else { r"C:\Exemplo\Pasta nova" }.into());
    }
    let d = rfd::FileDialog::new().set_parent(&ui.window().window_handle());
    let xml = |d: rfd::FileDialog| d.add_filter("Política do Windows", &["xml"]);
    let p = if e == Escolha::PoliticaAbrir {
        xml(d.set_title("Importar configuração")).pick_file()
    } else if e == Escolha::PoliticaSalvar {
        xml(d.set_title("Exportar configuração").set_file_name("protecao-contra-exploracao.xml")).save_file()
    } else if app { d.set_title("Escolher um app").add_filter("Programas", &["exe"]).pick_file() } else { d.set_title("Escolher uma pasta").pick_folder() };
    p.map(|p| p.to_string_lossy().into_owned())
}

fn sou_admin() -> bool {
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

/// Faz a ação aqui mesmo se der; se o Windows negar (ou ela sempre exigir), pede administrador.
fn executar_ou_elevar(a: &Acao) -> (Result<(), Falha>, Option<Reservado>) {
    if !a.exige_admin() || sou_admin() {
        let _com = wmi::Com::novo();
        match acoes::executar(a) {
            Err(f) if negado(f.codigo) && !sou_admin() => {}
            r => return (r, sou_admin().then(leitura::reservado)),
        }
    }
    match elevado::pedir(a) {
        Ok(r) => (r.erro.map_or(Ok(()), |(codigo, texto)| Err(Falha { codigo, texto })), r.reservado),
        Err(f) => (Err(f), None),
    }
}

fn caminho_firewall() -> Option<std::path::PathBuf> {
    Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Programs\AppsLimpos\firewall.exe"))
}

fn abrir_no_windows(alvo: &'static str) -> Result<(), String> {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR, w};
    let r = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(alvo), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    // ShellExecute devolve mais de 32 quando dá certo.
    if r.0 as usize > 32 { Ok(()) } else { Err(windows::core::Error::from_win32().message()) }
}

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == elevado::ARG) {
        std::process::exit(elevado::filho(&args[1..]));
    }
    if !fluent::single_instance("seguranca", |_| {
        com(|n| n.ui.upgrade().inspect(|ui| fluent::bring_to_front(ui.window())));
    }) {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let (linhas, cartoes) = (Rc::new(VecModel::default()), Rc::new(VecModel::default()));
    ui.set_linhas(linhas.clone().into());
    ui.set_cartoes(cartoes.clone().into());
    ui.set_teste(fluent::em_teste());
    let estado = match (fluent::em_teste(), std::env::var("SEG_DEMO").as_deref()) {
        (true, Ok("sem-admin")) => demo::sem_admin(),
        (true, _) => demo::estado(),
        _ => Estado::default(),
    };
    let rota = std::env::var("SEG_ROTA").ok().filter(|_| fluent::em_teste()).unwrap_or_else(|| "inicio".into());
    let vista = Vista { rota, irmao_firewall: caminho_firewall().is_some_and(|p| p.exists()), ..Default::default() };
    NUCLEO.with(|n| {
        *n.borrow_mut() = Some(Nucleo {
            ui: ui.as_weak(),
            estado,
            vista,
            faltam: 0,
            reler: false,
            ocupado: false,
            pendente: None,
            conferir: None,
            verificacao: None,
            cancelada: false,
            linhas,
            cartoes,
            visto: Default::default(),
            toast: Timer::default(),
            relogio: Timer::default(),
            espera: Timer::default(),
        })
    });
    ui.on_navegar(|r| {
        com(|n| n.ir(&r));
    });
    ui.on_clicou(|id| {
        com(|n| n.comando(&id, None));
    });
    ui.on_mudou(|id, v| {
        com(|n| n.comando(&id, Some(&v)));
    });
    ui.on_buscou(|t| {
        com(|n| {
            n.vista.busca = t.to_string();
            n.mostrar();
        });
    });
    ui.on_reler(|| {
        com(Nucleo::ler);
    });
    let w = ui.as_weak();
    ui.on_cancelado(move || {
        com(|n| n.pendente = None);
        if let Some(ui) = w.upgrade() {
            ui.set_dialogo(false);
        }
    });
    let w = ui.as_weak();
    ui.on_confirmado(move || {
        if let Some(ui) = w.upgrade() {
            ui.set_dialogo(false);
        }
        com(|n| match n.pendente.take() {
            Some(Pendente::Fazer(a)) => n.fazer(a),
            Some(Pendente::Abrir(d)) => n.abrir(d),
            None => {}
        });
    });
    com(Nucleo::ler);
    com(Nucleo::mostrar);
    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    NUCLEO.with(|n| n.borrow_mut().take());
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn icones_iguais_aos_do_phosphor() {
        let ph = include_str!("../../../fluent/ui/phosphor.slint");
        for (n, c) in ICONES {
            let esperado = format!("string> {n}: \"\\u{{{:x}}}\"", c.chars().next().unwrap() as u32);
            assert!(ph.contains(&esperado), "{n}");
        }
        // toda linha com ícone usa um nome da tabela
        for rota in ["inicio", "virus", "virus/verificar", "virus/exclusoes", "conta", "firewall", "navegador", "dispositivo", "saude", "familia", "historico", "config"] {
            let p = tela::montar(&Vista { rota: rota.into(), ..Default::default() }, &demo::estado());
            for l in p.linhas.iter().chain(&p.cartoes).filter(|l| !l.icone.is_empty()) {
                assert!(!icone(l.icone).is_empty(), "{}", l.icone);
            }
        }
    }

    #[test]
    fn so_abre_o_que_esta_na_lista() {
        assert!(destino("cmd").is_none() && destino("https://x").is_none());
    }
}
