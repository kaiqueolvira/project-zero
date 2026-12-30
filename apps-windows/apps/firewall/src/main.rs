#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Firewall do Windows no visual Maktub. Lê sem pedir nada; mudar pede administrador, uma ação por vez.

mod acoes;
mod contas;
mod demo;
mod elevado;
mod politica;
mod regra;
mod tela;
mod wmi;

use acoes::{Acao, Reservado};
use politica::Perfil;
use regra::Regra;
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, VecModel};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use tela::{Filtro, Lida};

slint::include_modules!();

/// Teste automático ou app rodando no palco: nada é mudado nem pedido ao Windows.
pub fn travado() -> bool {
    cfg!(test) || fluent::em_teste()
}

type Leitura = Result<(Vec<Perfil>, i32, Vec<Regra>, Vec<String>), String>;

struct Nucleo {
    ui: slint::Weak<App>,
    perfis: Vec<Perfil>,
    ativos: i32,
    placas: Vec<String>,
    regras: Vec<Lida>,
    /// Índices de `regras` que passam nos filtros.
    vistas: Vec<usize>,
    marcadas: HashSet<usize>,
    grupos: Vec<String>,
    predefinidos: Vec<String>,
    modelo: Rc<VecModel<ItemRegra>>,
    reservado: Option<Reservado>,
    /// Regra aberta nas propriedades: a original e se é uma cópia nova.
    aberta: Option<(Regra, bool)>,
    /// Regra de conexão aberta para edição.
    conexao: Option<politica::Consec>,
    perguntada: Option<Acao>,
    aviso: Timer,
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

fn textos(v: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    lista(v.into_iter().map(SharedString::from).collect())
}

fn ler_tudo() -> Leitura {
    if travado() {
        let (p, a) = demo::perfis();
        return Ok((p, a, demo::regras(), demo::placas()));
    }
    let _com = wmi::Com::novo();
    let e = |e: windows::core::Error| e.message();
    let (p, a) = politica::perfis().map_err(e)?;
    Ok((p, a, politica::regras().map_err(e)?, politica::placas()))
}

impl Nucleo {
    fn ler(&mut self, ui: &App) {
        if ui.get_carregando() {
            return;
        }
        ui.set_carregando(true);
        std::thread::spawn(|| {
            let r = ler_tudo();
            let _ = slint::invoke_from_event_loop(move || com(|n, ui| n.chegou(ui, r)));
        });
    }

    fn chegou(&mut self, ui: &App, r: Leitura) {
        ui.set_carregando(false);
        match r {
            Ok((p, a, r, placas)) => {
                (self.perfis, self.ativos, self.placas) = (p, a, placas);
                self.regras = r.into_iter().map(Lida::nova).collect();
                ui.set_erro_leitura("".into());
            }
            Err(e) => ui.set_erro_leitura(e.into()),
        }
        self.marcadas.clear();
        self.mostrar_perfis(ui);
        let valem = |entrada| self.regras.iter().filter(|l| l.r.entrada == entrada && l.r.ligada && l.r.perfis & self.ativos != 0).count() as i32;
        ui.set_ativas_entrada(valem(true));
        ui.set_ativas_saida(valem(false));
        self.filtrar(ui);
    }

    fn mostrar_perfis(&self, ui: &App) {
        ui.set_perfis(lista(self.perfis.iter().map(|p| tela::perfil_para(p, self.ativos)).collect()));
    }

