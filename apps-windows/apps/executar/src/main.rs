#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Executar (Win+R) no visual Maktub.

mod comando;
mod historico;
mod janela;
mod residente;
mod sistema;
mod sugestoes;

use comando::{interpretar, nao_encontrado};
use historico::Dados;
use sistema::{Falha, Pc};
use slint::platform::Key;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use sugestoes::{Fontes, Sugestao, Tipo};

slint::include_modules!();

const BASE: f32 = 228.0;
const OPCOES: f32 = 560.0;

struct Estado {
    dados: Dados,
    lista: Vec<Sugestao>,
    /// O que a pessoa escreveu antes de andar pela lista com as setas.
    digitado: String,
    comandos: Arc<Mutex<Vec<String>>>,
    /// Procurar no PATH a cada letra atrasaria a digitação: espera uma pausa.
    prever: slint::Timer,
}

type E = Rc<RefCell<Estado>>;

thread_local! {
    static TELA: RefCell<Option<(slint::Weak<App>, E)>> = const { RefCell::new(None) };
}

fn gravar(ui: &App, st: &Estado) {
    ui.set_quantos(st.dados.historico.len() as i32);
    if let Err(e) = historico::gravar(&historico::arquivo(), &st.dados) {
        avisar(ui, "err", &format!("Não consegui gravar o histórico: {e}"));
    }
}

fn avisar(ui: &App, tipo: &str, texto: &str) {
    ui.set_aviso_tipo(tipo.into());
    ui.set_aviso(texto.into());
}

/// Altura da lista para `n` linhas (de 1 a 5; o resto rola).
fn altura_da_lista(n: usize) -> f32 {
    n.clamp(1, 5) as f32 * 42.0 + 10.0
}

/// Mostra na barra de status o que vai abrir.
fn prever(ui: &App) {
    let achado = interpretar(&ui.get_texto(), &Pc).map(|c| sistema::localizar(&c));
    ui.set_achou(!matches!(achado, Some(None)));
    ui.set_onde(achado.flatten().unwrap_or_default().into());
}

fn escrever(ui: &App, texto: &str) {
    ui.set_texto(texto.into());
    ui.invoke_cursor(texto.len() as i32);
    prever(ui);
}

fn mostrar_lista(ui: &App, st: &mut Estado, itens: Vec<Sugestao>) {
    let linhas: Vec<Linha> = itens
        .iter()
        .map(|s| Linha {
            texto: s.texto.as_str().into(),
            tipo: match s.tipo {
                Tipo::Historico => 0,
                Tipo::Pasta => 1,
                Tipo::Arquivo => 2,
                Tipo::Comando => 3,
                Tipo::Endereco => 4,
                Tipo::Variavel => 5,
            },
        })
        .collect();
    let abre = !itens.is_empty();
    // Aberta, a lista só cresce: a janela não fica pulando a cada letra.
    let antes = if ui.get_lista() { ui.get_altura_lista() } else { 0.0 };
    let lista = if abre { altura_da_lista(itens.len()).max(antes) } else { 0.0 };
    st.lista = itens;
    st.digitado = ui.get_texto().into();
    ui.set_atual(-1);
    ui.set_linhas(ModelRc::new(VecModel::from(linhas)));
    if lista != antes {
        // 10 é o vão entre a lista e o campo.
        let alt = if abre { BASE + lista + 10.0 } else { BASE };
        if abre && antes == 0.0 {
            ui.set_lista_em_cima(!janela::cabe_embaixo(ui.window(), BASE + altura_da_lista(5) + 10.0));
        }
        if abre {
            ui.set_altura_lista(lista);
        }
        ui.set_lista(abre);
        janela::altura(ui.window(), alt, ui.get_lista_em_cima());
    }
}

fn todo_historico(st: &Estado) -> Vec<Sugestao> {
    st.dados.historico.iter().map(|h| Sugestao { texto: h.clone(), tipo: Tipo::Historico }).collect()
}

fn atualizar_sugestoes(ui: &App, st: &mut Estado) {
    let texto = ui.get_texto();
    let mut variaveis: Vec<String> = std::env::vars().map(|(k, _)| k).collect();
    variaveis.sort();
    let itens = {
        let cmds = st.comandos.lock().unwrap_or_else(|e| e.into_inner());
        sugestoes::sugerir(
            &texto,
            &Fontes {
                historico: &st.dados.historico,
                comandos: &cmds,
                var: &|n| std::env::var(n).ok(),
                variaveis: &variaveis,
                listar: &sistema::listar,
            },
        )
    };
    mostrar_lista(ui, st, itens);
}

