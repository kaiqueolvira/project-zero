//! O cérebro do app, numa thread só dele: recebe o que foi reconhecido, decide com o
//! interpretador e a confiança, age pela `Mao` e diz à tela o que aconteceu. Também mantém a
//! gramática igual ao que está na tela.

use crate::certeza::confianca_basta;
use crate::comandos::*;
use crate::ditado::{Juiz, Saida, limpo};
use crate::frases::{Nomes, gramatica};
use crate::grade::{Grade, Ret};
use crate::itens::{self, Campo, Item, Visto};
use crate::sistema::{self as sis, App, Janela, Mao, atalho, ctrl};
use crate::texto;
use crate::vocabulario::{self, Troca};
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use voz::fluxo::Fila;
use voz::{Captura, Dito, Evento, Fonte, Frase, Gramatica, Livre, Reconhecedor, Sessao};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Microfone {
    Desligado,
    Abrindo,
    Dormindo,
    Ouvindo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Neutro,
    Certo,
    Atencao,
    Erro,
}

/// O que fica por cima da tela.
#[derive(Clone, Debug, PartialEq)]
pub enum Sobre {
    Nada,
    Numeros(Vec<Ret>),
    /// O quadro atual; a tela desenha as nove partes.
    Grade(Ret),
    Opcoes(String, Vec<String>),
}

/// Avisos para a tela.
#[derive(Clone, Debug, PartialEq)]
pub enum Aviso {
    Microfone(Microfone),
    Modo(Modo),
    Ouvindo(String),
    Resposta(Tipo, String),
    Sobre(Sobre),
    AbrirAjuda,
    AbrirGuia,
    AbrirVocabulario,
}

pub enum Pedido {
    Ligar,
    Desligar,
    Acordar,
    Dormir,
    Modo(Modo),
    Voz(u32, Evento),
    Livre(u32, Dito),
    CapturaCaiu(u32, String),
    Config(Config),
    Sair(Sender<()>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub personalizados: Vec<Personalizado>,
    /// -0,2 (obedece mais) a 0,2 (só com muita certeza).
    pub ajuste: f32,
    /// No modo ditado, escreve fala livre com o modelo local.
    pub ditado_livre: bool,
    /// Palavras que o modelo recebe como dica.
    pub vocabulario: Vec<String>,
    pub trocas: Vec<Troca>,
}

#[derive(Clone)]
enum Escolha {
    Trocar(String),
    Janela(Janela),
}

enum Camada {
    Nada,
    Numeros(Vec<Item>),
    Grade(Grade),
    Opcoes(Vec<Escolha>),
}

/// O campo em que a pessoa estava, ou por que não dá para escrever nele.
type Campinho = Result<Vec<i32>, &'static str>;

/// O ditado livre ligado.
struct Ditado {
    /// `None` só em teste: o modelo não é carregado.
    livre: Option<Livre>,
    pronto: bool,
    juiz: Juiz,
    /// Quanto somar às posições do modelo para bater com as do reconhecedor de comandos.
    desvio: u64,
    /// O campo em foco quando cada fala terminou, pelo começo dela.
    campos: VecDeque<(u64, Campinho)>,
}

/// A última fala ditada que foi escrita: de onde veio, em que campo e como ficou.
struct Ultimo {
    de: u64,
    campo: Vec<i32>,
    texto: String,
}

/// Quanto o mouse anda a cada passo do movimento contínuo, por velocidade.
const PASSOS: [i32; 5] = [2, 5, 10, 20, 40];
/// Tecla segurada solta sozinha depois disto: ninguém fica com o Ctrl preso por esquecimento.
const SEGURAR: Duration = Duration::from_secs(60);

pub struct Cerebro {
    avisar: Box<dyn Fn(Aviso) + Send>,
    para_mim: Sender<Pedido>,
    nivel: std::sync::Arc<std::sync::atomic::AtomicU32>,
    mao: Option<Mao>,
    config: Config,
    ligado: Option<(Captura, Sessao)>,
    vez: u32,
    livre: Option<Ditado>,
    livre_vez: u32,
    /// O modelo não abriu: não tenta de novo até a pessoa mexer em algo.
    livre_falhou: bool,
    /// Por onde o som do microfone chega também ao modelo.
    ramal: Arc<Mutex<Option<Arc<Fila>>>>,
    olhar: fn() -> Visto,
    mic: Microfone,
    modo: Modo,
    camada: Camada,
    arrasto: Option<(i32, i32)>,
    rolando: Option<Direcao>,
    movendo: Option<Direcao>,
    /// 0 a 4, para a rolagem e o mouse contínuos.
    veloc: usize,
    par: bool,
    segurando: Vec<u16>,
    segurando_ate: Instant,
    tique_em: Instant,
    ultimo: Option<Ultimo>,
    /// Correção à espera de outras formas de ouvir: a fala e o texto marcado.
    corrigindo: Option<(u64, String)>,
    /// A fala do comando que está sendo feito, na contagem do modelo.
    comando_de: Option<u64>,
    apps: Vec<App>,
    alvo: Option<Janela>,
    nomes: Nomes,
    gram: Gramatica,
    /// Último texto escrito por voz, para "apagar isso" e "corrigir isso".
    escrito: String,
    falando: Option<Instant>,
    ler_tela_em: Instant,
}

pub fn iniciar(
    config: Config,
    nivel: std::sync::Arc<std::sync::atomic::AtomicU32>,
    avisar: impl Fn(Aviso) + Send + 'static,
) -> Sender<Pedido> {
    let (tx, rx) = channel();
    let eu = tx.clone();
    std::thread::spawn(move || {
        Cerebro::novo(config, nivel, Box::new(avisar), eu).rodar(rx);
    });
    tx
}

/// Diz o que a ação faz, para a barra e para o teste de frases.
pub fn descrever(a: &Acao, meus: &[Personalizado]) -> String {
    use Acao::*;
    let clique = |c: &Clique| match c {
        Clique::Esquerdo => "Clicar",
        Clique::Direito => "Clicar com o direito",
        Clique::Duplo => "Clicar duas vezes",
        Clique::Triplo => "Clicar três vezes",
    };
    let dir = |d: &Direcao| match d {
        Direcao::Cima => "cima",
        Direcao::Baixo => "baixo",
        Direcao::Esquerda => "a esquerda",
        Direcao::Direita => "a direita",
    };
    let vez = |n: u32| if n == 1 { String::new() } else { format!(" {n} vezes") };
    let trecho = |t: &Trecho| match t {
        Trecho::Isso => "o que está marcado".to_string(),
        Trecho::Tudo => "tudo".into(),
        Trecho::PalavrasAntes(n) => format!("{n} palavra(s) para trás"),
        Trecho::PalavrasDepois(n) => format!("{n} palavra(s) para a frente"),
        Trecho::LetrasAntes(n) => format!("{n} letra(s) para trás"),
        Trecho::LetrasDepois(n) => format!("{n} letra(s) para a frente"),
        Trecho::LinhasAntes(n) => format!("{n} linha(s) para cima"),
        Trecho::LinhasDepois(n) => format!("{n} linha(s) para baixo"),
        Trecho::AteInicio => "até o começo".into(),
        Trecho::AteFim => "até o fim".into(),
        Trecho::Entre(a, b) => format!("de \"{a}\" até \"{b}\""),
        Trecho::Linha => "a linha".into(),
        Trecho::Paragrafo => "o parágrafo".into(),
        Trecho::Escrito(s) => format!("\"{s}\""),
    };
    match a {
        Acordar => "Acordar".into(),
        Dormir => "Dormir".into(),
        Desligar => "Desligar o microfone".into(),
        Modo(m) => format!("Modo {}", nome_modo(*m)),
        AbrirApp(n) => format!("Abrir {n}"),
        Janela(j, n) => {
            let v = match j {
                JanelaAcao::Fechar => "Fechar",
                JanelaAcao::Minimizar => "Minimizar",
                JanelaAcao::Maximizar => "Maximizar",
                JanelaAcao::Restaurar => "Restaurar",
                JanelaAcao::Trocar => "Mudar para",
            };
            format!("{v} {}", n.as_deref().unwrap_or("a janela da frente"))
        }
        Encaixar(e) => match e {
            Encosto::Esquerda => "Encaixar a janela à esquerda".into(),
            Encosto::Direita => "Encaixar a janela à direita".into(),
            Encosto::Canto(d, b) => {
                format!("Encaixar a janela no canto {} {}", if *b { "inferior" } else { "superior" }, if *d { "direito" } else { "esquerdo" })
            }
        },
        AreaDeTrabalho => "Mostrar a área de trabalho".into(),
        ListarJanelas => "Mostrar as janelas".into(),
        Clicar(c, n) => format!("{} em {n}", clique(c)),
        ClicarNumero(c, n) => format!("{} no número {n}", clique(c)),
        ClicarAqui(c) => format!("{} aqui", clique(c)),
        MostrarNumeros => "Mostrar números".into(),
        MostrarNumerosBarra => "Mostrar números na barra de tarefas".into(),
        MostrarGrade => "Mostrar a grade".into(),
        Grade(n) => format!("Entrar no quadrado {n}"),
        GradeVoltar => "Voltar um passo na grade".into(),
        Ocultar => "Tirar números e grade".into(),
        Rolar(d, n) => format!("Rolar para {}{}", dir(d), vez(*n)),
        RolarSempre(d) => format!("Rolar para {} até \"parar\"", dir(d)),
        RolarTudo(Direcao::Cima | Direcao::Esquerda) => "Rolar até o começo".into(),
        RolarTudo(_) => "Rolar até o fim".into(),
        Velocidade(true) => "Mais rápido".into(),
        Velocidade(false) => "Mais devagar".into(),
        MoverSempre(d) => format!("Mover o mouse para {} até \"parar\"", dir(d)),
        Arrastar(d, n) => format!("Arrastar {n} px para {}", dir(d)),
        Segurar(v) => format!("Segurar {}", nome_tecla(*v)),
        SoltarTeclas => "Soltar as teclas".into(),
        IrAo(d, s) => format!("Pôr o cursor {} de \"{s}\"", if *d { "depois" } else { "antes" }),
        Andar(u, f, n) => {
            let u = match u {
                Unidade::Letra => "letra(s)",
                Unidade::Palavra => "palavra(s)",
                Unidade::Linha => "linha(s)",
                Unidade::Paragrafo => "parágrafo(s)",
            };
            format!("Andar {n} {u} {}", if *f { "para a frente" } else { "para trás" })
        }
        Vocabulario => "Abrir o vocabulário".into(),
        Parar => "Parar".into(),
        MoverMouse(d, n) => format!("Mover o mouse {n} px para {}", dir(d)),
        MarcarArrasto => "Marcar o começo do arrasto".into(),
        SoltarArrasto => "Arrastar até aqui".into(),
        Teclas(c, n) => format!("Pressionar {}{}", c.nome(), vez(*n)),
        Escrever(t) => format!("Escrever \"{t}\""),
        Pontuar("\n") => "Nova linha".into(),
        Pontuar("\n\n") => "Novo parágrafo".into(),
        Pontuar(p) => format!("Escrever {p}"),
        Letra(c) => format!("Escrever {c}"),
        Selecionar(t) => format!("Selecionar {}", trecho(t)),
        Desmarcar => "Desmarcar".into(),
        Apagar(t) => format!("Apagar {}", trecho(t)),
        Corrigir(t) => format!("Corrigir {}", t.as_ref().map_or("o que está marcado".into(), |t| format!("\"{t}\""))),
        IrPara(l) => format!(
            "Ir para o {}",
            match l {
                Lugar::InicioTexto => "início",
                Lugar::FimTexto => "fim",
                Lugar::InicioLinha => "início da linha",
                Lugar::FimLinha => "fim da linha",
            }
        ),
        Formatar(f) => match f {
            Formato::Negrito => "Negrito",
            Formato::Italico => "Itálico",
            Formato::Sublinhado => "Sublinhar",
            Formato::Maiusculas => "Tudo em maiúsculas",
            Formato::Minusculas => "Tudo em minúsculas",
            Formato::Iniciais => "Iniciais maiúsculas",
        }
        .into(),
        Copiar => "Copiar".into(),
        Recortar => "Recortar".into(),
        Colar => "Colar".into(),
        Desfazer => "Desfazer".into(),
        Refazer => "Refazer".into(),
        Personalizado(i) => meus.get(*i).map_or("Comando seu".into(), |p| format!("Seu comando \"{}\"", p.frase)),
        Ajuda => "Mostrar os comandos".into(),
        Guia => "Abrir o guia".into(),
    }
}

pub fn nome_modo(m: Modo) -> &'static str {
    match m {
        Modo::Padrao => "padrão",
        Modo::Comando => "comando",
        Modo::Ditado => "ditado",
    }
}

