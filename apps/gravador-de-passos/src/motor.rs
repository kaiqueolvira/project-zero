//! Do clique ao passo pronto. Uma linha fotografa e pergunta; outra marca a imagem e grava no
//! disco. A regra das senhas mora em `decide`: sem certeza de que não há senha à vista, a
//! imagem é jogada fora antes de chegar perto do disco.

use crate::cofre::Pasta;
use crate::gancho::agora;
use crate::gesto::{Cru, Gesto, Maquina, Saida};
use crate::imagem::{self, Marca};
use crate::mundo::{Janela, Mundo};
use crate::passo::{Alvo, Passo, Resposta, Ret, Senha, descreve, uma_linha};
use crate::prefs::Area;
use image::RgbaImage;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError, channel, sync_channel};
use std::time::{Duration, Instant};

pub enum Msg {
    Cru(Cru),
    /// A imagem já foi conferida por quem fotografou (ver `foto_para_comentar`).
    Comentario { texto: String, janela: String, programa: String, imagem: Option<RgbaImage>, motivo: String },
    /// Pausou: o que estava pela metade se decide já.
    Assenta,
    Parar,
}

pub enum Novo {
    Passo { passo: Passo, mini: Option<RgbaImage> },
    Erro(String),
    Limite,
    /// Tudo o que faltava já foi gravado.
    Fim,
}

#[derive(Clone, Copy, Debug)]
pub struct Opcoes {
    pub area: Area,
    pub imagens: bool,
}

pub struct Motor {
    pub fila: SyncSender<Msg>,
    /// Quantos passos cabem; pode crescer durante a gravação.
    pub limite: Arc<AtomicUsize>,
}

pub const SENHA: &str = "Sem imagem: havia um campo de senha na janela.";
pub const NAO_SEI: &str = "Sem imagem: não deu para conferir se havia um campo de senha na janela.";
pub const RECUSOU: &str = "Sem imagem: o Windows não deixou fotografar a tela.";
const MUITOS: &str = "Sem imagem: muitos cliques seguidos, e o computador não acompanhou.";
const DISCO: &str = "Sem imagem: não deu para gravar no disco.";

/// Imagens inteiras esperando na memória (uma tela 4K tem 33 MB).
const NA_MEMORIA: usize = 5;

impl Motor {
    pub fn novo(mundo: Box<dyn Mundo>, o: Opcoes, limite: usize, pasta: Arc<Pasta>, avisa: impl Fn(Novo) + Send + Clone + 'static) -> Motor {
        let (fila, rx) = sync_channel(4096);
        let limite = Arc::new(AtomicUsize::new(limite));
        let l = limite.clone();
        std::thread::spawn(move || {
            let (escritor, pronto) = channel();
            let memoria = Arc::new(AtomicUsize::new(0));
            let (a, m) = (avisa.clone(), memoria.clone());
            let disco = std::thread::spawn(move || escreve(pronto, &pasta, &m, a));
            let mut linha = Linha { mundo, o, limite: l, avisa: &avisa, escritor, memoria, abertos: VecDeque::new(), feitos: 0, avisou: false, com_senha: vec![] };
            linha.roda(rx);
            drop(linha);
            let _ = disco.join();
            avisa(Novo::Fim);
        });
        Motor { fila, limite }
    }

    /// Termina o que falta, em segundo plano; `Novo::Fim` avisa quando acabou.
    pub fn para(self) {
        // A fila pode estar cheia: esperar aqui travaria a janela.
        std::thread::spawn(move || {
            let _ = self.fila.send(Msg::Parar);
        });
    }
}

/// Um passo pronto para o disco.
struct Pronto {
    quando: i64,
    programa: String,
    janela: String,
    descricao: String,
    comentario: String,
    imagem: Option<RgbaImage>,
    motivo: String,
    marca: Marca,
}

struct Clique {
    id: u64,
    ponto: (i32, i32),
    quando: i64,
    janela: Janela,
    gesto: Option<Gesto>,
    foto: Option<(RgbaImage, Ret)>,
    motivo: &'static str,
    volta: Option<Receiver<Resposta>>,
    resposta: Resposta,
    prazo: Instant,
}

enum Aberto {
    Clique(Box<Clique>),
    /// Só espera a vez, para sair na ordem em que aconteceu.
    Pronto(Box<Pronto>),
}

