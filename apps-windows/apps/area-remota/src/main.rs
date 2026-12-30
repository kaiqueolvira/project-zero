#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Conexão de Área de Trabalho Remota no visual Maktub, sobre o componente do próprio Windows.

mod args;
mod componente;
mod dados;
mod plano;
mod rdp;
mod sessao;

use dados::Recentes;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use rdp::Arquivo;
use sessao::Aviso;
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::Win32::Foundation::HWND;

slint::include_modules!();

/// Teste automático ou app no palco: nada conecta, nada é apagado.
pub fn travado() -> bool {
    cfg!(test) || fluent::em_teste()
}

enum Pergunta {
    Conectar,
    EsquecerCredencial(String),
}

struct Nucleo {
    ui: slint::Weak<App>,
    /// O arquivo como foi lido: o que a tela não conhece volta para o disco igual.
    base: Arquivo,
    caminho: Option<PathBuf>,
    recentes: Recentes,
    pergunta: Option<Pergunta>,
    aviso: Timer,
    espera: Timer,
}

thread_local! {
    static N: RefCell<Option<Nucleo>> = const { RefCell::new(None) };
}

fn com(f: impl FnOnce(&mut Nucleo, &App)) {
    N.with_borrow_mut(|n| {
        if let Some(n) = n
            && let Some(ui) = n.ui.upgrade()
        {
            f(n, &ui);
        }
    });
}

fn lista<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn alca(ui: &App) -> HWND {
    match ui.window().window_handle().window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as *mut _),
        _ => HWND::default(),
    }
}

impl Nucleo {
    fn avisar(&mut self, ui: &App, titulo: &str, texto: &str, erro: bool) {
        fluent::tema::evento(if erro { fluent::tema::Evento::Erro } else { fluent::tema::Evento::Ok });
        ui.set_aviso_erro(erro);
        ui.set_aviso_titulo(titulo.into());
        ui.set_aviso_texto(texto.into());
        ui.set_aviso_visivel(true);
        let w = ui.as_weak();
        self.aviso.start(slint::TimerMode::SingleShot, Duration::from_secs(8), move || {
            if let Some(ui) = w.upgrade() {
                ui.set_aviso_visivel(false);
            }
        });
    }

