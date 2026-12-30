//! Painel de emojis: estado, desenhos (feitos fora da tela) e a busca digitada no próprio teclado.
//! Com a busca aberta as teclas ficam aqui: nada sai para o outro programa.

use crate::*;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Números das escolhas por mouse parado e pela varredura (as teclas vão de 0 a 999).
pub const EMOJI: usize = 2000;
pub const BOTAO: usize = 3000;
/// Botões da faixa de cima, a partir de `BOTAO`: 0 abre e fecha, 1.. grupos.
const BUSCAR: usize = 100;
const APAGAR: usize = 101;
const OPCOES: usize = 102;
const LAYOUT: usize = 103;
const LADO: u32 = 48;
/// Quantos emojis recentes ficam guardados.
pub const RECENTES: usize = 24;

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Aberto {
    #[default]
    Nao,
    Grade,
    Busca,
}

#[derive(Default)]
pub struct Painel {
    pub aberto: Aberto,
    /// 0 = recentes; os outros são os grupos, a partir de 1.
    grupo: usize,
    busca: String,
    pub achados: Vec<usize>,
    figuras: Vec<Option<Image>>,
}

/// Desenha todos numa linha de execução à parte e entrega um grupo por vez.
fn desenhar_todos() {
    let r = std::thread::Builder::new().name("emojis".into()).spawn(|| {
        let mut lote = Vec::new();
        let n = emojis::todos().len();
        for (i, e) in emojis::todos().iter().enumerate() {
            if let Some(px) = figura::imagem(e.c, LADO) {
                lote.push((i, SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&px, LADO, LADO)));
            }
            if lote.len() == 60 || i + 1 == n {
                let l = std::mem::take(&mut lote);
                let _ = slint::invoke_from_event_loop(move || {
                    com_tela(|ui, st| {
                        let mut a = st.borrow_mut();
                        for (i, b) in l {
                            a.painel.figuras[i] = Some(Image::from_rgba8_premultiplied(b));
                        }
                        a.listar_emojis(ui);
                    });
                });
            }
        }
    });
    if let Err(e) = r {
        eprintln!("emojis: {e}");
    }
}

impl App_ {
    /// A linha 0 da varredura: sugestões ou emojis achados, e o botão do painel no fim.
    pub fn topo(&self) -> Vec<usize> {
        let mut v: Vec<usize> = match self.painel.aberto {
            Aberto::Busca => (0..self.painel.achados.len()).map(|i| EMOJI + i).collect(),
            _ => (0..self.sugestoes.len()).map(|i| SUGESTAO + i).collect(),
        };
        if !v.is_empty() || self.painel.aberto == Aberto::Busca {
            v.push(BOTAO);
        }
        v
    }

    fn listar_emojis(&mut self, ui: &App) {
        let recentes = || -> Vec<usize> {
            self.cfg.recentes.chars().filter_map(|c| emojis::todos().iter().position(|e| e.c == c)).collect()
        };
        let p = &self.painel;
        let v = match (p.aberto, p.grupo) {
            (Aberto::Nao, _) => vec![],
            (Aberto::Grade, 0) => recentes(),
            (Aberto::Grade, g) => emojis::achar("", g - 1),
            (Aberto::Busca, _) if p.busca.trim().is_empty() => {
                let mut v = recentes();
                v.extend(emojis::achar("", 0).into_iter().filter(|i| !recentes().contains(i)));
                v
            }
            (Aberto::Busca, _) => emojis::achar(&p.busca, 0),
        };
        let cabem = if p.aberto == Aberto::Busca { ui.get_cabem().max(3) as usize } else { usize::MAX };
        self.painel.achados = v.into_iter().take(cabem).collect();
        let p = &self.painel;
        let itens: Vec<EmojiUi> = p
            .achados
            .iter()
            .map(|i| EmojiUi { figura: p.figuras.get(*i).cloned().flatten().unwrap_or_default(), nome: emojis::todos()[*i].nome.into() })
            .collect();
        ui.set_emojis(ModelRc::new(VecModel::from(itens)));
        ui.set_painel(p.aberto as i32);
        ui.set_grupo(p.grupo as i32);
        ui.set_busca(p.busca.as_str().into());
        self.linhas_da_varredura();
    }

    pub fn abrir_painel(&mut self, ui: &App, como: Aberto) {
        if como != Aberto::Nao && self.painel.figuras.is_empty() {
            self.painel.figuras = vec![None; emojis::todos().len()];
            desenhar_todos();
        }
        if self.painel.aberto == Aberto::Nao {
            self.painel.grupo = self.cfg.recentes.is_empty() as usize;
        }
        // Na varredura a grade não dá para percorrer: abre direto a busca, que usa as teclas.
        self.painel.aberto = if como == Aberto::Grade && self.cfg.modo == 2 { Aberto::Busca } else { como };
        self.painel.busca.clear();
        self.listar_emojis(ui);
        self.mostrar(ui);
    }