struct Linha<'a, F: Fn(Novo)> {
    mundo: Box<dyn Mundo>,
    o: Opcoes,
    limite: Arc<AtomicUsize>,
    avisa: &'a F,
    escritor: Sender<Pronto>,
    memoria: Arc<AtomicUsize>,
    abertos: VecDeque<Aberto>,
    feitos: usize,
    avisou: bool,
    /// Janelas em que o último clique viu um campo de senha.
    com_senha: Vec<isize>,
}

/// A imagem pode ser guardada? `None` = pode. `antes`: o clique anterior nesta janela viu um
/// campo de senha, que pode ter sumido entre a foto e a resposta (o clique em "Entrar").
pub fn decide(senha: Senha, antes: bool) -> Option<&'static str> {
    match (senha, antes) {
        (Senha::Sim, _) | (Senha::Nao, true) => Some(SENHA),
        (Senha::NaoSei, _) => Some(NAO_SEI),
        (Senha::Nao, false) => None,
    }
}

impl<F: Fn(Novo)> Linha<'_, F> {
    fn roda(&mut self, rx: Receiver<Msg>) {
        let mut q = Maquina::nova(self.mundo.medidas());
        loop {
            let espera = if q.aberta() || !self.abertos.is_empty() { 25 } else { 1000 };
            match rx.recv_timeout(Duration::from_millis(espera)) {
                Ok(Msg::Cru(c)) => self.saidas(q.entra(c)),
                Ok(Msg::Assenta) => self.saidas(q.fim()),
                Ok(Msg::Comentario { texto, janela, programa, imagem, motivo }) => {
                    self.saidas(q.fim());
                    self.comenta(texto, janela, programa, imagem, motivo);
                }
                Err(RecvTimeoutError::Timeout) => self.saidas(q.passou(agora())),
                Ok(Msg::Parar) | Err(RecvTimeoutError::Disconnected) => {
                    self.saidas(q.fim());
                    while !self.abertos.is_empty() {
                        self.anda();
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    return;
                }
            }
            self.anda();
        }
    }

    fn saidas(&mut self, v: Vec<Saida>) {
        for s in v {
            match s {
                Saida::Abre { id, x, y } => self.abre(id, x, y),
                Saida::Fecha { id, gesto } => {
                    for a in &mut self.abertos {
                        if let Aberto::Clique(c) = a
                            && c.id == id
                        {
                            c.gesto = Some(gesto);
                        }
                    }
                    // Avisa quando o último que cabe se completa, não antes: o gancho sai aí.
                    if self.feitos >= self.limite.load(Ordering::SeqCst) && !std::mem::replace(&mut self.avisou, true) {
                        (self.avisa)(Novo::Limite);
                    }
                }
            }
        }
    }

    fn abre(&mut self, id: u64, x: i32, y: i32) {
        // A área segura do Windows e janelas que somem na hora não têm o que contar.
        let Some(janela) = self.mundo.janela_em(x, y).filter(|j| !j.nossa) else { return };
        if self.feitos >= self.limite.load(Ordering::SeqCst) {
            return;
        }
        self.avisou = false;
        self.feitos += 1;
        let (mut foto, mut motivo) = (None, "");
        if self.o.imagens {
            if self.memoria.load(Ordering::SeqCst) >= NA_MEMORIA {
                motivo = MUITOS;
            } else {
                foto = self.mundo.fotografa(self.o.area, (x, y), &janela);
                match foto {
                    Some(_) => _ = self.memoria.fetch_add(1, Ordering::SeqCst),
                    None => motivo = RECUSOU,
                }
            }
        }
        let volta = Some(self.mundo.pergunta(Some((x, y)), &janela));
        let prazo = Instant::now() + self.mundo.paciencia();
        let quando = chrono::Utc::now().timestamp_millis();
        self.abertos.push_back(Aberto::Clique(Box::new(Clique { id, ponto: (x, y), quando, janela, gesto: None, foto, motivo, volta, resposta: Resposta::default(), prazo })));
    }

    fn comenta(&mut self, comentario: String, janela: String, programa: String, imagem: Option<RgbaImage>, motivo: String) {
        if imagem.is_some() {
            self.memoria.fetch_add(1, Ordering::SeqCst);
        }
        let quando = chrono::Utc::now().timestamp_millis();
        let p = Pronto { quando, programa, janela, descricao: "Comentário".into(), comentario, imagem, motivo, marca: Marca::default() };
        self.abertos.push_back(Aberto::Pronto(Box::new(p)));
    }

    /// Recolhe respostas e manda para o disco, em ordem, o que já está decidido.
    fn anda(&mut self) {
        let mut abandonou = false;
        for a in &mut self.abertos {
            let Aberto::Clique(a) = a else { continue };
            let Some(v) = &a.volta else { continue };
            match v.try_recv() {
                Ok(r) => {
                    a.resposta = r;
                    a.volta = None;
                }
                Err(TryRecvError::Disconnected) => a.volta = None,
                Err(TryRecvError::Empty) if Instant::now() >= a.prazo => {
                    a.volta = None;
                    abandonou = true;
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        if abandonou {
            self.mundo.abandona();
        }
        while let Some(a) = self.abertos.pop_front() {
            let p = match a {
                Aberto::Pronto(p) => *p,
                Aberto::Clique(c) => match c.gesto {
                    Some(g) if c.volta.is_none() => self.fecha(*c, g),
                    _ => return self.abertos.push_front(Aberto::Clique(c)),
                },
            };
            let _ = self.escritor.send(p);
        }
    }

    fn fecha(&mut self, a: Clique, gesto: Gesto) -> Pronto {
        let antes = a.janela.conferir.iter().any(|h| self.com_senha.contains(h));
        let nao = decide(a.resposta.senha, antes);
        self.com_senha = if a.resposta.senha == Senha::Sim { a.janela.conferir.clone() } else { vec![] };
        let alvo = a.resposta.alvo.map(|v| Alvo { nome: uma_linha(&self.mundo.limpa(&v.nome), 80), ..v });
        let descricao = descreve(gesto, alvo.as_ref(), &a.janela.titulo);
        let (mut imagem, mut motivo, mut marca) = (None, a.motivo.to_string(), Marca::default());
        if let Some((foto, r)) = a.foto {
            if let Some(m) = nao {
                // A foto morre aqui, sem nunca ter ido para o disco.
                self.memoria.fetch_sub(1, Ordering::SeqCst);
                motivo = m.into();
            } else {
                let em = |(x, y): (i32, i32)| (x.saturating_sub(r.x), y.saturating_sub(r.y));
                marca = Marca {
                    alvo: alvo.as_ref().and_then(|v| v.ret).map(|v| v.dentro_de(&r)),
                    ponto: Some(em(a.ponto)),
                    ate: if let Gesto::Arrastar(_, x, y) = gesto { Some(em((x, y))) } else { None },
                };
                imagem = Some(foto);
            }
        }
        Pronto { quando: a.quando, programa: a.janela.programa, janela: a.janela.titulo, descricao, comentario: String::new(), imagem, motivo, marca }
    }
}

fn escreve(rx: Receiver<Pronto>, pasta: &Pasta, memoria: &AtomicUsize, avisa: impl Fn(Novo)) {
    while let Ok(p) = rx.recv() {
        let (mut nome, mut mini, mut motivo) = (None, None, p.motivo);
        if let Some(mut i) = p.imagem {
            imagem::marca(&mut i, &p.marca);
            match pasta.guarda(&i) {
                Ok((n, m)) => (nome, mini) = (Some(n), Some(m)),
                Err(e) => {
                    motivo = DISCO.into();
                    avisa(Novo::Erro(e));
                }
            }
            drop(i);
            memoria.fetch_sub(1, Ordering::SeqCst);
        }
        let passo = Passo { id: 0, imagem: nome, motivo, quando: p.quando, programa: p.programa, janela: p.janela, descricao: p.descricao, comentario: p.comentario };
        avisa(Novo::Passo { passo, mini });
    }
}

/// A tela para marcar uma área ao comentar, ou o motivo de não haver.
pub struct ParaComentar {
    pub foto: Result<(RgbaImage, Ret), String>,
    pub janela: Janela,
}

/// Fotografa a tela da janela da frente, com a mesma regra das senhas. Demora: fora da interface.
pub fn foto_para_comentar(mundo: &mut dyn Mundo, imagens: bool) -> ParaComentar {
    let Some(janela) = mundo.janela_da_frente() else {
        return ParaComentar { foto: Err(RECUSOU.into()), janela: Janela::default() };
    };
    if !imagens {
        return ParaComentar { foto: Err(String::new()), janela };
    }
    let meio = (janela.ret.x.saturating_add(janela.ret.w / 2), janela.ret.y.saturating_add(janela.ret.h / 2));
    let foto = mundo.fotografa(Area::Monitor, meio, &janela);
    let r = mundo.pergunta(None, &janela).recv_timeout(mundo.paciencia());
    let foto = match (decide(r.unwrap_or_default().senha, false), foto) {
        (Some(m), _) => Err(m.to_string()),
        (None, None) => Err(RECUSOU.into()),
        (None, Some(f)) => Ok(f),
    };
    ParaComentar { foto, janela }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gesto::{Botao, Medidas, Oque};

    /// Junta o que o motor avisou até o fim.
    fn grava(mundo: Box<dyn Mundo>, o: Opcoes, limite: usize, pasta: &str, msgs: Vec<Msg>) -> (Vec<Passo>, usize, std::path::PathBuf) {
        let d = crate::teste::pasta(pasta);
        let (tx, rx) = channel();
        let m = Motor::novo(mundo, o, limite, Arc::new(Pasta::em(&d)), move |n| _ = tx.send(n));
        for x in msgs {
            m.fila.send(x).unwrap();
        }
        m.para();
        let (mut v, mut limites) = (vec![], 0);
        loop {
            match rx.recv_timeout(Duration::from_secs(120)).unwrap() {
                Novo::Passo { passo, mini } => {
                    assert_eq!(passo.imagem.is_some(), mini.is_some());
                    v.push(passo);
                }
                Novo::Erro(e) => panic!("{e}"),
                Novo::Limite => limites += 1,
                Novo::Fim => return (v, limites, d),
            }
        }
    }

    const PADRAO: Opcoes = Opcoes { area: Area::Monitor, imagens: true };

    fn clique(x: i32, y: i32, t: u64) -> [Msg; 2] {
        [Oque::Desce(Botao::Esquerdo), Oque::Sobe(Botao::Esquerdo)].map(|oque| Msg::Cru(Cru { oque, x, y, t }))
    }

    /// Um mundo em que cada clique recebe a resposta combinada.
    struct Combinado {
        respostas: VecDeque<Option<Senha>>,
        presos: Vec<Sender<Resposta>>,
        abandonos: Arc<AtomicUsize>,
    }
    impl Combinado {
        fn novo(r: &[Option<Senha>]) -> Combinado {
            Combinado { respostas: r.iter().copied().collect(), presos: vec![], abandonos: Arc::default() }
        }
    }
    impl Mundo for Combinado {
        fn medidas(&self) -> Medidas {
            Medidas { duplo_ms: 50, duplo_x: 2, duplo_y: 2, arrasto: 8 }
        }
        fn janela_em(&mut self, x: i32, _: i32) -> Option<Janela> {
            (x >= 0).then(|| Janela { nossa: x == 999, titulo: "Conta".into(), programa: "a.exe".into(), ret: Ret { x: 0, y: 0, w: 60, h: 60 }, conferir: vec![7] })
        }
        fn janela_da_frente(&mut self) -> Option<Janela> {
            self.janela_em(1, 1)
        }
        fn fotografa(&mut self, _: Area, _: (i32, i32), _: &Janela) -> Option<(RgbaImage, Ret)> {
            Some((RgbaImage::from_pixel(60, 60, image::Rgba([9, 9, 9, 255])), Ret { x: 0, y: 0, w: 60, h: 60 }))
        }
        fn pergunta(&mut self, _: Option<(i32, i32)>, _: &Janela) -> Receiver<Resposta> {
            let (tx, rx) = channel();
            match self.respostas.pop_front().flatten() {
                Some(senha) => _ = tx.send(Resposta { alvo: Some(Alvo { nome: "de fulana".into(), tipo: 50000, ..Default::default() }), senha }),
                None => self.presos.push(tx),
            }
            rx
        }
        fn abandona(&mut self) {
            self.abandonos.fetch_add(1, Ordering::SeqCst);
        }
        fn paciencia(&self) -> Duration {
            Duration::from_millis(120)
        }
        fn limpa(&self, s: &str) -> String {
            s.replace("fulana", "[usuário]")
        }
    }

    fn pngs(d: &std::path::Path) -> usize {
        std::fs::read_dir(d).unwrap().filter(|e| e.as_ref().unwrap().path().extension().is_some_and(|x| x == "png")).count()
    }

    #[test]
    fn sem_certeza_nao_ha_imagem_nem_no_disco() {
        // Erro, sem resposta, senha: nada pode ir para o disco. O quarto clique é na janela em
        // que o terceiro viu senha; no quinto ela já não estava.
        let r = [Some(Senha::NaoSei), None, Some(Senha::Sim), Some(Senha::Nao), Some(Senha::Nao)];
        let m = Combinado::novo(&r);
        let ab = m.abandonos.clone();
        let msgs = (0..5).flat_map(|k| clique(10, 10, k * 1000)).collect();
        let (v, _, d) = grava(Box::new(m), PADRAO, 100, "senha", msgs);
        assert_eq!(v.iter().map(|p| p.motivo.as_str()).collect::<Vec<_>>(), [NAO_SEI, NAO_SEI, SENHA, SENHA, ""]);
        assert_eq!(v.iter().map(|p| p.imagem.is_some()).collect::<Vec<_>>(), [false, false, false, false, true]);
        assert_eq!(pngs(&d), 2, "uma imagem e a miniatura dela");
        assert!(ab.load(Ordering::SeqCst) >= 1);
        assert_eq!(v[0].descricao, r#"Clique com o botão esquerdo em "de [usuário]" (botão) em "Conta""#);
        assert!(v[1].descricao.ends_with(r#"esquerdo em "Conta""#), "sem resposta, só a janela");
    }

    #[test]
    fn a_regra_inteira() {
        assert_eq!(decide(Senha::Nao, false), None);
        for (s, a) in [(Senha::Nao, true), (Senha::Sim, false), (Senha::Sim, true), (Senha::NaoSei, false), (Senha::NaoSei, true)] {
            assert!(decide(s, a).is_some());
        }
        assert_eq!(Resposta::default().senha, Senha::NaoSei);
    }

    #[test]
    fn os_nossos_cliques_e_o_limite() {
        let m = Combinado::novo(&[Some(Senha::Nao); 9]);
        let msgs = [(999, 0), (-5, 1000), (1, 2000), (1, 3000), (1, 4000), (1, 5000)].into_iter().flat_map(|(x, t)| clique(x, 1, t)).collect();
        let (v, limites, _) = grava(Box::new(m), PADRAO, 2, "limite", msgs);
        assert_eq!((v.len(), limites), (2, 1), "avisa uma vez e não passa do limite");
    }

    #[test]
    fn sem_imagens_por_escolha() {
        let (v, _, d) = grava(Box::new(Combinado::novo(&[Some(Senha::Nao)])), Opcoes { imagens: false, ..PADRAO }, 9, "semimg", clique(1, 1, 0).into());
        assert_eq!((v.len(), v[0].imagem.clone(), v[0].motivo.as_str(), pngs(&d)), (1, None, "", 0));
    }

    #[test]
    fn comentario_sai_na_ordem() {
        let mut msgs: Vec<Msg> = clique(1, 1, 0).into();
        msgs.push(Msg::Comentario { texto: "olhe aqui".into(), janela: "J".into(), programa: "a.exe".into(), imagem: Some(RgbaImage::new(20, 20)), motivo: String::new() });
        msgs.extend(clique(1, 1, 5000));
        let (v, _, _) = grava(Box::new(Combinado::novo(&[None, Some(Senha::Nao)])), PADRAO, 9, "coment", msgs);
        assert_eq!(v.iter().map(|p| p.comentario.as_str()).collect::<Vec<_>>(), ["", "olhe aqui", ""]);
        assert!(v[1].imagem.is_some() && v[1].descricao == "Comentário");
    }

    #[test]
    fn foto_do_comentario_segue_a_mesma_regra() {
        assert!(foto_para_comentar(&mut Combinado::novo(&[Some(Senha::Nao)]), true).foto.is_ok());
        for r in [None, Some(Senha::Sim), Some(Senha::NaoSei)] {
            assert!(foto_para_comentar(&mut Combinado::novo(&[r]), true).foto.is_err());
        }
        assert!(foto_para_comentar(&mut Combinado::novo(&[Some(Senha::Nao)]), false).foto.is_err());
    }

    #[test]
    fn o_roteiro_passa_pelo_caminho_real() {
        let mut msgs = vec![];
        for (k, (x, y)) in [(212, 151), (420, 260), (5, 5), (520, 330), (800, 151), (330, 151)].into_iter().enumerate() {
            msgs.extend(clique(x, y, k as u64 * 1000));
        }
        // Poucos por vez, para a fila de imagens na memória não encher num PC lento.
        let (v, _, d) = grava(Box::new(crate::mentira::Teatro::novo()), PADRAO, 100, "roteiro", msgs);
        assert_eq!(v.len(), 5, "o clique no gravador ficou de fora");
        assert_eq!(v[1].descricao, r#"Clique com o botão esquerdo em campo de texto "Nome do cliente" em "Relatório de vendas""#);
        assert_eq!((v[2].motivo.as_str(), v[3].motivo.as_str()), (SENHA, NAO_SEI));
        let i = imagem::abre(&d.join(v[0].imagem.as_ref().unwrap())).unwrap();
        assert_eq!(i.dimensions(), (1280, 720));
        assert_ne!(i, crate::mentira::cena(), "tem as marcas");
    }
}