fn andar(ui: &App, st: &Estado, passo: i32) {
    let n = st.lista.len() as i32;
    // -1 é o texto que a pessoa escreveu.
    let i = (ui.get_atual() + 1 + passo).rem_euclid(n + 1) - 1;
    ui.set_atual(i);
    let t = if i < 0 { &st.digitado } else { &st.lista[i as usize].texto };
    escrever(ui, t);
}

fn completar(ui: &App, st: &mut Estado) {
    let i = ui.get_atual().max(0) as usize;
    if let Some(s) = st.lista.get(i).cloned() {
        escrever(ui, &s.texto);
        // Numa pasta, já mostra o que tem dentro.
        if s.tipo == Tipo::Pasta { atualizar_sugestoes(ui, st) } else { mostrar_lista(ui, st, Vec::new()) }
    }
}

fn fechar(ui: &App, st: &mut Estado) {
    mostrar_lista(ui, st, Vec::new());
    let _ = ui.hide();
    if !st.dados.win_r {
        let _ = slint::quit_event_loop();
    }
}

fn executar(ui: &App, st: &E, admin: bool) {
    if ui.get_ocupado() {
        return;
    }
    let linha: String = ui.get_texto().trim().into();
    let Some(cmd) = interpretar(&linha, &Pc) else { return };
    mostrar_lista(ui, &mut st.borrow_mut(), Vec::new());
    ui.set_ocupado(true);
    let dono = janela::hwnd(ui.window()).map_or(0, |h| h.0 as usize);
    let w = ui.as_weak();
    // Fora da tela: um caminho de rede ou a pergunta de administrador podem demorar.
    std::thread::spawn(move || {
        let r = sistema::executar(&cmd, admin, dono);
        // Só aparece na barra em teste.
        let resumo = if admin { format!("{} como administrador", cmd.arquivo) } else { cmd.arquivo.clone() };
        let _ = w.upgrade_in_event_loop(move |ui| {
            ui.set_ocupado(false);
            TELA.with_borrow(|t| {
                let Some((_, st)) = t else { return };
                terminou(&ui, st, &linha, &cmd.arquivo, &resumo, r);
            });
        });
    });
}

fn terminou(ui: &App, st: &E, linha: &str, nome: &str, resumo: &str, r: Result<(), Falha>) {
    let erro = match r {
        Ok(()) => {
            fluent::tema::evento(fluent::tema::Evento::Ok);
            let mut st = st.borrow_mut();
            st.dados.usar(linha);
            gravar(ui, &st);
            // Em teste a janela fica, para dar para ver o resultado.
            if fluent::em_teste() { ui.set_onde(format!("teste: abriria {resumo}").into()) } else { fechar(ui, &mut st) }
            return;
        }
        Err(Falha::Cancelado) => {
            ui.invoke_focar();
            return;
        }
        Err(Falha::NaoEncontrado) => nao_encontrado(nome),
        Err(Falha::Outra(m)) => m,
    };
    fluent::tema::evento(fluent::tema::Evento::Erro);
    ui.set_erro_titulo(nome.into());
    janela::altura(ui.window(), BASE + 40.0, true);
    ui.set_erro(erro.into());
}

fn fechar_erro(ui: &App) {
    ui.set_erro(SharedString::new());
    janela::altura(ui.window(), BASE, true);
    ui.invoke_selecionar_tudo();
}

fn preparar(ui: &App, st: &mut Estado) {
    sistema::renovar_ambiente();
    ui.set_pagina(0);
    ui.set_erro(SharedString::new());
    ui.set_aviso(SharedString::new());
    mostrar_lista(ui, st, Vec::new());
    ui.set_texto(st.dados.historico.first().map(String::as_str).unwrap_or_default().into());
    prever(ui);
    let c = st.comandos.clone();
    std::thread::spawn(move || {
        let v = sistema::comandos();
        *c.lock().unwrap_or_else(|e| e.into_inner()) = v;
    });
}

/// Mostra a janela (de novo) no canto, com o último comando selecionado.
fn abrir(ui: &App, st: &E) {
    if ui.window().is_visible() {
        janela::para_frente(ui.window());
        ui.invoke_selecionar_tudo();
        return;
    }
    preparar(ui, &mut st.borrow_mut());
    ui.window().set_position(janela::canto_previsto(BASE));
    if ui.show().is_err() {
        return;
    }
    fluent::when_native(ui, |ui| {
        fluent::style_window(ui.window(), fluent::Backdrop::Mica);
        janela::altura(ui.window(), BASE, true);
        janela::no_canto(ui.window());
        janela::para_frente(ui.window());
        ui.invoke_selecionar_tudo();
    });
}

fn abrir_da_tela() {
    let alvo = TELA.with_borrow(|t| t.as_ref().and_then(|(w, st)| Some((w.upgrade()?, st.clone()))));
    if let Some((ui, st)) = alvo {
        abrir(&ui, &st);
    }
}

