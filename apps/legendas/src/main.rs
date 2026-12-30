#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ajustes;
mod faixa;
mod legenda;

use ajustes::{CorFundo, CorTexto, Efeito, Letra, Lugar};
use legenda::Legenda;
use slint::{Color, ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use voz::{Captura, Dito, Evento, Fonte, Livre, Modo, Reconhecedor, Sessao};

slint::include_modules!();

/// A captura e quem transcreve (reconhecedor do Windows ou modelo local). Guardados só para
/// ficarem vivos: soltar fecha o aparelho e devolve a memória.
type Ligado = (Captura, Box<dyn std::any::Any + Send>);

/// Uma fonte de som sendo transcrita.
struct Ouvinte {
    fonte: Fonte,
    /// Muda a cada abertura: avisos de uma sessão já fechada são ignorados.
    vez: u32,
    ligado: Option<Ligado>,
    pronto: bool,
    erro: Option<String>,
    tentar: Option<Instant>,
}

struct Estado {
    faixa_ui: App,
    ajustes_ui: Option<Ajustes>,
    a: ajustes::Ajustes,
    /// Reconhecedores que sabem fala livre, e todos os instalados.
    idiomas: Vec<Reconhecedor>,
    instalados: Vec<Reconhecedor>,
    legenda: Legenda,
    ouvintes: Vec<Ouvinte>,
    vez: u32,
    pausado: bool,
    escondida: bool,
    faixa: faixa::Faixa,
    atalho: Option<faixa::Atalho>,
    atalho_erro: String,
    aviso: String,
    gravar_em: Option<Instant>,
    teste: usize,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

/// Volume atual (bits de um f32), escrito pela thread de captura.
static NIVEL: AtomicU32 = AtomicU32::new(0);

fn com<R>(f: impl FnOnce(&mut Estado) -> R) -> Option<R> {
    ESTADO.with(|e| e.try_borrow_mut().ok()?.as_mut().map(f))
}

fn na_tela(f: impl FnOnce(&mut Estado) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        com(f);
    });
}

fn rgb(c: Color) -> [u8; 3] {
    [c.red(), c.green(), c.blue()]
}
fn cor([r, g, b]: [u8; 3]) -> Color {
    Color::from_rgb_u8(r, g, b)
}

const TEXTOS: [(CorTexto, &str, [u8; 3]); 6] = [
    (CorTexto::Tema, "Do tema", [0; 3]),
    (CorTexto::Branco, "Branco", [255, 255, 255]),
    (CorTexto::Amarelo, "Amarelo", [255, 235, 60]),
    (CorTexto::Verde, "Verde", [120, 240, 120]),
    (CorTexto::Ciano, "Ciano", [110, 230, 250]),
    (CorTexto::Preto, "Preto", [0, 0, 0]),
];
const FUNDOS: [(CorFundo, &str, [u8; 3]); 4] = [
    (CorFundo::Tema, "Do tema", [0; 3]),
    (CorFundo::Preto, "Preto", [0, 0, 0]),
    (CorFundo::Branco, "Branco", [255, 255, 255]),
    (CorFundo::Azul, "Azul", [12, 24, 72]),
];

/// (letra, nome, família). A primeira usa a do tema.
const LETRAS: [(Letra, &str, &str); 7] = [
    (Letra::Tema, "Do tema", ""),
    (Letra::SemSerifa, "Sem serifa", "Arial"),
    (Letra::Serifa, "Com serifa", "Times New Roman"),
    (Letra::MonoSemSerifa, "Largura fixa", "Consolas"),
    (Letra::MonoSerifa, "Máquina de escrever", "Courier New"),
    (Letra::Casual, "Casual", "Comic Sans MS"),
    (Letra::Cursiva, "Cursiva", "Segoe Script"),
];
const EFEITOS: [Efeito; 3] = [Efeito::Nenhum, Efeito::Contorno, Efeito::Sombra];

/// Pergunta onde salvar. Em teste, o caminho vem de `LEGENDAS_TESTE_SALVAR`.
fn onde_salvar(j: &Ajustes) -> Option<std::path::PathBuf> {
    if fluent::em_teste() {
        return std::env::var_os("LEGENDAS_TESTE_SALVAR").map(Into::into);
    }
    rfd::FileDialog::new()
        .set_title("Salvar o texto das legendas")
        .add_filter("Texto", &["txt"])
        .set_file_name("Legendas.txt")
        .set_parent(&j.window().window_handle())
        .save_file()
}

