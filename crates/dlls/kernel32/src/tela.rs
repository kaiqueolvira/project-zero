//! Modelo da tela do console: células, cursor, gravação de texto e sequências de controle.
//! Requisitos em `specs/A04/SPEC.md`. Não fala com o terminal: quem desenha é `vidro.rs`.

/// De onde vem uma cor. O número fica nos 24 bits de baixo.
pub const PADRAO: u32 = 0;
pub const INDICE: u32 = 1 << 24;
pub const DE_256: u32 = 2 << 24;

pub const NEGRITO: u16 = 1;
pub const FRACO: u16 = 2;
pub const ITALICO: u16 = 4;
pub const SUBLINHADO: u16 = 8;
pub const PISCA: u16 = 16;
pub const RISCADO: u16 = 32;
/// Daqui para cima, os bits são os mesmos dos atributos do console.
pub const SOBRELINHA: u16 = 0x400;
pub const INVERSO: u16 = 0x4000;
pub const SUBLINHA_ANTIGA: u16 = 0x8000;
const ANTIGOS: u16 = 0xdc00;

/// Cor do console para cada uma das 256 cores, medida no Windows.
const CORES_256: &[u8; 256] = b"042615378cae9dbf01119921111122333322bb33aabbbbaaaabb55551188119922333322bb33aabbbbaaaabb4d55554ddddd688899aabb33aabbbbaaaabb4ddddd4cdddd668899667777aeee77aaeebb4cdddd4cdddd66cc776677776eee77eeeeffccddddccccdd6ccc776677776eee77eeeeff0000008888888888777777ff";
/// O mesmo para cores RGB: só contam 3 bits de vermelho, 3 de verde e 2 de azul.
const CORES_RGB: &[u8; 256] = b"0119001121112819223322b3aabbaaab0511001181112819223322b3aaabaaab5551451188192899223322b3aabbaaab45514551855188992289a2b3aabbaaab4d554d554ddd68d96889aab3aabbaaab4ddd4ddd4cdd6cdd66896677aee7aaeb4cdd4cdd4cdd6ccd66c766776ee7eeefccddccddcccdcccd6cc766776ee7eeef";