/// Atalhos que mudam no Office em português: lá Ctrl+A abre arquivo, Ctrl+N é negrito e Ctrl+S
/// sublinha. Mandar os do resto do Windows faria outra coisa.
pub struct Atalhos {
    pub tudo: Combo,
    pub negrito: Combo,
    pub sublinhar: Combo,
    pub refazer: Combo,
}

pub fn atalhos(exe: &str, office_em_portugues: bool) -> Atalhos {
    let e = exe.to_lowercase();
    let office = ["winword", "excel", "powerpnt", "outlook", "onenote", "mspub"].contains(&e.as_str());
    if office && office_em_portugues {
        Atalhos { tudo: ctrl('T'), negrito: ctrl('N'), sublinhar: ctrl('S'), refazer: atalho(&[ALT, SHIFT], 0x08) }
    } else {
        Atalhos { tudo: ctrl('A'), negrito: ctrl('B'), sublinhar: ctrl('U'), refazer: ctrl('Y') }
    }
}

/// Idioma da interface do Office (só leitura). Sem registro, vale o do Windows.
fn office_em_portugues() -> bool {
    use windows::Win32::Globalization::GetUserDefaultUILanguage;
    use windows::Win32::System::Registry::*;
    use windows::core::w;
    let mut b = [0u16; 64];
    let mut t = 128u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Office\\16.0\\Common\\LanguageResources"),
            w!("UILanguageTag"),
            RRF_RT_REG_SZ,
            None,
            Some(b.as_mut_ptr() as *mut _),
            Some(&mut t),
        )
    };
    if r.is_ok() {
        return String::from_utf16_lossy(&b).to_lowercase().starts_with("pt");
    }
    unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x16 }
}

type Feito = Result<String, String>;

impl Cerebro {
    fn novo(
        config: Config,
        nivel: std::sync::Arc<std::sync::atomic::AtomicU32>,
        avisar: Box<dyn Fn(Aviso) + Send>,
        para_mim: Sender<Pedido>,
    ) -> Self {
        Self {
            avisar,
            para_mim,
            nivel,
            mao: Mao::nova(),
            config,
            ligado: None,
            vez: 0,
            livre: None,
            livre_vez: 0,
            livre_falhou: false,
            ramal: Default::default(),
            olhar: itens::ver,
            mic: Microfone::Desligado,
            modo: Modo::Padrao,
            camada: Camada::Nada,
            arrasto: None,
            rolando: None,
            movendo: None,
            veloc: 1,
            par: false,
            segurando: Vec::new(),
            segurando_ate: Instant::now(),
            tique_em: Instant::now(),
            ultimo: None,
            corrigindo: None,
            comando_de: None,
            apps: Vec::new(),
            alvo: None,
            nomes: Nomes::default(),
            gram: Gramatica::default(),
            escrito: String::new(),
            falando: None,
            ler_tela_em: Instant::now(),
        }
    }