fn salvar_texto(p: &std::path::Path, t: &str) -> std::io::Result<()> {
    let novo = p.with_extension("txt.novo");
    std::fs::write(&novo, t).and_then(|_| std::fs::rename(&novo, p)).inspect_err(|_| {
        let _ = std::fs::remove_file(&novo);
    })
}

/// Cores em uso: (texto, parcial, fundo). A parcial é o texto puxado para o fundo, mas nunca
/// abaixo do contraste de leitura.
fn cores(a: &ajustes::Ajustes) -> (Color, Color, Color) {
    let t = fluent::tema::atual();
    let texto = TEXTOS.iter().find(|x| x.0 == a.texto && x.0 != CorTexto::Tema).map_or(rgb(t.ink), |x| x.2);
    let fundo = FUNDOS.iter().find(|x| x.0 == a.fundo && x.0 != CorFundo::Tema).map_or(rgb(t.surf), |x| x.2);
    let parcial = [0.35, 0.25, 0.15, 0.0]
        .into_iter()
        .map(|p| fluent::tema::misturar(texto, fundo, p))
        .find(|c| fluent::tema::contraste(*c, fundo) >= 4.5)
        .unwrap_or(texto);
    (cor(texto), cor(parcial), cor(fundo))
}

fn tintas<T: Copy + PartialEq>(v: &[(T, &str, [u8; 3])], do_tema: Color) -> ModelRc<Tinta> {
    let l: Vec<Tinta> = v
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let c = if i == 0 { rgb(do_tema) } else { x.2 };
            Tinta { nome: x.1.into(), cor: cor(c), marca: cor(fluent::tema::texto_sobre(c)) }
        })
        .collect();
    ModelRc::new(VecModel::from(l))
}

impl Estado {
    fn fontes(&self) -> Vec<Fonte> {
        let mut v = Vec::new();
        if self.a.computador {
            v.push(Fonte::Computador);
        }
        if self.a.microfone {
            v.push(Fonte::Microfone);
        }
        v
    }

    fn idioma(&self) -> Option<&Reconhecedor> {
        self.idiomas.iter().find(|r| r.id == self.a.idioma).or(self.idiomas.first())
    }

    /// Liga e desliga as fontes para bater com os ajustes.
    fn acertar(&mut self) {
        let quer = if self.pausado || self.escondida { Vec::new() } else { self.fontes() };
        let mut i = 0;
        while i < self.ouvintes.len() {
            if quer.contains(&self.ouvintes[i].fonte) {
                i += 1;
            } else {
                let o = self.ouvintes.remove(i);
                self.legenda.parcial(o.fonte, "");
                fechar(o.ligado);
            }
        }
        for f in quer {
            if !self.ouvintes.iter().any(|o| o.fonte == f) {
                self.abrir(f);
            }
        }
        if self.ouvintes.is_empty() {
            NIVEL.store(0, Ordering::Relaxed);
        }
        self.pintar();
    }

    fn reabrir(&mut self) {
        for o in self.ouvintes.drain(..) {
            fechar(o.ligado);
        }
        self.acertar();
    }