    fn filtrar(&mut self, ui: &App) {
        let entrada = ui.get_pagina() != 2;
        let escolhido = self.grupos.get((ui.get_f_grupo() - 1).max(0) as usize).cloned().filter(|_| ui.get_f_grupo() > 0);
        let grupos = tela::grupos(&self.regras, entrada);
        // O grupo escolhido continua o mesmo ao trocar de lista, se existir lá.
        let grupo = escolhido.and_then(|g| grupos.iter().position(|x| *x == g));
        if grupos != self.grupos || ui.get_grupos().row_count() == 0 {
            ui.set_grupos(textos(std::iter::once("Todos".to_string()).chain(grupos.iter().cloned())));
            self.grupos = grupos;
        }
        ui.set_f_grupo(grupo.map_or(0, |i| i as i32 + 1));
        let f = Filtro {
            entrada,
            busca: ui.get_busca().into(),
            perfil: ui.get_f_perfil(),
            estado: ui.get_f_estado(),
            acao: ui.get_f_acao(),
            grupo: grupo.map(|i| self.grupos[i].clone()),
        };
        self.vistas = tela::filtrar(&self.regras, &f);
        // Regra fora da vista não fica marcada: uma ação nunca atinge o que não se vê.
        let vistas: HashSet<usize> = self.vistas.iter().copied().collect();
        self.marcadas.retain(|i| vistas.contains(i));
        self.modelo.set_vec(self.vistas.iter().map(|i| self.regras[*i].item(self.marcadas.contains(i))).collect::<Vec<_>>());
        ui.set_total(self.regras.iter().filter(|l| l.r.entrada == entrada).count() as i32);
        ui.set_marcadas(self.marcadas.len() as i32);
        if ui.get_foco() >= self.vistas.len() as i32 {
            ui.set_foco(-1);
        }
    }

    fn marcar(&mut self, ui: &App, linhas: std::ops::Range<usize>, sim: bool) {
        for l in linhas {
            let Some(i) = self.vistas.get(l).copied() else { continue };
            if sim { self.marcadas.insert(i) } else { self.marcadas.remove(&i) };
            if let Some(mut x) = self.modelo.row_data(l) {
                x.marcada = sim;
                self.modelo.set_row_data(l, x);
            }
        }
        ui.set_marcadas(self.marcadas.len() as i32);
    }

    fn ids(&self) -> Vec<String> {
        let mut v: Vec<usize> = self.marcadas.iter().copied().collect();
        v.sort_unstable();
        v.into_iter().map(|i| self.regras[i].r.id()).collect()
    }

    fn avisar(&mut self, ui: &App, titulo: &str, texto: &str, erro: bool) {
        fluent::tema::evento(if erro { fluent::tema::Evento::Erro } else { fluent::tema::Evento::Ok });
        ui.set_aviso_erro(erro);
        ui.set_aviso_titulo(titulo.into());
        ui.set_aviso_texto(texto.into());
        ui.set_aviso_visivel(true);
        let w = ui.as_weak();
        self.aviso.start(slint::TimerMode::SingleShot, Duration::from_secs(6), move || {
            if let Some(ui) = w.upgrade() {
                ui.set_aviso_visivel(false);
            }
        });
    }

    /// Valida, pede administrador e, no fim, relê tudo.
    fn fazer(&mut self, ui: &App, a: Acao) {
        if ui.get_ocupado() {
            return;
        }
        let a = match a.validar() {
            Ok(a) => a,
            Err(e) => return self.falhou(ui, &e),
        };
        ui.set_erro("".into());
        ui.set_ocupado(true);
        std::thread::spawn(move || {
            let r = elevado::pedir(&a);
            let _ = slint::invoke_from_event_loop(move || com(|n, ui| n.terminou(ui, &a, r)));
        });
    }

    fn falhou(&mut self, ui: &App, e: &str) {
        if ui.get_folha() > 0 {
            fluent::tema::evento(fluent::tema::Evento::Erro);
            ui.set_erro(e.into());
        } else {
            self.avisar(ui, "Nada foi mudado", e, true);
        }
    }

    fn terminou(&mut self, ui: &App, a: &Acao, r: Result<elevado::Resposta, String>) {
        ui.set_ocupado(false);
        match r {
            Ok(r) => {
                self.reservado = Some(r.reservado);
                self.mostrar_reservado(ui);
                match r.erro {
                    None => {
                        ui.set_folha(0);
                        self.avisar(ui, a.feito(), "", false);
                    }
                    Some(e) => self.falhou(ui, &format!("O Windows recusou: {e}")),
                }
            }
            Err(e) => self.falhou(ui, &e),
        }
        if *a != Acao::LerReservado {
            self.ler(ui);
        }
    }

