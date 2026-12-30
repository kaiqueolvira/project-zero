//! O mundo de mentira dos testes: um roteiro de cliques e uma tela desenhada aqui. Segue pelo
//! mesmo caminho dos cliques de verdade (fila, motor, marcas, disco, revisão). `PASSOS_TESTE=n`
//! diz quantos cliques dar; sem ela, nenhum.

use crate::gancho::agora;
use crate::gesto::{Botao, Cru, Medidas, Oque};
use crate::motor::Msg;
use crate::mundo::{Janela, Mundo};
use crate::passo::{Alvo, EDICAO, Resposta, Ret, Senha};
use crate::prefs::Area;
use image::{Rgba, RgbaImage};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, channel};
use std::time::Duration;

#[derive(Clone, Copy)]
enum Como {
    Clique(Botao),
    Duplo,
    Arrasta(i32, i32),
    Roda(i32),
}

#[derive(Clone, Copy)]
struct Ato {
    em: (i32, i32),
    como: Como,
    nome: &'static str,
    tipo: i32,
    ret: (i32, i32, i32, i32),
    janela: &'static str,
    /// `None`: o programa não responde.
    senha: Option<Senha>,
    nossa: bool,
}

const COMUM: Ato = Ato {
    em: (0, 0),
    como: Como::Clique(Botao::Esquerdo),
    nome: "",
    tipo: 50000,
    ret: (0, 0, 0, 0),
    janela: "Relatório de vendas",
    senha: Some(Senha::Nao),
    nossa: false,
};

const ROTEIRO: [Ato; 11] = [
    Ato { em: (212, 151), nome: "Novo", ret: (170, 134, 90, 34), ..COMUM },
    Ato { em: (420, 260), nome: "Nome do cliente", tipo: EDICAO, ret: (330, 244, 420, 34), ..COMUM },
    Ato { em: (240, 402), como: Como::Clique(Botao::Direito), nome: "Pedido 1042", tipo: 50007, ret: (170, 386, 700, 32), ..COMUM },
    Ato { em: (250, 440), como: Como::Duplo, nome: "Pedido 1043", tipo: 50007, ret: (170, 422, 700, 32), ..COMUM },
    // O clique no próprio gravador não pode virar passo.
    Ato { em: (5, 5), nome: "Parar", nossa: true, ..COMUM },
    Ato { em: (600, 500), como: Como::Roda(-3), nome: "Pedidos", tipo: 50008, ret: (170, 380, 700, 220), ..COMUM },
    Ato { em: (300, 475), como: Como::Arrasta(900, 300), nome: "Pedido 1044", tipo: 50007, ret: (170, 458, 700, 32), ..COMUM },
    Ato { em: (520, 330), nome: "Senha", tipo: EDICAO, ret: (330, 314, 420, 34), janela: "Entrar na conta", senha: Some(Senha::Sim), ..COMUM },
    Ato { em: (800, 151), nome: "Enviar", senha: None, ..COMUM },
    Ato { em: (440, 96), como: Como::Clique(Botao::Meio), nome: "Relatório de vendas", tipo: 50019, ret: (160, 76, 300, 40), ..COMUM },
    Ato { em: (330, 151), nome: "Salvar", ret: (290, 134, 90, 34), ..COMUM },
];

const DUPLO: u64 = 60;
static FEITOS: AtomicUsize = AtomicUsize::new(0);

pub fn recomeca() {
    FEITOS.store(0, Ordering::SeqCst);
}

/// Faz o papel do gancho. Continua de onde parou depois de uma pausa.
pub fn clica(fila: SyncSender<Msg>, para: &AtomicBool) {
    let n: usize = std::env::var("PASSOS_TESTE").ok().and_then(|v| v.parse().ok()).unwrap_or(0).min(500);
    std::thread::sleep(Duration::from_millis(300));
    while !para.load(Ordering::SeqCst) {
        let k = FEITOS.load(Ordering::SeqCst);
        if k >= n {
            return;
        }
        FEITOS.store(k + 1, Ordering::SeqCst);
        toca(&ROTEIRO[k % ROTEIRO.len()], &fila);
        std::thread::sleep(Duration::from_millis(DUPLO * 4));
    }
}

fn toca(a: &Ato, fila: &SyncSender<Msg>) {
    let (x, y) = a.em;
    // A hora é escrita à mão: num PC ocupado a pausa entre dois toques pode demorar mais.
    let t = agora();
    let manda = |oque, x, y| _ = fila.try_send(Msg::Cru(Cru { oque, x, y, t }));
    match a.como {
        Como::Clique(b) => {
            manda(Oque::Desce(b), x, y);
            manda(Oque::Sobe(b), x, y);
        }
        Como::Duplo => {
            for _ in 0..2 {
                manda(Oque::Desce(Botao::Esquerdo), x, y);
                manda(Oque::Sobe(Botao::Esquerdo), x, y);
            }
        }
        Como::Arrasta(x2, y2) => {
            manda(Oque::Desce(Botao::Esquerdo), x, y);
            manda(Oque::Sobe(Botao::Esquerdo), x2, y2);
        }
        Como::Roda(n) => (0..n.abs()).for_each(|_| manda(Oque::Roda(120 * n.signum(), false), x, y)),
    }
}