    fn abrir(&mut self, fonte: Fonte) {
        self.vez += 1;
        let vez = self.vez;
        self.ouvintes.push(Ouvinte { fonte, vez, ligado: None, pronto: false, erro: None, tentar: None });
        if fluent::em_teste() {
            if let Some(o) = self.ouvintes.last_mut() {
                o.pronto = true;
            }
            return;
        }
        let local = self.a.portugues_local;
        let rec = self.idioma().cloned();
        if !local && rec.is_none() {
            return;
        }
        // Abrir o aparelho e carregar o modelo demora: fora da thread da tela.
        std::thread::spawn(move || {
            let (fila, s): (_, Box<dyn std::any::Any + Send>) = match rec {
                Some(rec) if !local => {
                    let s = Sessao::abrir(rec, Modo::Ditado, move |e| na_tela(move |st| st.ouviu(vez, e)));
                    (s.fila.clone(), Box::new(s))
                }
                _ => {
                    let s = Livre::abrir(true, move |d| na_tela(move |st| st.disse(vez, d)));
                    (s.fila.clone(), Box::new(s))
                }
            };
            let r = Captura::abrir(
                fonte,
                move |p| {
                    NIVEL.store(voz::audio::nivel(p).to_bits(), Ordering::Relaxed);
                    fila.por(p);
                },
                move |e| na_tela(move |st| st.caiu(vez, e)),
            );
            match r {
                Ok(c) => na_tela(move |st| match st.ouvintes.iter_mut().find(|o| o.vez == vez) {
                    Some(o) => {
                        o.ligado = Some((c, s));
                        st.pintar();
                    }
                    // Desligaram enquanto abria.
                    None => fechar(Some((c, s))),
                }),
                Err(e) => na_tela(move |st| st.caiu(vez, e)),
            }
        });
    }

    fn ouviu(&mut self, vez: u32, e: Evento) {
        let Some(o) = self.ouvintes.iter_mut().find(|o| o.vez == vez) else { return };
        let fonte = o.fonte;
        match e {
            Evento::Pronto => o.pronto = true,
            Evento::Parcial(t) => self.legenda.parcial(fonte, &t),
            Evento::Final(f) => self.legenda.pronta(fonte, &f.texto),
            Evento::Rejeitado(_) => self.legenda.parcial(fonte, ""),
            Evento::Erro(m) => return self.caiu(vez, format!("Reconhecedor: {m}")),
            Evento::Voz | Evento::Fim => {}
        }
        self.pintar();
    }

    /// O mesmo, vindo do modelo local.
    fn disse(&mut self, vez: u32, d: Dito) {
        let Some(o) = self.ouvintes.iter_mut().find(|o| o.vez == vez) else { return };
        let fonte = o.fonte;
        match d {
            Dito::Pronto => o.pronto = true,
            Dito::Parcial(t) => self.legenda.parcial(fonte, &t),
            Dito::Texto { texto: Some(t), .. } => self.legenda.pronta(fonte, &t),
            Dito::Texto { texto: None, .. } => self.legenda.parcial(fonte, ""),
            // O computador não deu conta: o buraco aparece, em vez de sumir calado.
            Dito::Perdeu(s) => self.legenda.pronta(fonte, &format!("[faltaram {s:.0} s]")),
            Dito::Erro(m) => return self.caiu(vez, m),
            Dito::Trecho { .. } | Dito::Outras { .. } | Dito::Fim => {}
        }
        self.pintar();
    }

    /// Aparelho trocado ou erro: mostra o motivo e tenta de novo sozinho.
    fn caiu(&mut self, vez: u32, motivo: String) {
        if let Some(o) = self.ouvintes.iter_mut().find(|o| o.vez == vez) {
            fechar(o.ligado.take());
            o.erro = Some(motivo);
            o.tentar = Some(Instant::now() + Duration::from_secs(4));
            fluent::tema::evento(fluent::tema::Evento::Erro);
        }
        self.pintar();
    }

    fn aviso_atual(&self) -> (String, bool, bool) {
        if !self.aviso.is_empty() {
            return (self.aviso.clone(), true, false);
        }
        let local = self.a.portugues_local;
        if !local && self.idioma().is_none() {
            return ("Nenhum reconhecedor deste Windows transcreve fala livre sem internet. Veja os Ajustes.".into(), true, false);
        }
        if self.pausado && self.legenda.vazia() {
            return ("Pausado. Nada está sendo ouvido.".into(), false, false);
        }
        if self.fontes().is_empty() {
            return ("Escolha o que ouvir nos Ajustes: o som do computador ou o microfone.".into(), false, false);
        }
        if let Some(e) = self.ouvintes.iter().find_map(|o| o.erro.clone()) {
            return (e, true, false);
        }
        if !self.legenda.vazia() {
            return Default::default();
        }
        if !self.pausado && self.ouvintes.iter().any(|o| !o.pronto) {
            return (if local { "Carregando o modelo local..." } else { "Preparando o reconhecedor..." }.into(), false, true);
        }
        if local {
            return ("Pronto para legendar em português. O texto chega uns 3 segundos depois da fala.".into(), false, false);
        }
        let lingua = self.idioma().map(|r| r.idioma_nome()).unwrap_or_default();
        (format!("Pronto para legendar em {lingua}."), false, false)
    }