    fn mostrar_reservado(&self, ui: &App) {
        let Some(r) = &self.reservado else { return };
        ui.set_consec_lido(1);
        ui.set_consec(lista(r.consec.iter().map(tela::item_consec).collect()));
        ui.set_assoc(lista(r.associacoes.iter().map(tela::item_assoc).collect()));
    }

    fn perguntar(&mut self, ui: &App, titulo: &str, texto: &str, botao: &str, a: Acao) {
        self.perguntada = Some(a);
        ui.set_pergunta_titulo(titulo.into());
        ui.set_pergunta_texto(texto.into());
        ui.set_pergunta_botao(botao.into());
        ui.set_pergunta(true);
    }

    fn abrir(&mut self, ui: &App, r: Regra, copia: bool) {
        let mut e = tela::para_edicao(&r);
        if copia {
            e.nome = format!("{} (cópia)", e.nome).into();
        }
        self.aberta = Some((r, copia));
        ui.set_r(e);
        ui.set_aba(0);
        ui.set_erro("".into());
        ui.set_folha(1);
    }

    fn assistente(&mut self, ui: &App) {
        let entrada = ui.get_pagina() != 2;
        self.predefinidos = tela::grupos(&self.regras, entrada);
        ui.set_predefinidos(textos(self.predefinidos.iter().cloned()));
        ui.set_predefinido(0);
        ui.set_r(tela::para_edicao(&Regra::nova(entrada)));
        ui.set_tipo(0);
        ui.set_erro("".into());
        self.ir_passo(ui, 0);
        self.trocar_predefinido(ui);
        ui.set_folha(2);
    }

    fn do_predefinido(&self, ui: &App) -> Vec<String> {
        let (g, entrada) = (self.predefinidos.get(ui.get_predefinido().max(0) as usize), ui.get_r().entrada);
        self.regras.iter().filter(|l| l.r.entrada == entrada && Some(&l.grupo) == g).map(|l| l.r.id()).collect()
    }

    fn trocar_predefinido(&self, ui: &App) {
        ui.set_predefinido_regras(self.do_predefinido(ui).len() as i32);
    }

    fn ir_passo(&self, ui: &App, indice: usize) {
        let v = tela::passos(ui.get_tipo(), ui.get_r().acao == 1);
        let i = indice.min(v.len() - 1);
        ui.set_passo(v[i]);
        ui.set_ultimo(i + 1 == v.len());
        ui.set_passo_texto(if i == 0 { "Escolha o tipo".into() } else { format!("Passo {} de {}", i + 1, v.len()).into() });
        ui.set_erro("".into());
    }

    fn andar(&mut self, ui: &App, avancar: bool) {
        let (passo, mut e) = (ui.get_passo(), ui.get_r());
        // Regra de porta começa em TCP, como no Windows.
        if passo == 0 && avancar && ui.get_tipo() == 1 && !matches!(e.protocolo, 4 | 5) {
            e.protocolo = 4;
            ui.set_r(e.clone());
        }
        if avancar && let Err(m) = tela::conferir_passo(passo, &e) {
            return self.falhou(ui, &m);
        }
        let v = tela::passos(ui.get_tipo(), e.acao == 1);
        let i = v.iter().position(|p| *p == passo).unwrap_or(0);
        if !avancar {
            return self.ir_passo(ui, i.saturating_sub(1));
        }
        if i + 1 < v.len() {
            return self.ir_passo(ui, i + 1);
        }
        if ui.get_tipo() == 2 {
            let ids = self.do_predefinido(ui);
            return self.fazer(ui, Acao::Predefinidas { ids, permitir: e.acao != 2 });
        }
        match tela::de_edicao(&e, &Regra::nova(e.entrada)) {
            Ok(r) => self.fazer(ui, Acao::Criar(r)),
            Err(m) => self.falhou(ui, &m),
        }
    }