fn indice(tom: u32, padrao: u16) -> u16 {
    let n = (tom & 0xff) as usize;
    let digito = |t: &[u8; 256], i: usize| (t[i] as char).to_digit(16).unwrap_or(0) as u16;
    match tom >> 24 {
        1 => n as u16 & 15,
        2 => digito(CORES_256, n),
        3 => {
            let (r, g, b) = (tom >> 16 & 0xff, tom >> 8 & 0xff, tom & 0xff);
            digito(CORES_RGB, (r >> 5 << 5 | g >> 5 << 2 | b >> 6) as usize)
        }
        _ => padrao,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Tinta {
    pub frente: u32,
    pub fundo: u32,
    pub marcas: u16,
}

impl Tinta {
    /// A partir dos atributos do console. Os bits de meio caractere e o 0x2000 não contam.
    pub fn antiga(a: u16) -> Self {
        let tom = |i: u16, padrao| {
            if i == padrao {
                PADRAO
            } else {
                INDICE | u32::from(i)
            }
        };
        Self {
            frente: tom(a & 15, 7),
            fundo: tom(a >> 4 & 15, 0),
            marcas: a & ANTIGOS,
        }
    }

    /// Atributos do console mais parecidos.
    pub fn atributos(self) -> u16 {
        let mut f = indice(self.frente, 7);
        if self.marcas & NEGRITO != 0 && self.frente < DE_256 {
            f |= 8;
        }
        self.marcas & ANTIGOS | indice(self.fundo, 0) << 4 | f
    }

    /// Para apagar valem as cores, sem negrito nem as outras marcas.
    fn de_apagar(self) -> Self {
        Self { marcas: 0, ..self }
    }
}

/// Metade que a célula mostra de um caractere largo.
pub const ESQUERDA: u16 = 0x100;
pub const DIREITA: u16 = 0x200;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Celula {
    pub c: u32,
    pub tinta: Tinta,
    pub meia: u16,
}

impl Celula {
    pub fn vazia(tinta: Tinta) -> Self {
        Self {
            c: 32,
            tinta,
            meia: 0,
        }
    }

    /// Como os programas leem: fora do plano básico vira U+FFFD.
    pub fn letra(self) -> u16 {
        u16::try_from(self.c).unwrap_or(0xfffd)
    }

    pub fn atributos(self) -> u16 {
        self.tinta.atributos() | self.meia
    }
}

#[derive(Clone)]
pub struct Linha {
    pub celulas: Vec<Celula>,
    /// O texto continua na linha de baixo.
    dobrada: bool,
    /// Colunas mudadas desde o último desenho.
    pub suja: Option<(usize, usize)>,
}

impl Linha {
    fn nova(largura: usize, tinta: Tinta) -> Self {
        Self {
            celulas: vec![Celula::vazia(tinta); largura],
            dobrada: false,
            suja: Some((0, largura)),
        }
    }

    fn marcar(&mut self, de: usize, ate: usize) {
        let (a, b) = self.suja.unwrap_or((de, ate));
        self.suja = Some((a.min(de), b.max(ate)));
    }
}

/// Trechos de caracteres que ocupam duas colunas, medidos no Windows (início e fim, sem o fim).
#[rustfmt::skip]
const LARGOS: &[(u32, u32)] = &[
    (0x1100, 0x1160), (0x231a, 0x231c), (0x2329, 0x232b), (0x23e9, 0x23ed), (0x23f0, 0x23f1),
    (0x23f3, 0x23f4), (0x25fd, 0x25ff), (0x2614, 0x2616), (0x2648, 0x2654), (0x267f, 0x2680),
    (0x2693, 0x2694), (0x26a1, 0x26a2), (0x26aa, 0x26ac), (0x26bd, 0x26bf), (0x26c4, 0x26c6),
    (0x26ce, 0x26cf), (0x26d4, 0x26d5), (0x26ea, 0x26eb), (0x26f2, 0x26f4), (0x26f5, 0x26f6),
    (0x26fa, 0x26fb), (0x26fd, 0x26fe), (0x2705, 0x2706), (0x270a, 0x270c), (0x2728, 0x2729),
    (0x274c, 0x274d), (0x274e, 0x274f), (0x2753, 0x2756), (0x2757, 0x2758), (0x2795, 0x2798),
    (0x27b0, 0x27b1), (0x27bf, 0x27c0), (0x2b1b, 0x2b1d), (0x2b50, 0x2b51), (0x2b55, 0x2b56),
    (0x2e80, 0x2e9a), (0x2e9b, 0x2ef4), (0x2f00, 0x2fd6), (0x2ff0, 0x2ffc), (0x3000, 0x303f),
    (0x3041, 0x3097), (0x3099, 0x3100), (0x3105, 0x3130), (0x3131, 0x318f), (0x3190, 0x31e4),
    (0x31f0, 0x321f), (0x3220, 0x3248), (0x3250, 0x4dc0), (0x4e00, 0xa48d), (0xa490, 0xa4c7),
    (0xa960, 0xa97d), (0xac00, 0xd7a4), (0xf900, 0xfb00), (0xfe10, 0xfe1a), (0xfe30, 0xfe53),
    (0xfe54, 0xfe67), (0xfe68, 0xfe6c), (0xff01, 0xff61), (0xffe0, 0xffe7), (0x16fe0, 0x16fe5),
    (0x16ff0, 0x16ff2), (0x17000, 0x187f8), (0x18800, 0x18cd6), (0x18d00, 0x18d09),
    (0x1aff0, 0x1aff4), (0x1aff5, 0x1affc), (0x1affd, 0x1afff), (0x1b000, 0x1b123),
    (0x1b132, 0x1b133), (0x1b150, 0x1b153), (0x1b155, 0x1b156), (0x1b164, 0x1b168),
    (0x1b170, 0x1b2fc), (0x1f004, 0x1f005), (0x1f0cf, 0x1f0d0), (0x1f18e, 0x1f18f),
    (0x1f191, 0x1f19b), (0x1f1e6, 0x1f203), (0x1f210, 0x1f23c), (0x1f240, 0x1f249),
    (0x1f250, 0x1f252), (0x1f260, 0x1f266), (0x1f300, 0x1f321), (0x1f32d, 0x1f336),
    (0x1f337, 0x1f37d), (0x1f37e, 0x1f394), (0x1f3a0, 0x1f3cb), (0x1f3cf, 0x1f3d4),
    (0x1f3e0, 0x1f3f1), (0x1f3f4, 0x1f3f5), (0x1f3f8, 0x1f43f), (0x1f440, 0x1f441),
    (0x1f442, 0x1f4fd), (0x1f4ff, 0x1f53e), (0x1f54b, 0x1f54f), (0x1f550, 0x1f568),
    (0x1f57a, 0x1f57b), (0x1f595, 0x1f597), (0x1f5a4, 0x1f5a5), (0x1f5fb, 0x1f650),
    (0x1f680, 0x1f6c6), (0x1f6cc, 0x1f6cd), (0x1f6d0, 0x1f6d3), (0x1f6d5, 0x1f6d8),
    (0x1f6dc, 0x1f6e0), (0x1f6eb, 0x1f6ed), (0x1f6f4, 0x1f6fd), (0x1f7e0, 0x1f7ec),
    (0x1f7f0, 0x1f7f1), (0x1f90c, 0x1f93b), (0x1f93c, 0x1f946), (0x1f947, 0x1fa00),
    (0x1fa70, 0x1fa7d), (0x1fa80, 0x1fa89), (0x1fa90, 0x1fabe), (0x1fabf, 0x1fac6),
    (0x1face, 0x1fadc), (0x1fae0, 0x1fae9), (0x1faf0, 0x1faf9), (0x20000, 0x40000),
];

pub fn largura(c: u32) -> usize {
    let i = LARGOS.partition_point(|(_, fim)| *fim <= c);
    1 + usize::from(LARGOS.get(i).is_some_and(|(de, _)| *de <= c))
}

/// Bits do modo de saída.
pub const PROCESSAR: u32 = 1;
pub const DOBRAR: u32 = 2;
pub const SEQUENCIAS: u32 = 4;
const SEM_VOLTAR: u32 = 8;

const ESC: u32 = 0x1b;

/// Onde a leitura de uma sequência de controle está.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Leitor {
    #[default]
    Texto,
    Escape,
    /// Depois de ESC e de um caractere intermediário.
    Escolha,
    Pedido,
    /// Texto para o terminal, até BEL ou ESC \. Falso: é ignorado.
    Recado(bool),
    /// Dentro de um recado, depois de ESC.
    FimDeRecado,
}

#[derive(Clone, Copy, Default)]
struct Guardado {
    x: usize,
    y: usize,
    tinta: Tinta,
    origem: bool,
    linhas_em: [bool; 2],
    segundo: bool,
}

pub struct Tela {
    pub linhas: Vec<Linha>,
    pub largura: usize,
    pub x: usize,
    pub y: usize,
    /// O último caractere ocupou a última coluna, e o próximo vai para a linha de baixo.
    pendente: bool,
    pub tinta: Tinta,
    pub modo: u32,
    pub tamanho_do_cursor: u32,
    pub visivel: bool,
    /// Primeira linha da janela e tamanho dela.
    pub topo: usize,
    pub janela: (usize, usize),
    regiao: Option<(usize, usize)>,
    origem: bool,
    inserir: bool,
    paradas: Vec<bool>,
    guardado: Guardado,
    /// G0 e G1 desenham linhas em vez de letras.
    linhas_em: [bool; 2],
    segundo: bool,
    ultimo: Option<u32>,
    leitor: Leitor,
    sequencia: Vec<u32>,
    principal: Option<(Vec<Linha>, Guardado)>,
    /// Setas em modo de aplicação.
    pub setas_de_aplicacao: bool,
    /// Coluna em que o trecho de texto atual começou.
    inicio: usize,
    /// Linhas que saíram por cima, para o histórico do terminal.
    pub sairam: Vec<Linha>,
    pub guardar_saida: bool,
    /// Quantas vezes a tela toda subiu.
    pub subidas: usize,
    pub respostas: Vec<u16>,
    pub titulo: Option<Vec<u16>>,
    /// Pedido de mudança da janela, em colunas e linhas, e quantos eventos ela produz.
    pub novo_tamanho: Option<((usize, usize), usize)>,
    /// Tamanho novo, que vira um evento para quem lê a entrada.
    pub mudou_para: Option<(usize, usize)>,
}

impl Tela {
    pub fn nova(largura: usize, altura: usize) -> Self {
        Self {
            linhas: vec![Linha::nova(largura, Tinta::default()); altura],
            largura,
            x: 0,
            y: 0,
            pendente: false,
            tinta: Tinta::default(),
            modo: PROCESSAR | DOBRAR | SEQUENCIAS,
            tamanho_do_cursor: 25,
            visivel: true,
            topo: 0,
            janela: (largura, altura),
            regiao: None,
            origem: false,
            inserir: false,
            paradas: paradas(largura),
            guardado: Guardado::default(),
            linhas_em: [false; 2],
            segundo: false,
            ultimo: None,
            leitor: Leitor::Texto,
            sequencia: Vec::new(),
            principal: None,
            setas_de_aplicacao: false,
            inicio: 0,
            sairam: Vec::new(),
            guardar_saida: false,
            subidas: 0,
            respostas: Vec::new(),
            titulo: None,
            novo_tamanho: None,
            mudou_para: None,
        }
    }

    pub fn altura(&self) -> usize {
        self.linhas.len()
    }

    pub fn sujar_tudo(&mut self) {
        let n = self.largura;
        self.linhas.iter_mut().for_each(|l| l.marcar(0, n));
    }

    pub fn ir_para(&mut self, x: usize, y: usize) {
        (self.x, self.y) = (x, y);
        self.pendente = false;
        self.acompanhar();
    }

    /// A janela segue o cursor.
    fn acompanhar(&mut self) {
        let antes = self.topo;
        self.topo = self
            .topo
            .min(self.y)
            .max((self.y + 1).saturating_sub(self.janela.1));
        if self.topo != antes {
            self.sujar_tudo();
        }
    }

    pub fn celula(&self, x: usize, y: usize) -> Celula {
        self.linhas[y].celulas[x]
    }

    /// Troca o conteúdo sem mexer na cor, se `tinta` for `None`.
    pub fn por(&mut self, x: usize, y: usize, c: u32, tinta: Option<Tinta>) -> usize {
        let largo = largura(c) == 2 && x + 1 < self.largura;
        let n = 1 + usize::from(largo);
        self.soltar_metades(x, y, n);
        let l = &mut self.linhas[y];
        for i in 0..n {
            let celula = &mut l.celulas[x + i];
            celula.c = c;
            celula.meia = match (largo, i) {
                (false, _) => 0,
                (_, 0) => ESQUERDA,
                _ => DIREITA,
            };
            if let Some(t) = tinta {
                celula.tinta = t;
            }
        }
        l.marcar(x, x + n);
        n
    }

    /// Quem perde metade de um caractere largo perde a outra também.
    fn soltar_metades(&mut self, x: usize, y: usize, n: usize) {
        let l = &mut self.linhas[y];
        if l.celulas[x].meia == DIREITA && x > 0 {
            (l.celulas[x - 1].c, l.celulas[x - 1].meia) = (32, 0);
            l.marcar(x - 1, x);
        }
        let fim = x + n;
        if l.celulas.get(fim).is_some_and(|c| c.meia == DIREITA) {
            (l.celulas[fim].c, l.celulas[fim].meia) = (32, 0);
            l.marcar(fim, fim + 1);
        }
    }

    pub fn trocar_celula(&mut self, x: usize, y: usize, c: Celula) {
        self.linhas[y].celulas[x] = c;
        self.linhas[y].marcar(x, x + 1);
    }

    pub fn pintar(&mut self, x: usize, y: usize, tinta: Tinta) {
        self.linhas[y].celulas[x].tinta = tinta;
        self.linhas[y].marcar(x, x + 1);
    }

    fn apagar(&mut self, y: usize, de: usize, ate: usize) {
        if de >= ate {
            return;
        }
        self.soltar_metades(de, y, ate - de);
        let vazia = Celula::vazia(self.tinta.de_apagar());
        self.linhas[y].celulas[de..ate].fill(vazia);
        self.linhas[y].marcar(de, ate);
    }

    /// Primeira e última linha em que a tela rola.
    fn limites(&self) -> (usize, usize) {
        self.regiao.unwrap_or((0, self.altura() - 1))
    }

    /// Sobe `n` linhas entre `de` e `ate`, inclusive.
    fn subir(&mut self, de: usize, ate: usize, n: usize) {
        let n = n.min(ate + 1 - de);
        let vazia = Linha::nova(self.largura, self.tinta.de_apagar());
        let toda = de == 0 && ate + 1 == self.altura();
        let guarda = toda && self.guardar_saida && self.janela.1 == self.altura();
        if toda {
            self.subidas += n;
        }
        for _ in 0..n {
            // A linha nova fica com a marca de continuação que já havia no lugar dela.
            let marca = self.linhas[ate].dobrada && !toda;
            let fora = self.linhas.remove(de);
            self.linhas.insert(ate, vazia.clone());
            self.linhas[ate].dobrada = marca;
            if guarda && self.principal.is_none() {
                self.sairam.push(fora);
            }
        }
        if !guarda || self.principal.is_some() {
            let largura = self.largura;
            self.linhas[de..=ate]
                .iter_mut()
                .for_each(|l| l.marcar(0, largura));
        }
    }

    fn descer(&mut self, de: usize, ate: usize, n: usize) {
        let n = n.min(ate + 1 - de);
        let vazia = Linha::nova(self.largura, self.tinta.de_apagar());
        for _ in 0..n {
            let marca = self.linhas[de].dobrada;
            self.linhas.remove(ate);
            self.linhas.insert(de, vazia.clone());
            self.linhas[de].dobrada = marca;
        }
        let largura = self.largura;
        self.linhas[de..=ate]
            .iter_mut()
            .for_each(|l| l.marcar(0, largura));
    }

    /// Fim de linha: a atual deixa de continuar na de baixo.
    fn nova_linha(&mut self) {
        self.linhas[self.y].dobrada = false;
        self.linha_de_baixo();
    }

    /// Vai para a linha de baixo, rolando se preciso.
    fn linha_de_baixo(&mut self) {
        self.pendente = false;
        let (de, ate) = self.limites();
        if self.y == ate {
            self.subir(de, ate, 1);
        } else if self.y + 1 < self.altura() {
            self.y += 1;
        }
        self.acompanhar();
    }

    pub fn escrever(&mut self, texto: &[u16]) {
        self.inicio = self.x;
        for c in char::decode_utf16(texto.iter().copied()) {
            let c = c.map_or_else(|e| e.unpaired_surrogate().into(), u32::from);
            if self.modo & (PROCESSAR | SEQUENCIAS) == PROCESSAR | SEQUENCIAS {
                self.ler_sequencia(c);
            } else {
                self.escrever_simples(c);
            }
        }
    }

    fn voltar(&mut self) {
        self.pendente = false;
        let larga = self.x > 1 && self.celula(self.x - 1, self.y).meia == DIREITA;
        self.x = self.x.saturating_sub(1 + usize::from(larga));
    }

    fn enter(&mut self) {
        if self.modo & SEM_VOLTAR == 0 {
            self.x = 0;
        }
        self.nova_linha();
    }

    /// Sem sequências de controle: ao encher a linha, já passa para a de baixo.
    pub fn escrever_simples(&mut self, c: u32) {
        if self.modo & PROCESSAR != 0 {
            match c {
                7 => return,
                8 => self.voltar(),
                9 => {
                    let ate = (self.x / 8 + 1) * 8;
                    for _ in self.x..ate.min(self.largura) {
                        self.por_e_andar(32);
                    }
                }
                10 => self.enter(),
                13 => self.x = 0,
                0 => return self.por_e_andar(32),
                _ => return self.por_e_andar(c),
            }
            self.inicio = self.x;
        } else {
            self.por_e_andar(if c == 0 { 32 } else { c });
        }
    }

    fn por_e_andar(&mut self, c: u32) {
        if std::mem::take(&mut self.pendente) {
            self.dobrar();
        }
        if self.x + largura(c) > self.largura {
            self.fim_da_linha();
        }
        self.x += self.por(self.x, self.y, c, Some(self.tinta));
        if self.x >= self.largura {
            self.fim_da_linha();
        }
    }

    fn dobrar(&mut self) {
        self.linhas[self.y].dobrada = true;
        self.x = 0;
        self.linha_de_baixo();
    }

    fn fim_da_linha(&mut self) {
        if self.modo & DOBRAR != 0 {
            self.dobrar();
        } else {
            self.x = self.inicio.min(self.largura - 1);
        }
    }

    /// Com sequências de controle: ao encher a linha, só passa para a de baixo no próximo caractere.
    fn escrever_com_espera(&mut self, c: u32) {
        let n = largura(c);
        let cheia = self.pendente || self.x + n > self.largura;
        if cheia && self.modo & DOBRAR != 0 {
            self.dobrar();
        } else if self.x + n > self.largura {
            self.x = self.largura.saturating_sub(n);
        }
        if self.inserir {
            self.abrir_espaco(n);
        }
        self.x += self.por(self.x, self.y, c, Some(self.tinta));
        if self.x >= self.largura {
            self.x = self.largura - 1;
            self.pendente = self.modo & DOBRAR != 0;
        }
        self.ultimo = Some(c);
    }

    fn abrir_espaco(&mut self, n: usize) {
        let (x, y) = (self.x, self.y);
        let n = n.min(self.largura - x);
        self.linhas[y].celulas[x..].rotate_right(n);
        self.linhas[y].marcar(x, self.largura);
        let vazia = Celula::vazia(self.tinta.de_apagar());
        self.linhas[y].celulas[x..x + n].fill(vazia);
    }

    fn ler_sequencia(&mut self, c: u32) {
        match (self.leitor, c) {
            (Leitor::Recado(_), 7) => self.fim_do_recado(),
            (Leitor::Recado(_), ESC) => {
                if self.leitor == Leitor::Recado(false) {
                    self.sequencia.clear();
                }
                self.leitor = Leitor::FimDeRecado;
            }
            (Leitor::FimDeRecado, 0x5c) => self.fim_do_recado(),
            (_, 0x18 | 0x1a) => self.leitor = Leitor::Texto,
            (_, ESC) => self.leitor = Leitor::Escape,
            (Leitor::Recado(true), 32..) => self.sequencia.push(c),
            (Leitor::Recado(_), _) => {}
            (Leitor::Texto, _) => self.texto_ou_controle(c),
            (_, 0..=31) => self.texto_ou_controle(c),
            (Leitor::Escape | Leitor::FimDeRecado, _) => {
                self.sequencia.clear();
                self.escape(c);
            }
            (Leitor::Escolha, 0x20..=0x2f) | (Leitor::Pedido, 0x20..=0x3f) => {
                self.sequencia.push(c);
            }
            (Leitor::Escolha, _) => {
                self.leitor = Leitor::Texto;
                self.escolher(c);
            }
            (Leitor::Pedido, _) => {
                self.leitor = Leitor::Texto;
                self.pedido(c);
                self.ultimo = None;
            }
        }
    }

    fn texto_ou_controle(&mut self, c: u32) {
        // `CSI b` só repete o caractere que vier logo antes; o próximo texto o define de novo.
        self.ultimo = None;
        match c {
            8 => self.voltar(),
            9 => {
                if !self.pendente {
                    self.x = self.parada(1);
                } else {
                    self.dobrar();
                }
            }
            10..=12 => self.enter(),
            13 => {
                self.x = 0;
                self.pendente = false;
            }
            14 => self.segundo = true,
            15 => self.segundo = false,
            0..=31 | 0x7f..=0x9f => {}
            _ => {
                let desenha = self.linhas_em[usize::from(self.segundo)];
                self.escrever_com_espera(if desenha { linha_desenhada(c) } else { c });
            }
        }
    }

    /// Coluna da próxima parada de tabulação, ou da última coluna.
    fn parada(&self, n: usize) -> usize {
        let depois = (self.x + 1..self.largura).filter(|x| self.paradas[*x]);
        depois.take(n).nth(n - 1).unwrap_or(self.largura - 1)
    }

    fn parada_antes(&self, n: usize) -> usize {
        let antes = (0..self.x).rev().filter(|x| self.paradas[*x]);
        antes.take(n).nth(n - 1).unwrap_or(0)
    }

    fn escape(&mut self, c: u32) {
        self.leitor = Leitor::Texto;
        if c != u32::from(b'[') {
            self.ultimo = None;
        }
        let Some(c) = char::from_u32(c) else { return };
        match c {
            '[' => self.leitor = Leitor::Pedido,
            ']' => self.leitor = Leitor::Recado(true),
            'P' | '_' | '^' | 'X' => self.leitor = Leitor::Recado(false),
            ' '..='/' => {
                self.sequencia.push(c.into());
                self.leitor = Leitor::Escolha;
            }
            '7' => self.guardado = self.guardar(),
            '8' => self.devolver(self.guardado),
            'D' => self.nova_linha(),
            'E' => {
                self.x = 0;
                self.nova_linha();
            }
            'M' => {
                self.pendente = false;
                let (de, ate) = self.limites();
                if self.y == de {
                    self.descer(de, ate, 1);
                } else {
                    self.y = self.y.saturating_sub(1);
                }
            }
            'H' => self.paradas[self.x] = true,
            'Z' => self.responder("\x1b[?61;6;7;21;22;23;24;28;32;42c"),
            'c' => {
                self.suavizar();
                self.apagar_linhas(self.topo, self.topo + self.janela.1);
                self.paradas = paradas(self.largura);
                self.ir_para(0, self.topo);
            }
            '6' => self.x = self.x.saturating_sub(1),
            '9' => self.x = (self.x + 1).min(self.largura - 1),
            _ => {}
        }
    }

    /// Volta às opções iniciais, sem apagar nem mover o cursor.
    fn suavizar(&mut self) {
        self.regiao = None;
        self.origem = false;
        self.inserir = false;
        self.visivel = true;
        self.tinta = Tinta::default();
        self.linhas_em = [false; 2];
        self.segundo = false;
        self.setas_de_aplicacao = false;
        self.guardado = Guardado::default();
    }

    fn guardar(&self) -> Guardado {
        Guardado {
            x: self.x,
            y: self.y,
            tinta: self.tinta,
            origem: self.origem,
            linhas_em: self.linhas_em,
            segundo: self.segundo,
        }
    }

    fn devolver(&mut self, g: Guardado) {
        self.tinta = g.tinta;
        self.origem = g.origem;
        self.linhas_em = g.linhas_em;
        self.segundo = g.segundo;
        self.ir_para(g.x.min(self.largura - 1), g.y.min(self.altura() - 1));
    }

    fn escolher(&mut self, c: u32) {
        match (self.sequencia.first().copied(), c) {
            (Some(0x28), _) => self.linhas_em[0] = c == '0'.into(),
            (Some(0x29), _) => self.linhas_em[1] = c == '0'.into(),
            // ESC # 8: enche a tela de letras E.
            (Some(0x23), 0x38) => {
                for y in self.topo..self.topo + self.janela.1 {
                    for x in 0..self.largura {
                        self.por(x, y, 'E'.into(), Some(Tinta::default()));
                    }
                }
                self.regiao = None;
                self.ir_para(0, self.topo);
            }
            _ => {}
        }
    }

    fn fim_do_recado(&mut self) {
        self.leitor = Leitor::Texto;
        let texto: String = self
            .sequencia
            .drain(..)
            .filter_map(char::from_u32)
            .collect();
        if let Some(("0" | "1" | "2" | "21", titulo)) = texto.split_once(';') {
            self.titulo = Some(titulo.encode_utf16().collect());
        }
    }

    fn responder(&mut self, texto: &str) {
        self.respostas.extend(texto.encode_utf16());
    }

    fn apagar_linhas(&mut self, de: usize, ate: usize) {
        (de..ate).for_each(|y| self.apagar(y, 0, self.largura));
    }

    fn pedido(&mut self, fim: u32) {
        let sequencia = std::mem::take(&mut self.sequencia);
        let marca = |c: &&u32| (0x3c..=0x3f).contains(*c);
        let antes: String = sequencia
            .iter()
            .take_while(marca)
            .filter_map(|c| char::from_u32(*c))
            .collect();
        let resto = &sequencia[antes.len()..];
        let numeros = resto.iter().take_while(|c| (0x30..=0x3b).contains(*c));
        let numeros: String = numeros.filter_map(|c| char::from_u32(*c)).collect();
        let meio: String = resto[numeros.len()..]
            .iter()
            .filter_map(|c| char::from_u32(*c))
            .collect();
        let numeros: Vec<Option<usize>> = numeros
            .split(';')
            .map(|n| {
                n.split(':')
                    .next()?
                    .parse()
                    .ok()
                    .map(|n: usize| n.min(32767))
            })
            .collect();
        let bruto = |i: usize| numeros.get(i).copied().flatten().unwrap_or(0);
        // Na maioria dos pedidos, zero e ausente valem um.
        let n = bruto(0).max(1);
        let (base, ultima) = (self.topo, self.topo + self.janela.1 - 1);
        let (de, ate) = self.limites();
        let dentro = (de..=ate).contains(&self.y);
        let Some(fim) = char::from_u32(fim) else {
            return;
        };
        match (antes.as_str(), meio.as_str(), fim) {
            ("", "", 'A' | 'F') => {
                let limite = if self.y >= de { de.max(base) } else { base };
                self.ir_para(
                    if fim == 'F' { 0 } else { self.x },
                    self.y.saturating_sub(n).max(limite),
                );
            }
            ("", "", 'B' | 'E' | 'e') => {
                let limite = if self.y <= ate {
                    ate.min(ultima)
                } else {
                    ultima
                };
                self.ir_para(
                    if fim == 'E' { 0 } else { self.x },
                    (self.y + n).min(limite),
                );
            }
            ("", "", 'C' | 'a') => self.ir_para((self.x + n).min(self.largura - 1), self.y),
            ("", "", 'D') => self.ir_para(self.x.saturating_sub(n), self.y),
            ("", "", 'G' | '`') => self.ir_para((n - 1).min(self.largura - 1), self.y),
            ("", "", 'd') => self.na_linha(n - 1, self.x),
            ("", "", 'H' | 'f') => {
                self.na_linha(n - 1, (bruto(1).max(1) - 1).min(self.largura - 1))
            }
            ("" | "?", "", 'J') => {
                self.pendente = false;
                match bruto(0) {
                    0 => {
                        self.apagar(self.y, self.x, self.largura);
                        self.apagar_linhas(self.y + 1, ultima + 1);
                    }
                    1 => {
                        self.apagar(self.y, 0, self.x + 1);
                        self.apagar_linhas(base, self.y);
                    }
                    2 => self.apagar_linhas(base, ultima + 1),
                    _ => {}
                }
            }
            ("" | "?", "", 'K') => {
                self.pendente = false;
                match bruto(0) {
                    0 => self.apagar(self.y, self.x, self.largura),
                    1 => self.apagar(self.y, 0, self.x + 1),
                    2 => self.apagar(self.y, 0, self.largura),
                    _ => {}
                }
            }
            ("", "", 'X') => {
                self.pendente = false;
                self.apagar(self.y, self.x, (self.x + n).min(self.largura));
            }
            ("", "", '@') => {
                self.pendente = false;
                self.abrir_espaco(n);
            }
            ("", "", 'P') => {
                self.pendente = false;
                let n = n.min(self.largura - self.x);
                let (x, y) = (self.x, self.y);
                self.linhas[y].celulas[x..].rotate_left(n);
                self.apagar(y, self.largura - n, self.largura);
                self.linhas[y].marcar(x, self.largura);
            }
            ("", "", 'L' | 'M') if dentro => {
                if fim == 'L' {
                    self.descer(self.y, ate, n);
                } else {
                    self.subir(self.y, ate, n);
                }
                self.x = 0;
                self.pendente = false;
            }
            ("", "", 'S') => self.subir(de.max(base), ate, n),
            ("", "", 'T') if numeros.len() == 1 => self.descer(de.max(base), ate, n),
            ("", "", 'r') => {
                let ate = match bruto(1) {
                    0 => self.janela.1,
                    n => n.min(self.janela.1),
                };
                if n < ate {
                    let toda = n == 1 && ate == self.janela.1;
                    self.regiao = (!toda).then_some((base + n - 1, base + ate - 1));
                    self.na_linha(0, 0);
                }
            }
            ("", "", 's') => self.guardado = self.guardar(),
            ("", "", 'u') => self.devolver(self.guardado),
            ("", "", 'm') => self.tingir(&numeros),
            ("", "", 'n') => match bruto(0) {
                5 => self.responder("\x1b[0n"),
                6 => self.responder(&format!("\x1b[{}R", self.onde())),
                _ => {}
            },
            ("?", "", 'n') if bruto(0) == 6 => self.responder(&format!("\x1b[?{};1R", self.onde())),
            ("", "", 'c') if bruto(0) == 0 => self.responder("\x1b[?61;6;7;21;22;23;24;28;32;42c"),
            (">", "", 'c') if bruto(0) == 0 => self.responder("\x1b[>0;10;1c"),
            ("=", "", 'c') if bruto(0) == 0 => self.responder("\x1bP!|00000000\x1b\\"),
            ("", "", 'h' | 'l') => {
                if numeros.contains(&Some(4)) {
                    self.inserir = fim == 'h';
                }
            }
            ("?", "", 'h' | 'l') => {
                numeros
                    .iter()
                    .flatten()
                    .for_each(|n| self.opcao(*n, fim == 'h'));
            }
            ("", "!", 'p') => self.suavizar(),
            ("", "", 't') => match bruto(0) {
                8 => {
                    let ou = |n: usize, padrao| if n == 0 { padrao } else { n };
                    let (l, a) = self.janela;
                    self.novo_tamanho = Some(((ou(bruto(2), l), ou(bruto(1), a)), 2));
                }
                18 => self.responder(&format!("\x1b[8;{};{}t", self.janela.1, self.janela.0)),
                _ => {}
            },
            ("", "", 'b') => {
                if let Some(c) = self.ultimo {
                    (0..n).for_each(|_| self.escrever_com_espera(c));
                }
            }
            ("", "", 'I') => self.ir_para(self.parada(n), self.y),
            ("", "", 'Z') => self.ir_para(self.parada_antes(n), self.y),
            ("", "", 'g') => match bruto(0) {
                0 => self.paradas[self.x] = false,
                3 => self.paradas.fill(false),
                _ => {}
            },
            _ => {}
        }
    }

    /// Linha e coluna do cursor, como o programa pergunta.
    fn onde(&self) -> String {
        let base = if self.origem {
            self.limites().0
        } else {
            self.topo
        };
        format!("{};{}", self.y - base.min(self.y) + 1, self.x + 1)
    }

    /// Linha contada da janela ou, no modo de origem, da região que rola.
    fn na_linha(&mut self, y: usize, x: usize) {
        let (de, ate) = match (self.origem, self.regiao) {
            (true, Some(r)) => r,
            _ => (self.topo, self.topo + self.janela.1 - 1),
        };
        self.ir_para(x, (de + y).min(ate));
    }

    fn opcao(&mut self, qual: usize, liga: bool) {
        match qual {
            1 => self.setas_de_aplicacao = liga,
            6 => {
                self.origem = liga;
                self.na_linha(0, 0);
            }
            7 => self.modo = self.modo & !DOBRAR | if liga { DOBRAR } else { 0 },
            25 => self.visivel = liga,
            1049 => match (liga, self.principal.take()) {
                (true, None) => {
                    let g = self.guardar();
                    let vazia = Linha::nova(self.largura, self.tinta.de_apagar());
                    let novas = vec![vazia; self.altura()];
                    let antes = std::mem::replace(&mut self.linhas, novas);
                    self.principal = Some((antes, g));
                    self.mudou_para = Some(self.janela);
                }
                (false, Some((linhas, g))) => {
                    self.linhas = linhas;
                    self.devolver(g);
                    self.sujar_tudo();
                }
                (_, p) => self.principal = p,
            },
            _ => {}
        }
    }

    fn tingir(&mut self, numeros: &[Option<usize>]) {
        let t = &mut self.tinta;
        /// As cores das sequências trocam azul e vermelho em relação às do console.
        fn trocar(n: usize) -> u32 {
            let n = n as u32;
            INDICE | n & 0b1010 | (n & 1) << 2 | (n & 4) >> 2
        }
        let mut n = numeros.iter().map(|n| n.unwrap_or(0));
        while let Some(qual) = n.next() {
            let (liga, marca) = match qual {
                0 => {
                    *t = Tinta::default();
                    continue;
                }
                1 => (true, NEGRITO),
                2 => (true, FRACO),
                3 => (true, ITALICO),
                4 | 21 => (true, SUBLINHADO),
                5 | 6 => (true, PISCA),
                7 => (true, INVERSO),
                9 => (true, RISCADO),
                22 => (false, NEGRITO | FRACO),
                23 => (false, ITALICO),
                24 => (false, SUBLINHADO | SUBLINHA_ANTIGA),
                25 => (false, PISCA),
                27 => (false, INVERSO),
                29 => (false, RISCADO),
                53 => (true, SOBRELINHA),
                55 => (false, SOBRELINHA),
                _ => (true, 0),
            };
            t.marcas = if liga {
                t.marcas | marca
            } else {
                t.marcas & !marca
            };
            match qual {
                30..=37 => t.frente = trocar(qual - 30),
                90..=97 => t.frente = trocar(qual - 82),
                39 => t.frente = PADRAO,
                40..=47 => t.fundo = trocar(qual - 40),
                100..=107 => t.fundo = trocar(qual - 92),
                49 => t.fundo = PADRAO,
                38 | 48 => {
                    let tom = match n.next() {
                        Some(5) => DE_256 | n.next().unwrap_or(0) as u32 & 0xff,
                        Some(2) => {
                            (0..3).fold(3, |v, _| v << 8 | n.next().unwrap_or(0) as u32 & 0xff)
                        }
                        _ => continue,
                    };
                    *if qual == 38 {
                        &mut t.frente
                    } else {
                        &mut t.fundo
                    } = tom;
                }
                _ => {}
            }
        }
    }

    /// Linhas da tela principal, e se quem aparece é a alternativa.
    pub fn principais(&self) -> (&[Linha], bool) {
        match &self.principal {
            Some((linhas, _)) => (linhas, true),
            None => (&self.linhas, false),
        }
    }

    /// Preencher até o fim da linha faz com que ela deixe de continuar.
    pub fn soltar_linha(&mut self, y: usize) {
        self.linhas[y].dobrada = false;
    }

    /// Muda só o tamanho da memória da tela, sem refazer as linhas.
    pub fn cortar(&mut self, largura: usize, altura: usize) {
        if (largura, altura) != (self.largura, self.altura()) {
            self.mudou_para = Some((largura, altura));
        }
        for l in &mut self.linhas {
            l.celulas.resize(largura, Celula::vazia(Tinta::default()));
            l.suja = Some((0, largura));
        }
        self.linhas
            .resize(altura, Linha::nova(largura, Tinta::default()));
        self.largura = largura;
        self.ajustar();
    }

    /// Muda a janela e a memória juntas, dobrando e desdobrando as linhas compridas.
    pub fn redimensionar(&mut self, largura: usize, altura: usize) {
        let vazia = Celula::vazia(Tinta::default());
        let usada = |l: &Linha| l.dobrada || l.celulas.iter().any(|c| *c != vazia);
        let ultima = self.linhas.iter().rposition(usada).map_or(0, |i| i + 1);
        let ultima = ultima.max(self.y + 1);
        let mut novas: Vec<Linha> = Vec::new();
        let mut cursor = None;
        let mut y = 0;
        let excesso = |n: usize| n.checked_sub(altura);
        // Observado: o que não cabe some por cima, uma linha do texto por vez, até chegar à do
        // cursor; o que vier depois dela se perde.
        while y < ultima && cursor.is_none_or(|(_, c)| excesso(novas.len()).is_none_or(|e| e < c)) {
            let mut texto: Vec<Celula> = Vec::new();
            let mut lugar = None;
            loop {
                let l = &self.linhas[y];
                if y == self.y {
                    lugar = Some(texto.len() + self.x);
                }
                texto.extend(&l.celulas);
                y += 1;
                if !l.dobrada || y >= ultima {
                    break;
                }
            }
            let fim = texto.iter().rposition(|c| *c != vazia).map_or(0, |i| i + 1);
            texto.truncate(fim);
            let primeira = novas.len();
            if let Some(l) = lugar {
                cursor = Some((l % largura, primeira + l / largura));
            }
            let partes = fim
                .div_ceil(largura)
                .max(lugar.map_or(1, |l| l / largura + 1));
            for i in 0..partes {
                let c = cursor.map_or(usize::MAX, |(_, c)| c);
                if i > 0 && excesso(novas.len()).is_some_and(|e| e >= c) {
                    // Observado: ao perder a linha do cursor no meio de um texto, para ali, e a
                    // linha perdida reaparece embaixo.
                    novas.push(novas[c].clone());
                    break;
                }
                let parte = texto.iter().skip(i * largura).take(largura).copied();
                let mut celulas: Vec<Celula> = parte.collect();
                celulas.resize(largura, vazia);
                novas.push(Linha {
                    celulas,
                    dobrada: i + 1 < partes,
                    suja: Some((0, largura)),
                });
            }
        }
        let fora = excesso(novas.len()).unwrap_or(0);
        novas.drain(..fora);
        novas.resize(altura, Linha::nova(largura, Tinta::default()));
        self.linhas = novas;
        self.principal = None;
        // Se a linha dele sumiu, o cursor dá a volta e aparece embaixo.
        let (x, y) = cursor.unwrap_or_default();
        (self.x, self.y) = (
            x,
            if y < fora {
                (y + altura).saturating_sub(fora)
            } else {
                y - fora
            },
        );
        self.largura = largura;
        self.janela = (largura, altura);
        self.topo = 0;
        self.ajustar();
    }

    fn ajustar(&mut self) {
        self.regiao = None;
        self.pendente = false;
        self.paradas = paradas(self.largura);
        self.x = self.x.min(self.largura - 1);
        self.y = self.y.min(self.altura() - 1);
        self.topo = self
            .topo
            .min(self.altura() - self.janela.1.min(self.altura()));
        self.acompanhar();
    }

    /// Prepara a linha que o usuário vai digitar e diz onde ela começa.
    pub fn comecar_linha(&mut self) -> (usize, usize) {
        if self.pendente {
            self.dobrar();
        }
        (self.x, self.y)
    }

    /// Enter do usuário no fim da linha digitada.
    pub fn fim_de_linha(&mut self, desce: bool) {
        self.x = 0;
        if desce {
            self.nova_linha();
        }
    }

    /// Desenha a linha digitada a partir de `inicio` e deixa o cursor antes do caractere `cursor`.
    /// `antes` é quantas colunas o desenho anterior ocupava. Devolve o início, que pode ter subido,
    /// e quantas colunas o novo ocupa.
    pub fn desenhar_linha(
        &mut self,
        inicio: (usize, usize),
        texto: &[u16],
        cursor: usize,
        antes: usize,
    ) -> ((usize, usize), usize) {
        let modo = std::mem::replace(&mut self.modo, DOBRAR);
        let subidas = self.subidas;
        self.ir_para(inicio.0, inicio.1);
        let mut colunas = 0;
        let mut lugar = None;
        let mut i = 0;
        for c in char::decode_utf16(texto.iter().copied()) {
            if i >= cursor && lugar.is_none() {
                lugar = Some((self.x, self.y + self.subidas));
            }
            i += c.as_ref().map_or(1, |c| c.len_utf16());
            let c = c.map_or_else(|e| e.unpaired_surrogate().into(), u32::from);
            let partes: &[u32] = match c {
                9 => &[32; 8][self.x % 8..],
                0..=31 => &[0x5e, c + 64],
                _ => &[c],
            };
            for c in partes {
                colunas += largura(*c);
                self.por_e_andar(*c);
            }
        }
        let (x, y) = lugar.unwrap_or((self.x, self.y + self.subidas));
        // O que sobrou do desenho anterior, sem passar do fim da tela.
        let de = self.y * self.largura + self.x;
        for i in de..(de + antes.saturating_sub(colunas)).min(self.largura * self.altura()) {
            self.por(i % self.largura, i / self.largura, 32, Some(self.tinta));
        }
        self.modo = modo;
        self.ir_para(x, y.saturating_sub(self.subidas));
        let subiu = self.subidas - subidas;
        ((inicio.0, inicio.1.saturating_sub(subiu)), colunas)
    }
}

fn paradas(largura: usize) -> Vec<bool> {
    (0..largura).map(|x| x % 8 == 0).collect()
}

/// Conjunto de caracteres de desenho de linhas do VT100.
fn linha_desenhada(c: u32) -> u32 {
    const DESENHOS: &str = "\u{a0}◆▒␉␌␍␊°±␤␋┘┐┌└┼⎺⎻─⎼⎽├┤┴┬│≤≥π≠£·";
    let i = c.checked_sub(0x5f).map(|i| i as usize);
    i.and_then(|i| DESENHOS.chars().nth(i)).map_or(c, u32::from)
}