    fn rodar(mut self, rx: Receiver<Pedido>) {
        loop {
            let espera = if self.movendo.is_some() { 30 } else if self.rolando.is_some() { 180 } else { 300 };
            match rx.recv_timeout(Duration::from_millis(espera)) {
                Ok(Pedido::Sair(feito)) => {
                    self.soltar_teclas();
                    self.ligado = None;
                    self.livre = None;
                    let _ = feito.send(());
                    return;
                }
                Ok(p) => self.pedido(p),
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.tique();
        }
    }

    fn pedido(&mut self, p: Pedido) {
        match p {
            Pedido::Ligar => self.ligar(),
            Pedido::Desligar => self.desligar(),
            Pedido::Acordar => self.acordar(true),
            Pedido::Dormir => self.acordar(false),
            Pedido::Modo(m) => self.trocar_modo(m),
            Pedido::Config(c) => {
                let outras = c.vocabulario != self.config.vocabulario;
                self.config = c;
                self.livre_falhou = false;
                if outras {
                    self.soltar_livre();
                }
                self.acertar_livre();
                self.atualizar_gramatica();
            }
            Pedido::CapturaCaiu(v, m) if v == self.vez => {
                self.desligar();
                self.responder(Tipo::Erro, m);
            }
            Pedido::Voz(v, e) if v == self.vez => self.voz(e),
            Pedido::Livre(v, d) if v == self.livre_vez => self.disse(d),
            Pedido::CapturaCaiu(..) | Pedido::Voz(..) | Pedido::Livre(..) | Pedido::Sair(_) => {}
        }
    }

    fn responder(&self, t: Tipo, s: impl Into<String>) {
        (self.avisar)(Aviso::Resposta(t, s.into()));
    }

    /// No ditado livre só entram os comandos da pessoa que escrevem: nenhuma fala abre programa
    /// nem aperta tecla.
    fn meus(&self) -> Vec<String> {
        let livre = self.livre.is_some();
        self.config.personalizados.iter().filter(|p| p.ativo && (!livre || so_escreve(p))).map(|p| p.frase.clone()).collect()
    }

    fn por_mic(&mut self, m: Microfone) {
        self.mic = m;
        (self.avisar)(Aviso::Microfone(m));
    }

    fn ligar(&mut self) {
        if self.mic != Microfone::Desligado {
            return;
        }
        self.por_mic(Microfone::Abrindo);
        self.vez += 1;
        self.livre_falhou = false;
        let vez = self.vez;
        if self.apps.is_empty() {
            match sis::apps() {
                Ok(v) => self.apps = v,
                Err(e) => self.responder(Tipo::Atencao, e),
            }
        }
        self.nomes.apps = self.apps.iter().map(|a| a.nome.clone()).collect();
        self.nomes.personalizados = self.meus();
        self.ler_tela();
        self.gram = gramatica(self.modo, false, &self.nomes);
        if sis::em_teste() {
            self.por_mic(Microfone::Ouvindo);
            self.acertar_livre();
            return;
        }
        let Some(rec) = reconhecedor() else {
            self.por_mic(Microfone::Desligado);
            self.responder(Tipo::Erro, "Este Windows não tem o reconhecedor de voz em português. Instale a fala do idioma em Configurações, Hora e idioma, Fala.");
            return;
        };
        let eu = self.para_mim.clone();
        let sessao = Sessao::abrir(rec, voz::Modo::Comandos(self.gram.clone()), move |e| {
            let _ = eu.send(Pedido::Voz(vez, e));
        });
        let (fila, nivel, eu) = (sessao.fila.clone(), self.nivel.clone(), self.para_mim.clone());
        let ramal = self.ramal.clone();
        let captura = Captura::abrir(
            Fonte::Microfone,
            move |p| {
                nivel.store(voz::audio::nivel(p).to_bits(), std::sync::atomic::Ordering::Relaxed);
                let r = trancar(&ramal);
                fila.por(p);
                if let Some(f) = r.as_ref() {
                    f.por(p);
                }
            },
            move |e| {
                let _ = eu.send(Pedido::CapturaCaiu(vez, e));
            },
        );
        match captura {
            Ok(c) => self.ligado = Some((c, sessao)),
            Err(e) => {
                self.por_mic(Microfone::Desligado);
                self.responder(Tipo::Erro, e);
            }
        }
    }

    fn desligar(&mut self) {
        self.ligado = None;
        self.vez += 1;
        self.rolando = None;
        self.movendo = None;
        self.soltar_teclas();
        self.falando = None;
        self.nivel.store(0, std::sync::atomic::Ordering::Relaxed);
        self.por_camada(Camada::Nada);
        self.por_mic(Microfone::Desligado);
        self.acertar_livre();
    }

    fn acordar(&mut self, sim: bool) {
        if matches!(self.mic, Microfone::Desligado | Microfone::Abrindo) {
            return;
        }
        self.rolando = None;
        self.movendo = None;
        if !sim {
            self.soltar_teclas();
            self.por_camada(Camada::Nada);
        }
        self.por_mic(if sim { Microfone::Ouvindo } else { Microfone::Dormindo });
        self.acertar_livre();
        self.atualizar_gramatica();
    }

    fn trocar_modo(&mut self, m: Modo) {
        self.modo = m;
        (self.avisar)(Aviso::Modo(m));
        self.livre_falhou = false;
        self.acertar_livre();
        self.atualizar_gramatica();
    }

    /// Carrega ou solta o modelo de fala livre: só fica na memória com a opção ligada, no modo
    /// ditado e com o microfone ouvindo.
    fn acertar_livre(&mut self) {
        let quer = self.config.ditado_livre && self.modo == Modo::Ditado && self.mic == Microfone::Ouvindo && !self.livre_falhou;
        if quer == self.livre.is_some() {
            return;
        }
        self.soltar_livre();
        if !quer {
            return;
        }
        let vez = self.livre_vez;
        let livre = (!sis::em_teste()).then(|| {
            let eu = self.para_mim.clone();
            Livre::abrir_com(true, vocabulario::dica(&self.config.vocabulario).0, move |d| {
                let _ = eu.send(Pedido::Livre(vez, d));
            })
        });
        self.livre = Some(Ditado { livre, pronto: false, juiz: Juiz::default(), desvio: 0, campos: VecDeque::new() });
        if sis::em_teste() {
            self.disse(Dito::Pronto);
        } else {
            self.responder(Tipo::Neutro, "Carregando o modelo de ditado...");
        }
    }

    /// O que ainda vier da sessão de antes não vale mais.
    fn soltar_livre(&mut self) {
        self.livre_vez += 1;
        *trancar(&self.ramal) = None;
        self.ultimo = None;
        self.corrigindo = None;
        if let Some(velho) = self.livre.take() {
            std::thread::spawn(move || drop(velho));
        }
    }

    fn soltar_teclas(&mut self) {
        for v in std::mem::take(&mut self.segurando) {
            if let Some(m) = &self.mao {
                let _ = m.segurar(v, false);
            }
        }
    }

    fn ditando(&self) -> bool {
        self.livre.as_ref().is_some_and(|d| d.pronto)
    }

    /// O que o modelo de fala livre contou.
    fn disse(&mut self, d: Dito) {
        let Some(l) = &mut self.livre else { return };
        match d {
            Dito::Pronto => {
                let mut r = trancar(&self.ramal);
                l.desvio = self.ligado.as_ref().map_or(0, |(_, s)| s.fila.proxima());
                *r = l.livre.as_ref().map(|x| x.fila.clone());
                l.pronto = true;
                drop(r);
                self.responder(Tipo::Certo, "Pode ditar. O texto sai uns 3 segundos depois da fala.");
            }
            // Em campo de senha, ou que não se sabe o que é, nem a prévia aparece.
            Dito::Parcial(t) => {
                if itens::aceita(&(self.olhar)()).is_ok() {
                    (self.avisar)(Aviso::Ouvindo(limpo(&t)));
                }
            }
            Dito::Trecho { de, ate } => {
                let campo = itens::aceita(&(self.olhar)());
                l.campos.push_back((de, campo));
                if l.campos.len() > 40 {
                    l.campos.pop_front();
                }
                l.juiz.fala(de + l.desvio, ate + l.desvio);
                self.escoar();
            }
            Dito::Texto { de, ate, texto } => {
                l.juiz.texto(de + l.desvio, ate + l.desvio, texto);
                self.escoar();
            }
            Dito::Perdeu(s) => self.responder(Tipo::Atencao, format!("O computador está ocupado: {s:.0} s de fala ficaram sem texto.")),
            Dito::Erro(m) => {
                self.livre_falhou = true;
                self.acertar_livre();
                self.responder(Tipo::Erro, m);
            }
            Dito::Outras { de, textos } => self.outras_formas(de, textos),
            Dito::Fim => {}
        }
    }

    /// Só mexe no que foi ditado se a pessoa ainda está no mesmo campo, e ele aceita texto.
    fn mesmo_campo(&self) -> Result<(), String> {
        let u = self.ultimo.as_ref().ok_or("Dite algo antes de corrigir.")?;
        let agora = itens::aceita(&(self.olhar)()).map_err(|m| format!("{m} Não mexi."))?;
        if agora == u.campo { Ok(()) } else { Err("Você mudou de campo depois de ditar. Não mexi.".into()) }
    }

    /// As opções para `s`, o que está marcado. No ditado livre, pede ao modelo outras formas de
    /// ouvir a mesma fala; elas entram no fim da lista, para os números já lidos não mudarem.
    fn opcoes_de_correcao(&mut self, s: &str) {
        let mut v: Vec<(String, Escolha)> = Vec::new();
        for f in [Formato::Iniciais, Formato::Maiusculas, Formato::Minusculas] {
            if let Some(n) = texto::formatar(s, f).filter(|n| *n != s && !v.iter().any(|x| x.0 == n.trim())) {
                v.push((n.trim().into(), Escolha::Trocar(n)));
            }
        }
        v.push((APAGAR.into(), Escolha::Trocar(String::new())));
        let de = self.ultimo.as_ref().filter(|u| self.livre.is_some() && u.texto.trim() == s.trim()).map(|u| u.de);
        self.por_opcoes(if de.is_some() { "Corrigir (procurando outras formas)" } else { "Corrigir" }, v);
        if let Some(de) = de {
            self.corrigindo = Some((de, s.into()));
            let comando = self.comando_de.take();
            if let Some(l) = self.livre.as_ref().and_then(|l| l.livre.as_ref()) {
                l.outras(de, comando);
            }
        }
    }

    fn outras_formas(&mut self, de: u64, textos: Vec<String>) {
        let Some((_, s)) = self.corrigindo.take().filter(|c| c.0 == de) else { return };
        let Camada::Opcoes(e) = &self.camada else { return };
        let mut v: Vec<(String, Escolha)> = e
            .iter()
            .filter_map(|e| match e {
                Escolha::Trocar(t) => Some((if t.is_empty() { APAGAR.into() } else { t.trim().into() }, e.clone())),
                Escolha::Janela(_) => None,
            })
            .collect();
        let antes = v.len();
        for t in textos {
            let t = texto::como(&s, &limpo(&vocabulario::trocar(&limpo(&t), &self.config.trocas)));
            if t.trim() != s.trim() && !t.trim().is_empty() && !v.iter().any(|x| x.0 == t.trim()) {
                v.push((t.trim().into(), Escolha::Trocar(t)));
            }
        }
        if v.len() == antes {
            self.responder(Tipo::Neutro, "Não achei outra forma de ouvir essa fala.");
        }
        self.por_opcoes("Corrigir", v);
    }

    /// Faz, em ordem, o que já tem destino.
    fn escoar(&mut self) {
        let desligar = |f: &Frase| matches!(interpretar(&f.texto, &Contexto { modo: Modo::Ditado, ..Default::default() }), Leitura::Faz(Acao::Desligar));
        // Um comando pode soltar o modelo no meio do caminho.
        while let Some(l) = &mut self.livre
            && let Some(s) = l.juiz.tirar(desligar)
        {
            let (de, texto) = match s {
                Saida::Comando(f) => {
                    let onde = f.de.saturating_sub(l.desvio);
                    self.comando_de = l.campos.iter().map(|c| c.0).min_by_key(|d| d.abs_diff(onde));
                    self.comando_no_ditado(&f);
                    continue;
                }
                Saida::Texto { de, texto } => (de, texto),
            };
            let campo = l.campos.iter().position(|c| c.0 + l.desvio == de).and_then(|i| l.campos.remove(i));
            let (Some(t), Some((_, campo))) = (texto, campo) else {
                self.responder(Tipo::Neutro, "Não entendi essa fala.");
                continue;
            };
            match self.escrever_ditado(&t, campo, de.saturating_sub(self.livre.as_ref().map_or(0, |l| l.desvio))) {
                Ok(s) => self.responder(Tipo::Certo, s),
                Err(e) => self.responder(Tipo::Atencao, e),
            }
        }
    }

    /// Escreve o que foi ditado, se o campo ainda é o mesmo de quando a fala terminou e se dá para
    /// confirmar que não é de senha. O texto não passa pelo interpretador de comandos.
    fn escrever_ditado(&mut self, t: &str, campo: Campinho, de: u64) -> Feito {
        let t = limpo(&vocabulario::trocar(&limpo(t), &self.config.trocas));
        let antes = campo.map_err(|m| format!("{m} Não escrevi."))?;
        let agora = itens::aceita(&(self.olhar)()).map_err(|m| format!("{m} Não escrevi."))?;
        if antes != agora {
            return Err("Você mudou de campo antes de o texto ficar pronto. Não escrevi.".into());
        }
        let c = itens::campo();
        if c.as_ref().is_some_and(|c| c.senha) {
            return Err("É um campo de senha. Não escrevi.".into());
        }
        let novo = texto::juntar(&c.map_or_else(|| self.escrito.clone(), |c| c.antes), &t);
        self.soltar_teclas();
        // Só vale depois de escrito: se falhar no meio, não há o que corrigir.
        self.ultimo = None;
        if let Some(m) = &self.mao {
            m.escrever(&novo)?;
        }
        self.ultimo = Some(Ultimo { de, campo: agora, texto: novo.clone() });
        self.escrito = novo;
        if self.mao.is_none() {
            return Ok(format!("Escrever \"{t}\" (modo de teste: nada foi feito)"));
        }
        // O programa precisa receber isto antes de o campo ser lido para a próxima fala.
        std::thread::sleep(Duration::from_millis(80));
        Ok(format!("Escrevi \"{t}\""))
    }

    /// O que um comando faz no ditado livre; `None` se ele não vale ali.
    fn acao_no_ditado(&self, f: &Frase) -> Option<Acao> {
        let opcoes = self.nomes.opcoes;
        let ctx = Contexto { modo: Modo::Ditado, opcoes, personalizados: &self.config.personalizados, ..Default::default() };
        let Leitura::Faz(a) = interpretar(&f.texto, &ctx) else { return None };
        let vale = match &a {
            Acao::Personalizado(i) => self.config.personalizados.get(*i).is_some_and(so_escreve),
            Acao::Escrever(t) => !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()),
            Acao::ClicarNumero(..) | Acao::Ocultar => opcoes,
            a => a.no_ditado(),
        };
        (vale && confianca_basta(f, &a, self.config.ajuste).is_ok()).then_some(a)
    }