    fn pintar(&self) {
        let u = &self.faixa_ui;
        let (p, q) = self.legenda.mostrar(self.a.filtro, self.a.computador && self.a.microfone);
        u.set_prontas(p.into());
        u.set_parcial(q.into());
        let (aviso, erro, ocupado) = self.aviso_atual();
        let resumo = if self.pausado { ("pausado", "warn") } else if erro { ("com problema", "err") } else if ocupado { ("preparando", "warn") } else { ("ouvindo", "ok") };
        u.set_aviso(aviso.into());
        u.set_aviso_erro(erro);
        u.set_ocupado(ocupado);
        u.set_pausado(self.pausado);
        u.set_microfone(self.a.microfone);
        u.set_microfone_abrindo(self.ouvintes.iter().any(|o| o.fonte == Fonte::Microfone && !o.pronto && o.erro.is_none()));
        u.set_solta(self.a.lugar == Lugar::Solta);
        let (texto, parcial, fundo) = cores(&self.a);
        let familia = LETRAS.iter().find(|l| l.0 == self.a.letra).map_or("", |l| l.2);
        let e = Estilo {
            tamanho: self.a.tamanho,
            opacidade: self.a.opacidade,
            texto: texto.with_alpha(self.a.opacidade_texto),
            parcial: parcial.with_alpha(self.a.opacidade_texto),
            fundo,
            letra: familia.into(),
            efeito: self.a.efeito as i32,
        };
        u.set_estilo(e.clone());
        if let Some(j) = &self.ajustes_ui {
            j.set_estilo(e);
            j.set_estado(resumo.0.into());
            j.set_estado_tipo(resumo.1.into());
            j.set_microfone(self.a.microfone);
            j.set_local(self.a.portugues_local);
            j.set_tem_texto(self.legenda.tem_texto());
            j.set_atalho_erro(self.atalho_erro.as_str().into());
            j.set_atalho_ligado(self.a.atalho_ligado);
        }
    }

    fn por_no_lugar(&mut self) {
        if self.escondida {
            return;
        }
        if let Some(h) = faixa::hwnd(self.faixa_ui.window()) {
            let escala = self.faixa_ui.window().scale_factor();
            self.faixa.por(h, self.a.lugar, self.a.tamanho, escala, self.a.solta);
        }
    }

    fn guardar(&mut self) {
        self.gravar_em = Some(Instant::now() + Duration::from_millis(600));
    }

    fn gravar(&mut self) {
        self.gravar_em = None;
        match self.a.gravar() {
            Ok(()) => self.aviso.clear(),
            Err(e) => self.aviso = e,
        }
    }

    fn mostrar(&mut self, sim: bool) {
        self.escondida = !sim;
        if sim {
            let _ = self.faixa_ui.show();
        } else {
            if let Some(h) = faixa::hwnd(self.faixa_ui.window()) {
                self.faixa.soltar(h);
            }
            let _ = self.faixa_ui.hide();
        }
        self.acertar();
    }

    fn ligar_atalho(&mut self, texto: &str) {
        self.atalho = None;
        self.atalho_erro.clear();
        if !texto.is_empty() {
            match ajustes::atalho(texto) {
                Ok(_) => self.a.atalho = texto.into(),
                Err(e) => {
                    self.atalho_erro = e;
                    self.pintar();
                    return;
                }
            }
        }
        if self.a.atalho_ligado
            && let Ok((m, t)) = ajustes::atalho(&self.a.atalho)
        {
            match faixa::Atalho::ligar(m, t, || na_tela(|st| st.mostrar(st.escondida))) {
                Ok(a) => self.atalho = Some(a),
                Err(e) => self.atalho_erro = e,
            }
        }
        self.guardar();
        self.pintar();
    }