    /// Tecla com a busca aberta. `false` = é dos botões do teclado e segue o caminho normal.
    pub fn tecla_da_busca(&mut self, ui: &App, k: &Tecla) -> bool {
        if self.painel.aberto != Aberto::Busca || matches!(k.papel, Papel::Acao(_)) {
            return false;
        }
        match k.papel {
            Papel::Letra => {
                let e = Estado { shift: false, caps: false, altgr: false };
                // Acento solto não faz falta: a busca ignora acentos.
                if let Some(s) = rotulos::sai(self.layout, k.sc, e).filter(|s| !s.morta && s.c.is_alphanumeric())
                    && self.painel.busca.chars().count() < 24
                {
                    self.painel.busca.push(s.c);
                }
            }
            Papel::Fixa("Espaço") if !self.painel.busca.is_empty() => self.painel.busca.push(' '),
            Papel::Fixa("Backspace") => {
                self.painel.busca.pop();
            }
            Papel::Fixa("Esc") => self.abrir_painel(ui, Aberto::Nao),
            _ => {}
        }
        self.listar_emojis(ui);
        self.mostrar(ui);
        true
    }
}

pub fn escolher_emoji(ui: &App, st: &E, i: usize) {
    let mut a = st.borrow_mut();
    let Some(e) = a.painel.achados.get(i).map(|i| &emojis::todos()[*i]) else { return };
    if a.cfg.som {
        som::clique();
    }
    let mut ev = a.mods.soltar();
    ev.extend(envio::texto(&emojis::escrito(e.c)));
    a.enviar(&ev);
    a.previsor.esquecer();
    // Como nas palavras: só fica guardado quando o Windows confirmou que o campo é de texto comum.
    if a.previsor.campo == Campo::Texto && a.cfg.aprender {
        a.cfg.recentes = std::iter::once(e.c).chain(a.cfg.recentes.chars().filter(|c| *c != e.c)).take(RECENTES).collect();
        let cfg = a.cfg.clone();
        a.mostrar(ui);
        drop(a);
        salvar(&cfg);
        return;
    }
    a.mostrar(ui);
}

pub fn botao(ui: &App, st: &E, n: usize) {
    match n - BOTAO {
        0 => {
            let como = if st.borrow().painel.aberto == Aberto::Nao { Aberto::Grade } else { Aberto::Nao };
            st.borrow_mut().abrir_painel(ui, como);
        }
        BUSCAR => st.borrow_mut().abrir_painel(ui, Aberto::Busca),
        APAGAR => {
            let mut a = st.borrow_mut();
            a.enviar(&toque(0x0E));
            a.previsor.esquecer();
            a.mostrar(ui);
        }
        OPCOES => abrir_opcoes(st),
        LAYOUT => {
            let mut a = st.borrow_mut();
            let Some(l) = rotulos::proximo(&rotulos::instalados(), a.layout) else { return };
            if fluent::em_teste() {
                a.layout = l;
                a.remontar(ui);
            } else {
                rotulos::pedir(l);
            }
        }
        g if g <= emojis::grupos().len() + 1 => {
            let mut a = st.borrow_mut();
            a.painel.grupo = g - 1;
            a.listar_emojis(ui);
        }
        _ => {}
    }
}

/// Tamanho da janela para cada desenho: (largura, altura, lado), em pontos; largura 0 = a tela toda.
pub fn medida(desenho: i32) -> (f32, f32, i32) {
    match desenho {
        1 => (980.0, 420.0, 0),
        2 => (460.0, 370.0, -1),
        3 => (460.0, 370.0, 1),
        4 => (0.0, 400.0, 0),
        _ => (1060.0, 360.0, 0),
    }
}

pub fn arrumar(ui: &App, c: &Config) {
    let Some(h) = janela::hwnd(ui.window()) else { return };
    let (l, a, lado) = medida(c.desenho);
    let k = ui.window().scale_factor() * c.tamanho as f32 / 100.0;
    janela::arrumar(h, (l * k).round() as i32, (a * k).round() as i32, lado);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medidas_por_desenho() {
        assert_eq!(medida(2).2, -1);
        assert_eq!(medida(3).2, 1);
        assert_eq!(medida(4).0, 0.0);
        // Nenhum passa de uma tela comum de 1366 pontos.
        assert!((0..5).all(|d| medida(d).0 <= 1100.0 && medida(d).1 >= 300.0));
    }
}