    fn comando_no_ditado(&mut self, f: &Frase) {
        let Some(a) = self.acao_no_ditado(f) else { return };
        match self.fazer(&a) {
            Ok(s) => self.responder(Tipo::Certo, s),
            Err(e) => self.responder(Tipo::Erro, e),
        }
    }

    fn por_camada(&mut self, c: Camada) {
        self.camada = c;
        self.corrigindo = None;
        self.nomes.opcoes = matches!(&self.camada, Camada::Opcoes(v) if v.iter().all(|e| matches!(e, Escolha::Trocar(_))));
        self.nomes.numeros = match &self.camada {
            Camada::Nada => 0,
            Camada::Numeros(v) => v.len() as u32,
            Camada::Opcoes(v) => v.len() as u32,
            Camada::Grade(_) => 9,
        };
        let s = match &self.camada {
            Camada::Nada => Sobre::Nada,
            Camada::Numeros(v) => Sobre::Numeros(v.iter().map(|i| i.ret).collect()),
            Camada::Grade(g) => Sobre::Grade(g.atual()),
            // As opções têm título: quem as abre avisa a tela.
            Camada::Opcoes(_) => return self.atualizar_gramatica(),
        };
        (self.avisar)(Aviso::Sobre(s));
        self.atualizar_gramatica();
    }

    fn por_opcoes(&mut self, titulo: &str, v: Vec<(String, Escolha)>) {
        let (nomes, escolhas): (Vec<_>, Vec<_>) = v.into_iter().take(9).unzip();
        self.por_camada(Camada::Opcoes(escolhas));
        (self.avisar)(Aviso::Sobre(Sobre::Opcoes(titulo.into(), nomes)));
    }

    /// Refaz a gramática se o que dá para dizer mudou. No meio de uma frase, espera ela acabar.
    fn atualizar_gramatica(&mut self) {
        if self.falando.is_some_and(|t| t.elapsed() < Duration::from_secs(6)) {
            return;
        }
        self.nomes.personalizados = self.meus();
        let nova = gramatica(self.modo, self.mic == Microfone::Dormindo, &self.nomes);
        if nova != self.gram {
            if let Some((_, s)) = &self.ligado {
                s.trocar(voz::Modo::Comandos(nova.clone()));
            }
            self.gram = nova;
        }
    }

    /// Lê janelas, itens e texto em foco para a gramática. Só com o microfone ouvindo.
    fn ler_tela(&mut self) {
        if let Some(j) = sis::da_frente() {
            self.alvo = Some(j);
        }
        self.nomes.janelas = sis::janelas().iter().flat_map(|j| sis::nomes_da_janela(j)).collect();
        self.nomes.itens = match &self.alvo {
            Some(j) => itens::itens(j.h).unwrap_or_default().into_iter().map(|i| i.nome).filter(|n| !n.is_empty()).collect(),
            None => Vec::new(),
        };
        self.nomes.palavras = itens::campo().map(|c| texto::palavras(&c.texto)).unwrap_or_default();
        self.ler_tela_em = Instant::now() + Duration::from_millis(2500);
    }