    fn confirmar(&mut self, ui: &App) {
        let r = match ui.get_folha() {
            1 => {
                let Some((velha, copia)) = self.aberta.clone() else { return };
                tela::de_edicao(&ui.get_r(), &velha).map(|r| if copia { Acao::Criar(Regra { grupo: String::new(), ..r }) } else { Acao::Salvar { id: velha.id(), regra: r } })
            }
            2 => return self.andar(ui, true),
            3 => {
                let p = ui.get_p();
                let fora = ui.get_placas().iter().filter(|x| !x.protegida).map(|x| x.nome.to_string()).collect();
                tela::perfil_de(&p, fora).map(Acao::Perfil)
            }
            4 => match &self.conexao {
                Some(c) => tela::consec_mudou(c, &ui.get_c()).map(Acao::ConsecMudar),
                None => tela::consec_de(&ui.get_c()).map(Acao::ConsecCriar),
            },
            _ => return,
        };
        match r {
            Ok(a) => self.fazer(ui, a),
            Err(e) => self.falhou(ui, &e),
        }
    }

    /// Quantas regras de conexão têm este nome: o Windows as encontra só pelo nome.
    fn homonimas(&self, nome: &str) -> usize {
        self.reservado.iter().flat_map(|r| &r.consec).filter(|c| c.nome.eq_ignore_ascii_case(nome)).count()
    }

    fn abrir_conexao(&mut self, ui: &App, i: i32) {
        let Some(c) = self.reservado.as_ref().and_then(|r| r.consec.get(i as usize)).cloned() else { return };
        if self.homonimas(&c.nome) > 1 {
            return self.avisar(ui, "Nome repetido", "Mais de uma regra tem este nome, e o Windows mudaria todas juntas.", true);
        }
        ui.set_c(tela::consec_para(&c));
        ui.set_c_editando(true);
        self.conexao = Some(c);
        ui.set_erro("".into());
        ui.set_folha(4);
    }

    fn abrir_perfil(&mut self, ui: &App, i: i32) {
        let Some(p) = self.perfis.get(i as usize) else { return };
        // Uma placa excluída que não está ligada agora continua na lista.
        let mut nomes = self.placas.clone();
        nomes.extend(p.excluidas.iter().filter(|x| !self.placas.contains(x)).cloned());
        ui.set_placas(lista(nomes.into_iter().map(|n| Placa { protegida: !p.excluidas.contains(&n), nome: n.into() }).collect()));
        ui.set_p(tela::perfil_para(p, self.ativos));
        ui.set_erro("".into());
        ui.set_folha(3);
    }

    fn perfil_ligar(&mut self, ui: &App, i: i32, sim: bool) {
        let Some(p) = self.perfis.get(i as usize).cloned() else { return };
        // O interruptor volta ao estado real; só muda se o Windows aceitar.
        self.mostrar_perfis(ui);
        let a = Acao::Perfil(Perfil { ligado: sim, ..p.clone() });
        if sim {
            self.fazer(ui, a);
        } else {
            let texto = format!("Sem ele, programas podem receber conexões nas redes do perfil {}.", tela::nome_perfil(p.id));
            self.perguntar(ui, "Desligar o firewall?", &texto, "Desligar", a);
        }
    }

