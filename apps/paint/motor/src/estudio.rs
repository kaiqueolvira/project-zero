//! O editor em si, sem janela: ferramentas, seleção, formas e texto soltos, camadas e comandos.
//! A interface só repassa ponteiro e teclas e pergunta o que mudou.

use crate::caixa::{Alca, Caixa};
use crate::documento::Doc;
use crate::forma::{Desenho, Estilo, Forma, Tinta};
use crate::historico::Historico;
use crate::img::{NADA, diferenca, sobre};
use crate::pincel::{Pincel, Ponta, Traco};
use crate::selecao::Selecao;
use crate::texto::{Alinha, Editor, Fonte, Linha, Tecla, Tipografia, quebra};
use crate::{Img, Px, Ret, balde, tamanho_ok, transforma};
use serde::{Deserialize, Serialize};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ferramenta {
    Selecao,
    Laco,
    Lapis,
    Balde,
    Texto,
    Borracha,
    ContaGotas,
    Lupa,
    Pincel,
    Forma,
}

impl Ferramenta {
    pub const TODAS: [Ferramenta; 10] = [
        Ferramenta::Selecao,
        Ferramenta::Laco,
        Ferramenta::Lapis,
        Ferramenta::Pincel,
        Ferramenta::Balde,
        Ferramenta::Texto,
        Ferramenta::Borracha,
        Ferramenta::ContaGotas,
        Ferramenta::Forma,
        Ferramenta::Lupa,
    ];
    pub fn nome(self) -> &'static str {
        match self {
            Ferramenta::Selecao => "Seleção retangular",
            Ferramenta::Laco => "Seleção de forma livre",
            Ferramenta::Lapis => "Lápis",
            Ferramenta::Balde => "Preencher",
            Ferramenta::Texto => "Texto",
            Ferramenta::Borracha => "Borracha",
            Ferramenta::ContaGotas => "Conta-gotas",
            Ferramenta::Lupa => "Lupa",
            Ferramenta::Pincel => "Pincel",
            Ferramenta::Forma => "Formas",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Botao {
    Esq,
    Dir,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Giro {
    Direita,
    Esquerda,
    Meia,
    EspelhaH,
    EspelhaV,
}

/// Tudo que a pessoa ajusta e que fica guardado entre uma abertura e outra.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Opcoes {
    pub cor1: Px,
    pub cor2: Px,
    pub tam_lapis: i32,
    pub tam_pincel: i32,
    pub tam_borracha: i32,
    pub tam_forma: i32,
    /// 1 a 100 %.
    pub opacidade: i32,
    pub pincel: Pincel,
    pub forma: Forma,
    pub contorno: Estilo,
    pub interior: Estilo,
    /// 0 a 100 %.
    pub tolerancia: i32,
    pub sel_transparente: bool,
    pub borracha_cor2: bool,
    pub fonte: Fonte,
    pub alinha: Alinha,
    pub texto_opaco: bool,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            cor1: [0, 0, 0, 255],
            cor2: [255, 255, 255, 255],
            tam_lapis: 1,
            tam_pincel: 5,
            tam_borracha: 10,
            tam_forma: 3,
            opacidade: 100,
            pincel: Pincel::Pincel,
            forma: Forma::Retangulo,
            contorno: Estilo::Solido,
            interior: Estilo::Nenhum,
            tolerancia: 10,
            sel_transparente: false,
            borracha_cor2: false,
            fonte: Fonte { familia: "Segoe UI".into(), pt: 14., negrito: false, italico: false, sublinhado: false, tachado: false },
            alinha: Alinha::Esquerda,
            texto_opaco: false,
        }
    }
}

impl Opcoes {
    /// Valores lidos do disco podem estar fora da faixa.
    pub fn arruma(&mut self) {
        for t in [&mut self.tam_lapis, &mut self.tam_pincel, &mut self.tam_borracha, &mut self.tam_forma] {
            *t = (*t).clamp(1, TAM_MAX);
        }
        self.opacidade = self.opacidade.clamp(1, 100);
        self.tolerancia = self.tolerancia.clamp(0, 100);
        self.fonte.pt = if self.fonte.pt.is_finite() { self.fonte.pt.clamp(1., 500.) } else { 14. };
        self.cor1[3] = 255;
        self.cor2[3] = 255;
    }
    pub fn tam(&mut self, f: Ferramenta) -> Option<&mut i32> {
        match f {
            Ferramenta::Lapis => Some(&mut self.tam_lapis),
            Ferramenta::Pincel => Some(&mut self.tam_pincel),
            Ferramenta::Borracha => Some(&mut self.tam_borracha),
            Ferramenta::Forma => Some(&mut self.tam_forma),
            _ => None,
        }
    }
    fn opac(&self) -> u8 {
        (self.opacidade * 255 / 100) as u8
    }
    fn tinta(&self) -> Tinta {
        Tinta { contorno: self.contorno, interior: self.interior, cor1: self.cor1, cor2: self.cor2, tam: self.tam_forma as f32, opac: self.opac() }
    }
}

pub const TAM_MAX: i32 = 200;