    fn tique(&mut self) {
        if let Some(l) = &mut self.livre {
            l.juiz.tique(Instant::now());
        }
        if !self.segurando.is_empty() && self.segurando_ate <= Instant::now() {
            self.soltar_teclas();
            self.responder(Tipo::Atencao, "Soltei a tecla que estava segurada.");
        }
        self.par = !self.par;
        let anda = match (&self.mao, self.rolando, self.movendo) {
            // Na velocidade mais baixa, rola uma vez sim, outra não.
            (Some(m), Some(d), _) if self.veloc > 0 || self.par => m.rolar(d, self.veloc.max(1) as u32),
            (Some(m), _, Some(d)) => {
                let (x, y) = sis::ponteiro();
                let (dx, dy) = sis::rumo(d, PASSOS[self.veloc]);
                m.mover(x + dx, y + dy)
            }
            _ => Ok(()),
        };
        if let Err(e) = anda {
            self.rolando = None;
            self.movendo = None;
            self.responder(Tipo::Erro, e);
        }
        // O mouse anda a cada 30 ms; olhar as janelas não precisa disso tudo.
        if self.movendo.is_some() && self.tique_em.elapsed() < Duration::from_millis(250) {
            return;
        }
        self.tique_em = Instant::now();
        if self.mic != Microfone::Ouvindo || sis::em_teste() {
            return;
        }
        let mudou = match (sis::da_frente(), &self.alvo) {
            (Some(a), Some(b)) => a.h != b.h || a.titulo != b.titulo,
            (a, _) => a.is_some(),
        };
        if mudou {
            // Os números e a grade são da janela de antes.
            if matches!(self.camada, Camada::Numeros(_)) {
                self.por_camada(Camada::Nada);
            }
            self.ler_tela_em = Instant::now();
        }
        if self.falando.is_none() && self.ler_tela_em <= Instant::now() {
            self.ler_tela();
            self.atualizar_gramatica();
        }
    }

    fn voz(&mut self, e: Evento) {
        match e {
            Evento::Pronto => {
                self.por_mic(Microfone::Ouvindo);
                self.acertar_livre();
            }
            Evento::Voz => self.falando = Some(Instant::now()),
            Evento::Parcial(t) => {
                self.falando = Some(Instant::now());
                if self.mic == Microfone::Ouvindo && !self.ditando() {
                    (self.avisar)(Aviso::Ouvindo(t));
                }
            }
            Evento::Final(f) => {
                self.falando = None;
                self.frase(f);
                self.atualizar_gramatica();
            }
            Evento::Rejeitado(_) => {
                self.falando = None;
                if self.mic == Microfone::Ouvindo && !self.ditando() {
                    self.responder(Tipo::Neutro, "Não entendi. Diga \"o que posso dizer\" para ver os comandos.");
                }
                self.atualizar_gramatica();
            }
            Evento::Fim => {}
            Evento::Erro(m) => {
                self.desligar();
                self.responder(Tipo::Erro, format!("Reconhecedor: {m}"));
            }
        }
    }

    pub fn frase(&mut self, f: Frase) {
        if self.ditando() {
            // O que não serve de comando fica para o texto, sem aviso.
            if self.acao_no_ditado(&f).is_some()
                && let Some(l) = &mut self.livre
            {
                l.juiz.comando(f, Instant::now());
                self.escoar();
            }
            return;
        }
        let ctx = Contexto {
            modo: self.modo,
            dormindo: self.mic == Microfone::Dormindo,
            numeros: matches!(self.camada, Camada::Numeros(_) | Camada::Opcoes(_)),
            grade: matches!(self.camada, Camada::Grade(_)),
            opcoes: self.nomes.opcoes,
            personalizados: &self.config.personalizados,
        };
        let acao = match interpretar(&f.texto, &ctx) {
            Leitura::Faz(a) => a,
            Leitura::Dormindo => return,
            Leitura::NaoEntendi => return self.responder(Tipo::Neutro, format!("Não entendi \"{}\".", f.texto)),
        };
        if let Err(e) = confianca_basta(&f, &acao, self.config.ajuste) {
            return self.responder(Tipo::Atencao, e);
        }
        match self.fazer(&acao) {
            Ok(s) => self.responder(Tipo::Certo, s),
            Err(e) => self.responder(Tipo::Erro, e),
        }
        self.ler_tela_em = Instant::now() + Duration::from_millis(500);
    }

    fn fazer(&mut self, a: &Acao) -> Feito {
        let dito = descrever(a, &self.config.personalizados);
        // Qualquer comando novo interrompe a rolagem contínua.
        if let Acao::Velocidade(mais) = a {
            if self.rolando.is_none() && self.movendo.is_none() {
                return Err("Nada está rolando nem se movendo.".into());
            }
            self.veloc = if *mais { (self.veloc + 1).min(PASSOS.len() - 1) } else { self.veloc.saturating_sub(1) };
            return Ok(dito);
        }
        let rolava = self.rolando.take().is_some() | self.movendo.take().is_some();
        // O que é do próprio app não precisa da mão.
        match a {
            Acao::Acordar => self.acordar(true),
            Acao::Dormir => self.acordar(false),
            Acao::Desligar => self.desligar(),
            Acao::Modo(m) => self.trocar_modo(*m),
            Acao::Ajuda => (self.avisar)(Aviso::AbrirAjuda),
            Acao::Guia => (self.avisar)(Aviso::AbrirGuia),
            Acao::Vocabulario => (self.avisar)(Aviso::AbrirVocabulario),
            Acao::SoltarTeclas => self.soltar_teclas(),
            Acao::Ocultar => self.por_camada(Camada::Nada),
            Acao::Parar => return if rolava { Ok("Parei".into()) } else { Err("Não havia nada rolando nem se movendo.".into()) },
            Acao::MostrarNumeros => {
                let h = self.alvo.as_ref().ok_or("Nenhuma janela na frente.")?.h;
                return self.mostrar_numeros(h);
            }
            Acao::MostrarNumerosBarra => return self.mostrar_numeros(sis::barra_de_tarefas().ok_or("Não achei a barra de tarefas.")?),
            Acao::MostrarGrade => self.por_camada(Camada::Grade(Grade::nova(sis::tela(self.alvo.as_ref())))),
            Acao::Grade(n) => return self.entrar(*n),
            Acao::GradeVoltar => {
                let Camada::Grade(mut g) = std::mem::replace(&mut self.camada, Camada::Nada) else {
                    return Err("A grade não está na tela.".into());
                };
                let voltou = g.voltar();
                self.por_camada(Camada::Grade(g));
                if !voltou {
                    return Err("A grade já está na tela inteira.".into());
                }
            }
            Acao::ListarJanelas => {
                let v = sis::janelas();
                if v.is_empty() {
                    return Err("Nenhuma janela aberta.".into());
                }
                self.por_opcoes("Janelas abertas", v.into_iter().map(|j| (j.titulo.clone(), Escolha::Janela(j))).collect());
            }
            Acao::MarcarArrasto => self.arrasto = Some(sis::ponteiro()),
            _ => {
                let Some(mao) = self.mao.take() else {
                    if let Acao::Corrigir(_) = a {
                        if self.livre.is_some() {
                            self.mesmo_campo()?;
                        }
                        let s = if self.escrito.is_empty() { "reunião".into() } else { self.escrito.clone() };
                        self.opcoes_de_correcao(&s);
                    }
                    return Ok(format!("{dito} (modo de teste: nada foi feito)"));
                };
                let r = self.agir(&mao, a);
                self.mao = Some(mao);
                r?;
            }
        }
        Ok(dito)
    }

    fn mostrar_numeros(&mut self, h: isize) -> Feito {
        let v = itens::itens(h)?;
        if v.is_empty() {
            return Err("Não achei nada clicável nessa janela. Tente \"mostrar grade\".".into());
        }
        let n = v.len();
        self.por_camada(Camada::Numeros(v));
        Ok(format!("{n} itens. Diga um número."))
    }

    fn entrar(&mut self, n: u32) -> Feito {
        let Camada::Grade(mut g) = std::mem::replace(&mut self.camada, Camada::Nada) else {
            return Err("A grade não está na tela.".into());
        };
        let coube = g.entrar(n);
        let (x, y) = g.atual().centro();
        self.por_camada(Camada::Grade(g));
        if let Some(m) = &self.mao {
            m.mover(x, y)?;
        }
        Ok(if coube { format!("Quadrado {n}. Diga \"clicar\" ou outro número.") } else { "O ponteiro já está no lugar. Diga \"clicar\".".into() })
    }

    fn janela(&self, nome: Option<&str>) -> Result<Janela, String> {
        match nome {
            None => self.alvo.clone().ok_or("Nenhuma janela na frente.".into()),
            Some(n) => sis::melhor(&sis::janelas(), n, sis::nomes_da_janela).cloned().ok_or(format!("Não achei uma janela de \"{n}\".")),
        }
    }