/// Chamado pela linha do gancho: só avisa a tela.
fn win_r_apertado() {
    let _ = slint::invoke_from_event_loop(abrir_da_tela);
}

fn tecla(ui: &App, st: &E, t: &str, ctrl: bool, shift: bool, alt: bool) -> bool {
    let e = |k: Key| t == SharedString::from(k).as_str();
    if !ui.get_erro().is_empty() {
        if e(Key::Return) || e(Key::Escape) || t == " " {
            fechar_erro(ui);
        }
        return true;
    }
    if e(Key::Return) {
        executar(ui, st, ctrl && shift);
        return true;
    }
    let mut st = st.borrow_mut();
    if e(Key::Escape) {
        if ui.get_lista() { mostrar_lista(ui, &mut st, Vec::new()) } else { fechar(ui, &mut st) }
        return true;
    }
    if e(Key::F4) || (alt && (e(Key::DownArrow) || e(Key::UpArrow))) {
        alternar_lista(ui, &mut st);
        return true;
    }
    if e(Key::DownArrow) || e(Key::UpArrow) {
        if !ui.get_lista() {
            let todos = todo_historico(&st);
            mostrar_lista(ui, &mut st, todos);
        }
        if !st.lista.is_empty() {
            andar(ui, &st, if e(Key::DownArrow) { 1 } else { -1 });
        }
        return true;
    }
    if e(Key::Tab) && !shift && ui.get_lista() {
        completar(ui, &mut st);
        return true;
    }
    if e(Key::Delete) && shift && ui.get_lista() && ui.get_atual() >= 0 {
        apagar(ui, &mut st, ui.get_atual() as usize);
        return true;
    }
    false
}

fn alternar_lista(ui: &App, st: &mut Estado) {
    let itens = if ui.get_lista() { Vec::new() } else { todo_historico(st) };
    mostrar_lista(ui, st, itens);
}

fn apagar(ui: &App, st: &mut Estado, i: usize) {
    let Some(s) = st.lista.get(i).filter(|s| s.tipo == Tipo::Historico).cloned() else { return };
    st.dados.apagar(&s.texto);
    gravar(ui, st);
    let mut resto = std::mem::take(&mut st.lista);
    resto.remove(i);
    mostrar_lista(ui, st, resto);
}

fn procurar(ui: &App, st: &E) {
    let dono = ui.window().window_handle();
    let d = rfd::AsyncFileDialog::new()
        .set_title("Procurar")
        .set_parent(&dono)
        .add_filter("Programas", &["exe", "pif", "com", "bat", "cmd"])
        .add_filter("Todos os arquivos", &["*"])
        .pick_file();
    let (w, st) = (ui.as_weak(), st.clone());
    let _ = slint::spawn_local(async move {
        let f = d.await;
        let (Some(ui), Some(f)) = (w.upgrade(), f) else { return };
        mostrar_lista(&ui, &mut st.borrow_mut(), Vec::new());
        escrever(&ui, &comando::com_aspas(&f.path().to_string_lossy()));
        ui.invoke_focar();
    });
}

fn mudar_win_r(ui: &App, st: &mut Estado, ligar: bool) {
    let r = sistema::definir_autoinicio(ligar).and_then(|_| if ligar { residente::ligar(win_r_apertado) } else { Ok(()) });
    match r {
        Ok(()) => {
            st.dados.win_r = ligar;
            if !ligar {
                residente::desligar();
            }
            gravar(ui, st);
            fluent::tema::evento(fluent::tema::Evento::Ok);
            let t = match (ligar, fluent::em_teste()) {
                (true, true) => "Modo de teste: nada foi instalado",
                (true, false) => "Pronto: o Win+R agora abre este Executar",
                (false, _) => "O Win+R voltou a ser o do Windows",
            };
            avisar(ui, "ok", t);
        }
        Err(e) => {
            if ligar {
                let _ = sistema::definir_autoinicio(false);
            }
            ui.set_win_r(!ligar);
            fluent::tema::evento(fluent::tema::Evento::Erro);
            avisar(ui, "err", &format!("Não deu para mudar o Win+R: {e}"));
        }
    }
}

fn ctrl_shift() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_SHIFT};
    unsafe { GetKeyState(VK_CONTROL.0 as i32) < 0 && GetKeyState(VK_SHIFT.0 as i32) < 0 }
}