/// Algo desenhado por cima da camada ativa que ainda não foi gravado nela.
enum Solto {
    Selecao { orig: Img, caixa: Caixa },
    Forma { d: Desenho, fase: Fase },
    Texto { caixa: Caixa, ed: Editor, linhas: Vec<Linha> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fase {
    /// Curva: faltam as duas dobras. Polígono: faltam vértices.
    Dobra(u8),
    Vertices,
    Pronta,
}

enum Acao {
    Traco(Box<Traco>),
    Retangulo((f32, f32)),
    Laco(Vec<(f32, f32)>),
    Alca { alca: Alca, de: (f32, f32), antes: Caixa, rastro: bool },
    NovaForma((f32, f32)),
    PontoForma(usize),
    NovoTexto((f32, f32)),
    CursorTexto,
}

/// O que a interface desenha por cima da imagem.
#[derive(Default)]
pub struct Marcas {
    /// Contornos tracejados: pontos e se fecham.
    pub linhas: Vec<(Vec<(f32, f32)>, bool)>,
    /// Contorno pela máscara (seleção parada).
    pub mascara: bool,
    pub alcas: Vec<(f32, f32)>,
    /// Cursor de texto: topo e altura.
    pub cursor: Option<((f32, f32), f32)>,
    pub marcados: Vec<Ret>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    Normal,
    Cruz,
    Mover,
    Texto,
    LesteOeste,
    NorteSul,
    /// Diagonal "\".
    Desce,
    /// Diagonal "/".
    Sobe,
    Girar,
}

pub struct Estudio {
    pub doc: Doc,
    pub op: Opcoes,
    hist: Historico,
    composto: Img,
    sujo: Ret,
    solto: Option<Solto>,
    solto_img: Option<(Img, i32, i32)>,
    mexeu: bool,
    pub selecao: Option<Selecao>,
    acao: Option<Acao>,
    ferr: Ferramenta,
    anterior: Ferramenta,
    tipos: Rc<dyn Tipografia>,
    pub zoom: f32,
    semente: u32,
    /// Traço reto com Shift: ponto inicial e eixo escolhido (`true` = horizontal).
    trava: Option<((f32, f32), Option<bool>)>,
    /// Aviso para a pessoa (a interface pega e mostra).
    pub aviso: Option<String>,
    /// Muda a cada passo gravado: a interface sabe quando refazer miniaturas.
    pub versao: u64,
}

const TELA_NOVA: (i32, i32) = (1152, 648);

impl Estudio {
    pub fn novo(tipos: Rc<dyn Tipografia>) -> Estudio {
        Estudio::com_doc(Doc::novo(TELA_NOVA.0, TELA_NOVA.1), tipos)
    }
    pub fn com_doc(mut doc: Doc, tipos: Rc<dyn Tipografia>) -> Estudio {
        let hist = Historico::novo(&mut doc);
        Estudio {
            composto: Img::nova(doc.w, doc.h, NADA),
            sujo: doc.ret(),
            doc,
            op: Opcoes::default(),
            hist,
            solto: None,
            solto_img: None,
            mexeu: false,
            selecao: None,
            acao: None,
            ferr: Ferramenta::Pincel,
            anterior: Ferramenta::Pincel,
            tipos,
            zoom: 1.,
            semente: 0x5EED,
            trava: None,
            aviso: None,
            versao: 1,
        }
    }
    /// Troca o documento (novo ou aberto), mantendo ferramenta e opções.
    pub fn troca_doc(&mut self, mut doc: Doc) {
        self.hist = Historico::novo(&mut doc);
        self.composto = Img::nova(doc.w, doc.h, NADA);
        self.sujo = doc.ret();
        self.doc = doc;
        self.solto = None;
        self.solto_img = None;
        self.selecao = None;
        self.acao = None;
        self.versao += 1;
    }

    // -------------------------------------------------------- estado

    pub fn ferramenta(&self) -> Ferramenta {
        self.ferr
    }
    pub fn escolhe(&mut self, f: Ferramenta) {
        if f == self.ferr {
            return;
        }
        self.assenta();
        if !matches!(f, Ferramenta::ContaGotas | Ferramenta::Lupa) {
            self.selecao = None;
        }
        if !matches!(self.ferr, Ferramenta::ContaGotas | Ferramenta::Lupa) {
            self.anterior = self.ferr;
        }
        self.ferr = f;
    }
    pub fn mudou(&self) -> bool {
        self.hist.mudou_desde_salvo() || (self.solto.is_some() && self.mexeu)
    }
    pub fn marca_salvo(&mut self) {
        self.hist.marca_salvo();
    }
    pub fn pode_desfazer(&self) -> bool {
        self.hist.pode_desfazer() || (self.solto.is_some() && self.mexeu)
    }
    pub fn pode_refazer(&self) -> bool {
        self.hist.pode_refazer() && self.solto.is_none()
    }
    pub fn ocupado(&self) -> bool {
        self.acao.is_some()
    }
    pub fn editando_texto(&self) -> bool {
        matches!(self.solto, Some(Solto::Texto { .. }))
    }
    /// Há uma seleção (parada ou solta)?
    pub fn tem_selecao(&self) -> bool {
        self.selecao.is_some() || matches!(self.solto, Some(Solto::Selecao { .. }))
    }
    pub fn tem_solto(&self) -> bool {
        self.solto.is_some()
    }
    /// Tamanho mostrado na barra de status: seleção, forma ou texto em curso.
    pub fn tamanho_marcado(&self) -> Option<(i32, i32)> {
        let c = |c: &Caixa| (c.w.round() as i32, c.h.round() as i32);
        match &self.solto {
            Some(Solto::Selecao { caixa, .. } | Solto::Texto { caixa, .. }) => Some(c(caixa)),
            Some(Solto::Forma { d, .. }) if d.por_pontos() => {
                let r = Ret::de_pontos(d.pts.iter().copied(), 0.);
                Some((r.w(), r.h()))
            }
            Some(Solto::Forma { d, .. }) => Some(c(&d.caixa)),
            None => self.selecao.as_ref().map(|s| (s.ret.w(), s.ret.h())),
        }
    }

    /// Recompõe o que mudou e devolve a região (em pixels da imagem).
    pub fn atualiza(&mut self) -> Ret {
        if (self.composto.w, self.composto.h) != (self.doc.w, self.doc.h) {
            self.composto = Img::nova(self.doc.w, self.doc.h, NADA);
            self.sujo = self.doc.ret();
        }
        let r = std::mem::take(&mut self.sujo).corta(self.doc.ret());
        self.doc.compor(&mut self.composto, r, self.solto_img.as_ref().map(|(i, x, y)| (i, *x, *y)));
        r
    }
    pub fn composto(&self) -> &Img {
        &self.composto
    }
    pub fn suja_tudo(&mut self) {
        self.sujo = self.doc.ret();
    }

    fn passo(&mut self) {
        if self.hist.registra(&mut self.doc) {
            self.versao += 1;
        }
    }
    fn pinta(&mut self, r: Ret) {
        self.doc.suja(r);
        self.sujo = self.sujo.une(r);
    }

    // -------------------------------------------------------- objeto solto

    fn troca_img(&mut self, nova: Option<(Img, i32, i32)>) {
        let ret = |o: &Option<(Img, i32, i32)>| o.as_ref().map_or(Ret::VAZIO, |(i, x, y)| Ret::novo(*x, *y, i.w, i.h));
        self.sujo = self.sujo.une(ret(&self.solto_img)).une(ret(&nova));
        self.solto_img = nova;
    }

    /// Redesenha o objeto solto. `rapido`: enquanto arrasta, sem suavizar.
    fn refaz_solto(&mut self, rapido: bool) {
        let tela = self.doc.ret();
        let nova = match &mut self.solto {
            None => None,
            Some(Solto::Forma { d, .. }) => d.rasteriza(&self.op.tinta(), tela),
            Some(Solto::Selecao { orig, caixa }) => {
                let (w, h) = ((caixa.w.round() as i32).max(1), (caixa.h.round() as i32).max(1));
                let mut i = if (w, h) == (orig.w, orig.h) { orig.clone() } else { transforma::redimensiona(orig, w, h, !rapido) };
                if self.op.sel_transparente {
                    let fora = self.op.cor2;
                    i.mapeia(|p| if diferenca(p, fora) == 0 { NADA } else { p });
                }
                if caixa.ang != 0. {
                    i = transforma::gira(&i, caixa.ang);
                }
                let (x, y) = ((caixa.cx - i.w as f32 / 2.).round() as i32, (caixa.cy - i.h as f32 / 2.).round() as i32);
                Some((i, x, y))
            }
            Some(Solto::Texto { caixa, ed, linhas }) => {
                let f = &self.op.fonte;
                let alt = self.tipos.altura(f).max(1);
                let w = (caixa.w.round() as i32).max(1);
                *linhas = quebra(&ed.texto, w - 2 * FOLGA_TEXTO, self.op.alinha, |s| self.tipos.avancos(f, s));
                // A caixa cresce para caber o texto; o topo fica no lugar.
                let precisa = (linhas.len() as i32 * alt + 2 * FOLGA_TEXTO) as f32;
                if caixa.h < precisa {
                    caixa.cy += (precisa - caixa.h) / 2.;
                    caixa.h = precisa;
                }
                let h = caixa.h.round() as i32;
                let (x, y) = caixa.canto();
                let (x, y) = (x.round() as i32, y.round() as i32);
                // Só o pedaço que cai na tela é desenhado.
                let r = Ret::novo(x, y, w, h).corta(tela);
                if r.vazio() || (ed.texto.is_empty() && !self.op.texto_opaco) {
                    None
                } else {
                    let ls: Vec<_> = linhas
                        .iter()
                        .enumerate()
                        .map(|(i, l)| (ed.texto[l.ini..l.fim].iter().collect(), x - r.x0 + FOLGA_TEXTO + l.x, y - r.y0 + FOLGA_TEXTO + i as i32 * alt))
                        .collect();
                    let m = self.tipos.mascara(f, &ls, r.w(), r.h());
                    let fundo = if self.op.texto_opaco { self.op.cor2 } else { NADA };
                    let mut i = Img::nova(r.w(), r.h(), fundo);
                    i.px.iter_mut().zip(m).for_each(|(p, c)| *p = sobre(*p, self.op.cor1, c));
                    Some((i, r.x0, r.y0))
                }
            }
        };
        self.troca_img(nova);
    }

    /// Chame depois de mexer em `op`: o objeto solto acompanha na hora.
    pub fn opcoes_mudaram(&mut self) {
        if self.solto.is_some() {
            self.refaz_solto(false);
        }
    }

    /// Grava o objeto solto na camada. Devolve a área que ele ocupava.
    pub fn assenta(&mut self) -> Option<Ret> {
        self.termina_acao();
        let s = self.solto.take()?;
        if let Solto::Forma { d, fase: Fase::Vertices } = &s
            && d.pts.len() < 2
        {
            self.troca_img(None);
            return None;
        }
        let area = match &s {
            Solto::Selecao { caixa, .. } | Solto::Texto { caixa, .. } => caixa.ret(),
            Solto::Forma { .. } => Ret::VAZIO,
        };
        if let Some((i, x, y)) = self.solto_img.take() {
            let r = self.doc.camada_mut().img.sobrepoe(&i, x, y, 255);
            self.sujo = self.sujo.une(Ret::novo(x, y, i.w, i.h));
            self.pinta(r);
        }
        self.passo();
        Some(area)
    }

    /// Joga fora o que está em andamento e não foi gravado.
    fn descarta(&mut self) {
        self.acao = None;
        self.solto = None;
        self.troca_img(None);
        let r = self.hist.restaura(&mut self.doc);
        self.sujo = self.sujo.une(r);
    }

    /// Levanta a seleção: os pixels saem da camada e ficam soltos.
    fn ergue(&mut self) -> bool {
        if matches!(self.solto, Some(Solto::Selecao { .. })) {
            return true;
        }
        let Some(s) = self.selecao.take() else { return false };
        let orig = s.extrai(&self.doc.camada().img);
        s.limpa(&mut self.doc.camada_mut().img);
        self.pinta(s.ret);
        self.solto = Some(Solto::Selecao { orig, caixa: Caixa::de_ret(s.ret) });
        self.mexeu = false;
        self.refaz_solto(false);
        true
    }

    fn caixa(&self) -> Option<Caixa> {
        match &self.solto {
            Some(Solto::Selecao { caixa, .. } | Solto::Texto { caixa, .. }) => Some(*caixa),
            Some(Solto::Forma { d, fase: Fase::Pronta }) if !d.por_pontos() => Some(d.caixa),
            Some(_) => None,
            None => self.selecao.as_ref().map(|s| Caixa::de_ret(s.ret)),
        }
    }
    fn tol(&self) -> f32 {
        8. / self.zoom
    }
    fn braco(&self) -> Option<f32> {
        (!self.editando_texto()).then_some(26. / self.zoom)
    }

    pub fn cursor(&self, p: (f32, f32)) -> Cursor {
        if let Some(Solto::Forma { d, fase }) = &self.solto
            && d.por_pontos()
            && *fase == Fase::Pronta
            && d.pts.iter().any(|q| (q.0 - p.0).hypot(q.1 - p.1) <= self.tol())
        {
            return Cursor::Mover;
        }
        if let Some(c) = self.caixa().filter(|_| self.solto.is_some() || matches!(self.ferr, Ferramenta::Selecao | Ferramenta::Laco)) {
            match c.pega(p, self.tol(), self.braco()) {
                Some(Alca::Gira) => return Cursor::Girar,
                Some(Alca::Borda(x, y)) => {
                    // A direção na tela depende do giro da caixa.
                    let a = (y as f32).atan2(x as f32) + c.ang;
                    let n = (a / std::f32::consts::FRAC_PI_4).round() as i32;
                    return [Cursor::LesteOeste, Cursor::Desce, Cursor::NorteSul, Cursor::Sobe][n.rem_euclid(4) as usize];
                }
                Some(Alca::Dentro) => {
                    let miolo = self.editando_texto() && !self.na_borda(&c, p);
                    return if miolo { Cursor::Texto } else { Cursor::Mover };
                }
                None => {}
            }
        }
        match self.ferr {
            Ferramenta::Texto => Cursor::Texto,
            _ => Cursor::Cruz,
        }
    }
    fn na_borda(&self, c: &Caixa, p: (f32, f32)) -> bool {
        let (x, y) = c.dentro(p);
        let t = 4. / self.zoom;
        c.w / 2. - x.abs() < t || c.h / 2. - y.abs() < t
    }

    pub fn marcas(&self) -> Marcas {
        let mut m = Marcas::default();
        match &self.acao {
            Some(Acao::Laco(p)) => {
                m.linhas.push((p.clone(), false));
                return m;
            }
            Some(Acao::NovoTexto(_)) => return m,
            _ => {}
        }
        let caixa = |m: &mut Marcas, c: &Caixa, gira: Option<f32>| {
            m.linhas.push((c.cantos().to_vec(), true));
            m.alcas.extend(c.alcas(gira).into_iter().map(|a| a.1));
        };
        match &self.solto {
            None => {
                if let Some(s) = &self.selecao {
                    m.mascara = true;
                    if !matches!(self.acao, Some(Acao::Retangulo(_))) {
                        m.alcas.extend(Caixa::de_ret(s.ret).alcas(self.braco()).into_iter().map(|a| a.1));
                    }
                }
            }
            Some(Solto::Selecao { caixa: c, .. }) => caixa(&mut m, c, self.braco()),
            Some(Solto::Forma { d, fase }) => {
                if d.por_pontos() {
                    m.alcas.extend(d.pts.iter().copied());
                } else if *fase == Fase::Pronta {
                    caixa(&mut m, &d.caixa, self.braco());
                }
            }
            Some(Solto::Texto { caixa: c, ed, linhas }) => {
                caixa(&mut m, c, None);
                let alt = self.tipos.altura(&self.op.fonte).max(1);
                let (x, y) = c.canto();
                let (x, y) = (x.round() as i32 + FOLGA_TEXTO, y.round() as i32 + FOLGA_TEXTO);
                if let Some(l) = linhas.get(ed.linha(linhas)) {
                    let i = ed.linha(linhas) as i32;
                    let cx = l.xs[(ed.cursor - l.ini).min(l.xs.len() - 1)];
                    m.cursor = Some((((x + l.x + cx) as f32, (y + i * alt) as f32), alt as f32));
                }
                let (a, b) = ed.selecao();
                for (i, l) in linhas.iter().enumerate().filter(|(_, l)| a < b && l.ini < b && l.fim >= a) {
                    let (p, q) = (a.max(l.ini) - l.ini, b.min(l.fim) - l.ini);
                    let fim = l.xs[q] + if b > l.fim { 4 } else { 0 };
                    m.marcados.push(Ret { x0: x + l.x + l.xs[p], y0: y + i as i32 * alt, x1: x + l.x + fim, y1: y + (i as i32 + 1) * alt });
                }
            }
        }
        m
    }

    // -------------------------------------------------------- ponteiro

    /// Botão apertado em `p` (coordenadas da imagem).
    pub fn aperta(&mut self, p: (f32, f32), b: Botao, m: Mods) {
        self.termina_acao();
        let tol = self.tol();
        // 1) objeto solto ou seleção: alças e miolo
        if let Some(Solto::Forma { d, fase }) = &mut self.solto {
            match *fase {
                Fase::Dobra(n) => {
                    let (i, f) = (d.pts[1], d.pts[2]);
                    d.pts[1] = if n == 0 { p } else { i };
                    d.pts[2] = if n == 0 { p } else { f };
                    if n == 1 {
                        d.pts[2] = p;
                    }
                    self.acao = Some(Acao::PontoForma(if n == 0 { usize::MAX } else { 2 }));
                    self.refaz_solto(true);
                    return;
                }
                Fase::Vertices => {
                    let q = d.pts[0];
                    if d.pts.len() > 2 && (q.0 - p.0).hypot(q.1 - p.1) <= tol {
                        self.fecha_poligono();
                        return;
                    }
                    let ant = d.pts[d.pts.len() - 1];
                    d.pts.push(if m.shift { trava45(ant, p) } else { p });
                    self.acao = Some(Acao::PontoForma(d.pts.len() - 1));
                    self.refaz_solto(true);
                    return;
                }
                Fase::Pronta if d.por_pontos() => {
                    if let Some(i) = d.pts.iter().position(|q| (q.0 - p.0).hypot(q.1 - p.1) <= tol) {
                        self.acao = Some(Acao::PontoForma(i));
                        return;
                    }
                }
                Fase::Pronta => {}
            }
        }
        let usa_sel = matches!(self.ferr, Ferramenta::Selecao | Ferramenta::Laco);
        if b == Botao::Esq
            && (self.solto.is_some() || usa_sel)
            && let Some(c) = self.caixa()
            && let Some(alca) = c.pega(p, tol, self.braco())
        {
            if let Some(Solto::Texto { ed, linhas, .. }) = &mut self.solto
                && alca == Alca::Dentro
                && {
                    let (x, y) = c.dentro(p);
                    let t = 4. / self.zoom;
                    c.w / 2. - x.abs() >= t && c.h / 2. - y.abs() >= t
                }
            {
                ed.cursor = pos_texto(&c, ed, linhas, self.tipos.altura(&self.op.fonte), p);
                if !m.shift {
                    ed.ancora = ed.cursor;
                }
                self.acao = Some(Acao::CursorTexto);
                return;
            }
            if usa_sel {
                self.ergue();
            }
            // Ctrl deixa uma cópia no lugar; Shift deixa um rastro.
            let sel = matches!(self.solto, Some(Solto::Selecao { .. })) && alca == Alca::Dentro;
            if sel && (m.ctrl || m.shift) {
                self.carimba();
            }
            self.acao = Some(Acao::Alca { alca, de: p, antes: c, rastro: sel && m.shift });
            return;
        }
        if self.solto.is_some() {
            let texto = self.editando_texto();
            self.assenta();
            if texto {
                return;
            }
        }
        // 2) a ferramenta
        let cor = if b == Botao::Esq { self.op.cor1 } else { self.op.cor2 };
        if !self.doc.camada().visivel && !matches!(self.ferr, Ferramenta::ContaGotas | Ferramenta::Lupa) {
            self.aviso = Some("A camada escolhida está escondida. Mostre-a para desenhar nela.".into());
            return;
        }
        let px = (p.0.floor() as i32, p.1.floor() as i32);
        match self.ferr {
            Ferramenta::Selecao => {
                self.selecao = None;
                self.acao = Some(Acao::Retangulo(p));
            }
            Ferramenta::Laco => {
                self.selecao = None;
                self.acao = Some(Acao::Laco(vec![p]));
            }
            Ferramenta::Lapis | Ferramenta::Pincel | Ferramenta::Borracha => {
                let (ponta, cor, tam) = match self.ferr {
                    Ferramenta::Lapis => (Ponta::Lapis, cor, self.op.tam_lapis),
                    Ferramenta::Pincel => (Ponta::Pincel(self.op.pincel), cor, self.op.tam_pincel),
                    _ if b == Botao::Dir => (Ponta::Troca(self.op.cor1), self.op.cor2, self.op.tam_borracha),
                    _ if self.op.borracha_cor2 => (Ponta::BorrachaCor, self.op.cor2, self.op.tam_borracha),
                    _ => (Ponta::Borracha, NADA, self.op.tam_borracha),
                };
                let opac = if self.ferr == Ferramenta::Borracha { 255 } else { self.op.opac() };
                self.semente = self.semente.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let mut t = Box::new(Traco::novo(ponta, cor, tam as f32, opac, self.doc.w, self.doc.h, self.semente));
                let r = t.ponto(&mut self.doc.camada_mut().img, p.0, p.1);
                self.pinta(r);
                self.trava = m.shift.then_some((p, None));
                self.acao = Some(Acao::Traco(t));
            }
            Ferramenta::Balde => {
                let tol = (self.op.tolerancia * 255 / 100) as u8;
                let o = self.op.opac();
                let r = balde::preenche(&mut self.doc.camada_mut().img, px.0, px.1, cor, tol, o);
                self.pinta(r);
                self.passo();
            }
            Ferramenta::ContaGotas => {
                self.atualiza();
                let c = self.composto.em(px.0, px.1);
                if self.doc.ret().contem(px.0, px.1) {
                    let c = sobre(self.doc.fundo.cor, c, 255);
                    if b == Botao::Esq { self.op.cor1 = c } else { self.op.cor2 = c }
                    self.escolhe(self.anterior);
                }
            }
            Ferramenta::Lupa => {}
            Ferramenta::Forma => {
                let f = self.op.forma;
                let pts = match f {
                    Forma::Linha | Forma::Poligono => vec![p, p],
                    Forma::Curva => vec![p; 4],
                    _ => vec![],
                };
                let d = Desenho { forma: f, caixa: Caixa::de_cantos(p, p), pts, fechado: f != Forma::Poligono, trocado: b == Botao::Dir };
                self.solto = Some(Solto::Forma { d, fase: Fase::Pronta });
                self.mexeu = false;
                self.acao = Some(Acao::NovaForma(p));
            }
            Ferramenta::Texto => {
                if b == Botao::Esq {
                    self.acao = Some(Acao::NovoTexto(p));
                }
            }
        }
    }

    pub fn arrasta(&mut self, p: (f32, f32), m: Mods) {
        let tela = self.doc.ret();
        match &mut self.acao {
            None => {}
            Some(Acao::Traco(t)) => {
                // Shift: traço reto, na horizontal ou na vertical do ponto em que ele foi apertado.
                let p = match (m.shift, self.trava) {
                    (false, _) => {
                        self.trava = None;
                        p
                    }
                    (true, None) => {
                        self.trava = Some((p, None));
                        p
                    }
                    (true, Some((i, eixo))) => {
                        let (dx, dy) = ((p.0 - i.0).abs(), (p.1 - i.1).abs());
                        let eixo = eixo.or((dx.max(dy) > 3.).then_some(dx >= dy));
                        self.trava = Some((i, eixo));
                        match eixo {
                            Some(true) => (p.0, i.1),
                            Some(false) => (i.0, p.1),
                            None => i,
                        }
                    }
                };
                let r = t.ponto(&mut self.doc.camada_mut().img, p.0, p.1);
                self.pinta(r);
            }
            Some(Acao::Retangulo(i)) => {
                let i = *i;
                let p = if m.shift { quadra(i, p) } else { p };
                self.selecao = Selecao::de_ret(entre(i, p), tela);
            }
            Some(Acao::Laco(v)) => {
                if v.last() != Some(&p) {
                    v.push(p);
                }
            }
            Some(Acao::Alca { alca, de, antes, rastro }) => {
                let (alca, rastro) = (*alca, *rastro);
                let texto = matches!(self.solto, Some(Solto::Texto { .. }));
                let mut n = antes.arrasta(alca, *de, p, m.shift && alca != Alca::Dentro);
                if alca == Alca::Dentro {
                    // Move em pixels inteiros, para não borrar nem desalinhar.
                    n.cx = antes.cx + (p.0 - de.0).round();
                    n.cy = antes.cy + (p.1 - de.1).round();
                } else if alca != Alca::Gira && n.ang == 0. {
                    // Bordas em pixels inteiros.
                    let (a, b) = (n.cantos()[0], n.cantos()[2]);
                    let (a, b) = ((a.0.round(), a.1.round()), (b.0.round(), b.1.round()));
                    n = Caixa::de_cantos(a, (b.0.max(a.0 + 1.), b.1.max(a.1 + 1.)));
                }
                if texto {
                    n.w = n.w.max(20.);
                }
                match &mut self.solto {
                    Some(Solto::Selecao { caixa, .. } | Solto::Texto { caixa, .. }) => *caixa = n,
                    Some(Solto::Forma { d, .. }) => d.caixa = n,
                    None => {}
                }
                self.mexeu = true;
                if alca == Alca::Dentro && matches!(self.solto, Some(Solto::Selecao { .. })) {
                    self.reposiciona();
                    if rastro {
                        self.carimba();
                    }
                } else {
                    self.refaz_solto(true);
                }
            }
            Some(Acao::NovaForma(i)) => {
                let i = *i;
                if let Some(Solto::Forma { d, .. }) = &mut self.solto {
                    if d.por_pontos() {
                        let q = if m.shift { trava45(i, p) } else { p };
                        match d.forma {
                            Forma::Curva => {
                                let k = |t: f32| (i.0 + (q.0 - i.0) * t, i.1 + (q.1 - i.1) * t);
                                d.pts = vec![i, k(1. / 3.), k(2. / 3.), q];
                            }
                            _ => d.pts[1] = q,
                        }
                    } else {
                        let r = entre(i, if m.shift { quadra(i, p) } else { p });
                        d.caixa = Caixa::de_ret(Ret::novo(r.x0, r.y0, r.w().max(1), r.h().max(1)));
                    }
                }
                self.mexeu = true;
                self.refaz_solto(true);
            }
            Some(Acao::PontoForma(k)) => {
                let k = *k;
                if let Some(Solto::Forma { d, .. }) = &mut self.solto {
                    if k == usize::MAX {
                        d.pts[1] = p;
                        d.pts[2] = p;
                    } else {
                        let viz = if d.forma == Forma::Linha { d.pts[1 - k] } else { d.pts[k.saturating_sub(1)] };
                        d.pts[k] = if m.shift && d.forma != Forma::Curva { trava45(viz, p) } else { p };
                    }
                }
                self.mexeu = true;
                self.refaz_solto(true);
            }
            Some(Acao::NovoTexto(_)) => {}
            Some(Acao::CursorTexto) => {
                if let Some(Solto::Texto { caixa, ed, linhas }) = &mut self.solto {
                    ed.cursor = pos_texto(caixa, ed, linhas, self.tipos.altura(&self.op.fonte), p);
                }
            }
        }
    }

    pub fn solta(&mut self, p: (f32, f32), m: Mods) {
        self.arrasta(p, m);
        match self.acao.take() {
            Some(a @ Acao::Traco(_)) => {
                self.acao = Some(a);
                self.termina_acao();
            }
            Some(Acao::Laco(v)) => self.selecao = Selecao::de_pontos(&v, self.doc.ret()),
            Some(Acao::Alca { alca, .. }) => {
                if alca != Alca::Dentro || matches!(self.solto, Some(Solto::Forma { .. })) {
                    self.refaz_solto(false);
                }
            }
            Some(Acao::NovaForma(i)) => {
                let pequena = (p.0 - i.0).abs().max((p.1 - i.1).abs()) < 1.5;
                if let Some(Solto::Forma { d, fase }) = &mut self.solto {
                    *fase = match d.forma {
                        Forma::Curva => Fase::Dobra(0),
                        Forma::Poligono => Fase::Vertices,
                        _ => Fase::Pronta,
                    };
                    if pequena {
                        // Clique sem arrastar não cria nada.
                        self.solto = None;
                        self.troca_img(None);
                    } else {
                        self.refaz_solto(false);
                    }
                }
            }
            Some(Acao::PontoForma(_)) => {
                if let Some(Solto::Forma { fase, .. }) = &mut self.solto {
                    *fase = match *fase {
                        Fase::Dobra(0) => Fase::Dobra(1),
                        Fase::Dobra(_) => Fase::Pronta,
                        f => f,
                    };
                }
                self.refaz_solto(false);
            }
            Some(Acao::NovoTexto(i)) => {
                let r = entre(i, p);
                let alt = self.tipos.altura(&self.op.fonte) + 2 * FOLGA_TEXTO;
                let caixa = if r.w() < 12 {
                    let sobra = self.doc.w - i.0 as i32;
                    let larg = (self.op.fonte.px() * 14.).max(120.) as i32;
                    Caixa::de_ret(Ret::novo(i.0 as i32, i.1 as i32 - alt / 2, larg.min(sobra.max(60)), alt))
                } else {
                    Caixa::de_ret(Ret::novo(r.x0, r.y0, r.w().max(20), r.h().max(alt)))
                };
                self.solto = Some(Solto::Texto { caixa, ed: Editor::default(), linhas: vec![] });
                self.mexeu = false;
                self.refaz_solto(false);
            }
            Some(Acao::Retangulo(_) | Acao::CursorTexto) | None => {}
        }
    }

    /// Clique duplo: fecha o polígono ou escolhe a palavra.
    pub fn duplo(&mut self) {
        if matches!(self.solto, Some(Solto::Forma { fase: Fase::Vertices, .. })) {
            self.fecha_poligono();
        } else if let Some(Solto::Texto { ed, linhas, .. }) = &mut self.solto {
            ed.tecla(Tecla::Direita, false, true, linhas);
            ed.tecla(Tecla::Esquerda, true, true, linhas);
        }
    }

    /// Fecha um polígono aberto (clique duplo, clique no começo ou Enter).
    pub fn fecha_poligono(&mut self) {
        self.acao = None;
        if let Some(Solto::Forma { d, fase }) = &mut self.solto
            && *fase == Fase::Vertices
        {
            d.pts.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1.);
            *fase = Fase::Pronta;
            if d.pts.len() > 2 {
                d.fecha_poligono();
            }
        }
        self.refaz_solto(false);
    }

    fn termina_acao(&mut self) {
        match self.acao.take() {
            Some(Acao::Traco(mut t)) => {
                let r = t.termina(&mut self.doc.camada_mut().img);
                self.pinta(r);
                self.passo();
            }
            Some(Acao::Laco(v)) => self.selecao = Selecao::de_pontos(&v, self.doc.ret()),
            _ => {}
        }
    }

    /// Spray com o ponteiro parado. Devolve se há o que redesenhar.
    pub fn tique(&mut self) -> bool {
        if let Some(Acao::Traco(t)) = &mut self.acao
            && t.e_spray()
        {
            let r = t.jato(&mut self.doc.camada_mut().img);
            self.pinta(r);
            return true;
        }
        false
    }

    fn reposiciona(&mut self) {
        let (Some(Solto::Selecao { caixa, .. }), Some((i, x, y))) = (&self.solto, &mut self.solto_img) else { return };
        let r = Ret::novo(*x, *y, i.w, i.h);
        (*x, *y) = ((caixa.cx - i.w as f32 / 2.).round() as i32, (caixa.cy - i.h as f32 / 2.).round() as i32);
        self.sujo = self.sujo.une(r).une(Ret::novo(*x, *y, i.w, i.h));
    }

    /// Grava uma cópia do que está solto sem soltá-lo.
    fn carimba(&mut self) {
        if let Some((i, x, y)) = self.solto_img.take() {
            let r = self.doc.camada_mut().img.sobrepoe(&i, x, y, 255);
            self.solto_img = Some((i, x, y));
            self.pinta(r);
            self.mexeu = true;
        }
    }

    // -------------------------------------------------------- texto

    /// Aplica uma mudança no texto em edição; `false` se não há texto aberto.
    pub fn no_texto(&mut self, f: impl FnOnce(&mut Editor, &[Linha])) -> bool {
        let Some(Solto::Texto { ed, linhas, .. }) = &mut self.solto else { return false };
        let antes = ed.texto.len();
        let marcado = ed.selecao();
        f(ed, linhas);
        if ed.texto.len() != antes || marcado.0 != marcado.1 {
            self.mexeu = true;
        }
        self.refaz_solto(false);
        true
    }
    pub fn texto_marcado(&self) -> Option<String> {
        match &self.solto {
            Some(Solto::Texto { ed, .. }) => Some(ed.selecionado()),
            _ => None,
        }
    }

    // -------------------------------------------------------- comandos

    pub fn desfaz(&mut self) {
        let em_curso = self.acao.is_some() || (self.solto.is_some() && self.mexeu);
        if self.acao.is_some() || self.solto.is_some() {
            self.descarta();
        }
        self.selecao = None;
        self.versao += 1;
        if em_curso {
            return;
        }
        if let Some(r) = self.hist.desfaz(&mut self.doc) {
            self.sujo = self.sujo.une(r);
        }
        self.confere_leitura();
    }
    fn confere_leitura(&mut self) {
        if self.hist.falhou() {
            self.aviso = Some("Parte deste passo estava no disco e não pôde ser lida. Confira a imagem antes de salvar.".into());
        }
    }
    pub fn refaz(&mut self) {
        if self.solto.is_some() || self.acao.is_some() {
            return;
        }
        self.selecao = None;
        self.versao += 1;
        if let Some(r) = self.hist.refaz(&mut self.doc) {
            self.sujo = self.sujo.une(r);
        }
        self.confere_leitura();
    }
    /// Esc: desiste da forma/texto/traço; a seleção é solta onde está.
    pub fn esc(&mut self) {
        match self.solto {
            Some(Solto::Selecao { .. }) => {
                self.assenta();
            }
            Some(_) => self.descarta(),
            None if self.acao.is_some() => self.descarta(),
            None => {}
        }
        self.acao = None;
        self.selecao = None;
    }
    pub fn seleciona_tudo(&mut self) {
        if self.no_texto(|e, _| e.seleciona_tudo()) {
            return;
        }
        self.assenta();
        if !matches!(self.ferr, Ferramenta::Selecao | Ferramenta::Laco) {
            self.escolhe(Ferramenta::Selecao);
        }
        self.selecao = Selecao::de_ret(self.doc.ret(), self.doc.ret());
    }
    pub fn inverte_selecao(&mut self) {
        let solta = matches!(self.solto, Some(Solto::Selecao { .. }));
        if let Some(r) = self.assenta().filter(|_| solta) {
            self.selecao = Selecao::de_ret(r, self.doc.ret());
        }
        self.selecao = match self.selecao.take() {
            Some(s) => s.inverte(self.doc.ret()),
            None => Selecao::de_ret(self.doc.ret(), self.doc.ret()),
        };
        if !matches!(self.ferr, Ferramenta::Selecao | Ferramenta::Laco) {
            self.ferr = Ferramenta::Selecao;
        }
    }
    /// Imagem para a área de transferência.
    pub fn copia(&mut self) -> Option<Img> {
        let mut i = match (&self.solto, &self.selecao) {
            (Some(Solto::Selecao { .. }), _) => self.solto_img.as_ref()?.0.clone(),
            (None, Some(s)) => s.extrai(&self.doc.camada().img),
            _ => return None,
        };
        // Com uma camada só, o papel branco vai junto, como no Paint clássico.
        if self.doc.camadas.len() == 1 && self.doc.fundo.visivel {
            let f = self.doc.fundo.cor;
            match &self.selecao {
                Some(s) if s.mask.is_some() => {
                    let r = s.ret;
                    for y in 0..i.h {
                        for x in 0..i.w {
                            if s.contem(x + r.x0, y + r.y0) {
                                let c = i.em(x, y);
                                i.poe(x, y, sobre(f, c, 255));
                            }
                        }
                    }
                }
                Some(_) => i.mapeia(|p| sobre(f, p, 255)),
                None => {}
            }
        }
        Some(i)
    }
    pub fn exclui(&mut self) -> bool {
        match (&self.solto, &self.selecao) {
            (Some(Solto::Texto { .. }), _) => return self.no_texto(|e, l| e.tecla(Tecla::Deleta, false, false, l)),
            (Some(Solto::Forma { .. }), _) => self.descarta(),
            (Some(Solto::Selecao { .. }), _) => {
                self.solto = None;
                self.troca_img(None);
                self.passo();
            }
            (None, Some(_)) => {
                if let Some(s) = self.selecao.take() {
                    s.limpa(&mut self.doc.camada_mut().img);
                    self.pinta(s.ret);
                    self.passo();
                }
            }
            _ => return false,
        }
        true
    }
    /// Cola uma imagem solta com o canto em `em`; a tela cresce se for preciso.
    pub fn cola(&mut self, img: Img, em: (i32, i32)) -> Result<(), String> {
        self.assenta();
        self.selecao = None;
        if !self.doc.camada().visivel {
            return Err("A camada escolhida está escondida. Mostre-a para colar nela.".into());
        }
        let (w, h) = (self.doc.w.max(img.w), self.doc.h.max(img.h));
        if (w, h) != (self.doc.w, self.doc.h) {
            self.redimensiona_tela(w, h)?;
        }
        let x = em.0.clamp(0, w - img.w);
        let y = em.1.clamp(0, h - img.h);
        self.ferr = Ferramenta::Selecao;
        self.solto = Some(Solto::Selecao { caixa: Caixa::de_ret(Ret::novo(x, y, img.w, img.h)), orig: img });
        self.mexeu = true;
        self.refaz_solto(false);
        Ok(())
    }
    /// Setas do teclado: move o objeto solto ou a seleção.
    pub fn empurra(&mut self, dx: i32, dy: i32) -> bool {
        if self.solto.is_none() && !self.ergue() {
            return false;
        }
        match &mut self.solto {
            Some(Solto::Selecao { caixa, .. } | Solto::Texto { caixa, .. }) => {
                caixa.cx += dx as f32;
                caixa.cy += dy as f32;
            }
            Some(Solto::Forma { d, .. }) => {
                d.caixa.cx += dx as f32;
                d.caixa.cy += dy as f32;
                if d.por_pontos() {
                    d.pts.iter_mut().for_each(|p| *p = (p.0 + dx as f32, p.1 + dy as f32));
                }
            }
            None => {}
        }
        self.mexeu = true;
        if matches!(self.solto, Some(Solto::Selecao { .. })) { self.reposiciona() } else { self.refaz_solto(false) }
        true
    }

    /// Prepara a seleção (ou a forma solta) para girar/esticar como imagem.
    fn como_imagem(&mut self) -> bool {
        if matches!(self.solto, Some(Solto::Forma { .. })) {
            if let Some((i, x, y)) = self.solto_img.clone() {
                self.solto = Some(Solto::Selecao { caixa: Caixa::de_ret(Ret::novo(x, y, i.w, i.h)), orig: i });
                return true;
            }
            self.descarta();
        }
        if self.editando_texto() {
            self.assenta();
        }
        self.ergue()
    }

    pub fn gira(&mut self, g: Giro) {
        let f = match g {
            Giro::Direita => transforma::gira90,
            Giro::Esquerda => transforma::gira270,
            Giro::Meia => transforma::gira180,
            Giro::EspelhaH => transforma::espelha_h,
            Giro::EspelhaV => transforma::espelha_v,
        };
        if self.como_imagem() {
            if let Some(Solto::Selecao { orig, caixa }) = &mut self.solto {
                *orig = f(orig);
                match g {
                    Giro::Direita | Giro::Esquerda => std::mem::swap(&mut caixa.w, &mut caixa.h),
                    Giro::EspelhaH | Giro::EspelhaV => caixa.ang = -caixa.ang,
                    Giro::Meia => {}
                }
            }
            self.mexeu = true;
            self.refaz_solto(false);
        } else {
            self.doc.todas(f);
            if matches!(g, Giro::Direita | Giro::Esquerda) {
                self.doc.dpi = (self.doc.dpi.1, self.doc.dpi.0);
            }
            self.passo();
            self.suja_tudo();
        }
    }

    /// Tamanho do que "Redimensionar" vai mudar: a seleção ou a imagem.
    pub fn alvo(&self) -> (i32, i32) {
        self.tamanho_marcado().filter(|_| self.tem_selecao()).unwrap_or((self.doc.w, self.doc.h))
    }

    /// Redimensionar, inclinar e girar (graus) a seleção ou a imagem inteira.
    pub fn redimensiona(&mut self, w: i32, h: i32, incl: (f32, f32), graus: f32, suave: bool) -> Result<(), String> {
        tamanho_ok(w as i64, h as i64)?;
        let (w2, h2) = transforma::tamanho_inclinado(w, h, incl.0, incl.1);
        tamanho_ok(w2, h2)?;
        let ang = graus.to_radians();
        let g = transforma::tamanho_girado(w2 as i32, h2 as i32, ang);
        tamanho_ok(g.0 as i64, g.1 as i64)?;
        let f = move |i: &Img| {
            let mut n = transforma::redimensiona(i, w, h, suave);
            if incl != (0., 0.) {
                n = transforma::inclina(&n, incl.0, incl.1);
            }
            if graus.rem_euclid(360.) != 0. {
                n = transforma::gira(&n, ang);
            }
            n
        };
        if self.tem_selecao() && self.como_imagem() {
            if let Some(Solto::Selecao { orig, caixa }) = &mut self.solto {
                let (x, y) = caixa.canto();
                *orig = f(orig);
                *caixa = Caixa { ang: caixa.ang, ..Caixa::de_ret(Ret::novo(x.round() as i32, y.round() as i32, orig.w, orig.h)) };
            }
            self.mexeu = true;
            self.refaz_solto(false);
        } else {
            self.assenta();
            self.doc.todas(f);
            self.selecao = None;
            self.passo();
            self.suja_tudo();
        }
        Ok(())
    }

    /// Muda o tamanho do papel (alças da tela e Propriedades): corta ou aumenta à direita e embaixo.
    pub fn redimensiona_tela(&mut self, w: i32, h: i32) -> Result<(), String> {
        tamanho_ok(w as i64, h as i64)?;
        self.assenta();
        if (w, h) != (self.doc.w, self.doc.h) {
            self.selecao = None;
            self.doc.todas(|i| i.recorte(Ret::novo(0, 0, w, h)));
            self.passo();
            self.suja_tudo();
        }
        Ok(())
    }
    pub fn define_dpi(&mut self, d: f32) {
        self.doc.dpi = (d, d);
        self.passo();
    }

    /// Corta a imagem na seleção (em todas as camadas).
    pub fn corta(&mut self) -> bool {
        let livre = match &self.solto {
            Some(Solto::Selecao { .. }) => None,
            _ => self.selecao.clone(),
        };
        let r = match (&self.solto, &livre) {
            (Some(Solto::Selecao { .. }), _) => self.assenta(),
            (_, Some(s)) => Some(s.ret),
            _ => None,
        };
        let Some(r) = r.map(|r| r.corta(self.doc.ret())).filter(|r| !r.vazio()) else { return false };
        self.assenta();
        self.selecao = None;
        if let Some(s) = livre.filter(|s| s.mask.is_some()) {
            let i = s.extrai(&self.doc.camada().img);
            let ativa = self.doc.ativa;
            self.doc.todas(|c| c.recorte(r));
            self.doc.camadas[ativa].img = i;
        } else {
            self.doc.todas(|i| i.recorte(r));
        }
        self.passo();
        self.suja_tudo();
        true
    }

    pub fn inverte_cores(&mut self) {
        let sel = self.tem_selecao();
        if sel && self.como_imagem() {
            if let Some(Solto::Selecao { orig, .. }) = &mut self.solto {
                let r = orig.ret();
                transforma::inverte_cores(orig, r);
            }
            self.mexeu = true;
            self.refaz_solto(false);
            return;
        }
        self.assenta();
        let r = self.doc.ret();
        // O papel aparece através da camada: com uma camada só, inverte junto o que se vê.
        let f = self.doc.fundo;
        let unica = self.doc.camadas.len() == 1 && f.visivel;
        let c = &mut self.doc.camada_mut().img;
        if unica {
            c.mapeia(|p| sobre(f.cor, p, 255));
        }
        transforma::inverte_cores(c, r);
        self.pinta(r);
        self.passo();
    }
    pub fn preto_e_branco(&mut self) {
        self.assenta();
        for c in &mut self.doc.camadas {
            transforma::preto_e_branco(&mut c.img);
            c.sujo = c.img.ret();
        }
        self.passo();
        self.suja_tudo();
    }
    /// O que "Remover fundo" vai ver: a seleção ou a camada, com o papel por baixo se ele aparece.
    pub fn alvo_do_fundo(&self) -> Img {
        let papel = |mut i: Img, s: Option<&Selecao>| {
            if self.doc.camadas.len() == 1 && self.doc.fundo.visivel {
                let f = self.doc.fundo.cor;
                for y in 0..i.h {
                    for x in 0..i.w {
                        if s.is_none_or(|s| s.contem(x + s.ret.x0, y + s.ret.y0)) {
                            let c = i.em(x, y);
                            i.poe(x, y, sobre(f, c, 255));
                        }
                    }
                }
            }
            i
        };
        match (&self.solto, &self.selecao) {
            (Some(Solto::Selecao { orig, .. }), _) => orig.clone(),
            (_, Some(s)) => papel(s.extrai(&self.doc.camada().img), Some(s)),
            _ => papel(self.doc.camada().img.clone(), None),
        }
    }
    /// Tira o fundo pela cor (veja `fundo::remove`). Devolve quantos pixels ficaram transparentes.
    pub fn remove_fundo(&mut self, tol: i32, ligada: bool, suave: bool) -> usize {
        if !self.tem_selecao() {
            self.assenta();
        }
        let mut i = self.alvo_do_fundo();
        let n = crate::fundo::remove(&mut i, tol, ligada, suave);
        if n == 0 {
            return 0;
        }
        if self.tem_selecao() && self.como_imagem() {
            if let Some(Solto::Selecao { orig, .. }) = &mut self.solto {
                *orig = i;
            }
            self.mexeu = true;
            self.refaz_solto(false);
            return n;
        }
        let r = self.doc.ret();
        self.doc.camada_mut().img = i;
        self.pinta(r);
        // Sem outra camada embaixo, o papel branco esconderia o resultado.
        if self.doc.camadas.len() == 1 {
            self.doc.fundo.visivel = false;
        }
        self.passo();
        self.suja_tudo();
        n
    }
    /// "Limpar imagem": apaga a camada ativa toda.
    pub fn limpa_camada(&mut self) {
        self.assenta();
        self.selecao = None;
        let r = self.doc.ret();
        self.doc.camada_mut().img.preenche(r, NADA);
        self.pinta(r);
        self.passo();
    }

    // -------------------------------------------------------- camadas (índice 0 = mais baixa)

    fn camadas_mudaram(&mut self) {
        self.passo();
        self.suja_tudo();
    }
    pub fn ativa(&mut self, i: usize) {
        if i < self.doc.camadas.len() && i != self.doc.ativa {
            self.assenta();
            self.doc.ativa = i;
            self.passo();
            self.versao += 1;
        }
    }
    pub fn nova_camada(&mut self) -> Result<(), String> {
        self.assenta();
        if self.doc.camadas.len() >= 100 {
            return Err("O limite é de 100 camadas.".into());
        }
        let n = Img::nova(self.doc.w, self.doc.h, NADA);
        self.doc.insere(self.doc.ativa + 1, n, None);
        self.camadas_mudaram();
        Ok(())
    }
    pub fn duplica_camada(&mut self) -> Result<(), String> {
        self.assenta();
        if self.doc.camadas.len() >= 100 {
            return Err("O limite é de 100 camadas.".into());
        }
        let c = self.doc.camada().clone();
        self.doc.insere(self.doc.ativa + 1, c.img, Some(format!("{} (cópia)", c.nome)));
        let n = self.doc.camada_mut();
        n.opacidade = c.opacidade;
        n.visivel = c.visivel;
        self.camadas_mudaram();
        Ok(())
    }
    pub fn apaga_camada(&mut self) -> bool {
        self.assenta();
        if self.doc.camadas.len() < 2 {
            return false;
        }
        self.doc.camadas.remove(self.doc.ativa);
        self.doc.ativa = self.doc.ativa.saturating_sub(1);
        self.camadas_mudaram();
        true
    }
    pub fn mescla_camada(&mut self) -> bool {
        self.assenta();
        let ok = self.doc.mescla_abaixo(self.doc.ativa);
        if ok {
            self.camadas_mudaram();
        }
        ok
    }
    pub fn move_camada(&mut self, de: usize, para: usize) {
        let n = self.doc.camadas.len();
        if de >= n || para >= n || de == para {
            return;
        }
        self.assenta();
        let c = self.doc.camadas.remove(de);
        self.doc.camadas.insert(para, c);
        self.doc.ativa = para;
        self.camadas_mudaram();
    }
    pub fn mostra_camada(&mut self, i: usize, v: bool) {
        self.assenta();
        if let Some(c) = self.doc.camadas.get_mut(i) {
            c.visivel = v;
            self.camadas_mudaram();
        }
    }
    /// `fim`: soltou o controle, vira um passo no histórico.
    pub fn opacidade_camada(&mut self, v: u8, fim: bool) {
        self.assenta();
        self.doc.camada_mut().opacidade = v;
        self.suja_tudo();
        if fim {
            self.passo();
        }
    }
    pub fn fundo(&mut self, cor: Option<Px>, visivel: Option<bool>) {
        self.assenta();
        self.doc.fundo.cor = cor.unwrap_or(self.doc.fundo.cor);
        self.doc.fundo.visivel = visivel.unwrap_or(self.doc.fundo.visivel);
        self.camadas_mudaram();
    }
}

const FOLGA_TEXTO: i32 = 3;

fn entre(a: (f32, f32), b: (f32, f32)) -> Ret {
    let r = |v: f32| v.round() as i32;
    Ret { x0: r(a.0.min(b.0)), y0: r(a.1.min(b.1)), x1: r(a.0.max(b.0)), y1: r(a.1.max(b.1)) }
}
/// Shift: quadrado perfeito no maior lado, na direção do arrasto.
fn quadra(i: (f32, f32), p: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (p.0 - i.0, p.1 - i.1);
    let l = dx.abs().max(dy.abs());
    (i.0 + l * if dx < 0. { -1. } else { 1. }, i.1 + l * if dy < 0. { -1. } else { 1. })
}
/// Shift em linhas: ângulo travado de 45 em 45 graus.
fn trava45(i: (f32, f32), p: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (p.0 - i.0, p.1 - i.1);
    let a = (dy.atan2(dx) / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
    let l = dx * a.cos() + dy * a.sin();
    (i.0 + l * a.cos(), i.1 + l * a.sin())
}
fn pos_texto(c: &Caixa, ed: &Editor, linhas: &[Linha], alt: i32, p: (f32, f32)) -> usize {
    if linhas.is_empty() {
        return 0;
    }
    let (x, y) = c.canto();
    let n = ((p.1 - y - FOLGA_TEXTO as f32) / alt.max(1) as f32).floor().clamp(0., linhas.len() as f32 - 1.) as usize;
    Editor::em_x(linhas, n, (p.0 - x) as i32 - FOLGA_TEXTO, &ed.texto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::{BRANCO, PRETO};
    use crate::texto::falsa::Blocos;

    const M: Mods = Mods { shift: false, ctrl: false };
    const SH: Mods = Mods { shift: true, ctrl: false };
    const CT: Mods = Mods { shift: false, ctrl: true };
    const VERM: Px = [255, 0, 0, 255];

    fn est() -> Estudio {
        let mut e = Estudio::com_doc(Doc::novo(100, 80), Rc::new(Blocos));
        e.op.cor1 = VERM;
        e.atualiza();
        e
    }
    fn risca(e: &mut Estudio, a: (f32, f32), b: (f32, f32), m: Mods) {
        e.aperta(a, Botao::Esq, m);
        e.arrasta(((a.0 + b.0) / 2., (a.1 + b.1) / 2.), m);
        e.solta(b, m);
    }
    /// O composto incremental tem de ser igual ao composto refeito do zero.
    fn confere(e: &mut Estudio) -> Img {
        e.atualiza();
        let inc = e.composto().clone();
        e.suja_tudo();
        e.atualiza();
        assert!(inc == *e.composto(), "região suja incompleta");
        inc
    }
    fn quadrado(e: &mut Estudio) {
        let r = Ret::novo(10, 10, 20, 20);
        e.doc.camada_mut().img.preenche(r, PRETO);
        e.pinta(r);
        e.passo();
    }

    #[test]
    fn traco_desfaz_refaz() {
        let mut e = est();
        e.escolhe(Ferramenta::Lapis);
        risca(&mut e, (5.5, 5.5), (50.5, 5.5), M);
        assert_eq!(confere(&mut e).em(30, 5), VERM);
        assert!(e.mudou());
        e.desfaz();
        assert_eq!(confere(&mut e).em(30, 5), BRANCO);
        assert!(!e.mudou());
        e.refaz();
        assert_eq!(confere(&mut e).em(30, 5), VERM);
        e.aperta((5.5, 20.5), Botao::Dir, M);
        e.solta((9.5, 20.5), M);
        e.op.cor2 = BRANCO;
        assert_eq!(e.doc.camada().img.em(7, 20), BRANCO);
    }

    #[test]
    fn tira_o_fundo_por_cor() {
        // Uma camada só: o papel conta como fundo e some junto.
        let mut e = est();
        quadrado(&mut e);
        assert_eq!(e.remove_fundo(5, true, false), 100 * 80 - 400);
        assert!(!e.doc.fundo.visivel);
        let i = confere(&mut e);
        assert_eq!((i.em(0, 0), i.em(15, 15)), (NADA, PRETO));
        e.desfaz();
        assert!(e.doc.fundo.visivel);
        assert_eq!(confere(&mut e).em(0, 0), BRANCO);
        // Só na seleção: ela fica solta e o resto não muda.
        e.escolhe(Ferramenta::Selecao);
        risca(&mut e, (5., 5.), (35., 35.), M);
        assert_eq!(e.remove_fundo(5, true, false), 30 * 30 - 400);
        assert!(e.tem_solto() && e.doc.fundo.visivel);
        assert_eq!(e.copia().unwrap().em(0, 0), NADA);
        assert_eq!(confere(&mut e).em(15, 15), PRETO);
    }

    #[test]
    fn shift_trava_o_traco() {
        let mut e = est();
        e.escolhe(Ferramenta::Lapis);
        e.aperta((10.5, 10.5), Botao::Esq, SH);
        for x in 1..20 {
            e.arrasta((10.5 + x as f32 * 2., 10.5 + x as f32 * 0.7), SH);
        }
        e.solta((60.5, 25.5), SH);
        assert!((10..60).all(|x| e.doc.camada().img.em(x, 10) == VERM));
        assert!((0..80).filter(|y| *y != 10).all(|y| e.doc.camada().img.em(40, y)[3] == 0));
    }

    #[test]
    fn mover_selecao_deixa_buraco_e_ctrl_copia() {
        let mut e = est();
        quadrado(&mut e);
        e.escolhe(Ferramenta::Selecao);
        risca(&mut e, (10., 10.), (30., 30.), M);
        assert_eq!(e.tamanho_marcado(), Some((20, 20)));
        risca(&mut e, (20., 20.), (60., 50.), M);
        let i = confere(&mut e);
        assert_eq!((i.em(15, 15), i.em(55, 45)), (BRANCO, PRETO));
        risca(&mut e, (60., 50.), (60., 20.), CT);
        let i = confere(&mut e);
        assert_eq!((i.em(55, 45), i.em(55, 15)), (PRETO, PRETO));
        e.esc();
        assert!(!e.tem_selecao());
        assert_eq!(confere(&mut e).em(55, 15), PRETO);
        e.desfaz();
        let i = confere(&mut e);
        assert_eq!((i.em(15, 15), i.em(55, 45)), (PRETO, BRANCO));
    }

    #[test]
    fn selecionar_sem_mexer_nao_vira_passo() {
        let mut e = est();
        quadrado(&mut e);
        e.marca_salvo();
        e.escolhe(Ferramenta::Selecao);
        risca(&mut e, (10., 10.), (30., 30.), M);
        risca(&mut e, (20., 20.), (20., 20.), M);
        e.esc();
        assert!(!e.mudou());
        e.desfaz();
        assert_eq!(confere(&mut e).em(15, 15), BRANCO);
    }

    #[test]
    fn redimensionar_e_girar_selecao() {
        let mut e = est();
        quadrado(&mut e);
        e.escolhe(Ferramenta::Selecao);
        risca(&mut e, (10., 10.), (30., 30.), M);
        risca(&mut e, (30., 30.), (50., 40.), M);
        assert_eq!(e.tamanho_marcado(), Some((40, 30)));
        assert_eq!(confere(&mut e).em(48, 38), PRETO);
        e.gira(Giro::Direita);
        assert_eq!(e.tamanho_marcado(), Some((30, 40)));
        assert_eq!((e.doc.w, e.doc.h), (100, 80));
        confere(&mut e);
        e.redimensiona(10, 10, (0., 0.), 0., true).unwrap();
        assert_eq!(e.tamanho_marcado(), Some((10, 10)));
        assert!(e.exclui());
        assert!(confere(&mut e).px.iter().all(|p| *p == BRANCO));
        e.desfaz();
        assert_eq!(confere(&mut e).em(15, 15), PRETO);
    }

    #[test]
    fn selecao_transparente() {
        let mut e = est();
        quadrado(&mut e);
        let mut i = Img::nova(10, 10, BRANCO);
        i.poe(0, 0, VERM);
        e.op.sel_transparente = true;
        e.cola(i, (12, 12)).unwrap();
        let c = confere(&mut e);
        assert_eq!((c.em(12, 12), c.em(15, 15)), (VERM, PRETO));
        e.op.sel_transparente = false;
        e.opcoes_mudaram();
        assert_eq!(confere(&mut e).em(15, 15), BRANCO);
    }

    #[test]
    fn colar_maior_aumenta_a_tela() {
        let mut e = est();
        e.cola(Img::nova(150, 40, PRETO), (30, 70)).unwrap();
        assert_eq!((e.doc.w, e.doc.h), (150, 80));
        assert_eq!(confere(&mut e).em(149, 79), PRETO);
        e.desfaz(); // tira o que foi colado
        assert_eq!(confere(&mut e).em(149, 79), BRANCO);
        e.desfaz(); // volta o tamanho
        assert_eq!((e.doc.w, e.doc.h), (100, 80));
        confere(&mut e);
    }

    #[test]
    fn copiar_recortar_laco_inverter_e_cortar() {
        let mut e = est();
        assert!(e.copia().is_none());
        quadrado(&mut e);
        e.escolhe(Ferramenta::Laco);
        e.aperta((10., 10.), Botao::Esq, M);
        for p in [(30., 10.), (30., 30.)] {
            e.arrasta(p, M);
        }
        e.solta((30., 30.), M);
        let c = e.copia().unwrap();
        assert_eq!((c.w, c.h, c.em(18, 1), c.em(1, 18)), (19, 19, PRETO, NADA));
        e.inverte_selecao();
        e.exclui();
        let i = confere(&mut e);
        assert_eq!((i.em(28, 12), i.em(12, 28)), (PRETO, BRANCO));
        e.escolhe(Ferramenta::Selecao);
        risca(&mut e, (20., 10.), (30., 25.), M);
        assert!(e.corta());
        assert_eq!((e.doc.w, e.doc.h), (10, 15));
        confere(&mut e);
        assert!(!e.corta());
        e.seleciona_tudo();
        assert_eq!(e.tamanho_marcado(), Some((10, 15)));
    }

    #[test]
    fn forma_ajusta_antes_de_gravar() {
        let mut e = est();
        e.escolhe(Ferramenta::Forma);
        e.op.interior = Estilo::Solido;
        e.op.cor2 = PRETO;
        risca(&mut e, (10., 10.), (30., 22.), SH);
        assert_eq!(e.tamanho_marcado(), Some((20, 20)));
        let i = confere(&mut e);
        assert_eq!((i.em(20, 20), i.em(10, 20)), (PRETO, VERM));
        assert!(e.doc.camada().img.px.iter().all(|p| p[3] == 0), "gravou antes da hora");
        risca(&mut e, (20., 20.), (60., 50.), M);
        e.op.cor2 = [0, 0, 255, 255];
        e.opcoes_mudaram();
        let i = confere(&mut e);
        assert_eq!((i.em(20, 20), i.em(60, 50)), (BRANCO, [0, 0, 255, 255]));
        e.assenta();
        assert_eq!(e.doc.camada().img.em(60, 50), [0, 0, 255, 255]);
        confere(&mut e);
        // clique sem arrastar não cria nada, Esc desiste
        risca(&mut e, (5., 5.), (5., 5.), M);
        assert!(!e.tem_solto());
        risca(&mut e, (5., 5.), (35., 15.), M);
        e.esc();
        assert_eq!(confere(&mut e).em(5, 5), BRANCO);
    }

    #[test]
    fn curva_e_poligono() {
        let mut e = est();
        e.escolhe(Ferramenta::Forma);
        e.op.forma = Forma::Curva;
        risca(&mut e, (10., 40.), (90., 40.), M);
        risca(&mut e, (50., 40.), (50., 5.), M);
        risca(&mut e, (60., 40.), (60., 75.), M);
        confere(&mut e);
        assert_eq!(e.marcas().alcas.len(), 4);
        e.assenta();
        assert!(e.doc.camada().img.em(50, 40) != VERM || e.doc.camada().img.em(30, 40) != VERM);
        e.op.forma = Forma::Poligono;
        e.op.interior = Estilo::Solido;
        e.op.cor2 = PRETO;
        risca(&mut e, (20., 20.), (60., 20.), M);
        risca(&mut e, (60., 60.), (60., 60.), M);
        risca(&mut e, (20., 60.), (20., 60.), M);
        assert!(!e.doc.camada().img.px.contains(&PRETO));
        risca(&mut e, (20., 20.), (20., 20.), M); // clique no começo fecha
        assert_eq!(confere(&mut e).em(40, 50), PRETO);
        assert_eq!(e.tamanho_marcado(), Some((40, 40)));
        e.assenta();
        confere(&mut e);
    }

    #[test]
    fn texto_editavel_ate_confirmar() {
        let mut e = est();
        e.op.fonte.pt = 10.;
        e.escolhe(Ferramenta::Texto);
        risca(&mut e, (10., 10.), (66., 20.), M);
        assert!(e.editando_texto());
        e.no_texto(|t, _| t.insere("abcde fgh"));
        let i = confere(&mut e);
        assert_eq!((i.em(14, 14), i.em(50, 14)), (VERM, VERM));
        // caixa de 56: cabem 10 letras; mais texto cresce para baixo
        e.no_texto(|t, _| t.insere(" ijklm"));
        assert_eq!(e.tamanho_marcado(), Some((56, 26)));
        assert_eq!(confere(&mut e).em(14, 24), VERM);
        assert!(e.marcas().cursor.is_some());
        e.op.texto_opaco = true;
        e.op.cor2 = [0, 255, 0, 255];
        e.opcoes_mudaram();
        assert_eq!(confere(&mut e).em(11, 11), [0, 255, 0, 255]);
        assert_eq!(e.doc.camada().img.em(14, 14), NADA);
        // clique fora grava; desfazer tira tudo de uma vez
        risca(&mut e, (90., 70.), (90., 70.), M);
        assert!(!e.editando_texto());
        assert_eq!(e.doc.camada().img.em(14, 14), VERM);
        e.desfaz();
        assert_eq!(confere(&mut e).em(14, 14), BRANCO);
    }

    #[test]
    fn camadas() {
        let mut e = est();
        quadrado(&mut e);
        e.nova_camada().unwrap();
        e.escolhe(Ferramenta::Balde);
        e.aperta((50., 50.), Botao::Esq, M);
        assert_eq!(confere(&mut e).em(15, 15), VERM);
        e.opacidade_camada(128, false);
        e.opacidade_camada(100, true);
        confere(&mut e);
        e.move_camada(1, 0);
        assert_eq!(confere(&mut e).em(15, 15), PRETO);
        e.mostra_camada(1, false);
        assert_ne!(confere(&mut e).em(15, 15), PRETO);
        e.ativa(1);
        e.escolhe(Ferramenta::Lapis);
        e.aperta((1., 1.), Botao::Esq, M);
        assert!(e.aviso.take().is_some());
        e.duplica_camada().unwrap();
        assert!(e.apaga_camada());
        for _ in 0..20 {
            e.desfaz();
            confere(&mut e);
        }
        assert_eq!(e.doc.camadas.len(), 1);
        assert!(confere(&mut e).px.iter().all(|p| *p == BRANCO));
        assert!(!e.apaga_camada() && !e.mescla_camada());
    }

    #[test]
    fn conta_gotas_volta_para_a_ferramenta() {
        let mut e = est();
        quadrado(&mut e);
        e.escolhe(Ferramenta::Lapis);
        e.escolhe(Ferramenta::ContaGotas);
        e.aperta((15., 15.), Botao::Dir, M);
        assert_eq!((e.op.cor2, e.ferramenta()), (PRETO, Ferramenta::Lapis));
    }

    #[test]
    fn imagem_toda() {
        let mut e = est();
        quadrado(&mut e);
        e.gira(Giro::Direita);
        assert_eq!((e.doc.w, e.doc.h), (80, 100));
        assert_eq!(confere(&mut e).em(60, 15), PRETO);
        e.redimensiona(40, 50, (0., 0.), 0., true).unwrap();
        confere(&mut e);
        e.redimensiona(40, 50, (45., 0.), 0., true).unwrap();
        assert_eq!((e.doc.w, e.doc.h), (90, 50));
        assert!(e.redimensiona(40_000, 1, (0., 0.), 0., true).is_err());
        assert!(e.redimensiona(20_000, 5_000, (89., 0.), 0., true).is_err());
        for _ in 0..3 {
            e.desfaz();
            confere(&mut e);
        }
        assert_eq!((e.doc.w, e.doc.h), (100, 80));
        e.inverte_cores();
        let i = confere(&mut e);
        assert_eq!((i.em(0, 0), i.em(15, 15)), (PRETO, BRANCO));
        e.redimensiona_tela(200, 10).unwrap();
        assert_eq!(confere(&mut e).em(199, 9), BRANCO);
    }

    #[test]
    fn setas_empurram_e_desfazer_descarta() {
        let mut e = est();
        quadrado(&mut e);
        e.seleciona_tudo();
        assert!(e.empurra(5, 0));
        assert_eq!(confere(&mut e).em(34, 15), PRETO);
        e.desfaz();
        let i = confere(&mut e);
        assert_eq!((i.em(34, 15), i.em(11, 15)), (BRANCO, PRETO));
        assert!(!e.empurra(1, 0));
    }

    /// `cargo test -p paint-motor -- --ignored --nocapture tempo` (com opt-level).
    #[test]
    #[ignore = "medição, não verificação"]
    fn tempo_em_4000x3000() {
        let mut e = Estudio::com_doc(Doc::novo(4000, 3000), Rc::new(Blocos));
        e.atualiza();
        let t = |n: &str, f: &mut dyn FnMut()| {
            let i = std::time::Instant::now();
            f();
            println!("{n}: {:.1} ms", i.elapsed().as_secs_f64() * 1000.);
        };
        for p in Pincel::TODOS {
            e.op.pincel = p;
            e.op.tam_pincel = 40;
            t(&format!("{p:?}: apertar"), &mut || e.aperta((100., 100.), Botao::Esq, M));
            t(&format!("{p:?}: 100 movimentos + compor"), &mut || {
                for i in 0..100 {
                    e.arrasta((100. + i as f32 * 30., 100. + i as f32 * 20.), M);
                    e.atualiza();
                }
            });
            t("  soltar", &mut || e.solta((3200., 2200.), M));
        }
        t("desfazer", &mut || {
            e.desfaz();
            e.atualiza();
        });
        t("balde", &mut || {
            e.escolhe(Ferramenta::Balde);
            e.aperta((3900., 10.), Botao::Esq, M);
            e.atualiza();
        });
        t("girar 90", &mut || {
            e.gira(Giro::Direita);
            e.atualiza();
        });
        t("redimensionar para 2000x1500", &mut || {
            e.redimensiona(2000, 1500, (0., 0.), 0., true).unwrap();
            e.atualiza();
        });
        e.desfaz();
        e.atualiza();
        let v = crate::vista::Vista { zoom: 0.25, ox: 0, oy: 0, w: 1400, h: 900 };
        let mut s = vec![NADA; 1400 * 900];
        t("vista inteira 25 %", &mut || v.desenha(e.composto(), &mut s, Ret::novo(0, 0, 1400, 900), false));
        t("PNG", &mut || {
            crate::arquivo::codifica(&e.doc, crate::arquivo::Formato::Png).unwrap();
        });
    }
}