    /// A cada 100 ms: volume, novas tentativas, encaixe e ajustes a salvar.
    fn tique(&mut self) {
        let alvo = f32::from_bits(NIVEL.load(Ordering::Relaxed));
        let agora = self.faixa_ui.get_nivel();
        let novo = if fluent::em_teste() && !self.pausado { 0.6 } else if alvo > agora { alvo } else { (agora - 0.08).max(alvo) };
        if (novo - agora).abs() > 0.01 {
            self.faixa_ui.set_nivel(novo);
        }
        let vencidos: Vec<Fonte> =
            self.ouvintes.iter().filter(|o| o.tentar.is_some_and(|t| t <= Instant::now())).map(|o| o.fonte).collect();
        if !vencidos.is_empty() {
            self.ouvintes.retain(|o| !vencidos.contains(&o.fonte));
            self.acertar();
        }
        self.por_no_lugar();
        if self.gravar_em.is_some_and(|t| t <= Instant::now()) {
            self.gravar();
        }
        if fluent::em_teste() {
            self.fala_de_teste();
        }
    }

    /// Transcrição inventada para ver a tela funcionando sem microfone nem som.
    fn fala_de_teste(&mut self) {
        const FALAS: [&str; 4] = [
            "bem vindos a este exemplo de legenda ao vivo",
            "o texto que ainda está sendo ouvido aparece mais claro",
            "quando a frase termina ela fica pronta e a faixa rola sozinha",
            "que merda de barulho é esse perguntou o vizinho",
        ];
        if self.pausado || self.ouvintes.is_empty() || self.teste >= FALAS.len() * 20 {
            return;
        }
        let (frase, passo) = (FALAS[self.teste / 20], self.teste % 20);
        let palavras: Vec<&str> = frase.split(' ').collect();
        if passo < 12 {
            self.legenda.parcial(Fonte::Computador, &palavras[..palavras.len().min(passo + 1)].join(" "));
        } else if passo == 12 {
            self.legenda.pronta(Fonte::Computador, frase);
        }
        self.teste += 1;
        self.pintar();
    }

    fn fechar_tudo(&mut self) {
        for o in self.ouvintes.drain(..) {
            // Aqui espera de verdade: o aparelho tem de estar fechado antes de sair.
            drop(o.ligado);
        }
        if let Some(h) = faixa::hwnd(self.faixa_ui.window()) {
            if self.a.lugar == Lugar::Solta && !self.escondida {
                self.a.solta = faixa::onde(h);
            }
            self.faixa.soltar(h);
        }
        self.atalho = None;
        self.gravar();
    }
}

/// Fecha fora da thread da tela (parar o reconhecedor pode levar uma fração de segundo).
fn fechar(l: Option<Ligado>) {
    if l.is_some() {
        std::thread::spawn(move || drop(l));
    }
}

fn sair() {
    com(Estado::fechar_tudo);
    let _ = slint::quit_event_loop();
}