    fn agir(&mut self, m: &Mao, a: &Acao) -> Result<(), String> {
        let exe = self.alvo.as_ref().map(|j| j.exe.clone()).unwrap_or_default();
        let at = atalhos(&exe, office_em_portugues());
        match a {
            Acao::AbrirApp(n) => {
                let app = sis::melhor(&self.apps, n, |x| vec![x.nome.clone()]).ok_or(format!("Não achei o app \"{n}\"."))?;
                m.abrir_app(app)
            }
            Acao::Janela(j, n) => m.janela(&self.janela(n.as_deref())?, *j),
            Acao::Encaixar(e) => m.encaixar(*e),
            Acao::AreaDeTrabalho => m.area_de_trabalho(),
            Acao::Clicar(c, n) => self.clicar_nome(m, *c, n),
            Acao::ClicarNumero(c, n) => self.clicar_numero(m, *c, *n),
            Acao::ClicarAqui(c) => {
                // A grade sai da frente antes do clique.
                self.por_camada(Camada::Nada);
                m.clicar(None, *c)
            }
            Acao::Rolar(d, n) => m.rolar(*d, *n * 3),
            Acao::RolarSempre(d) => {
                self.rolando = Some(*d);
                self.veloc = 1;
                Ok(())
            }
            // Uma volta grande da roda: os programas param sozinhos na ponta.
            Acao::RolarTudo(d) => m.rolar(*d, 250),
            Acao::MoverSempre(d) => {
                self.movendo = Some(*d);
                self.veloc = 1;
                Ok(())
            }
            Acao::Arrastar(d, n) => {
                let (x, y) = sis::ponteiro();
                let (dx, dy) = sis::rumo(*d, *n as i32);
                self.por_camada(Camada::Nada);
                m.arrastar((x, y), (x + dx, y + dy))
            }
            Acao::Segurar(v) => {
                m.segurar(*v, true)?;
                if !self.segurando.contains(v) {
                    self.segurando.push(*v);
                }
                self.segurando_ate = Instant::now() + SEGURAR;
                Ok(())
            }
            Acao::MoverMouse(d, n) => {
                let (x, y) = sis::ponteiro();
                let (dx, dy) = sis::rumo(*d, *n as i32);
                m.mover(x + dx, y + dy)
            }
            Acao::SoltarArrasto => {
                let de = self.arrasto.take().ok_or("Diga \"marcar\" no começo do arrasto antes.")?;
                self.por_camada(Camada::Nada);
                m.arrastar(de, sis::ponteiro())
            }
            Acao::Teclas(c, n) => {
                self.escrito.clear();
                m.teclas(c, *n)
            }
            Acao::Escrever(t) => self.escrever(m, t),
            Acao::Pontuar(t) => self.escrever(m, t),
            Acao::Letra(c) => {
                m.escrever(&c.to_string())?;
                self.escrito = c.to_string();
                Ok(())
            }
            Acao::Selecionar(t) => self.selecionar(m, t, &at),
            Acao::Desmarcar => m.teclas(&atalho(&[], sis::DIREITA), 1),
            Acao::Apagar(t) => {
                // "Apagar isso" sem nada marcado nem ditado apagaria a letra seguinte: recusa.
                self.selecionar(m, t, &at)?;
                self.escrito.clear();
                m.teclas(&atalho(&[], sis::APAGAR), 1)
            }
            Acao::Corrigir(t) => {
                if self.livre.is_some() {
                    self.mesmo_campo()?;
                }
                let alvo = match t {
                    Some(t) => Trecho::Escrito(t.clone()),
                    None => Trecho::Isso,
                };
                self.selecionar(m, &alvo, &at)?;
                std::thread::sleep(Duration::from_millis(80));
                let s = itens::campo().map(|c| c.selecionado).filter(|s| !s.is_empty()).ok_or("Não consegui ler o que está marcado.")?;
                self.opcoes_de_correcao(&s);
                Ok(())
            }
            Acao::IrPara(l) => m.teclas(
                &match l {
                    Lugar::InicioTexto => atalho(&[CTRL], sis::INICIO),
                    Lugar::FimTexto => atalho(&[CTRL], sis::FIM),
                    Lugar::InicioLinha => atalho(&[], sis::INICIO),
                    Lugar::FimLinha => atalho(&[], sis::FIM),
                },
                1,
            ),
            Acao::IrAo(depois, s) => {
                self.selecionar(m, &Trecho::Escrito(s.clone()), &at)?;
                std::thread::sleep(Duration::from_millis(60));
                m.teclas(&atalho(&[], if *depois { sis::DIREITA } else { sis::ESQUERDA }), 1)
            }
            Acao::Andar(u, frente, n) => {
                let (h, v) = if *frente { (sis::DIREITA, sis::BAIXO) } else { (sis::ESQUERDA, sis::CIMA) };
                m.teclas(
                    &match u {
                        Unidade::Letra => atalho(&[], h),
                        Unidade::Palavra => atalho(&[CTRL], h),
                        Unidade::Linha => atalho(&[], v),
                        Unidade::Paragrafo => atalho(&[CTRL], v),
                    },
                    *n,
                )
            }
            Acao::Formatar(Formato::Negrito) => m.teclas(&at.negrito, 1),
            Acao::Formatar(Formato::Italico) => m.teclas(&ctrl('I'), 1),
            Acao::Formatar(Formato::Sublinhado) => m.teclas(&at.sublinhar, 1),
            Acao::Formatar(f) => {
                let c = itens::campo().filter(|c| !c.selecionado.is_empty()).ok_or("Selecione o texto antes.")?;
                let novo = texto::formatar(&c.selecionado, *f).ok_or("Formato desconhecido.")?;
                m.escrever(&novo)?;
                self.escrito = novo;
                Ok(())
            }
            Acao::Copiar => m.teclas(&ctrl('C'), 1),
            Acao::Recortar => m.teclas(&ctrl('X'), 1),
            Acao::Colar => m.teclas(&ctrl('V'), 1),
            Acao::Desfazer => m.teclas(&ctrl('Z'), 1),
            Acao::Refazer => m.teclas(&at.refazer, 1),
            Acao::Personalizado(i) => {
                let p = self.config.personalizados.get(*i).cloned().ok_or("Esse comando não existe mais.")?;
                for passo in &p.passos {
                    passo.conferir()?;
                    match passo {
                        Passo::Texto(t) => m.escrever(t)?,
                        Passo::Teclas(t) => m.teclas(&combo(t).ok_or("Atalho inválido.")?, 1)?,
                        Passo::Abrir(x) => m.abrir(x)?,
                        Passo::Esperar(ms) => std::thread::sleep(Duration::from_millis(*ms as u64)),
                    }
                }
                Ok(())
            }
            // Tratadas em `fazer`.
            Acao::Acordar | Acao::Dormir | Acao::Desligar | Acao::Modo(_) | Acao::Ajuda | Acao::Guia | Acao::Ocultar
            | Acao::Parar | Acao::MostrarNumeros | Acao::MostrarGrade | Acao::Grade(_) | Acao::GradeVoltar
            | Acao::ListarJanelas | Acao::MarcarArrasto | Acao::MostrarNumerosBarra | Acao::Velocidade(_) | Acao::SoltarTeclas
            | Acao::Vocabulario => Ok(()),
        }
    }

    fn clicar_nome(&mut self, m: &Mao, c: Clique, nome: &str) -> Result<(), String> {
        let j = self.janela(None)?;
        let v = itens::itens(j.h)?;
        let alvo = crate::numeros::limpar(nome);
        let iguais: Vec<Item> =
            v.iter().filter(|i| crate::frases::falavel(&i.nome).is_some_and(|n| crate::numeros::limpar(&n) == alvo)).cloned().collect();
        if iguais.len() > 1 {
            // Mais de um com o mesmo nome: a pessoa escolhe pelo número.
            let n = iguais.len();
            self.por_camada(Camada::Numeros(iguais));
            return Err(format!("Há {n} itens com esse nome. Diga o número."));
        }
        let i = iguais.first().or_else(|| sis::melhor(&v, nome, |i| vec![i.nome.clone()])).ok_or(format!("Não achei \"{nome}\" nessa janela."))?;
        m.clicar(Some(i.ret.centro()), c)
    }

    fn clicar_numero(&mut self, m: &Mao, c: Clique, n: u32) -> Result<(), String> {
        let i = (n as usize).checked_sub(1).ok_or("Esse número não está na tela.")?;
        match std::mem::replace(&mut self.camada, Camada::Nada) {
            Camada::Numeros(v) if i < v.len() => {
                self.por_camada(Camada::Nada);
                std::thread::sleep(Duration::from_millis(60));
                m.clicar(Some(v[i].ret.centro()), c)
            }
            Camada::Opcoes(v) if i < v.len() => {
                self.por_camada(Camada::Nada);
                if self.livre.is_some() && matches!(v[i], Escolha::Trocar(_)) {
                    self.mesmo_campo()?;
                }
                match &v[i] {
                    Escolha::Janela(j) => m.janela(j, JanelaAcao::Trocar),
                    Escolha::Trocar(t) if t.is_empty() => m.teclas(&atalho(&[], sis::APAGAR), 1),
                    Escolha::Trocar(t) => {
                        self.escrito = t.clone();
                        if let Some(u) = &mut self.ultimo {
                            u.texto = t.clone();
                        }
                        m.escrever(t)
                    }
                }
            }
            Camada::Nada => Err("Diga \"mostrar números\" antes.".into()),
            outra => {
                self.camada = outra;
                Err(format!("Não há o número {n} na tela."))
            }
        }
    }