    fn mostrar(&mut self, ui: &App) {
        let (marcadas, todas, _) = rdp::unidades(&self.base);
        let mut letras = dados::letras();
        // Unidade do arquivo que não existe agora continua escolhida.
        letras.extend(marcadas.iter().filter(|c| !letras.contains(c)).copied().collect::<Vec<_>>());
        ui.set_unidades(lista(letras.iter().map(|c| Unidade { nome: format!("{c}:").into(), marcada: todas || marcadas.contains(c) }).collect()));
        ui.set_o(rdp::de_arquivo(&self.base));
        ui.set_arquivo(self.caminho.as_ref().and_then(|c| c.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default().into());
        let mut nota = Vec::new();
        if self.base.tem_senha() {
            nota.push("Este arquivo traz uma senha gravada, que não é usada: o Windows vai pedir a sua.");
        }
        if self.base.assinado() {
            nota.push("Este arquivo é assinado. A assinatura não foi conferida e sai se você salvar mudanças.");
        }
        ui.set_nota(nota.join(" ").into());
        ui.set_erro("".into());
        self.ver_credencial(ui);
    }

    fn mostrar_recentes(&self, ui: &App) {
        ui.set_recentes(lista(self.recentes.0.iter().map(|r| Recente { endereco: r.endereco.as_str().into(), usuario: r.usuario.as_str().into() }).collect()));
    }

    fn ver_credencial(&self, ui: &App) {
        let c = rdp::separar(&ui.get_o().endereco).ok().and_then(|(n, _)| dados::credencial(&n));
        ui.set_tem_credencial(c.is_some());
        ui.set_credencial(c.unwrap_or_default().into());
    }

    fn letras(ui: &App) -> Vec<char> {
        ui.get_unidades().iter().filter(|u| u.marcada).filter_map(|u| u.nome.chars().next()).collect()
    }

    fn montar(&self, ui: &App) -> Arquivo {
        let letras = Self::letras(ui);
        rdp::para_arquivo(&ui.get_o(), &letras, letras.len() == ui.get_unidades().row_count(), &self.base)
    }

    fn pedido(&self, ui: &App) -> Result<plano::Pedido, String> {
        let titulo = self.caminho.as_ref().and_then(|c| c.file_stem()).map(|n| n.to_string_lossy().to_string());
        let o = ui.get_o();
        let titulo = titulo.unwrap_or_else(|| o.endereco.trim().to_string());
        let mut p = plano::pedir(o, Self::letras(ui), titulo, self.base.texto("loadbalanceinfo").unwrap_or_default().into())?;
        p.publico = ui.get_publico();
        p.restrito = ui.get_modo_especial() == 1;
        p.guarda = ui.get_modo_especial() == 2;
        Ok(p)
    }

    fn perguntar(&mut self, ui: &App, p: Pergunta, titulo: &str, texto: &str, botao: &str, perigo: bool) {
        self.pergunta = Some(p);
        ui.set_pergunta_titulo(titulo.into());
        ui.set_pergunta_texto(texto.into());
        ui.set_pergunta_botao(botao.into());
        ui.set_pergunta_perigo(perigo);
        ui.set_pergunta(true);
    }

    /// Antes de conectar, mostra para onde vai e o que fica à disposição do outro lado.
    fn conferir(&mut self, ui: &App) {
        match self.pedido(ui) {
            Err(e) => {
                fluent::tema::evento(fluent::tema::Evento::Erro);
                ui.set_pagina(if e.starts_with("Gateway") { 4 } else if e.starts_with("Monitores") { 1 } else { 0 });
                if ui.get_pagina() == 0 {
                    ui.set_erro(e.into());
                } else {
                    self.avisar(ui, "Falta conferir", &e, true);
                }
            }
            Ok(p) => {
                ui.set_erro("".into());
                let c = rdp::compartilha(&p.op, &p.letras);
                let mut t = format!("O outro computador vai poder usar: {}.", c.join(", "));
                if self.caminho.is_some() {
                    t += " Só continue se você confia em quem mandou este arquivo.";
                }
                self.perguntar(ui, Pergunta::Conectar, &format!("Conectar a {}?", p.op.endereco.trim()), &t, "Conectar", false);
            }
        }
    }

    fn salvar(&mut self, ui: &App, c: Option<PathBuf>) {
        let a = self.montar(ui);
        let r = match &c {
            Some(c) => dados::gravar(c, &a.gravar()),
            None => dados::gravar_padrao(&a),
        };
        match r {
            Ok(()) => {
                self.base = a;
                let texto = c.as_ref().map_or("Vira o ponto de partida do app".into(), |c| c.display().to_string());
                self.caminho = c;
                let unidades = ui.get_unidades();
                self.mostrar(ui);
                ui.set_unidades(unidades);
                self.avisar(ui, "Conexão salva", &texto, false);
            }
            Err(e) => self.avisar(ui, "A conexão não foi salva", &e, true),
        }
    }

    fn abrir(&mut self, ui: &App, c: &Path) -> bool {
        match std::fs::read(c).map_err(|e| e.to_string()).and_then(|b| Arquivo::ler(&b)) {
            Ok(a) => {
                (self.base, self.caminho) = (a, Some(c.to_path_buf()));
                self.mostrar(ui);
                true
            }
            Err(e) => {
                self.avisar(ui, "O arquivo não abriu", &e, true);
                false
            }
        }
    }

    fn argumentos(&mut self, ui: &App, v: &[String]) {
        let a = args::ler(v);
        let abriu = a.arquivo.as_ref().is_some_and(|c| self.abrir(ui, Path::new(c)));
        let mut o = ui.get_o();
        if let Some(c) = &a.computador {
            o.endereco = c.as_str().into();
        }
        if let Some(g) = &a.gateway {
            (o.gateway, o.gateway_modo) = (g.as_str().into(), 1);
        }
        o.admin |= a.admin;
        o.pedir |= a.pedir;
        if a.cheia {
            o.tela_cheia = true;
        }
        if a.monitores {
            (o.tela_cheia, o.monitores_todos) = (true, true);
        }
        if a.largura.is_some() || a.altura.is_some() {
            let (l, h) = rdp::tamanho(&o);
            o.tela_cheia = a.cheia;
            o.tamanho = rdp::TAMANHOS.len() as i32;
            (o.largura, o.altura) = (a.largura.unwrap_or(l).to_string().into(), a.altura.unwrap_or(h).to_string().into());
        }
        ui.set_o(o);
        ui.set_publico(a.publico);
        if a.restrito || a.guarda {
            ui.set_modo_especial(if a.guarda { 2 } else { 1 });
        }
        self.ver_credencial(ui);
        if !a.recusadas.is_empty() {
            self.avisar(ui, "Opção não disponível aqui", &a.recusadas.join(" "), true);
        } else if !a.editar && (abriu || a.computador.is_some()) {
            // Como no Windows, abrir uma conexão já pergunta se é para conectar.
            self.conferir(ui);
        }
    }
}

/// Conecta fora do empréstimo do núcleo: o componente chama de volta e roda mensagens.
fn conectar() {
    let mut pronto = None;
    com(|n, ui| match n.pedido(ui) {
        Ok(p) => {
            let (e, u) = (p.op.endereco.trim().to_string(), p.op.usuario.trim().to_string());
            pronto = Some((p, alca(ui), e, u));
        }
        Err(e) => n.avisar(ui, "Não conectou", &e, true),
    });
    let Some((p, dono, endereco, usuario)) = pronto else { return };
    let publico = p.publico;
    let r = sessao::abrir(p, dono);
    com(|n, ui| {
        ui.set_sessoes(sessao::quantas() as i32);
        match r {
            Ok(fora) => {
                if !publico {
                    n.recentes.usar(&endereco, &usuario);
                    n.mostrar_recentes(ui);
                    if let Err(e) = n.recentes.gravar() {
                        n.avisar(ui, "Recentes não gravados", &e, true);
                    }
                }
                if !fora.is_empty() {
                    n.avisar(ui, "Este Windows ignorou algumas opções", &fora.join(", "), true);
                }
            }
            Err(e) => n.avisar(ui, "Não conectou", &e, true),
        }
    });
}

/// Janela de arquivo do Windows, fora do empréstimo do núcleo.
fn escolher(f: impl FnOnce(rfd::FileDialog) -> Option<PathBuf> + 'static, depois: impl FnOnce(&mut Nucleo, &App, PathBuf) + 'static) {
    Timer::single_shot(Duration::from_millis(1), move || {
        if travado() {
            return com(|n, ui| n.avisar(ui, "Teste", "A janela de arquivos fica fechada nos testes.", true));
        }
        let Some(ui) = N.with_borrow(|n| n.as_ref().and_then(|n| n.ui.upgrade())) else { return };
        let d = rfd::FileDialog::new().add_filter("Conexão remota", &["rdp"]).set_parent(&ui.window().window_handle());
        if let Some(c) = f(d) {
            com(|n, ui| depois(n, ui, c));
        }
    });
}

fn salvar_como() {
    com(|n, ui| {
        let nome = n.caminho.as_ref().and_then(|c| c.file_name()).map(|x| x.to_string_lossy().to_string());
        let nome = nome.unwrap_or_else(|| {
            let e = ui.get_o().endereco.replace(|c: char| !c.is_alphanumeric() && !"-._".contains(c), "-");
            format!("{}.rdp", if e.is_empty() { "conexao".into() } else { e })
        });
        escolher(move |d| d.set_file_name(nome).save_file(), |n, ui, c| n.salvar(ui, Some(c)));
    });
}

fn ligar(ui: &App) {
    ui.on_conectar(|| com(|n, ui| n.conferir(ui)));
    ui.on_respondido(|sim| {
        let mut p = None;
        com(|n, _| p = n.pergunta.take().filter(|_| sim));
        match p {
            // Deixa o diálogo sair da tela antes.
            Some(Pergunta::Conectar) => Timer::single_shot(Duration::from_millis(10), conectar),
            Some(Pergunta::EsquecerCredencial(c)) => com(|n, ui| {
                match dados::esquecer_credencial(&c) {
                    Ok(()) => n.avisar(ui, "Credencial apagada", &c, false),
                    Err(e) => n.avisar(ui, "A credencial ficou", &e, true),
                }
                n.ver_credencial(ui);
            }),
            None => {}
        }
    });
    ui.on_editou(|| {
        com(|n, ui| {
            ui.set_erro("".into());
            n.espera.start(slint::TimerMode::SingleShot, Duration::from_millis(400), || com(|n, ui| n.ver_credencial(ui)));
        })
    });
    ui.on_usar_recente(|i| {
        com(|n, ui| {
            if let Some(r) = n.recentes.0.get(i as usize) {
                let mut o = ui.get_o();
                (o.endereco, o.usuario) = (r.endereco.as_str().into(), r.usuario.as_str().into());
                ui.set_o(o);
                n.ver_credencial(ui);
                n.conferir(ui);
            }
        })
    });
    ui.on_esquecer_recente(|i| {
        com(|n, ui| {
            if (i as usize) < n.recentes.0.len() {
                n.recentes.0.remove(i as usize);
                n.mostrar_recentes(ui);
                if let Err(e) = n.recentes.gravar() {
                    n.avisar(ui, "Recentes não gravados", &e, true);
                }
            }
        })
    });
    ui.on_esquecer_credencial(|| {
        com(|n, ui| {
            if let Ok((c, _)) = rdp::separar(&ui.get_o().endereco) {
                n.perguntar(ui, Pergunta::EsquecerCredencial(c.clone()), "Esquecer a credencial?", &format!("O Windows vai pedir a senha de {c} de novo na próxima conexão."), "Esquecer", true);
            }
        })
    });
    ui.on_abrir(|| {
        escolher(rfd::FileDialog::pick_file, |n, ui, c| {
            n.abrir(ui, &c);
        })
    });
    ui.on_salvar(|| com(|n, ui| n.salvar(ui, n.caminho.clone())));
    ui.on_salvar_como(salvar_como);
    ui.on_nova(|| {
        com(|n, ui| {
            (n.base, n.caminho) = (dados::ler_padrao(), None);
            n.mostrar(ui);
            ui.set_pagina(0);
        })
    });
    ui.on_velocidade(|i| {
        com(|_, ui| {
            let mut o = ui.get_o();
            [o.papel, o.suavizar, o.composicao, o.arrastar, o.animacoes, o.temas] = rdp::velocidade(i);
            ui.set_o(o);
        })
    });
}

fn chegou(a: Aviso) {
    // Chega de dentro de mensagens da sessão: espera a vez para mexer na tela.
    let _ = slint::invoke_from_event_loop(move || {
        com(|n, ui| {
            ui.set_sessoes(sessao::quantas() as i32);
            match a {
                Aviso::Conectando => ui.set_estado("conectando".into()),
                Aviso::Conectado => ui.set_estado("conectado".into()),
                Aviso::Rede { qualidade, atraso } => ui.set_estado(format!("rede {}, {atraso} ms", ["sem medida", "fraca", "regular", "boa", "ótima"][qualidade.clamp(0, 4) as usize]).into()),
                Aviso::Fim { nome, motivo } => {
                    ui.set_estado("pronto".into());
                    n.ver_credencial(ui);
                    if !motivo.is_empty() {
                        n.avisar(ui, &format!("{nome}: a conexão terminou"), &motivo, true);
                    }
                }
            }
        })
    });
}

fn main() -> Result<(), slint::PlatformError> {
    let v: Vec<String> = std::env::args().skip(1).collect();
    let primeira = fluent::single_instance("area-remota", |v| {
        com(|n, ui| {
            fluent::bring_to_front(ui.window());
            n.argumentos(ui, &v);
        })
    });
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    ui.set_teste(fluent::em_teste());
    ui.set_estado("pronto".into());
    ui.set_tamanhos(lista(rdp::TAMANHOS.iter().map(|(l, a)| SharedString::from(format!("{l} por {a}"))).chain(["Personalizado".into()]).collect()));
    N.set(Some(Nucleo {
        ui: ui.as_weak(),
        base: dados::ler_padrao(),
        caminho: None,
        recentes: Recentes::ler(),
        pergunta: None,
        aviso: Timer::default(),
        espera: Timer::default(),
    }));
    ligar(&ui);
    sessao::ouvir(chegou);
    com(|n, ui| {
        if fluent::em_teste() && n.recentes.0.is_empty() {
            for (e, u) in [("192.168.0.40", ""), ("servidor.exemplo:3390", "EXEMPLO\\ana"), ("escritorio", "ana")] {
                n.recentes.usar(e, u);
            }
        }
        n.mostrar(ui);
        n.mostrar_recentes(ui);
        n.argumentos(ui, &v);
    });
    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    sessao::encerrar();
    r
}