pub struct Teatro {
    /// Quem espera uma resposta que nunca vem.
    presos: Vec<Sender<Resposta>>,
}

impl Teatro {
    pub fn novo() -> Teatro {
        Teatro { presos: vec![] }
    }
    fn ato(x: i32, y: i32) -> Option<&'static Ato> {
        ROTEIRO.iter().find(|a| a.em == (x, y))
    }
}

pub const TELA: Ret = Ret { x: 0, y: 0, w: 1280, h: 720 };
const JANELA: Ret = Ret { x: 140, y: 60, w: 1000, h: 600 };

impl Mundo for Teatro {
    fn medidas(&self) -> Medidas {
        Medidas { duplo_ms: DUPLO, duplo_x: 2, duplo_y: 2, arrasto: 8 }
    }
    fn janela_em(&mut self, x: i32, y: i32) -> Option<Janela> {
        Self::ato(x, y).map(|a| Janela {
            nossa: a.nossa,
            titulo: a.janela.into(),
            programa: "vendas.exe".into(),
            ret: JANELA,
            conferir: vec![a.janela.len() as isize],
        })
    }
    fn janela_da_frente(&mut self) -> Option<Janela> {
        Some(Janela { nossa: false, titulo: COMUM.janela.into(), programa: "vendas.exe".into(), ret: JANELA, conferir: vec![1] })
    }
    fn fotografa(&mut self, area: Area, _: (i32, i32), j: &Janela) -> Option<(RgbaImage, Ret)> {
        let r = match area {
            Area::Tudo | Area::Monitor => TELA,
            Area::Janela => j.ret,
        };
        let c = image::imageops::crop_imm(&cena(), r.x as u32, r.y as u32, r.w as u32, r.h as u32).to_image();
        Some((c, r))
    }
    fn pergunta(&mut self, ponto: Option<(i32, i32)>, _: &Janela) -> Receiver<Resposta> {
        let (tx, rx) = channel();
        let Some((x, y)) = ponto else {
            let senha = if std::env::var_os("PASSOS_TESTE_SENHA").is_some() { Senha::Sim } else { Senha::Nao };
            let _ = tx.send(Resposta { alvo: None, senha });
            return rx;
        };
        match Self::ato(x, y) {
            Some(Ato { senha: Some(senha), nome, tipo, ret: (x, y, w, h), .. }) => {
                let ret = Some(Ret { x: *x, y: *y, w: *w, h: *h });
                let alvo = Alvo { nome: nome.to_string(), tipo: *tipo, campo: *tipo == EDICAO, ret };
                let _ = tx.send(Resposta { alvo: Some(alvo), senha: *senha });
            }
            _ => self.presos.push(tx),
        }
        rx
    }
    fn abandona(&mut self) {
        self.presos.clear();
    }
    fn paciencia(&self) -> Duration {
        Duration::from_millis(400)
    }
}

/// Uma tela inventada, com cara de programa de pedidos. Traços no lugar das letras.
pub fn cena() -> RgbaImage {
    let mut i = RgbaImage::from_fn(TELA.w as u32, TELA.h as u32, |x, y| Rgba([(40 + x / 16) as u8, (70 + y / 12) as u8, 140, 255]));
    let mut bloco = |x: i32, y: i32, w: i32, h: i32, c: [u8; 3]| {
        for py in y.max(0)..(y + h).min(TELA.h) {
            for px in x.max(0)..(x + w).min(TELA.w) {
                i.put_pixel(px as u32, py as u32, Rgba([c[0], c[1], c[2], 255]));
            }
        }
    };
    bloco(JANELA.x, JANELA.y, JANELA.w, JANELA.h, [246, 247, 250]);
    bloco(140, 60, 1000, 56, [222, 226, 234]);
    bloco(160, 76, 300, 40, [246, 247, 250]);
    bloco(174, 92, 180, 8, [70, 76, 90]);
    for (k, c) in [[60, 120, 215], [210, 214, 222], [210, 214, 222]].into_iter().enumerate() {
        let x = 170 + k as i32 * 120;
        bloco(x, 134, 90, 34, c);
        bloco(x + 20, 147, 50, 8, if k == 0 { [255; 3] } else { [70, 76, 90] });
    }
    bloco(760, 134, 90, 34, [210, 214, 222]);
    for y in [244, 314] {
        bloco(190, y + 13, 110, 8, [110, 116, 130]);
        bloco(330, y, 420, 34, [200, 204, 214]);
        bloco(331, y + 1, 418, 32, [255; 3]);
    }
    for k in 0..6 {
        let y = 386 + k * 36;
        bloco(170, y, 700, 32, if k % 2 == 0 { [236, 239, 245] } else { [255; 3] });
        bloco(190, y + 12, 90 + k * 14, 8, [70, 76, 90]);
        bloco(420, y + 12, 160 - k * 11, 8, [130, 136, 150]);
        bloco(700, y + 12, 70, 8, [40, 140, 90]);
    }
    bloco(0, 680, 1280, 40, [28, 32, 44]);
    i
}