    fn escrever(&mut self, m: &Mao, t: &str) -> Result<(), String> {
        // Com o Ctrl preso, letras virariam atalhos.
        for v in std::mem::take(&mut self.segurando) {
            let _ = m.segurar(v, false);
        }
        let c = itens::campo();
        if c.as_ref().is_some_and(|c| c.senha) {
            // Em campo de senha: sem mexer no texto e sem guardar.
            self.escrito.clear();
            return m.escrever(t);
        }
        let novo = match c {
            Some(Campo { antes, .. }) => texto::juntar(&antes, t),
            None => texto::juntar(&self.escrito, t),
        };
        m.escrever(&novo)?;
        self.escrito = novo;
        Ok(())
    }

    fn selecionar(&mut self, m: &Mao, t: &Trecho, at: &Atalhos) -> Result<(), String> {
        let so = |v| atalho(&[], v);
        let shift = |v| atalho(&[SHIFT], v);
        let cs = |v| atalho(&[CTRL, SHIFT], v);
        match t {
            Trecho::Isso => {
                if itens::campo().is_some_and(|c| !c.selecionado.is_empty()) {
                    return Ok(());
                }
                // Quebra de linha conta como uma tecla, como qualquer letra.
                let n = self.escrito.chars().count() as u32;
                if n == 0 {
                    return Err("Selecione algo antes.".into());
                }
                m.teclas(&shift(sis::ESQUERDA), n)
            }
            Trecho::Tudo => m.teclas(&at.tudo, 1),
            Trecho::PalavrasAntes(n) => m.teclas(&cs(sis::ESQUERDA), *n),
            Trecho::PalavrasDepois(n) => m.teclas(&cs(sis::DIREITA), *n),
            Trecho::LetrasAntes(n) => m.teclas(&shift(sis::ESQUERDA), *n),
            Trecho::LetrasDepois(n) => m.teclas(&shift(sis::DIREITA), *n),
            Trecho::LinhasAntes(n) => m.teclas(&shift(sis::CIMA), *n),
            Trecho::LinhasDepois(n) => m.teclas(&shift(sis::BAIXO), *n),
            Trecho::AteInicio => m.teclas(&cs(sis::INICIO), 1),
            Trecho::AteFim => m.teclas(&cs(sis::FIM), 1),
            Trecho::Entre(a, b) => {
                let c = itens::campo().ok_or("Esse campo não deixa ler o texto.")?;
                let achado = texto::entre(&c.texto, a, b).ok_or(format!("Não achei de \"{a}\" até \"{b}\" no texto."))?;
                itens::selecionar(m, &achado)
            }
            Trecho::Linha => {
                m.teclas(&so(sis::INICIO), 1)?;
                m.teclas(&shift(sis::FIM), 1)
            }
            Trecho::Paragrafo => {
                m.teclas(&atalho(&[CTRL], sis::CIMA), 1)?;
                m.teclas(&cs(sis::BAIXO), 1)
            }
            Trecho::Escrito(s) => {
                let c = itens::campo().ok_or("Esse campo não deixa ler o texto.")?;
                let achado = texto::achar(&c.texto, s).ok_or(format!("Não achei \"{s}\" no texto."))?;
                itens::selecionar(m, &achado)
            }
        }
    }
}

const APAGAR: &str = "Apagar para dizer de novo";

fn so_escreve(p: &Personalizado) -> bool {
    p.passos.iter().all(|x| matches!(x, Passo::Texto(_) | Passo::Esperar(_)))
}