fn abrir_ajustes() {
    let ja = com(|st| st.ajustes_ui.as_ref().map(|j| j.clone_strong())).flatten();
    if let Some(j) = ja {
        let _ = j.show();
        fluent::when_native(&j, |j| {
            if !fluent::em_teste() {
                fluent::bring_to_front(j.window());
            }
        });
        return;
    }
    let j = match Ajustes::new() {
        Ok(j) => j,
        Err(e) => {
            com(|st| {
                st.aviso = format!("Não consegui abrir os ajustes: {e}");
                st.pintar();
            });
            return;
        }
    };
    fluent::maktub!(j);
    com(|st| {
        let a = &st.a;
        j.set_lugar(a.lugar as i32);
        j.set_letras(ModelRc::new(VecModel::from(LETRAS.iter().map(|l| l.1.into()).collect::<Vec<SharedString>>())));
        j.set_computador(a.computador);
        j.set_microfone(a.microfone);
        j.set_filtro(a.filtro);
        aparencia(&j, a);
        j.set_atalho_ligado(a.atalho_ligado);
        j.set_atalho(a.atalho.as_str().into());
        let nomes: Vec<SharedString> = st.idiomas.iter().map(|r| r.idioma_nome().into()).collect();
        j.set_idiomas(ModelRc::new(VecModel::from(nomes)));
        let atual = st.idioma().map(|r| r.id.clone());
        j.set_idioma(st.idiomas.iter().position(|r| Some(&r.id) == atual.as_ref()).unwrap_or(0) as i32);
        j.set_motor(st.idioma().map(|r| r.nome.clone()).unwrap_or_default().into());
        j.set_motor_aviso(faltam(&st.instalados).into());
        j.set_local(a.portugues_local);
        j.set_local_falta(voz::livre::achar().err().unwrap_or_default().into());
    });
    // As bolinhas "do tema" acompanham a paleta.
    let w = j.as_weak();
    fluent::tema::ligar(move |t| {
        let Some(j) = w.upgrade() else { return false };
        j.set_tintas_texto(tintas(&TEXTOS, t.ink));
        j.set_tintas_fundo(tintas(&FUNDOS, t.surf));
        true
    });

    let w = j.as_weak();
    j.on_mudou(move || {
        let Some(j) = w.upgrade() else { return };
        com(|st| {
            let a = &mut st.a;
            let antes = (a.lugar, a.computador, a.microfone);
            if a.lugar == Lugar::Solta
                && let Some(h) = faixa::hwnd(st.faixa_ui.window())
            {
                a.solta = faixa::onde(h);
            }
            a.lugar = [Lugar::Topo, Lugar::Embaixo, Lugar::Solta][j.get_lugar().clamp(0, 2) as usize];
            a.computador = j.get_computador();
            a.microfone = j.get_microfone();
            a.filtro = j.get_filtro();
            a.tamanho = j.get_tamanho().round();
            a.opacidade = j.get_opacidade() / 100.0;
            a.opacidade_texto = j.get_opacidade_texto() / 100.0;
            a.letra = LETRAS[j.get_letra().clamp(0, 6) as usize].0;
            a.efeito = EFEITOS[j.get_efeito().clamp(0, 2) as usize];
            a.texto = TEXTOS[j.get_tinta_texto().clamp(0, 5) as usize].0;
            a.fundo = FUNDOS[j.get_tinta_fundo().clamp(0, 3) as usize].0;
            let depois = (a.lugar, a.computador, a.microfone);
            if antes == depois { st.pintar() } else { st.acertar() }
            st.por_no_lugar();
            st.guardar();
        });
    });
    let w = j.as_weak();
    j.on_mudou_idioma(move || {
        let Some(j) = w.upgrade() else { return };
        com(|st| {
            let Some(r) = st.idiomas.get(j.get_idioma() as usize) else { return };
            st.a.idioma = r.id.clone();
            j.set_motor(r.nome.as_str().into());
            st.legenda.limpar();
            st.reabrir();
            st.guardar();
        });
    });
    j.on_mudou_local(|v| {
        com(|st| {
            st.a.portugues_local = v;
            st.legenda.limpar();
            st.reabrir();
            st.guardar();
        });
    });
    let w = j.as_weak();
    j.on_mudou_atalho(move |t| {
        let Some(j) = w.upgrade() else { return };
        com(|st| {
            st.a.atalho_ligado = j.get_atalho_ligado();
            st.ligar_atalho(&t);
        });
    });
    let w = j.as_weak();
    j.on_pronto(move |i| {
        let Some(j) = w.upgrade() else { return };
        com(|st| {
            st.a.pronto(i as usize);
            aparencia(&j, &st.a);
            st.pintar();
            st.por_no_lugar();
            st.guardar();
        });
    });
    let w = j.as_weak();
    j.on_salvar_texto(move || {
        let Some(j) = w.upgrade() else { return };
        j.set_salvo("".into());
        // O texto é o do clique; o diálogo não pode segurar o estado do app.
        let Some(t) = com(|st| st.legenda.transcricao(st.a.filtro)).filter(|t| !t.is_empty()) else { return };
        let Some(p) = onde_salvar(&j) else { return };
        let (ok, m) = match salvar_texto(&p, &t) {
            Ok(()) => (true, format!("Salvei em {}.", p.display())),
            Err(e) => (false, format!("Não consegui salvar: {e}")),
        };
        fluent::tema::evento(if ok { fluent::tema::Evento::Ok } else { fluent::tema::Evento::Erro });
        j.set_salvo_ok(ok);
        j.set_salvo(m.into());
    });
    j.on_limpar(|| {
        com(|st| {
            st.legenda.limpar();
            st.pintar();
        });
    });
    let _ = j.show();
    fluent::style(&j, fluent::Backdrop::Mica);
    com(|st| {
        st.ajustes_ui = Some(j);
        st.pintar();
    });
}