fn ligar_tela(ui: &App, st: &E) {
    /// `|ui, st| ...` com a tela e o estado já resolvidos.
    macro_rules! liga {
        ($on:ident, |$u:ident, $s:ident $(, $a:ident)*| $corpo:expr) => {{
            let (w, $s) = (ui.as_weak(), st.clone());
            ui.$on(move |$($a),*| {
                let Some($u) = w.upgrade() else { return Default::default() };
                $corpo
            });
        }};
    }
    liga!(on_editado, |u, s| {
        let mut s = s.borrow_mut();
        let w = u.as_weak();
        s.prever.start(slint::TimerMode::SingleShot, std::time::Duration::from_millis(120), move || {
            if let Some(u) = w.upgrade() {
                prever(&u);
            }
        });
        atualizar_sugestoes(&u, &mut s)
    });
    liga!(on_tecla, |u, s, t, c, sh, a| tecla(&u, &s, &t, c, sh, a));
    liga!(on_executar, |u, s, admin| executar(&u, &s, admin || ctrl_shift()));
    liga!(on_cancelar, |u, s| fechar(&u, &mut s.borrow_mut()));
    liga!(on_procurar, |u, s| procurar(&u, &s));
    liga!(on_alternar_lista, |u, s| {
        alternar_lista(&u, &mut s.borrow_mut());
        u.invoke_focar()
    });
    liga!(on_escolhida, |u, s, i| {
        let mut s = s.borrow_mut();
        u.set_atual(i);
        completar(&u, &mut s);
        u.invoke_focar()
    });
    liga!(on_apagar, |u, s, i| apagar(&u, &mut s.borrow_mut(), i as usize));
    liga!(on_fechar_erro, |u, _s| fechar_erro(&u));
    liga!(on_ir, |u, s, p| {
        mostrar_lista(&u, &mut s.borrow_mut(), Vec::new());
        u.set_aviso(SharedString::new());
        u.set_pagina(p);
        janela::altura(u.window(), if p == 1 { OPCOES } else { BASE }, true);
        if p == 0 {
            u.invoke_focar();
        }
    });
    liga!(on_mudar_win_r, |u, s, v| mudar_win_r(&u, &mut s.borrow_mut(), v));
    liga!(on_mudar_guardar, |u, s, v| {
        let mut s = s.borrow_mut();
        s.dados.guardar = v;
        gravar(&u, &s)
    });
    liga!(on_limpar, |u, s| {
        let mut s = s.borrow_mut();
        s.dados.historico.clear();
        avisar(&u, "ok", "Histórico apagado");
        gravar(&u, &s);
        u.set_texto(SharedString::new());
        prever(&u)
    });
    liga!(on_importar, |u, s| {
        let mut s = s.borrow_mut();
        let n = s.dados.importar(sistema::ler_run_mru());
        let t = match n {
            0 => "Nada novo para importar".to_string(),
            1 => "1 comando importado do Windows".to_string(),
            n => format!("{n} comandos importados do Windows"),
        };
        avisar(&u, "ok", &t);
        gravar(&u, &s)
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let so_residente = std::env::args().any(|a| a == "--residente");
    // Já aberto (ou residente): a outra cópia mostra a janela na hora.
    let primeira = fluent::single_instance("executar", |args| {
        if !args.iter().any(|a| a == "--residente") {
            abrir_da_tela();
        }
    });
    if !primeira {
        return Ok(());
    }

    let mut dados = historico::ler(&historico::arquivo());
    if fluent::em_teste() && dados.historico.is_empty() {
        dados.historico = ["notepad", "ms-settings:display", r"C:\Windows\System32", "shell:startup", "cmd /k ver"].map(String::from).to_vec();
    }
    // `--residente` sem a opção ligada (autoinício antigo): não fica escondido à toa.
    if so_residente && !dados.win_r && !fluent::em_teste() {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    ui.set_win_r(dados.win_r);
    ui.set_guardar(dados.guardar);
    ui.set_quantos(dados.historico.len() as i32);
    ui.set_admin(sistema::sou_admin());
    let win_r = dados.win_r;
    let st: E = Rc::new(RefCell::new(Estado { dados, lista: Vec::new(), digitado: String::new(), comandos: Arc::default(), prever: Default::default() }));
    ligar_tela(&ui, &st);
    TELA.set(Some((ui.as_weak(), st.clone())));

    let (w, s) = (ui.as_weak(), st.clone());
    ui.window().on_close_requested(move || {
        if let Some(ui) = w.upgrade() {
            fechar(&ui, &mut s.borrow_mut());
        }
        slint::CloseRequestResponse::HideWindow
    });

    if win_r && let Err(e) = residente::ligar(win_r_apertado) {
        avisar(&ui, "err", &format!("O Win+R não respondeu: {e}"));
    }
    if !so_residente {
        abrir(&ui, &st);
    }
    fluent::style(&ui, fluent::Backdrop::Mica);
    slint::run_event_loop_until_quit()?;
    residente::desligar();
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn lista_vai_de_uma_a_cinco_linhas() {
        assert_eq!(super::altura_da_lista(1), 52.0);
        assert_eq!(super::altura_da_lista(40), super::altura_da_lista(5));
    }
}