fn trancar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn reconhecedor() -> Option<Reconhecedor> {
    voz::reconhecedores().into_iter().filter(|r| r.idioma == 0x416).max_by_key(|r| r.onecore)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn cerebro() -> (Cerebro, Arc<Mutex<Vec<Aviso>>>) {
        let v = Arc::new(Mutex::new(Vec::new()));
        let w = v.clone();
        let (tx, _rx) = channel();
        let mut c = Cerebro::novo(Config::default(), Default::default(), Box::new(move |a| w.lock().unwrap().push(a)), tx);
        c.mic = Microfone::Ouvindo;
        (c, v)
    }
    fn diz(t: &str, conf: f32) -> Frase {
        Frase { texto: t.into(), confianca: conf, pior_palavra: conf, cobertura: 1.0, ..Default::default() }
    }
    fn ultima(v: &Arc<Mutex<Vec<Aviso>>>) -> (Tipo, String) {
        v.lock().unwrap().iter().rev().find_map(|a| if let Aviso::Resposta(t, s) = a { Some((*t, s.clone())) } else { None }).expect("sem resposta")
    }

    #[test]
    fn confianca_baixa_nao_executa() {
        let (mut c, v) = cerebro();
        c.frase(diz("dormir", 0.2));
        assert_eq!(c.mic, Microfone::Ouvindo);
        assert_eq!(ultima(&v).0, Tipo::Atencao);
        c.frase(diz("dormir", 0.9));
        assert_eq!(c.mic, Microfone::Dormindo);
    }

    #[test]
    fn dormindo_ignora_tudo_calado() {
        let (mut c, v) = cerebro();
        c.frase(diz("dormir", 0.95));
        let antes = v.lock().unwrap().len();
        c.frase(diz("fechar janela", 0.99));
        c.frase(diz("mostrar grade", 0.99));
        assert_eq!(v.lock().unwrap().len(), antes);
        c.frase(diz("acordar", 0.95));
        assert_eq!(c.mic, Microfone::Ouvindo);
    }

    #[test]
    fn grade_por_voz() {
        let (mut c, v) = cerebro();
        c.frase(diz("mostrar grade", 0.9));
        c.frase(diz("cinco", 0.9));
        let Camada::Grade(g) = &c.camada else { panic!() };
        assert!(g.atual().w * 2 < sis::tela(None).w);
        c.frase(diz("voltar grade", 0.9));
        c.frase(diz("voltar grade", 0.9));
        assert_eq!(ultima(&v).0, Tipo::Erro);
        c.frase(diz("ocultar", 0.9));
        assert!(matches!(c.camada, Camada::Nada));
        assert_eq!(c.nomes.numeros, 0);
    }

    /// Um cérebro ditando com o modelo de mentira.
    fn ditando() -> (Cerebro, Arc<Mutex<Vec<Aviso>>>) {
        let (mut c, v) = cerebro();
        c.config.ditado_livre = true;
        c.config.personalizados = vec![
            Personalizado { frase: "minha assinatura".into(), passos: vec![Passo::Texto("Ana".into())], ativo: true },
            Personalizado { frase: "abrir o banco".into(), passos: vec![Passo::Abrir("https://exemplo.com".into())], ativo: true },
        ];
        c.trocar_modo(Modo::Ditado);
        assert!(c.ditando() && c.livre.as_ref().unwrap().livre.is_none());
        (c, v)
    }
    fn fala(c: &mut Cerebro, de: u64, ate: u64, t: &str) {
        c.disse(Dito::Trecho { de, ate });
        c.disse(Dito::Texto { de, ate, texto: Some(t.into()) });
    }

    #[test]
    fn modelo_so_com_a_opcao_no_ditado_e_ouvindo() {
        let (mut c, _) = cerebro();
        c.trocar_modo(Modo::Ditado);
        assert!(c.livre.is_none(), "desligado por padrão");
        c.pedido(Pedido::Config(Config { ditado_livre: true, ..Default::default() }));
        assert!(c.livre.is_some());
        c.acordar(false);
        assert!(c.livre.is_none());
        c.acordar(true);
        assert!(c.livre.is_some());
        c.trocar_modo(Modo::Comando);
        assert!(c.livre.is_none());
        c.trocar_modo(Modo::Ditado);
        c.desligar();
        assert!(c.livre.is_none());
    }

    #[test]
    fn modelo_que_falha_nao_fica_tentando() {
        let (mut c, v) = ditando();
        c.disse(Dito::Erro("Pouca memória".into()));
        assert!(c.livre.is_none());
        assert_eq!(ultima(&v), (Tipo::Erro, "Pouca memória".into()));
        c.acertar_livre();
        assert!(c.livre.is_none());
    }

    #[test]
    fn texto_ditado_nunca_vira_comando() {
        // O modelo escreve exatamente a frase de um comando: continua sendo só texto.
        for t in ["Dormir", "fechar janela", "abrir o banco", "Desligar o microfone.", "modo comando", "pressionar enter", "apagar tudo"] {
            let (mut c, v) = ditando();
            fala(&mut c, 16_000, 48_000, t);
            assert_eq!(c.mic, Microfone::Ouvindo, "{t}");
            assert_eq!(c.modo, Modo::Ditado, "{t}");
            let (tipo, s) = ultima(&v);
            assert_eq!(tipo, Tipo::Certo);
            assert!(s.starts_with(&format!("Escrever \"{t}\"")), "{s}");
        }
    }

    #[test]
    fn comando_sozinho_funciona_no_ditado_livre() {
        let (mut c, v) = ditando();
        c.frase(Frase { de: 16_000, ate: 30_000, faixa: 0, ..diz("dormir", 0.95) });
        assert_eq!(c.mic, Microfone::Ouvindo, "espera a fala fechar");
        c.disse(Dito::Trecho { de: 15_000, ate: 31_000 });
        assert_eq!(c.mic, Microfone::Dormindo);
        let n = v.lock().unwrap().len();
        // A transcrição da mesma fala chega depois e é ignorada.
        c.pedido(Pedido::Livre(c.livre_vez - 1, Dito::Texto { de: 15_000, ate: 31_000, texto: Some("Dormir.".into()) }));
        assert_eq!(v.lock().unwrap().len(), n);
    }

    #[test]
    fn comando_que_abre_programa_nao_vale_no_ditado_livre() {
        let (mut c, v) = ditando();
        assert_eq!(c.meus(), ["minha assinatura"]);
        c.disse(Dito::Trecho { de: 0, ate: 16_000 });
        c.frase(Frase { de: 0, ate: 16_000, ..diz("abrir o banco", 0.99) });
        c.disse(Dito::Texto { de: 0, ate: 16_000, texto: Some("Abrir o banco.".into()) });
        assert!(ultima(&v).1.starts_with("Escrever \"Abrir o banco.\""));
    }

    #[test]
    fn senha_e_campo_desconhecido_nao_recebem_ditado() {
        const BOM: fn() -> Visto = || Visto { senha: Some(false), so_leitura: Some(false), ligado: true, de_texto: true, exe: "notepad".into(), quem: vec![1], ..Default::default() };
        const SENHA: fn() -> Visto = || Visto { senha: Some(true), ..BOM() };
        const OUTRO: fn() -> Visto = || Visto { quem: vec![2], ..BOM() };
        for olhar in [SENHA, Visto::default] {
            let (mut c, v) = ditando();
            c.olhar = olhar;
            c.disse(Dito::Parcial("segredo".into()));
            fala(&mut c, 0, 16_000, "segredo");
            let (tipo, s) = ultima(&v);
            assert!(tipo == Tipo::Atencao && s.contains("Não escrevi"), "{s}");
            // O que foi dito não aparece em lugar nenhum.
            assert!(!format!("{:?}", v.lock().unwrap()).contains("segredo"));
        }
        // O foco foi para a senha, ou para outro campo, enquanto o texto era calculado.
        for depois in [SENHA, OUTRO] {
            let (mut c, v) = ditando();
            c.olhar = BOM;
            c.disse(Dito::Trecho { de: 0, ate: 16_000 });
            c.olhar = depois;
            c.disse(Dito::Texto { de: 0, ate: 16_000, texto: Some("bom dia".into()) });
            assert!(ultima(&v).1.contains("Não escrevi"));
        }
    }

    fn opcoes(v: &Arc<Mutex<Vec<Aviso>>>) -> Vec<String> {
        v.lock().unwrap().iter().rev().find_map(|a| if let Aviso::Sobre(Sobre::Opcoes(_, o)) = a { Some(o.clone()) } else { None }).expect("sem opções")
    }

    #[test]
    fn trocas_da_pessoa_entram_no_ditado() {
        let (mut c, v) = ditando();
        c.config.trocas = vec![Troca { ouvir: "mac tube".into(), escrever: "Maktub".into() }];
        fala(&mut c, 0, 16_000, "Abra o Mac Tube.");
        assert!(ultima(&v).1.starts_with("Escrever \"Abra o Maktub.\""));
    }

    #[test]
    fn corrigir_isso_mostra_outras_formas_de_ouvir() {
        let (mut c, v) = ditando();
        c.disse(Dito::Trecho { de: 100_000, ate: 130_000 });
        c.frase(Frase { de: 101_000, ate: 129_000, ..diz("corrigir isso", 0.95) });
        assert_eq!(ultima(&v).0, Tipo::Erro, "nada foi ditado ainda");
        fala(&mut c, 200_000, 260_000, "O preço da caça.");
        c.disse(Dito::Trecho { de: 300_000, ate: 330_000 });
        c.frase(Frase { de: 301_000, ate: 329_000, ..diz("corrigir isso", 0.95) });
        let antes = opcoes(&v);
        assert!(antes.contains(&APAGAR.to_string()));
        // De outra fala: não vale.
        assert_eq!(c.corrigindo.as_ref().unwrap().0, 200_000);
        c.disse(Dito::Outras { de: 200_000, textos: vec!["o preço da casa.".into(), "O preço da caça.".into(), "o preço\r\nda asa".into()] });
        let depois = opcoes(&v);
        assert_eq!(depois[..antes.len()], antes[..], "os números já lidos não mudam");
        assert_eq!(depois[antes.len()..], ["O preço da casa.", "O preço da asa"]);
        // O número vale mesmo no ditado, e só enquanto as opções estão na tela.
        assert!(matches!(c.acao_no_ditado(&diz("cinco", 0.95)), Some(Acao::ClicarNumero(_, 5))));
        assert!(matches!(c.acao_no_ditado(&diz("cancelar", 0.95)), Some(Acao::Ocultar)));
        c.por_camada(Camada::Nada);
        assert!(c.acao_no_ditado(&diz("cinco", 0.95)).is_none());
        assert!(c.acao_no_ditado(&diz("fechar janela", 0.95)).is_none());
    }

    #[test]
    fn corrigir_nao_mexe_em_outro_campo() {
        let (mut c, _) = ditando();
        fala(&mut c, 0, 16_000, "bom dia");
        assert!(c.mesmo_campo().is_ok());
        c.olhar = Visto::default;
        assert!(c.mesmo_campo().is_err());
        c.olhar = || Visto { senha: Some(false), so_leitura: Some(false), ligado: true, de_texto: true, exe: "notepad".into(), quem: vec![9], ..Default::default() };
        assert!(c.mesmo_campo().is_err());
    }

    #[test]
    fn janelas_abertas_nao_deixam_numero_valer_no_ditado() {
        let (mut c, _) = ditando();
        c.fazer(&Acao::ListarJanelas).unwrap();
        assert!(!c.nomes.opcoes && c.acao_no_ditado(&diz("um", 0.95)).is_none());
    }

    #[test]
    fn velocidade_so_com_algo_andando() {
        let (mut c, _) = cerebro();
        assert!(c.fazer(&Acao::Velocidade(true)).is_err());
        c.movendo = Some(Direcao::Baixo);
        for _ in 0..9 {
            c.fazer(&Acao::Velocidade(true)).unwrap();
        }
        assert_eq!(c.veloc, PASSOS.len() - 1);
        assert_eq!(c.fazer(&Acao::Parar).unwrap(), "Parei");
        assert!(c.movendo.is_none() && c.fazer(&Acao::Parar).is_err());
    }

    #[test]
    fn vocabulario_novo_recarrega_a_dica() {
        let (mut c, _) = ditando();
        let vez = c.livre_vez;
        let mut n = c.config.clone();
        n.vocabulario = vec!["Maktub".into()];
        c.pedido(Pedido::Config(n));
        assert!(c.livre_vez > vez && c.livre.is_some());
    }

    #[test]
    fn sem_mao_nada_acontece() {
        let (mut c, v) = cerebro();
        assert!(c.mao.is_none());
        c.frase(diz("fechar janela", 0.99));
        assert!(ultima(&v).1.contains("nada foi feito"));
    }

    #[test]
    fn office_em_portugues_usa_os_atalhos_dele() {
        assert_eq!(atalhos("WINWORD", true).tudo, ctrl('T'));
        assert_eq!(atalhos("WINWORD", true).negrito, ctrl('N'));
        assert_eq!(atalhos("WINWORD", false).negrito, ctrl('B'));
        assert_eq!(atalhos("notepad", true).tudo, ctrl('A'));
    }
}