fn aparencia(j: &Ajustes, a: &ajustes::Ajustes) {
    j.set_tamanho(a.tamanho);
    j.set_opacidade(a.opacidade * 100.0);
    j.set_opacidade_texto(a.opacidade_texto * 100.0);
    j.set_letra(LETRAS.iter().position(|x| x.0 == a.letra).unwrap_or(0) as i32);
    j.set_efeito(a.efeito as i32);
    j.set_tinta_texto(TEXTOS.iter().position(|x| x.0 == a.texto).unwrap_or(0) as i32);
    j.set_tinta_fundo(FUNDOS.iter().position(|x| x.0 == a.fundo).unwrap_or(0) as i32);
}

/// Idiomas instalados que só entendem comandos, com o motivo.
fn faltam(v: &[Reconhecedor]) -> String {
    let mut nomes: Vec<String> = v
        .iter()
        .filter(|r| !r.ditado && !v.iter().any(|x| x.ditado && x.idioma == r.idioma))
        .map(Reconhecedor::idioma_nome)
        .collect();
    nomes.dedup();
    if nomes.is_empty() {
        return String::new();
    }
    format!(
        "O reconhecedor local de {} só entende listas de comandos: a Microsoft não instala com ele o modelo de fala livre, e o ditado dela nesse idioma passa pela internet. Por isso ele não aparece na lista.",
        nomes.join(", ")
    )
}

fn main() -> Result<(), slint::PlatformError> {
    let primeira = fluent::single_instance("legendas", |_| {
        com(|st| st.mostrar(true));
    });
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    ui.on_pausar(|| {
        com(|st| {
            st.pausado = !st.pausado;
            st.acertar();
        });
    });
    ui.on_alternar_microfone(|| {
        com(|st| {
            st.a.microfone = !st.a.microfone;
            st.acertar();
            st.guardar();
        });
    });
    ui.on_abrir_ajustes(abrir_ajustes);
    ui.on_fechar(sair);
    let w = ui.as_weak();
    ui.on_arrastar(move || {
        if let Some(h) = w.upgrade().and_then(|u| faixa::hwnd(u.window())) {
            faixa::arrastar(h, false);
        }
    });
    let w = ui.as_weak();
    ui.on_redimensionar(move || {
        if let Some(h) = w.upgrade().and_then(|u| faixa::hwnd(u.window())) {
            faixa::arrastar(h, true);
        }
    });
    ui.window().on_close_requested(|| {
        sair();
        slint::CloseRequestResponse::HideWindow
    });

    let instalados = voz::reconhecedores();
    let mut idiomas: Vec<Reconhecedor> = instalados.iter().filter(|r| r.ditado).cloned().collect();
    idiomas.sort_by_key(|r| r.idioma != 0x416);
    let mut a = ajustes::Ajustes::ler();
    // O microfone só liga por ação da pessoa, nunca sozinho ao abrir.
    a.microfone = false;
    ESTADO.with(|e| {
        *e.borrow_mut() = Some(Estado {
            faixa_ui: ui.clone_strong(),
            ajustes_ui: None,
            a,
            idiomas,
            instalados,
            legenda: Legenda::default(),
            ouvintes: Vec::new(),
            vez: 0,
            pausado: false,
            escondida: false,
            faixa: Default::default(),
            atalho: None,
            atalho_erro: String::new(),
            aviso: String::new(),
            gravar_em: None,
            teste: 0,
        });
    });
    com(|st| {
        st.acertar();
        if st.a.atalho_ligado {
            st.ligar_atalho("");
        }
    });
    // Mudança de paleta: as cores "do tema" da faixa acompanham.
    fluent::tema::ligar(|_| {
        com(|st| st.pintar());
        true
    });
    let relogio = slint::Timer::default();
    relogio.start(slint::TimerMode::Repeated, Duration::from_millis(100), || {
        com(Estado::tique);
    });
    if std::env::args().any(|a| a == "--ajustes") {
        slint::Timer::single_shot(Duration::from_millis(400), abrir_ajustes);
    }
    ui.show()?;
    slint::run_event_loop_until_quit()?;
    ESTADO.with(|e| e.borrow_mut().take());
    Ok(())
}
