//! O Narrador em si: guarda onde está, executa os comandos e decide o que falar.

use crate::comandos::{Alvo, Cmd, Unidade};
use crate::config::Config;
use crate::fala::{self, *};
use crate::mundo::*;
use crate::teclas::Cursor;
use crate::voz::{Voz, VozInstalada};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// O que a tela e o resto do app precisam fazer.
#[derive(Clone, Debug, PartialEq)]
pub enum Saida {
    Falou(String),
    Config(Config),
    Varredura(bool),
    Mudo(bool),
    Vista(&'static str),
    /// Título e itens de uma lista para escolher (links, títulos, marcos, busca).
    Lista(&'static str, Vec<String>),
    Pagina(Pagina),
    Moldura((i32, i32, i32, i32)),
    Aprender(bool),
    Passar,
    Cortina(bool),
    /// Situação da linha braille.
    Linha(String),
    Copiar(String),
    Sair,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pagina {
    Comandos,
    Historico,
    Braille,
    Localizar,
}

pub const VISTAS: [&str; 11] = ["itens", "títulos", "links", "marcos", "tabelas", "campos", "parágrafos", "linhas", "frases", "palavras", "letras"];

enum Leitura<E> {
    /// Texto do programa, linha a linha.
    Texto(Box<dyn Texto>),
    /// Item a item, até o fim da janela.
    Itens(E),
    Fila(VecDeque<String>),
}

pub struct Cerebro<M: Mundo> {
    m: M,
    voz: Voz,
    vozes: Vec<VozInstalada>,
    pub cfg: Config,
    saida: Box<dyn Fn(Saida)>,
    atual: Option<M::E>,
    antes: Option<M::E>,
    texto: Option<Box<dyn Texto>>,
    vista: usize,
    varredura: bool,
    mudo: bool,
    aprendendo: bool,
    cortina: bool,
    pub dev: bool,
    ultima: String,
    ultimo_cmd: Option<(Cmd, Instant)>,
    lendo: Option<Leitura<M::E>>,
    lista: Vec<M::E>,
    busca: String,
    contexto: Vec<String>,
    palavra: String,
    /// A varredura que a pessoa escolheu nesta janela, contra a automática.
    escolha: Option<bool>,
    janela: Option<M::E>,
    /// Janela de onde saiu a lista ou a busca: a do Narrador fica na frente enquanto se escolhe.
    raiz_da_lista: Option<M::E>,
    /// O que foi dito do item, para perceber mudança de valor sem mudança de foco.
    visto: String,
}

impl<M: Mundo> Cerebro<M> {
    pub fn novo(m: M, voz: Voz, vozes: Vec<VozInstalada>, cfg: Config, saida: Box<dyn Fn(Saida)>) -> Self {
        let c = Cerebro {
            m,
            voz,
            vozes,
            cfg,
            saida,
            atual: None,
            antes: None,
            texto: None,
            vista: 0,
            varredura: false,
            mudo: false,
            aprendendo: false,
            cortina: false,
            dev: false,
            ultima: String::new(),
            ultimo_cmd: None,
            lendo: None,
            lista: Vec::new(),
            busca: String::new(),
            contexto: Vec::new(),
            palavra: String::new(),
            escolha: None,
            janela: None,
            raiz_da_lista: None,
            visto: String::new(),
        };
        c.ajustar_voz();
        c
    }

    fn ajustar_voz(&self) {
        // Voz desinstalada: continua com a do Windows em vez de ficar mudo.
        if self.voz.ajustar(&self.cfg.voz, self.cfg.velocidade, self.cfg.volume).is_err() {
            let _ = self.voz.ajustar("", self.cfg.velocidade, self.cfg.volume);
        }
    }

    pub fn configurar(&mut self, c: Config) {
        self.cfg = c;
        self.ajustar_voz();
    }

    fn dizer(&mut self, t: &str) {
        self.dizer_com(t, 0, true);
    }

    fn dizer_com(&mut self, t: &str, tom: i32, cortar: bool) {
        let t = t.trim();
        if t.is_empty() {
            return;
        }
        self.ultima = t.to_string();
        (self.saida)(Saida::Falou(t.to_string()));
        if !self.mudo {
            let _ = self.voz.falar(&fala::pontuar(t, self.cfg.pontuacao), self.cfg.tom + tom, cortar);
        }
    }

    fn dizer_letra(&mut self, c: char) {
        let tom = if c.is_uppercase() && self.cfg.maiusculas == 2 { 5 } else { 0 };
        self.dizer_com(&fala::letra(c, self.cfg.maiusculas), tom, true);
    }

    fn mudar(&mut self, f: impl FnOnce(&mut Config)) {
        f(&mut self.cfg);
        self.cfg = self.cfg.clone().validar();
        self.ajustar_voz();
        (self.saida)(Saida::Config(self.cfg.clone()));
    }

    // ---- onde estou ----

    fn raiz(&self) -> Option<M::E> {
        self.m.janela()
    }

    fn aqui(&mut self) -> Option<M::E> {
        // Item de uma janela que fechou não leva a lugar nenhum: volta ao foco.
        if let (Some(a), Some(r)) = (&self.atual, self.raiz())
            && !self.m.igual(a, &r)
            && self.m.pai(a).is_none()
        {
            self.atual = None;
        }
        if self.atual.is_none() {
            self.atual = self.m.foco().or_else(|| self.raiz());
        }
        self.atual.clone()
    }

    /// Nomes de quem contém o item, de dentro para fora.
    fn volta(&self, e: &M::E) -> Vec<String> {
        let mut v = Vec::new();
        let mut a = e.clone();
        for _ in 0..24 {
            let Some(p) = self.m.pai(&a) else { break };
            let i = self.m.info(&p);
            let nome = i.nome.trim();
            if !nome.is_empty() && !matches!(i.tipo, TEXTO) && v.last().is_none_or(|u: &String| !u.starts_with(nome)) {
                let t = if i.marco.is_empty() { fala::tipo(i.tipo).to_string() } else { format!("marco {}", i.marco) };
                v.push(if t.is_empty() { nome.to_string() } else { format!("{nome}, {t}") });
            }
            if i.tipo == JANELA {
                break;
            }
            a = p;
        }
        v
    }

    /// O contexto que ainda não foi dito, conforme o nível.
    fn contexto_novo(&mut self, e: &M::E) -> String {
        if self.cfg.contexto == 0 {
            return String::new();
        }
        let agora = self.volta(e);
        let mut novos: Vec<String> = agora.iter().filter(|x| !self.contexto.contains(x)).cloned().collect();
        let janela = agora.last().cloned();
        self.contexto = agora;
        match self.cfg.contexto {
            1 => novos.retain(|x| Some(x) == janela.as_ref()),
            2 => {
                let j = novos.iter().position(|x| Some(x) == janela.as_ref());
                novos = novos.iter().enumerate().filter(|(i, _)| *i == 0 || Some(*i) == j).map(|x| x.1.clone()).collect();
            }
            _ => {}
        }
        novos.reverse();
        novos.join(", ")
    }

    fn ir(&mut self, e: M::E, com_contexto: bool) {
        let i = self.m.info(&e);
        self.antes = self.atual.replace(e.clone());
        self.texto = None;
        self.lendo = None;
        (self.saida)(Saida::Moldura(i.ret));
        let mut t = i.dizer(self.cfg.nivel);
        self.visto = i.dizer(3);
        if com_contexto {
            let c = self.contexto_novo(&e);
            if !c.is_empty() {
                t = if self.cfg.contexto_antes { format!("{c}. {t}") } else { format!("{t}. {c}") };
            }
        }
        if self.cfg.colunas_correio {
            for (coluna, valor) in self.m.colunas(&e) {
                t += &format!(". {coluna}: {valor}");
            }
        }
        // Senha: só o tipo; o conteúdo nunca chega aqui.
        self.dizer(&t);
        if self.cfg.focar_item && i.focavel {
            let _ = self.m.focar(&e);
        }
    }

    // ---- eventos ----

    pub fn foco_mudou(&mut self) {
        let Some(e) = self.m.foco() else { return };
        if self.atual.as_ref().is_some_and(|a| self.m.igual(a, &e)) {
            return;
        }
        let i = self.m.info(&e);
        self.palavra.clear();
        let j = self.raiz();
        if !matches!((&j, &self.janela), (Some(a), Some(b)) if self.m.igual(a, b)) {
            self.escolha = None;
            self.janela = j;
        }
        // Na web a varredura liga sozinha; em campo de texto ela sai para dar lugar à digitação.
        let sozinha = || self.cfg.varredura_na_web && (i.tipo == DOCUMENTO || self.na_web(&e));
        let quer = !matches!(i.tipo, EDICAO | COMBO) && self.escolha.unwrap_or_else(sozinha);
        if quer != self.varredura {
            self.por_varredura(quer);
        }
        self.ir(e, true);
    }

    fn na_web(&self, e: &M::E) -> bool {
        let mut a = e.clone();
        for _ in 0..24 {
            let Some(p) = self.m.pai(&a) else { return false };
            if self.m.info(&p).tipo == DOCUMENTO {
                return true;
            }
            a = p;
        }
        false
    }

    fn por_varredura(&mut self, sim: bool) {
        self.varredura = sim;
        (self.saida)(Saida::Varredura(sim));
    }

    pub fn mouse_em(&mut self, x: i32, y: i32) {
        let Some(e) = self.m.no_ponto(x, y) else { return };
        if self.atual.as_ref().is_none_or(|a| !self.m.igual(a, &e)) {
            self.ir(e, false);
        }
    }

    /// A pessoa digitou `c`. Em campo de senha não se fala nada do que foi digitado.
    pub fn digitou(&mut self, c: char) {
        // Espaço em um botão, caixa ou item não é texto: diz o que mudou.
        let texto = self.m.foco().is_none_or(|e| matches!(self.m.info(&e).tipo, EDICAO | DOCUMENTO | COMBO));
        if !texto && c == ' ' {
            return self.conferir();
        }
        if !self.cfg.eco_letras && !self.cfg.eco_palavras {
            return;
        }
        let senha = self.m.foco().is_none_or(|e| self.m.info(&e).senha);
        if senha {
            self.palavra.clear();
            if !c.is_control() {
                self.dizer("asterisco");
            }
            return;
        }
        if c.is_alphanumeric() {
            self.palavra.push(c);
        } else if c == '\u{8}' {
            self.palavra.pop();
        } else {
            let p = std::mem::take(&mut self.palavra);
            if self.cfg.eco_palavras && !p.is_empty() {
                self.dizer(&p);
                return;
            }
        }
        if self.cfg.eco_letras && !c.is_control() {
            self.dizer_letra(c);
        }
    }

    /// Aviso que o programa mandou anunciar (região viva, notificação).
    /// `urgente`: vale mais que o que está sendo dito.
    pub fn anuncio(&mut self, t: &str, urgente: bool) {
        if t.trim() != self.ultima {
            self.dizer_com(t, 0, urgente);
        }
    }

    pub fn ligar(&mut self, sim: bool) {
        self.calar();
        self.atual = None;
        self.contexto.clear();
        self.dizer(if sim { "Narrador ligado" } else { "Narrador desligado" });
        if self.cortina && !sim {
            self.cortina = false;
            (self.saida)(Saida::Cortina(false));
        }
        self.dev = false;
        self.por_varredura(false);
    }

    /// Tudo que a janela em uso conta, para a cobertura do modo de desenvolvedor.
    pub fn mapa(&self) -> Vec<(String, (i32, i32, i32, i32))> {
        self.raiz().map(|r| self.m.mapa(&r)).unwrap_or_default()
    }

    pub fn provar(&mut self) {
        self.dizer("Esta é a voz do Narrador, com a velocidade e o tom escolhidos.");
    }

    pub fn falando(&self) -> bool {
        self.voz.falando()
    }

    pub fn tecla(&mut self, nome: &str) {
        self.dizer(nome);
    }

    pub fn aprender(&mut self, tecla: &str, faz: Option<&str>) {
        self.dizer(&faz.map_or(tecla.to_string(), |f| format!("{tecla}: {f}")));
    }

    /// Mesmo item, outro valor (controle deslizante, combinação, caixa de seleção).
    fn conferir(&mut self) {
        let Some(e) = self.m.foco() else { return };
        if self.atual.as_ref().is_none_or(|a| !self.m.igual(a, &e)) {
            return;
        }
        let i = self.m.info(&e);
        let agora = i.dizer(3);
        if agora != self.visto {
            let so_valor = !i.senha && !i.valor.is_empty() && !self.visto.contains(&i.valor);
            self.dizer(if so_valor { &i.valor } else { &agora });
            self.visto = agora;
        }
    }

    /// O programa moveu o cursor de texto: diz a parte que ficou sob ele.
    pub fn cursor(&mut self, c: Cursor) {
        let Some(e) = self.m.foco() else { return };
        let tipo = self.m.info(&e).tipo;
        let Some(t) = self.m.texto(&e, true).filter(|_| matches!(tipo, EDICAO | DOCUMENTO)) else { return self.conferir() };
        self.palavra.clear();
        let s = match c {
            Cursor::Letra => {
                let l = t.ler(Unidade::Letra).chars().next();
                self.texto = Some(t);
                return match l {
                    Some(l) => self.dizer_letra(l),
                    None => self.dizer("fim"),
                };
            }
            Cursor::Palavra => t.ler(Unidade::Palavra),
            Cursor::Linha => t.ler(Unidade::Linha),
        };
        self.texto = Some(t);
        self.dizer(if s.trim().is_empty() { "linha em branco" } else { &s });
    }

    /// Chamado várias vezes por segundo: emenda a leitura contínua.
    pub fn pulso(&mut self) {
        if self.lendo.is_none() || self.voz.falando() {
            return;
        }
        let Some(l) = self.lendo.take() else { return };
        match l {
            Leitura::Texto(mut t) => {
                while t.andar(Unidade::Linha, 1) {
                    let s = t.ler(Unidade::Linha);
                    if !s.trim().is_empty() {
                        self.dizer_com(&s, 0, false);
                        self.lendo = Some(Leitura::Texto(t));
                        return;
                    }
                }
            }
            Leitura::Itens(e) => {
                if let Some(raiz) = self.raiz()
                    && let Some((x, i)) = andar(&self.m, &e, &raiz, true, |i| i.interessa())
                {
                    (self.saida)(Saida::Moldura(i.ret));
                    self.atual = Some(x.clone());
                    self.dizer_com(&i.dizer(self.cfg.nivel), 0, false);
                    self.lendo = Some(Leitura::Itens(x));
                }
            }
            Leitura::Fila(mut f) => {
                if let Some(t) = f.pop_front() {
                    self.dizer_com(&t, 0, false);
                    self.lendo = Some(Leitura::Fila(f));
                }
            }
        }
    }

    pub fn calar(&mut self) {
        self.lendo = None;
        self.voz.calar();
    }

    // ---- listas e busca ----

    fn listar(&mut self, titulo: &'static str, v: Vec<M::E>) {
        let nomes: Vec<String> = v.iter().map(|e| self.m.info(e)).map(|i| if i.titulo > 0 { format!("{} (nível {})", i.nome, i.titulo) } else if i.nome.is_empty() { i.marco } else { i.nome }).collect();
        self.lista = v;
        self.dizer(&match nomes.len() {
            0 => format!("nada em {titulo}"),
            1 => format!("{titulo}: 1"),
            n => format!("{titulo}: {n}"),
        });
        (self.saida)(Saida::Lista(titulo, nomes));
    }

    pub fn escolher(&mut self, i: usize) {
        if let Some(e) = self.lista.get(i).cloned() {
            let _ = self.m.focar(&e);
            self.ir(e, true);
        }
    }

    pub fn buscar(&mut self, t: &str) {
        self.busca = t.trim().to_lowercase();
        let raiz = self.raiz_da_lista.clone().or_else(|| self.raiz());
        let (Some(raiz), false) = (raiz, self.busca.is_empty()) else { return };
        let mut v = Vec::new();
        let mut e = raiz.clone();
        let b = self.busca.clone();
        while v.len() < 200 {
            let Some((x, _)) = andar(&self.m, &e, &raiz, true, |i| i.interessa() && !i.senha && (i.nome.to_lowercase().contains(&b) || i.valor.to_lowercase().contains(&b))) else { break };
            v.push(x.clone());
            e = x;
        }
        self.listar("resultados", v);
    }

    fn achar(&mut self, frente: bool, o_que: &str, serve: impl Fn(&Item) -> bool) {
        let (Some(e), Some(raiz)) = (self.aqui(), self.raiz()) else { return self.dizer("nenhuma janela") };
        match andar(&self.m, &e, &raiz, frente, serve) {
            Some((x, _)) => self.ir(x, false),
            None if o_que.is_empty() => self.dizer(if frente { "fim" } else { "começo" }),
            None => self.dizer(&format!("{} {o_que}", if frente { "não há próximo" } else { "não há anterior" })),
        }
    }

    // ---- texto ----

    fn pegar_texto(&mut self) -> Option<Box<dyn Texto>> {
        if let Some(t) = self.texto.take() {
            return Some(t);
        }
        let e = self.aqui()?;
        // Sem texto próprio: percorre o que seria falado. Senha fica no tipo.
        self.m.texto(&e, true).or_else(|| Some(Box::new(Solto::novo(&self.m.info(&e).dizer(1)))))
    }

    fn mover_texto(&mut self, u: Unidade, n: i32, duas_vezes: bool) {
        let Some(mut t) = self.pegar_texto() else { return self.dizer("sem texto") };
        if n != 0 && !t.andar(u, n) {
            self.texto = Some(t);
            return self.dizer(if n > 0 { "fim do texto" } else { "começo do texto" });
        }
        let s = t.ler(u);
        self.texto = Some(t);
        match (u, s.chars().next()) {
            (_, None) => self.dizer("em branco"),
            (Unidade::Letra, Some(c)) if duas_vezes => self.dizer(&fala::fonetica(c)),
            (Unidade::Letra, Some(c)) => self.dizer_letra(c),
            (Unidade::Palavra, _) if duas_vezes => self.dizer(&fala::soletrar(&s, self.cfg.maiusculas)),
            _ if s.trim().is_empty() => self.dizer("em branco"),
            _ => self.dizer(&s),
        }
    }

    fn passo_da_vista(&mut self, n: i32) {
        let f = n > 0;
        match VISTAS[self.vista] {
            "títulos" => self.achar(f, "título", |i| combina(i, Alvo::Titulo(0))),
            "links" => self.achar(f, "link", |i| combina(i, Alvo::Link)),
            "marcos" => self.achar(f, "marco", |i| combina(i, Alvo::Marco)),
            "tabelas" => self.achar(f, "tabela", |i| combina(i, Alvo::Tabela)),
            "campos" => self.achar(f, "campo", |i| combina(i, Alvo::Campo)),
            "parágrafos" => self.mover_texto(Unidade::Paragrafo, n, false),
            "linhas" => self.mover_texto(Unidade::Linha, n, false),
            "frases" => self.mover_texto(Unidade::Frase, n, false),
            "palavras" => self.mover_texto(Unidade::Palavra, n, false),
            "letras" => self.mover_texto(Unidade::Letra, n, false),
            _ => self.achar(f, "", |i| i.interessa()),
        }
    }

    // ---- tabelas ----

    fn celula(&mut self, f: impl FnOnce(&Celula) -> (i32, i32)) {
        let Some(e) = self.aqui() else { return };
        let Some(c) = self.m.celula(&e) else { return self.dizer("fora de uma tabela") };
        let (l, k) = f(&c);
        if l < 0 || k < 0 || l >= c.linhas || k >= c.colunas {
            return self.dizer("borda da tabela");
        }
        let Some(x) = self.m.celula_em(&e, l, k) else { return self.dizer("célula vazia") };
        self.ir(x, false);
        // Mudou de linha ou de coluna: diz o cabeçalho junto, sem cortar a célula.
        let cab = self.atual.clone().and_then(|e| self.m.cabecalho(&e, k == c.coluna));
        if let Some(cab) = cab.filter(|n| !self.ultima.starts_with(n.as_str())) {
            self.dizer_com(&cab, 0, false);
        }
    }

    fn ler_faixa(&mut self, linha: bool) {
        let Some(e) = self.aqui() else { return };
        let Some(c) = self.m.celula(&e) else { return self.dizer("fora de uma tabela") };
        let n = if linha { c.colunas } else { c.linhas };
        let v: Vec<String> = (0..n.min(200))
            .filter_map(|k| if linha { self.m.celula_em(&e, c.linha, k) } else { self.m.celula_em(&e, k, c.coluna) })
            .map(|x| self.m.info(&x))
            .map(|i| if i.valor.is_empty() { i.nome } else { i.valor })
            .collect();
        self.dizer(&v.join(", "));
    }

    // ---- comandos ----

    pub fn comando(&mut self, c: Cmd) {
        let duas = self.ultimo_cmd.is_some_and(|(u, q)| u == c && q.elapsed() < Duration::from_millis(600));
        self.ultimo_cmd = (!duas).then(|| (c, Instant::now()));
        if self.aprendendo && c != Cmd::Aprender {
            return;
        }
        if self.lendo.is_some() {
            self.lendo = None;
        }
        match c {
            Cmd::Sair => {
                self.dizer("Saindo do Narrador");
                (self.saida)(Saida::Sair);
            }
            Cmd::Aprender => {
                self.aprendendo = !self.aprendendo;
                (self.saida)(Saida::Aprender(self.aprendendo));
                self.dizer(if self.aprendendo { "Aprendizado de teclas ligado. Aperte qualquer tecla" } else { "Aprendizado de teclas desligado" });
            }
            Cmd::Parar => self.calar(),
            Cmd::Proximo => self.passo_da_vista(1),
            Cmd::Anterior => self.passo_da_vista(-1),
            Cmd::VistaProxima | Cmd::VistaAnterior => {
                let n = VISTAS.len();
                self.vista = (self.vista + if c == Cmd::VistaProxima { 1 } else { n - 1 }) % n;
                (self.saida)(Saida::Vista(VISTAS[self.vista]));
                self.dizer(VISTAS[self.vista]);
            }
            Cmd::ListaComandos => (self.saida)(Saida::Pagina(Pagina::Comandos)),
            Cmd::Historico => (self.saida)(Saida::Pagina(Pagina::Historico)),
            Cmd::Braille => (self.saida)(Saida::Pagina(Pagina::Braille)),
            Cmd::Localizar => {
                self.raiz_da_lista = self.raiz();
                (self.saida)(Saida::Pagina(Pagina::Localizar));
            }
            Cmd::LocalizarProximo | Cmd::LocalizarAnterior => {
                let b = self.busca.clone();
                if b.is_empty() {
                    return self.comando(Cmd::Localizar);
                }
                self.achar(c == Cmd::LocalizarProximo, "resultado", |i| i.interessa() && !i.senha && (i.nome.to_lowercase().contains(&b) || i.valor.to_lowercase().contains(&b)));
            }
            Cmd::ComandosItem => {
                let Some(e) = self.aqui() else { return };
                let v = self.m.acoes(&e);
                self.dizer(&if v.is_empty() { "nada a fazer com este item".to_string() } else { format!("Dá para {}", v.join(", ")) });
            }
            Cmd::Agir => {
                let Some(e) = self.aqui() else { return };
                match self.m.agir(&e) {
                    Ok(t) => self.dizer(&t),
                    Err(t) => self.dizer(&t),
                }
            }
            Cmd::BarraStatus => {
                let nome = self.raiz().and_then(|r| andar(&self.m, &r, &r, true, |i| i.tipo == BARRA_STATUS)).map(|(e, _)| self.todo_o_texto(&e));
                self.dizer(&nome.unwrap_or("esta janela não tem barra de status".into()));
            }
            Cmd::DataHora => self.dizer(&crate::sistema::data_hora()),
            Cmd::Bateria => self.dizer(&crate::sistema::bateria_e_rede()),
            Cmd::Cortina => {
                self.cortina = !self.cortina;
                (self.saida)(Saida::Cortina(self.cortina));
                self.dizer(if self.cortina { "Cortina ligada: a tela está preta" } else { "Cortina desligada" });
            }
            Cmd::Resumo => {
                let Some(r) = self.raiz() else { return };
                let n = |a| self.m.todos(&r, a).len();
                let v = [(n(Alvo::Titulo(0)), "título"), (n(Alvo::Link), "link"), (n(Alvo::Marco), "marco"), (n(Alvo::Tabela), "tabela"), (n(Alvo::Campo), "campo")];
                let t: Vec<String> = v.iter().filter(|x| x.0 > 0).map(|x| format!("{} {}{}", x.0, x.1, if x.0 > 1 { "s" } else { "" })).collect();
                self.dizer(&if t.is_empty() { "página sem títulos, links ou campos".to_string() } else { t.join(", ") });
            }
            Cmd::Mudo => {
                if self.mudo {
                    self.mudo = false;
                    self.dizer("Fala ligada");
                } else {
                    self.dizer("Fala desligada");
                    self.mudo = true;
                }
                (self.saida)(Saida::Mudo(self.mudo));
            }
            Cmd::Travar => {
                self.mudar(|c| c.travada = !c.travada);
                self.dizer(if self.cfg.travada { "Tecla Narrador travada" } else { "Tecla Narrador solta" });
            }
            Cmd::Passar => {
                (self.saida)(Saida::Passar);
                self.dizer("A próxima tecla vai para o programa");
            }
            Cmd::Maiusculas => {
                self.mudar(|c| c.maiusculas = (c.maiusculas + 1) % 3);
                self.dizer(["Maiúsculas sem aviso", "Dizer maiúscula", "Maiúsculas com tom mais alto"][self.cfg.maiusculas as usize]);
            }
            Cmd::Mouse => {
                self.mudar(|c| c.mouse = !c.mouse);
                self.dizer(if self.cfg.mouse { "Leitura do mouse ligada" } else { "Leitura do mouse desligada" });
            }
            Cmd::Volume(n) => {
                self.mudar(|c| c.volume += n * 5);
                self.dizer(&format!("Volume {}", self.cfg.volume));
            }
            Cmd::Velocidade(n) => {
                self.mudar(|c| c.velocidade += n);
                self.dizer(&format!("Velocidade {}", (self.cfg.velocidade + 10) * 5));
            }
            Cmd::Voz(n) => {
                if self.vozes.is_empty() {
                    return self.dizer("só há uma voz");
                }
                let t = self.vozes.len() as i32;
                let i = self.vozes.iter().position(|v| v.id == self.cfg.voz).unwrap_or(0) as i32;
                let v = self.vozes[(i + n).rem_euclid(t) as usize].clone();
                self.mudar(|c| c.voz = v.id);
                self.dizer(&v.nome);
            }
            Cmd::Pontuacao(n) => {
                self.mudar(|c| c.pontuacao += n);
                self.dizer(["Sem pontuação", "Alguma pontuação", "Quase toda a pontuação", "Toda a pontuação"][self.cfg.pontuacao as usize]);
            }
            Cmd::Verbosidade(n) => {
                self.mudar(|c| c.nivel = (c.nivel - 1 + n).rem_euclid(5) + 1);
                self.dizer(&format!("Detalhes, nível {}", self.cfg.nivel));
            }
            Cmd::EcoLetras => {
                self.mudar(|c| c.eco_letras = !c.eco_letras);
                self.dizer(if self.cfg.eco_letras { "Dizer as letras digitadas" } else { "Letras digitadas em silêncio" });
            }
            Cmd::ContextoNivel => {
                self.mudar(|c| c.contexto = (c.contexto + 1) % 4);
                self.dizer(["Sem contexto", "Contexto: só a janela", "Contexto: o mais próximo", "Contexto completo"][self.cfg.contexto as usize]);
            }
            Cmd::ContextoOrdem => {
                self.mudar(|c| c.contexto_antes = !c.contexto_antes);
                self.dizer(if self.cfg.contexto_antes { "Contexto antes do item" } else { "Contexto depois do item" });
            }
            Cmd::Contexto => {
                let Some(e) = self.aqui() else { return };
                let mut v = self.volta(&e);
                v.reverse();
                self.dizer(&if v.is_empty() { "sem contexto".to_string() } else { v.join(", ") });
            }
            Cmd::LerItem | Cmd::LerAvancado => {
                let Some(e) = self.aqui() else { return self.dizer("nenhum item") };
                let i = self.m.info(&e);
                (self.saida)(Saida::Moldura(i.ret));
                if duas {
                    let t = i.nome.clone();
                    return self.dizer(&fala::soletrar(&t, self.cfg.maiusculas));
                }
                self.dizer(&i.dizer(if c == Cmd::LerAvancado { 5 } else { self.cfg.nivel }));
            }
            Cmd::Titulo => {
                let t = self.raiz().map(|r| self.m.info(&r).nome).unwrap_or_default();
                self.dizer(if t.is_empty() { "janela sem título" } else { &t });
            }
            Cmd::LerJanela => {
                let Some(r) = self.raiz() else { return };
                let t = self.m.info(&r).nome;
                self.dizer(&format!("{t}, janela"));
                self.lendo = Some(Leitura::Itens(r));
            }
            Cmd::Repetir => {
                let t = self.ultima.clone();
                self.dizer(if t.is_empty() { "nada foi dito ainda" } else { &t });
            }
            Cmd::Copiar => {
                (self.saida)(Saida::Copiar(self.ultima.clone()));
                let t = std::mem::take(&mut self.ultima);
                self.dizer("Copiado");
                self.ultima = t;
            }
            Cmd::Selecao => {
                let t = self.m.foco().map(|e| self.m.selecao(&e)).unwrap_or_default();
                let t = if t.trim().is_empty() {
                    "nada selecionado".to_string()
                } else if duas {
                    fala::soletrar(&t, self.cfg.maiusculas)
                } else {
                    format!("{t}, selecionado")
                };
                self.dizer(&t);
            }
            Cmd::LerDocumento | Cmd::LerDoCursor => self.ler_corrido(c == Cmd::LerDocumento),
            Cmd::LerDoInicio => {
                let Some(t) = self.pegar_texto() else { return };
                let s = t.ate_aqui();
                self.texto = Some(t);
                let mut f: VecDeque<String> = s.split_inclusive(['\n', '\r', '.']).map(String::from).filter(|x| x.trim().len() > 1).collect();
                match f.pop_front() {
                    Some(p) => {
                        self.dizer(&p);
                        self.lendo = Some(Leitura::Fila(f));
                    }
                    None => self.dizer("começo do texto"),
                }
            }
            Cmd::Texto(u, n) => self.mover_texto(u, n, duas && n == 0),
            Cmd::Formatacao => {
                let Some(t) = self.pegar_texto() else { return };
                let f = t.formato();
                self.texto = Some(t);
                self.dizer(if f.is_empty() { "sem formatação" } else { &f });
            }
            Cmd::TextoInicio | Cmd::TextoFim => {
                let Some(mut t) = self.pegar_texto() else { return };
                t.ponta(c == Cmd::TextoFim);
                let s = t.ler(Unidade::Linha);
                self.texto = Some(t);
                self.dizer(&format!("{}. {s}", if c == Cmd::TextoFim { "fim do texto" } else { "começo do texto" }));
            }
            Cmd::CelulaPrimeira => self.celula(|_| (0, 0)),
            Cmd::CelulaUltima => self.celula(|c| (c.linhas - 1, c.colunas - 1)),
            Cmd::Celula(l, k) => self.celula(|c| (c.linha + l, c.coluna + k)),
            Cmd::ConteudoCelula => self.celula(|c| (c.linha, c.coluna)),
            Cmd::CabecalhoLinha | Cmd::CabecalhoColuna => {
                let t = self.aqui().and_then(|e| self.m.cabecalho(&e, c == Cmd::CabecalhoLinha));
                self.dizer(&t.unwrap_or("sem cabeçalho".into()));
            }
            Cmd::LerLinha => self.ler_faixa(true),
            Cmd::LerColuna => self.ler_faixa(false),
            Cmd::PosicaoCelula => {
                let t = self.aqui().and_then(|e| self.m.celula(&e));
                self.dizer(&t.map_or("fora de uma tabela".into(), |c| format!("linha {} de {}, coluna {} de {}", c.linha + 1, c.linhas, c.coluna + 1, c.colunas)));
            }
            Cmd::ItemPrimeiro => {
                self.atual = self.raiz();
                self.achar(true, "", |i| i.interessa());
            }
            Cmd::ItemUltimo => {
                let Some(mut e) = self.raiz() else { return };
                while let Some(f) = self.m.filho(&e, true) {
                    e = f;
                }
                if self.m.info(&e).interessa() {
                    return self.ir(e, false);
                }
                self.atual = Some(e);
                self.achar(false, "", |i| i.interessa());
            }
            Cmd::Voltar => match self.antes.take() {
                Some(e) => self.ir(e, true),
                None => self.dizer("não há para onde voltar"),
            },
            Cmd::MarcoPrincipal => {
                let e = self.raiz().and_then(|r| self.m.todos(&r, Alvo::Marco).into_iter().find(|e| self.m.info(e).marco == "principal"));
                match e {
                    Some(e) => self.ir(e, false),
                    None => self.dizer("não há conteúdo principal marcado"),
                }
            }
            Cmd::CursorAqui => match self.m.foco() {
                Some(e) => self.ir(e, true),
                None => self.dizer("nada tem o foco"),
            },
            Cmd::FocarItem => {
                let Some(e) = self.aqui() else { return };
                match self.m.focar(&e) {
                    Ok(()) => self.dizer("foco aqui"),
                    Err(t) => self.dizer(&t),
                }
            }
            Cmd::ItemLigado => match self.aqui().and_then(|e| self.m.ligado(&e)) {
                Some(e) => self.ir(e, false),
                None => self.dizer("nenhum item relacionado"),
            },
            Cmd::Anotacao => match self.aqui().and_then(|e| self.m.anotacao(&e)) {
                Some(e) => self.ir(e, false),
                None => self.dizer("nenhuma anotação aqui"),
            },
            Cmd::UltimoDaArea => match self.aqui().and_then(|e| self.m.pai(&e)).and_then(|p| self.m.filho(&p, true)) {
                Some(e) => self.ir(e, false),
                None => self.dizer("nada dentro"),
            },
            Cmd::Dev => {
                self.dev = !self.dev;
                self.dizer(if self.dev { "Modo de desenvolvedor ligado: a tela mostra só o que os programas contam" } else { "Modo de desenvolvedor desligado" });
            }
            Cmd::Colunas => {
                self.mudar(|c| c.colunas_correio = !c.colunas_correio);
                self.dizer(if self.cfg.colunas_correio { "Dizer as colunas das mensagens" } else { "Mensagens sem o nome das colunas" });
            }
            Cmd::Soletrar => {
                let Some(e) = self.aqui() else { return self.dizer("nenhum item") };
                let t = fala::soletrar(&self.m.info(&e).nome, self.cfg.maiusculas);
                self.dizer(&t);
            }
            Cmd::Pai | Cmd::Filho | Cmd::Irmao(_) => {
                let Some(e) = self.aqui() else { return };
                let (x, falta) = match c {
                    Cmd::Pai => (self.m.pai(&e).filter(|_| self.raiz().is_none_or(|r| !self.m.igual(&r, &e))), "já é a janela"),
                    Cmd::Filho => (self.m.filho(&e, false), "nada dentro"),
                    Cmd::Irmao(n) => (self.m.irmao(&e, n), if n > 0 { "último deste nível" } else { "primeiro deste nível" }),
                    _ => (None, ""),
                };
                match x {
                    Some(x) => self.ir(x, false),
                    None => self.dizer(falta),
                }
            }
            Cmd::Links | Cmd::Titulos | Cmd::Marcos => {
                let Some(r) = self.raiz() else { return };
                let (t, a) = match c {
                    Cmd::Links => ("links", Alvo::Link),
                    Cmd::Titulos => ("títulos", Alvo::Titulo(0)),
                    _ => ("marcos", Alvo::Marco),
                };
                let v = self.m.todos(&r, a);
                self.raiz_da_lista = Some(r);
                self.listar(t, v);
            }
            Cmd::Varredura => {
                self.por_varredura(!self.varredura);
                self.escolha = Some(self.varredura);
                self.dizer(if self.varredura { "Varredura ligada" } else { "Varredura desligada" });
            }
            Cmd::Ir(a, n) => {
                let nome = crate::comandos::VARREDURA.iter().find(|x| x.1 == a).map_or("item".into(), |x| x.2.to_lowercase());
                self.achar(n > 0, &nome, move |i| combina(i, a));
            }
        }
    }

    fn todo_o_texto(&self, e: &M::E) -> String {
        let i = self.m.info(e);
        let mut v: Vec<String> = [i.nome, i.valor].into_iter().filter(|t| !t.trim().is_empty()).collect();
        let mut a = e.clone();
        while v.len() < 40 {
            let Some((x, i)) = andar(&self.m, &a, e, true, |i| i.interessa()) else { break };
            if !v.contains(&i.nome) {
                v.push(i.dizer(1));
            }
            a = x;
        }
        if v.is_empty() { "barra de status vazia".into() } else { v.join(", ") }
    }

    fn ler_corrido(&mut self, do_comeco: bool) {
        let Some(e) = self.aqui() else { return };
        // O texto do item ou, se ele não tem, do documento que o contém.
        let mut t = self.m.texto(&e, !do_comeco);
        if t.is_none() && do_comeco {
            let mut a = e.clone();
            while let Some(p) = self.m.pai(&a) {
                if self.m.info(&p).tipo == DOCUMENTO {
                    t = self.m.texto(&p, false);
                    break;
                }
                a = p;
            }
        }
        match t {
            Some(t) => {
                let s = t.ler(Unidade::Linha);
                self.dizer(if s.trim().is_empty() { "lendo" } else { &s });
                self.lendo = Some(Leitura::Texto(t));
            }
            None => {
                let i = if do_comeco { self.raiz() } else { Some(e) };
                let Some(i) = i else { return };
                self.dizer(&self.m.info(&i).dizer(self.cfg.nivel));
                self.lendo = Some(Leitura::Itens(i));
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::demo::Demo;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Prova {
        c: Cerebro<Demo>,
        s: Rc<RefCell<Vec<Saida>>>,
    }

    impl Prova {
        fn nova(cfg: Config) -> Prova {
            let s: Rc<RefCell<Vec<Saida>>> = Rc::default();
            let g = s.clone();
            let c = Cerebro::novo(Demo::default(), Voz::nova().unwrap(), vec![], cfg, Box::new(move |x| g.borrow_mut().push(x)));
            Prova { c, s }
        }
        fn disse(&self) -> Vec<String> {
            self.s.borrow_mut().drain(..).filter_map(|s| if let Saida::Falou(t) = s { Some(t) } else { None }).collect()
        }
        /// Espera entre comandos iguais, para não contar como toque duplo.
        fn faz(&mut self, c: Cmd) -> String {
            self.c.ultimo_cmd = None;
            self.c.comando(c);
            self.disse().join(" | ")
        }
    }

    fn p() -> Prova {
        Prova::nova(Config { contexto: 0, ..Default::default() })
    }

    #[test]
    fn navega_por_item_e_por_tipo() {
        let mut p = p();
        assert_eq!(p.faz(Cmd::Proximo), "Enviados, item de lista, não selecionado");
        assert_eq!(p.faz(Cmd::Anterior), "Entrada, item de lista, selecionado");
        assert_eq!(p.faz(Cmd::Ir(Alvo::Titulo(2), 1)), "Convidados, título nível 2");
        assert_eq!(p.faz(Cmd::Ir(Alvo::Link, -1)), "Ver a agenda, link");
        assert_eq!(p.faz(Cmd::Ir(Alvo::Combo, 1)), "não há próximo caixa de combinação");
        assert_eq!(p.faz(Cmd::MarcoPrincipal), "Mensagem, marco principal");
        assert_eq!(p.faz(Cmd::ItemUltimo), "3 mensagens novas, barra de status");
        assert_eq!(p.faz(Cmd::Proximo), "fim");
        assert_eq!(p.faz(Cmd::Voltar), "Mensagem, marco principal");
    }

    #[test]
    fn le_texto_por_unidade_e_soletra() {
        let mut p = p();
        p.faz(Cmd::Ir(Alvo::Edicao, 1));
        assert_eq!(p.faz(Cmd::Texto(Unidade::Palavra, 0)), "Combinado,");
        p.c.comando(Cmd::Texto(Unidade::Palavra, 0));
        assert!(p.disse()[0].starts_with("c, o, m"));
        assert_eq!(p.faz(Cmd::Texto(Unidade::Palavra, 1)), "estarei");
        assert_eq!(p.faz(Cmd::Texto(Unidade::Letra, 0)), "e");
        assert_eq!(p.faz(Cmd::Selecao), "nada selecionado");
        p.faz(Cmd::FocarItem);
        assert_eq!(p.faz(Cmd::Selecao), "Combinado, selecionado");
    }

    #[test]
    fn senha_nunca_e_dita() {
        let mut p = p();
        p.faz(Cmd::Ir(Alvo::Edicao, 1));
        let t = p.faz(Cmd::Ir(Alvo::Edicao, 1));
        assert_eq!(t, "Código, edição, senha");
        p.faz(Cmd::FocarItem);
        p.c.digitou('x');
        assert_eq!(p.disse(), ["asterisco"]);
        for c in [Cmd::LerAvancado, Cmd::Texto(Unidade::Linha, 0), Cmd::Selecao, Cmd::LerDocumento] {
            let t = p.faz(c);
            assert!(!t.contains('•') && !t.contains(" x"), "{c:?}: {t}");
        }
    }

    #[test]
    fn eco_da_digitacao() {
        let mut p = p();
        p.c.digitou(' ');
        assert!(p.disse().is_empty(), "espaço em um item não é digitação");
        let edicao = p.c.m.todos(&0, Alvo::Edicao)[0];
        p.c.m.focar(&edicao).unwrap();
        for c in "oi ".chars() {
            p.c.digitou(c);
        }
        assert_eq!(p.disse(), ["o", "i", "oi"]);
        p.c.cfg.eco_letras = false;
        p.c.digitou('a');
        assert!(p.disse().is_empty());
    }

    #[test]
    fn tabela() {
        let mut p = p();
        p.faz(Cmd::Ir(Alvo::Tabela, 1));
        p.faz(Cmd::Filho);
        assert_eq!(p.faz(Cmd::Celula(1, 0)), "Ana, item");
        assert_eq!(p.faz(Cmd::Celula(0, 1)), "Sim, item | Resposta");
        assert_eq!(p.faz(Cmd::LerLinha), "Ana, Sim");
        assert_eq!(p.faz(Cmd::LerColuna), "Resposta, Sim, Talvez");
        assert_eq!(p.faz(Cmd::PosicaoCelula), "linha 2 de 3, coluna 2 de 2");
        assert_eq!(p.faz(Cmd::Celula(0, 1)), "borda da tabela");
        assert_eq!(p.faz(Cmd::CabecalhoLinha), "Ana");
    }

    #[test]
    fn colunas_anotacao_e_modo_de_desenvolvedor() {
        let mut p = p();
        p.faz(Cmd::Ir(Alvo::Tabela, 1));
        p.faz(Cmd::Filho);
        p.faz(Cmd::Colunas);
        assert_eq!(p.faz(Cmd::Celula(1, 0)), "Ana, item. Nome: Ana. Resposta: Sim");
        p.faz(Cmd::Colunas);
        assert_eq!(p.faz(Cmd::Anotacao), "nenhuma anotação aqui");
        assert_eq!(p.faz(Cmd::UltimoDaArea), "Talvez, item");
        p.faz(Cmd::Ir(Alvo::Titulo(1), -1));
        p.faz(Cmd::Proximo);
        assert_eq!(p.faz(Cmd::Anotacao), "Ver a agenda, link");
        assert!(p.faz(Cmd::Dev).contains("ligado") && p.c.dev);
        assert!(p.c.mapa().iter().any(|x| x.0 == "Enviar") && !p.c.mapa().iter().any(|x| x.0.contains('•')));
        p.c.ligar(false);
        assert!(!p.c.dev, "a tela volta quando o Narrador desliga");
        p.disse();
        p.c.anuncio("Cópia pronta", true);
        p.c.anuncio("Cópia pronta", true);
        assert_eq!(p.disse(), ["Cópia pronta"]);
    }

    #[test]
    fn contexto_so_quando_muda() {
        let mut p = Prova::nova(Config { contexto: 3, ..Default::default() });
        p.c.m.focar(&9).ok();
        p.c.foco_mudou();
        let t = p.disse().join("");
        assert!(t.starts_with("Correio de exemplo, janela, "), "{t}");
        let caixa = p.c.m.todos(&0, Alvo::Caixa)[0];
        p.c.m.focar(&caixa).unwrap();
        p.c.foco_mudou();
        assert!(!p.disse().join("").contains("Correio"));
        assert!(p.c.varredura, "dentro de documento a varredura liga sozinha");
    }

    #[test]
    fn varredura_respeita_a_escolha_e_sai_na_edicao() {
        let mut p = p();
        let foco = |p: &mut Prova, n| {
            p.c.m.focar(&n).unwrap();
            p.c.foco_mudou();
        };
        foco(&mut p, 9);
        assert!(p.c.varredura);
        p.faz(Cmd::Varredura);
        foco(&mut p, 6);
        assert!(!p.c.varredura, "desligada à mão continua desligada nesta janela");
        p.faz(Cmd::Varredura);
        let edicao = p.c.m.todos(&0, Alvo::Edicao)[0];
        foco(&mut p, edicao);
        assert!(!p.c.varredura);
        foco(&mut p, 9);
        assert!(p.c.varredura);
    }

    #[test]
    fn listas_e_busca() {
        let mut p = p();
        p.c.comando(Cmd::Titulos);
        let s = p.s.borrow_mut().drain(..).collect::<Vec<_>>();
        assert!(s.contains(&Saida::Lista("títulos", vec!["Reunião de quinta (nível 1)".into(), "Convidados (nível 2)".into()])));
        p.c.escolher(1);
        assert_eq!(p.disse(), ["Convidados, título nível 2"]);
        p.c.buscar("RELATÓRIO");
        assert_eq!(p.disse(), ["resultados: 1"]);
        assert_eq!(p.faz(Cmd::Resumo), "2 títulos, 1 link, 2 marcos, 1 tabela, 4 campos");
    }

    #[test]
    fn aprendizado_e_ajustes() {
        let mut p = p();
        p.faz(Cmd::Aprender);
        assert_eq!(p.faz(Cmd::Proximo), "");
        p.c.aprender("Narrador ↑", Some("Linha atual"));
        assert_eq!(p.disse(), ["Narrador ↑: Linha atual"]);
        p.faz(Cmd::Aprender);
        assert_eq!(p.faz(Cmd::Verbosidade(1)), "Detalhes, nível 4");
        p.faz(Cmd::Verbosidade(1));
        assert_eq!(p.faz(Cmd::Verbosidade(1)), "Detalhes, nível 1");
        assert_eq!(p.faz(Cmd::Mudo), "Fala desligada");
        assert!(p.c.mudo);
    }

    #[test]
    fn leitura_corrida_vai_ate_o_fim() {
        let mut p = p();
        p.c.comando(Cmd::LerJanela);
        for _ in 0..60 {
            p.c.voz.calar();
            p.c.pulso();
        }
        let v = p.disse();
        assert!(p.c.lendo.is_none());
        assert_eq!(v.last().unwrap(), "3 mensagens novas, barra de status");
        p.c.comando(Cmd::LerJanela);
        p.c.comando(Cmd::Parar);
        assert!(p.c.lendo.is_none());
    }
}