    fn salvar_lista(&mut self, ui: &App, c: PathBuf) {
        let t = regra::tabela(self.vistas.iter().map(|i| (&self.regras[*i].r, self.regras[*i].grupo.clone())));
        // Com BOM, para os acentos abrirem certo em planilhas.
        match std::fs::write(&c, format!("\u{feff}{t}")) {
            Ok(()) => self.avisar(ui, "Lista salva", &c.display().to_string(), false),
            Err(e) => self.avisar(ui, "A lista não foi salva", &e.to_string(), true),
        }
    }
}

/// Janela de arquivo do Windows, fora do empréstimo do núcleo (ela roda o próprio laço).
fn escolher(ui: &slint::Weak<App>, f: impl FnOnce(rfd::FileDialog) -> Option<PathBuf> + 'static, depois: impl FnOnce(&mut Nucleo, &App, PathBuf) + 'static) {
    let w = ui.clone();
    Timer::single_shot(Duration::from_millis(1), move || {
        let Some(ui) = w.upgrade() else { return };
        if travado() {
            return com(|n, ui| n.avisar(ui, "Teste", "A janela de arquivos fica fechada nos testes.", true));
        }
        if let Some(c) = f(rfd::FileDialog::new().set_parent(&ui.window().window_handle())) {
            com(|n, ui| depois(n, ui, c));
        }
    });
}

fn abrir_pasta_do_registro(arquivo: &str) -> Result<(), String> {
    if travado() {
        return Err("nos testes nenhum outro programa é aberto".into());
    }
    use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    use windows::core::{HSTRING, PCWSTR, w};
    let mut b = [0u16; 1024];
    let n = unsafe { ExpandEnvironmentStringsW(&HSTRING::from(arquivo), Some(&mut b)) } as usize;
    let c = PathBuf::from(String::from_utf16_lossy(&b[..n.saturating_sub(1).min(b.len())]));
    let pasta = c.parent().filter(|p| p.is_dir()).ok_or("a pasta do registro ainda não existe")?;
    let r = unsafe { ShellExecuteW(None, w!("explore"), &HSTRING::from(pasta), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    if r.0 as usize > 32 { Ok(()) } else { Err("o Explorador não abriu a pasta".into()) }
}

fn ligar(ui: &App) {
    ui.on_filtrar(|| com(|n, ui| n.filtrar(ui)));
    ui.on_atualizar(|| com(|n, ui| n.ler(ui)));
    ui.on_marcar(|i, sim| com(|n, ui| n.marcar(ui, i as usize..i as usize + 1, sim)));
    ui.on_marcar_todas(|sim| com(|n, ui| n.marcar(ui, 0..n.vistas.len(), sim)));
    ui.on_abrir_regra(|i| {
        com(|n, ui| {
            if let Some(i) = n.vistas.get(i as usize) {
                n.abrir(ui, n.regras[*i].r.clone(), false);
            }
        })
    });
    ui.on_duplicar(|| {
        com(|n, ui| {
            if let Some(i) = n.marcadas.iter().next() {
                n.abrir(ui, n.regras[*i].r.clone(), true);
            }
        })
    });
    ui.on_ligar(|sim| {
        com(|n, ui| {
            let ids = n.ids();
            n.fazer(ui, Acao::Ligar { ids, sim });
        })
    });
    ui.on_excluir(|| {
        com(|n, ui| {
            let ids = n.ids();
            let titulo = if ids.len() == 1 { "Excluir a regra?".to_string() } else { format!("Excluir {} regras?", ids.len()) };
            n.perguntar(ui, &titulo, "Não dá para desfazer. Exporte a política antes se quiser uma cópia.", "Excluir", Acao::Excluir { ids });
        })
    });
    ui.on_nova_regra(|| com(|n, ui| n.assistente(ui)));
    ui.on_trocar_predefinido(|| com(|n, ui| n.trocar_predefinido(ui)));
    ui.on_confirmar(|| com(|n, ui| n.confirmar(ui)));
    ui.on_voltar(|| com(|n, ui| n.andar(ui, false)));
    ui.on_abrir_perfil(|i| com(|n, ui| n.abrir_perfil(ui, i)));
    ui.on_perfil_ligar(|i, sim| com(|n, ui| n.perfil_ligar(ui, i, sim)));
    ui.on_ler_reservado(|| com(|n, ui| n.fazer(ui, Acao::LerReservado)));
    ui.on_nova_consec(|| {
        com(|n, ui| {
            n.conexao = None;
            ui.set_c_editando(false);
            ui.set_c(tela::consec_nova());
            ui.set_erro("".into());
            ui.set_folha(4);
        })
    });
    ui.on_consec_abrir(|i| com(|n, ui| n.abrir_conexao(ui, i)));
    ui.on_consec_ligar(|i, sim| {
        com(|n, ui| {
            n.mostrar_reservado(ui);
            if let Some(c) = n.reservado.as_ref().and_then(|r| r.consec.get(i as usize)) {
                let nome = c.nome.clone();
                n.fazer(ui, Acao::ConsecLigar { nome, sim });
            }
        })
    });
    ui.on_consec_excluir(|i| {
        com(|n, ui| {
            if let Some(c) = n.reservado.as_ref().and_then(|r| r.consec.get(i as usize)) {
                let nome = c.nome.clone();
                let texto = match n.homonimas(&nome) {
                    1 => format!("{nome}. Não dá para desfazer."),
                    k => format!("{k} regras se chamam {nome}, e o Windows exclui todas. Não dá para desfazer."),
                };
                n.perguntar(ui, "Excluir a regra de conexão?", &texto, "Excluir", Acao::ConsecExcluir(nome));
            }
        })
    });
    ui.on_restaurar(|| {
        com(|n, ui| n.perguntar(ui, "Restaurar a política padrão?", "Todas as regras criadas depois da instalação do Windows somem. Programas podem parar de receber conexões.", "Restaurar", Acao::Restaurar))
    });
    ui.on_respondido(|sim| {
        com(|n, ui| {
            if let Some(a) = n.perguntada.take().filter(|_| sim) {
                n.fazer(ui, a);
            }
        })
    });
    ui.on_ver_registro(|| {
        com(|n, ui| {
            let arquivo = n.perfis.first().map(|p| p.log.arquivo.clone()).unwrap_or_default();
            if let Err(e) = abrir_pasta_do_registro(&arquivo) {
                n.avisar(ui, "Não abriu", &e, true);
            }
        })
    });
    let w = ui.as_weak();
    ui.on_exportar({
        let w = w.clone();
        move || escolher(&w, |d| d.add_filter("Política do firewall", &["wfw"]).set_file_name("firewall.wfw").save_file(), |n, ui, c| n.fazer(ui, Acao::Exportar(c.display().to_string())))
    });
    ui.on_importar({
        let w = w.clone();
        move || {
            escolher(&w, |d| d.add_filter("Política do firewall", &["wfw"]).pick_file(), |n, ui, c| {
                n.perguntar(ui, "Trocar toda a política?", "Todas as regras e opções de agora dão lugar às do arquivo.", "Importar", Acao::Importar(c.display().to_string()))
            })
        }
    });
    ui.on_salvar_lista({
        let w = w.clone();
        move || escolher(&w, |d| d.add_filter("Texto", &["txt"]).set_file_name("regras.txt").save_file(), |n, ui, c| n.salvar_lista(ui, c))
    });
    ui.on_procurar_programa(move || {
        escolher(&w, |d| d.add_filter("Programas", &["exe"]).pick_file(), |_, ui, c| {
            let mut r = ui.get_r();
            r.programa = c.display().to_string().into();
            ui.set_r(r);
        })
    });
}

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == elevado::ARG) {
        std::process::exit(elevado::filho(&args[1..]));
    }
    if !fluent::single_instance("firewall", |_| com(|_, ui| fluent::bring_to_front(ui.window()))) {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    ui.set_teste(fluent::em_teste());
    ui.set_protocolos(textos(regra::PROTOCOLOS.iter().map(|p| p.0.to_string()).chain(["Personalizado".to_string()])));
    let modelo = Rc::new(VecModel::default());
    ui.set_regras(modelo.clone().into());
    N.set(Some(Nucleo {
        ui: ui.as_weak(),
        perfis: vec![],
        ativos: 0,
        placas: vec![],
        regras: vec![],
        vistas: vec![],
        marcadas: HashSet::new(),
        grupos: vec![],
        predefinidos: vec![],
        modelo,
        reservado: fluent::em_teste().then(demo::reservado).filter(|_| std::env::var_os("FW_RESERVADO").is_some()),
        aberta: None,
        conexao: None,
        perguntada: None,
        aviso: Timer::default(),
    }));
    ligar(&ui);
    com(|n, ui| {
        n.mostrar_reservado(ui);
        n.ler(ui);
    });
    fluent::run(&ui, fluent::Backdrop::Mica)
}
