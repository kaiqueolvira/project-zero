//! Ordem dos textos: a chave de ordenação e a comparação de dois textos.
//!
//! Cada letra tem um peso medido no Windows por `ferramentas/ordem.py`. A chave junta os pesos por
//! seção, da diferença mais forte para a mais fraca; a comparação anda pelos dois textos ao mesmo
//! tempo, e por isso responde outra coisa em alguns casos raros. As regras estão em
//! `specs/F10/SPEC.md`.

use super::{Linhas, Mapa, Tabela};
use std::cmp::Ordering;
use std::collections::{HashMap, VecDeque};
use std::sync::OnceLock;

pub const IGNORAR_CAIXA: u32 = 0x1;
pub const IGNORAR_ACENTOS: u32 = 0x2;
pub const IGNORAR_SIMBOLOS: u32 = 0x4;
pub const DIGITOS_COMO_NUMEROS: u32 = 0x8;
pub const IGNORAR_CAIXA_DO_IDIOMA: u32 = 0x10;
pub const IGNORAR_ACENTOS_DO_IDIOMA: u32 = 0x20;
pub const PONTUACAO_COMO_SIMBOLO: u32 = 0x1000;
pub const IGNORAR_KANA: u32 = 0x1_0000;
pub const IGNORAR_LARGURA: u32 = 0x2_0000;
/// Em turco e azerbaijano, o i com ponto e o sem ponto são letras diferentes.
const LETRAS_DO_IDIOMA: u32 = 0x800_0000;
/// Só na comparação: cada texto acaba no primeiro zero.
pub const PARAR_NO_ZERO: u32 = 0x1000_0000;

/// Peso secundário ou terciário de quem não tem nada de especial.
const COMUM: u8 = 2;
/// Peso primário da repetição que não tem o que repetir.
const SEM_LETRA: [u8; 2] = [0xff, 0xff];
/// Em turco, o segundo byte primário do i (o primeiro é 0E) e o peso de caixa da maiúscula.
const I_SEM_PONTO: u8 = 0x31;
const I_COM_PONTO: u8 = 0x32;
const I_MAIUSCULO: u8 = 0x12;
/// Um número é cortado em blocos deste tamanho.
const MAIOR_NUMERO: usize = 19;

/// Peso de uma letra, como está na tabela.
#[derive(Clone, Copy, PartialEq)]
enum Peso {
    Nada,
    Marca(u8),
    Pontuacao {
        peso: u8,
        dw: u8,
        cw: u8,
    },
    Letra {
        uw: [u8; 2],
        dw: u8,
        cw: u8,
        /// Terceiro byte do peso primário; quem tem não tem peso de acento.
        terceiro: u8,
    },
    Ideograma {
        uw: [u8; 2],
        dw: u8,
        cw: u8,
    },
    Kana {
        peso: u8,
        dw: u8,
        cw: u8,
    },
    /// Repete a letra anterior; a `longa` só alonga o som.
    Repeticao {
        longa: bool,
        dw: u8,
        meia: u8,
    },
    /// Pedaço de sílaba coreana. `indice` é a posição da letra moderna que vem antes na ordem.
    Jamo {
        peso: u8,
        moderno: bool,
        indice: u8,
        ordem: u8,
    },
    Varios,
}

/// Peso de uma letra que vale por várias: os dois bytes primários, acento e caixa.
type Quatro = [u8; 4];

struct Digito {
    valor: u8,
    dw: u8,
    cw: u8,
}

/// Ordem de um grupo de idiomas.
pub struct Ordem {
    /// Número que `GetNLSVersionEx` põe no começo do identificador.
    pub numero: u8,
    acentos_do_fim: bool,
    hungara: bool,
    turca: bool,
    mapas: [Mapa; 3],
    /// Peso dos ideogramas de U+20000 a U+2FFFF: os dois primeiros bytes e o terceiro.
    altos: Option<[Mapa; 2]>,
    varios: HashMap<u16, Vec<Quatro>>,
    grupos: HashMap<Box<[u16]>, Vec<Quatro>>,
    maior_grupo: usize,
    /// Um bit por letra: se ela começa algum grupo.
    comecos: Vec<u64>,
}

pub struct Ordens {
    linhas: Linhas,
    digitos: HashMap<u16, Digito>,
    ordens: Vec<Ordem>,
    nomes: HashMap<&'static [u8], (u8, u32)>,
    codigos: HashMap<u32, (u8, u32, u16)>,
}

fn quatros(t: &mut Tabela) -> Vec<Quatro> {
    (0..t.u8())
        .map(|_| std::array::from_fn(|_| t.u8()))
        .collect()
}

pub fn ordens() -> &'static Ordens {
    static LIDAS: OnceLock<Ordens> = OnceLock::new();
    LIDAS.get_or_init(|| {
        let mut t = Tabela(include_bytes!("ordem.bin"));
        Ordens {
            linhas: t.linhas(),
            digitos: t.lista(|t| {
                let letra = t.u16();
                let [valor, dw, cw] = std::array::from_fn(|_| t.u8());
                (letra, Digito { valor, dw, cw })
            }),
            ordens: t.lista(|t| {
                let (numero, jeito) = (t.u8(), t.u8());
                let mapas = std::array::from_fn(|_| Mapa::ler(t));
                let altos = (jeito & 4 != 0).then(|| std::array::from_fn(|_| Mapa::ler(t)));
                let varios = t.lista(|t| (t.u16(), quatros(t)));
                let grupos: HashMap<Box<[u16]>, _> = t.lista(|t| {
                    let n = t.u8();
                    ((0..n).map(|_| t.u16()).collect(), quatros(t))
                });
                Ordem {
                    numero,
                    acentos_do_fim: jeito & 1 != 0,
                    hungara: jeito & 2 != 0,
                    turca: jeito & 8 != 0,
                    mapas,
                    altos,
                    varios,
                    comecos: grupos.keys().fold(vec![0; 1024], |mut bits, g| {
                        bits[usize::from(g[0] >> 6)] |= 1 << (g[0] & 63);
                        bits
                    }),
                    maior_grupo: grupos.keys().map(|g| g.len()).max().unwrap_or(0),
                    grupos,
                }
            }),
            nomes: t.lista(|t| {
                let n = t.u8().into();
                (t.pegar(n), (t.u8(), t.u32()))
            }),
            codigos: t.lista(|t| (t.u32(), (t.u8(), t.u32(), t.u16()))),
        }
    })
}

/// Código de idioma de quem tem nome, mas não tem código próprio.
const SEM_CODIGO: u32 = 0x1000;
const ESPANHOL_TRADICIONAL: u32 = 0x40a;

impl Ordens {
    fn ordem(&self, numero: u8) -> &Ordem {
        let achada = self.ordens.iter().find(|o| o.numero == numero);
        // A primeira é a de quem não tem regra própria.
        achada.unwrap_or(&self.ordens[0])
    }

    /// Ordem e código efetivo de um nome já em minúsculas e com hífens. Nome desconhecido fica com
    /// a ordem do nome sem o último pedaço.
    pub fn do_nome(&self, nome: &str) -> (&Ordem, u32) {
        let mut parte = nome;
        loop {
            match self.nomes.get(parte.as_bytes()) {
                Some((ordem, codigo)) if parte.len() == nome.len() => {
                    return (self.ordem(*ordem), *codigo);
                }
                // O nome de uma ordem alternativa ("de-DE_phoneb") só vale inteiro.
                Some((ordem, codigo)) if *codigo <= 0xffff && *codigo != ESPANHOL_TRADICIONAL => {
                    return (self.ordem(*ordem), SEM_CODIGO);
                }
                _ => {}
            }
            match parte.rfind('-') {
                Some(i) => parte = &parte[..i],
                None => return (self.ordem(1), SEM_CODIGO),
            }
        }
    }

    /// Ordem, código efetivo e página de código de um código de idioma; página zero é de quem só
    /// tem Unicode.
    pub fn do_codigo(&self, codigo: u32) -> Option<(&Ordem, u32, u16)> {
        let (ordem, efetivo, pagina) = self.codigos.get(&codigo)?;
        Some((self.ordem(*ordem), *efetivo, *pagina))
    }

    /// Se a versão desta tabela conhece todas as letras.
    pub fn definidas(&self, texto: &[u16]) -> bool {
        let mut resto = texto;
        while let [letra, depois @ ..] = resto {
            if let (0xd800..0xdc00, [baixa @ 0xdc00..0xe000, fim @ ..]) = (*letra, depois) {
                let codigo = 0x10000 + (u32::from(*letra & 0x3ff) << 10 | u32::from(baixa & 0x3ff));
                if matches!(codigo, 0..0x40000 | 0xe0100..0xe01f0) {
                    resto = fim;
                    continue;
                }
            }
            let sabida = match *letra {
                0xd800..0xd8c0 | 0xdb80..0xf900 => false,
                // Sem peso, mas conhecidas.
                0 | 0xad | 0x34f | 0x640 | 0xecc | 0x1806 | 0x180b..=0x180d => true,
                0x200c..=0x200f | 0x202a..=0x202e | 0x2060..=0x2064 | 0x206a..=0x206f => true,
                0x3190 | 0x3191 | 0xfe00..=0xfe0f | 0xfff9..=0xfffd => true,
                _ => self.peso(&self.ordens[0], *letra) != Peso::Nada,
            };
            if !sabida {
                return false;
            }
            resto = depois;
        }
        true
    }

    fn peso(&self, ordem: &Ordem, letra: u16) -> Peso {
        let [linha, coluna] = letra.to_be_bytes();
        let [[tipo, a], [b, c], [d, e]] = std::array::from_fn(|i| {
            let linha = ordem.mapas[i].0[usize::from(linha)];
            self.linhas.valor(linha, coluna).to_le_bytes()
        });
        match tipo {
            0 => Peso::Nada,
            1 => Peso::Marca(a),
            2 => Peso::Pontuacao {
                peso: a,
                dw: b,
                cw: c,
            },
            3 => Peso::Letra {
                uw: [a, b],
                dw: c,
                cw: d,
                terceiro: e,
            },
            4 => Peso::Ideograma {
                uw: [a, b],
                dw: c,
                cw: d,
            },
            5 => Peso::Kana {
                peso: a,
                dw: b,
                cw: c,
            },
            6 => Peso::Repeticao {
                longa: a != 0,
                dw: b,
                meia: c,
            },
            7 => Peso::Jamo {
                peso: a,
                moderno: b != 0,
                indice: c,
                ordem: d,
            },
            _ => Peso::Varios,
        }
    }
}

/// Escritas em que as opções "do idioma" valem.
fn escrita_do_idioma(primeiro: u8) -> bool {
    matches!(primeiro, 0 | 1 | 3 | 6 | 13..=20 | 41)
}

/// Peso primário de um passo: 2 a 14 bytes, comparados em ordem.
#[derive(Clone, Copy)]
struct Primario {
    bytes: [u8; 14],
    n: u8,
}

impl Primario {
    fn novo(partes: &[u8]) -> Self {
        let mut bytes = [0; 14];
        bytes[..partes.len()].copy_from_slice(partes);
        Self {
            bytes,
            n: partes.len() as u8,
        }
    }
    fn ver(&self) -> &[u8] {
        &self.bytes[..self.n.into()]
    }
}

#[derive(Clone, Copy)]
struct Unidade {
    uw: Primario,
    dw: u8,
    /// Se o peso de acento entra na chave.
    com_dw: bool,
    cw: u8,
    /// Som repetido ou não, hiragana ou katakana, largura.
    kana: Option<[u8; 4]>,
    jamo: Option<[u8; 3]>,
    /// Repetição que muda de peso quando a outra ponta tem um acento solto.
    repete: Option<u8>,
    simbolo: bool,
    /// Repetição de letra com três bytes de peso: na comparação, o terceiro é o do acento.
    copia_de_tres: bool,
    /// Onde começa, se for um número.
    numero: Option<usize>,
}

impl Ordem {
    fn comeca_grupo(&self, letra: u16) -> bool {
        self.comecos[usize::from(letra >> 6)] >> (letra & 63) & 1 != 0
    }
}

impl Unidade {
    /// Se uma é repetição e a outra é letra, com três bytes de peso, e só o terceiro pode diferir.
    fn copia_do_acento(&self, outra: &Unidade) -> bool {
        let (a, b) = (self.uw.ver(), outra.uw.ver());
        self.copia_de_tres != outra.copia_de_tres
            && a.len() == 3
            && b.len() == 3
            && a[..2] == b[..2]
    }

    fn nova(uw: &[u8], dw: u8, cw: u8) -> Self {
        Self {
            uw: Primario::novo(uw),
            dw,
            com_dw: true,
            cw,
            kana: None,
            jamo: None,
            repete: None,
            simbolo: false,
            copia_de_tres: false,
            numero: None,
        }
    }
}

#[derive(Clone, Copy)]
enum Passo {
    Marca(u8),
    /// Pontuação, que só desempata.
    Pontuacao([u8; 2]),
    Unidade(Unidade),
}

/// Anda por um texto, um passo de cada vez.
struct Andar<'a> {
    ordens: &'static Ordens,
    ordem: &'a Ordem,
    texto: &'a [u16],
    opcoes: u32,
    /// O que sobra do peso de caixa com as opções pedidas.
    mascara: u8,
    comparando: bool,
    i: usize,
    fila: VecDeque<Passo>,
    /// Se passou por algo sem peso desde a última unidade.
    pulou: bool,
}

impl<'a> Andar<'a> {
    fn novo(ordem: &'a Ordem, texto: &'a [u16], opcoes: u32, comparando: bool) -> Self {
        let tira = |o: u32, bits: u8| if opcoes & o != 0 { !bits } else { 0xff };
        Self {
            ordens: ordens(),
            ordem,
            texto,
            opcoes,
            mascara: tira(IGNORAR_CAIXA, 0x18)
                & tira(IGNORAR_KANA, 0x20)
                & tira(IGNORAR_LARGURA, 0x01),
            comparando,
            i: 0,
            fila: VecDeque::new(),
            pulou: false,
        }
    }

    /// Volta ao começo, com outro texto e a mesma memória.
    fn recomecar(&mut self, texto: &'a [u16]) {
        self.texto = texto;
        self.i = 0;
        self.fila.clear();
        self.pulou = false;
    }

    fn tem(&self, opcao: u32) -> bool {
        self.opcoes & opcao != 0
    }

    fn peso(&self, i: usize) -> Peso {
        let peso = self.ordens.peso(self.ordem, self.texto[i]);
        let (segundo, cw) = match self.texto[i] {
            0x49 => (I_SEM_PONTO, I_MAIUSCULO),
            0x130 => (I_COM_PONTO, I_MAIUSCULO),
            0x131 => (I_SEM_PONTO, COMUM),
            _ => return peso,
        };
        if !self.turco() {
            return peso;
        }
        Peso::Letra {
            uw: [0x0e, segundo],
            dw: COMUM,
            cw,
            terceiro: 0,
        }
    }

    fn turco(&self) -> bool {
        self.ordem.turca && self.tem(LETRAS_DO_IDIOMA)
    }

    /// Ideograma acima de U+FFFF com peso próprio, escrito com duas unidades.
    fn alto(&mut self) -> bool {
        let (Some(altos), [alta @ 0xd840..0xd880, baixa @ 0xdc00..0xe000, ..]) =
            (&self.ordem.altos, &self.texto[self.i..])
        else {
            return false;
        };
        let [linha, coluna] = ((alta & 0x3f) << 10 | baixa & 0x3ff).to_be_bytes();
        let [[a, b], [terceiro, _]] = [0, 1].map(|i: usize| {
            let linha = altos[i].0[usize::from(linha)];
            self.ordens.linhas.valor(linha, coluna).to_le_bytes()
        });
        if a == 0 {
            return false;
        }
        self.por(Unidade {
            com_dw: false,
            ..Unidade::nova(&[a, b, terceiro], COMUM, COMUM)
        });
        self.i += 2;
        true
    }

    /// Acento e caixa depois das opções "do idioma".
    fn acento(&self, primeiro: u8, dw: u8) -> u8 {
        if self.tem(IGNORAR_ACENTOS_DO_IDIOMA) && escrita_do_idioma(primeiro) {
            COMUM
        } else {
            dw
        }
    }
    fn caixa(&self, primeiro: u8, cw: u8) -> u8 {
        let comum = self.tem(IGNORAR_CAIXA_DO_IDIOMA) && escrita_do_idioma(primeiro);
        (if comum { COMUM } else { cw }) & self.mascara
    }

    fn por(&mut self, u: Unidade) {
        self.fila.push_back(Passo::Unidade(u));
    }

    fn ver(&mut self) -> Option<Passo> {
        while self.fila.is_empty() && self.i < self.texto.len() {
            self.andar();
        }
        self.fila.front().copied()
    }

    /// Soma as marcas que vêm a seguir.
    fn marcas(&mut self) -> u8 {
        let mut soma = 0u8;
        while let Some(Passo::Marca(m)) = self.ver() {
            soma = soma.wrapping_add(m);
            self.fila.pop_front();
        }
        soma
    }

    fn andar(&mut self) {
        if self.tem(DIGITOS_COMO_NUMEROS) && self.numero() {
            return;
        }
        let peso = self.peso(self.i);
        if matches!(peso, Peso::Letra { .. } | Peso::Varios) && self.grupo(peso) {
            return;
        }
        let aqui = self.i;
        self.i += 1;
        match peso {
            Peso::Nada => self.pulou = true,
            Peso::Marca(m) => match self.tem(IGNORAR_ACENTOS_DO_IDIOMA) {
                true if self.comparando => self.pulou = true,
                true => self.fila.push_back(Passo::Marca(COMUM)),
                false => self.fila.push_back(Passo::Marca(m)),
            },
            Peso::Pontuacao { .. } if self.tem(IGNORAR_SIMBOLOS) => self.pulou = true,
            Peso::Pontuacao { peso, dw, cw } => {
                if self.tem(PONTUACAO_COMO_SIMBOLO) {
                    self.por(Unidade {
                        simbolo: true,
                        ..Unidade::nova(&[6, peso], dw, cw & self.mascara)
                    });
                } else {
                    let resto = self
                        .acento(6, dw)
                        .wrapping_mul(8)
                        .wrapping_add(self.caixa(6, cw));
                    self.fila.push_back(Passo::Pontuacao([peso, resto]));
                }
            }
            Peso::Letra {
                uw: [6..=12, _], ..
            } if self.tem(IGNORAR_SIMBOLOS) => {
                self.pulou = true;
            }
            Peso::Letra {
                uw: [a, b],
                dw,
                cw,
                terceiro,
            } => {
                let cw = self.caixa(a, cw);
                // O coreano tem o terceiro byte comum em algumas ordens, e a comparação não o vê.
                let coreano = self.comparando && terceiro == COMUM;
                self.por(if terceiro == 0 || coreano {
                    let dw = if coreano { COMUM } else { dw };
                    Unidade::nova(&[a, b], self.acento(a, dw), cw)
                } else {
                    Unidade {
                        com_dw: false,
                        ..Unidade::nova(&[a, b, terceiro], COMUM, cw)
                    }
                });
            }
            Peso::Ideograma { uw: [x, y], dw, cw } => {
                self.por(Unidade::nova(&[0xfd, 0xff, x, y], dw, cw & self.mascara));
            }
            Peso::Kana { peso, dw, cw } => self.kana(peso, dw, cw),
            Peso::Varios => self.varios(aqui),
            Peso::Jamo { .. } => self.jamo(aqui),
            Peso::Repeticao { longa, dw, meia } => self.repeticao(aqui, longa, dw, meia),
        }
    }

    fn kana(&mut self, peso: u8, dw: u8, cw: u8) {
        let cw = cw & self.mascara;
        // Na comparação, a opção de ignorar acentos do idioma não alcança o kana.
        let comum = self.tem(IGNORAR_ACENTOS_DO_IDIOMA) && !self.comparando;
        self.por(Unidade {
            kana: Some([cw & 2, 3, cw & 0x20, cw & 1]),
            ..Unidade::nova(&[0x22, peso], if comum { COMUM } else { dw }, COMUM)
        });
    }

    /// Letra que vale por várias.
    fn varios(&mut self, aqui: usize) {
        let ordem = self.ordem;
        for &[a, b, dw, cw] in ordem
            .varios
            .get(&self.texto[aqui])
            .map_or(&[][..], Vec::as_slice)
        {
            let do_i = [a, b, dw, cw] == [0x0e, I_COM_PONTO, COMUM, I_MAIUSCULO];
            let b = if do_i && self.turco() { I_SEM_PONTO } else { b };
            if self.comparando && self.tem(IGNORAR_SIMBOLOS) {
                match a {
                    6..=12 => continue,
                    1 => {
                        if !self.tem(IGNORAR_ACENTOS_DO_IDIOMA) {
                            self.fila.push_back(Passo::Marca(dw));
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            if self.comparando && a == 3 {
                // Kana juntado num quadrado ("㍻") vale pelo kana solto.
                let cw = self.caixa(a, cw);
                self.por(Unidade {
                    kana: Some([cw & 2, 3, cw & 0x20, cw & 1]),
                    ..Unidade::nova(&[0x22, b], self.acento(a, dw), COMUM)
                });
                continue;
            }
            self.por(Unidade::nova(
                &[a, b],
                self.acento(a, dw),
                self.caixa(a, cw),
            ));
        }
    }

    /// Letras que juntas têm peso próprio, como "ch" em tcheco.
    fn grupo(&mut self, peso: Peso) -> bool {
        if self.alto() {
            return true;
        }
        let ordem = self.ordem;
        let resto = &self.texto[self.i..];
        if !ordem.hungara && !ordem.comeca_grupo(resto[0]) {
            return false;
        }
        // Em húngaro, "ccs" vale por "cs" duas vezes.
        let dobra = ordem.hungara && resto.len() > 1 && {
            let igual = |a: Peso, b: Peso| match (a, b) {
                (
                    Peso::Letra { uw, dw, .. },
                    Peso::Letra {
                        uw: uw2, dw: dw2, ..
                    },
                ) => uw == uw2 && dw == dw2,
                _ => a == b && resto[0] == resto[1],
            };
            igual(peso, self.peso(self.i + 1))
        };
        for pula in (usize::from(!dobra)..2).map(|p| 1 - p) {
            let resto = &resto[pula..];
            let maior = ordem.maior_grupo.min(resto.len());
            for n in (2..=maior).rev() {
                let Some(pesos) = ordem.grupos.get(&resto[..n]) else {
                    continue;
                };
                // Na comparação e na busca, a primeira letra já vale um grupo inteiro.
                let (vezes, usadas) = match (pula, self.comparando) {
                    (0, _) => (1, n),
                    (_, true) => (1, 1),
                    (_, false) => (2, 1 + n),
                };
                for _ in 0..vezes {
                    for &[a, b, dw, cw] in pesos {
                        self.por(Unidade::nova(
                            &[a, b],
                            self.acento(a, dw),
                            self.caixa(a, cw),
                        ));
                    }
                }
                self.i += usadas;
                return true;
            }
        }
        false
    }

    /// Algarismos seguidos da mesma escrita, comparados pelo valor.
    fn numero(&mut self) -> bool {
        let digitos = &self.ordens.digitos;
        let Some(d) = digitos.get(&self.texto[self.i]) else {
            return false;
        };
        let iguais = self.texto[self.i..]
            .iter()
            .map_while(|l| digitos.get(l).filter(|o| (o.dw, o.cw) == (d.dw, d.cw)))
            .take(MAIOR_NUMERO);
        let valores: Vec<u8> = iguais.map(|d| d.valor).collect();
        let zeros = valores.iter().take_while(|v| **v == 0).count();
        // Dois algarismos por byte, cada um somado de 2 para não esbarrar nos separadores.
        let mut meios = Vec::with_capacity(MAIOR_NUMERO + 1);
        let uteis = &valores[zeros..];
        meios.extend((!uteis.len().is_multiple_of(2)).then_some(2));
        meios.extend(uteis.iter().map(|v| v + 2));
        let mut uw = vec![13, 2, 2 + uteis.len() as u8];
        uw.extend(meios.chunks(2).map(|p| p[0] << 4 | p[1]));
        uw.push(0xfe - zeros as u8);
        self.por(Unidade {
            numero: Some(self.i),
            ..Unidade::nova(&uw, d.dw, d.cw & self.mascara)
        });
        self.i += valores.len();
        true
    }

    /// Volta atrás num número e fica só com o primeiro algarismo dele, como letra.
    fn desfazer_numero(&mut self, inicio: usize) -> Option<Unidade> {
        let Peso::Letra {
            uw: [a, b], dw, cw, ..
        } = self.peso(inicio)
        else {
            return None;
        };
        self.i = inicio + 1;
        Some(Unidade::nova(&[a, b], dw, cw & self.mascara))
    }

    /// Repete o peso primário da letra anterior.
    fn repeticao(&mut self, aqui: usize, longa: bool, dw: u8, meia: u8) {
        let pulados = |p: &Peso| matches!(p, Peso::Nada | Peso::Marca(_) | Peso::Repeticao { .. });
        let anterior = (0..aqui).rev().find(|j| !pulados(&self.peso(*j)));
        let ignora = self.tem(IGNORAR_ACENTOS_DO_IDIOMA);
        let de_idioma = |p: u8| !self.comparando || escrita_do_idioma(p);
        let dw_final = |p: u8| if ignora && de_idioma(p) { COMUM } else { dw };
        let copia = |uw: &[u8], dw: u8| Unidade::nova(uw, dw, COMUM);
        let repete = Some(dw_final(6));
        let nova = match anterior.map(|j| (j, self.peso(j))) {
            None | Some((_, Peso::Varios)) => Unidade {
                com_dw: false,
                ..copia(&SEM_LETRA, 0)
            },
            Some((_, Peso::Kana { peso, cw, .. })) => {
                let cw = cw & self.mascara;
                let dw = if ignora && !self.comparando {
                    COMUM
                } else {
                    dw
                };
                let (peso, som, largura) = if longa {
                    (peso & 0x87, 5, meia & self.mascara)
                } else {
                    (peso, 4, cw)
                };
                Unidade {
                    kana: Some([cw & 2, som, cw & 0x20, largura & 1]),
                    ..copia(&[0x22, peso], dw)
                }
            }
            Some((
                j,
                Peso::Letra {
                    uw: [a, b],
                    terceiro,
                    ..
                },
            )) if terceiro != 0 => {
                let terceiro = if self.comparando {
                    dw
                } else if j + 1 == aqui {
                    terceiro
                } else {
                    match self.peso(aqui - 1) {
                        Peso::Marca(m) => m,
                        Peso::Repeticao { dw, .. } => dw,
                        _ => 0,
                    }
                };
                let dw = if self.comparando && escrita_do_idioma(a) {
                    COMUM
                } else {
                    dw_final(a)
                };
                Unidade {
                    copia_de_tres: self.comparando,
                    ..copia(&[a, b, terceiro], dw)
                }
            }
            Some((_, Peso::Letra { uw: [a, b], .. })) => copia(&[a, b], dw_final(a)),
            Some((_, Peso::Ideograma { uw: [x, _], .. })) => Unidade {
                repete,
                ..copia(&[5, x], dw_final(x))
            },
            Some((_, Peso::Pontuacao { peso, .. })) => Unidade {
                repete,
                ..copia(&[6, peso], dw_final(6))
            },
            Some((_, Peso::Jamo { peso, .. })) => copia(&[4, peso], dw_final(peso)),
            Some((_, Peso::Nada | Peso::Marca(_) | Peso::Repeticao { .. })) => return,
        };
        self.por(nova);
    }

    /// Sílaba coreana escrita em pedaços: começo, vogal e fim. A de três pedaços modernos vale
    /// pedaço por pedaço; com um pedaço antigo, fica logo depois da sílaba moderna mais próxima.
    fn jamo(&mut self, aqui: usize) {
        #[derive(PartialEq, PartialOrd)]
        enum Papel {
            Inicial,
            Vogal,
            Final,
        }
        let ler = |i: usize| {
            let letra = *self.texto.get(i)?;
            let Peso::Jamo {
                moderno,
                indice,
                ordem,
                ..
            } = self.peso(i)
            else {
                return None;
            };
            let papel = match letra {
                0x1100..0x1160 | 0xa960..0xa97d => Papel::Inicial,
                0x1160..0x11a8 | 0xd7b0..0xd7c7 => Papel::Vogal,
                _ => Papel::Final,
            };
            Some((letra, papel, moderno, usize::from(indice), ordem))
        };
        let mut i = aqui;
        let mut pegar = |papel: Papel| {
            let lido = ler(i).filter(|l| l.1 == papel);
            i += usize::from(lido.is_some());
            lido
        };
        let mut inicial = pegar(Papel::Inicial);
        let mut vogal = pegar(Papel::Vogal);
        let mut fim = pegar(Papel::Final);
        if let (Some(c), Some(v)) = (&inicial, &vogal) {
            if c.2 && v.2 && fim.as_ref().is_none_or(|f| f.2) {
                i = aqui + 1;
                (vogal, fim) = (None, None);
            }
        }
        let sem_vogal = vogal.as_ref().is_none_or(|v| v.0 == 0x1160);
        inicial = inicial.filter(|c| c.0 != 0x115f);
        let do_fim = fim.as_ref().map_or(0, |f| f.3);
        let mut primeiro = inicial.as_ref().map_or(0xff, |c| c.4);
        let silaba = match &inicial {
            None => Some(11170),
            Some((_, _, moderno, indice, _)) => {
                let base = indice * 588;
                let vogal = vogal.as_ref().filter(|_| !sem_vogal);
                if vogal.is_some() {
                    primeiro &= 0x7f;
                }
                let na_lista = match vogal {
                    _ if !moderno => base + 587,
                    None => base + do_fim,
                    Some((_, _, false, v, _)) => base + v * 28 + 27,
                    Some((_, _, true, v, _)) => base + v * 28 + do_fim,
                };
                if sem_vogal {
                    na_lista.checked_sub(1)
                } else {
                    Some(na_lista)
                }
            }
        };
        let base = match silaba.map(|s| self.ordens.peso(&self.ordens.ordens[0], 0xac00 + s as u16))
        {
            Some(Peso::Letra { uw, .. }) => uw,
            _ => [0xc0, 0x02],
        };
        let jamo = [
            primeiro,
            vogal.map_or(3, |v| v.4),
            fim.map_or(COMUM, |f| f.4),
        ];
        self.i = i;
        self.por(Unidade {
            jamo: Some(jamo),
            ..Unidade::nova(&base, COMUM, COMUM)
        });
    }
}

fn sem_fim(mut v: Vec<u8>, comum: impl Fn(u8) -> bool) -> Vec<u8> {
    while v.last().is_some_and(|b| comum(*b)) {
        v.pop();
    }
    v
}

/// A chave em pedaços, na ordem em que o Windows os grava; juntos, são a chave inteira. O número é o
/// menor espaço que ainda precisa sobrar para o que vem depois do pedaço.
pub fn chave(ordem: &Ordem, texto: &[u16], opcoes: u32) -> Vec<(Vec<u8>, usize)> {
    let mut passos = Andar::novo(ordem, texto, opcoes, false);
    let (mut uw, mut dw, mut cw) = (Vec::new(), Vec::<u8>::new(), Vec::new());
    let mut kana: Vec<[u8; 4]> = Vec::new();
    let mut especiais = Vec::new();
    while let Some(passo) = passos.ver() {
        passos.fila.pop_front();
        match passo {
            Passo::Marca(m) => match dw.last_mut() {
                Some(ultimo) => *ultimo = ultimo.wrapping_add(m),
                None => dw.push(m),
            },
            Passo::Pontuacao(p) => {
                let lugar = 0xffff_u16.wrapping_sub((uw.len() / 2) as u16);
                especiais.extend(lugar.to_be_bytes());
                especiais.extend(p);
            }
            Passo::Unidade(u) => {
                uw.extend(u.uw.ver());
                uw.extend(u.jamo.iter().flatten().flat_map(|b| [0xff, *b]));
                dw.extend(u.com_dw.then_some(u.dw));
                cw.extend((*u.uw.ver() != SEM_LETRA).then_some(u.cw));
                kana.extend(u.kana);
            }
        }
    }
    let comum = |b: u8| b <= COMUM;
    let sem_acentos = opcoes & IGNORAR_ACENTOS != 0;
    if sem_acentos {
        dw.clear();
    } else if ordem.acentos_do_fim {
        dw.reverse();
    }
    let ignora_tudo = IGNORAR_CAIXA | IGNORAR_LARGURA;
    if opcoes & ignora_tudo == ignora_tudo {
        cw.clear();
    }
    let com = |mut v: Vec<u8>, fim: u8| {
        v.push(fim);
        v
    };
    let mut partes = vec![
        (com(uw, 1), 4),
        (com(sem_fim(dw, comum), 1), 3),
        (com(sem_fim(cw, comum), 1), 2),
    ];
    if !kana.is_empty() {
        let coluna = |i: usize, soma: u8, comum: u8| {
            let v = kana.iter().map(|k| k[i] | soma).collect();
            sem_fim(v, |b| b == comum)
        };
        if sem_acentos {
            partes.push((vec![0xff, 2], 3));
        } else {
            partes.push((com(coluna(0, 0xc4, 0xc6), 0xff), 2));
            partes.push((com(coluna(1, 0, 3), 2), 2));
        }
        partes.push((com(coluna(2, 0xc4, 0xe4), 0xff), 2));
        partes.push((com(coluna(3, 0xc4, 0xc5), 0xff), 2));
    }
    partes.push((vec![1], 1));
    partes.push((com(especiais, 0), 0));
    partes
}

/// Compara dois textos.
pub fn comparar(ordem: &Ordem, a: &[u16], b: &[u16], opcoes: u32) -> Ordering {
    use Ordering::{Equal, Greater, Less};
    let ate_o_zero = |t| match opcoes & PARAR_NO_ZERO {
        0 => t,
        _ => <[u16]>::split(t, |l| *l == 0).next().unwrap_or(t),
    };
    let mut a = Andar::novo(ordem, ate_o_zero(a), opcoes, true);
    let mut b = Andar::novo(ordem, ate_o_zero(b), opcoes, true);
    // A primeira diferença de cada nível; o nível mais forte ganha.
    let (mut acento, mut caixa, mut kana, mut simbolo) = (Equal, Equal, [Equal; 4], Equal);
    let no_acento = |antes: Ordering, nova: Ordering| match ordem.acentos_do_fim {
        true => nova.then(antes),
        false => antes.then(nova),
    };
    let sem_marca = opcoes & IGNORAR_ACENTOS_DO_IDIOMA != 0;
    let sem_caixa = opcoes & (IGNORAR_CAIXA | IGNORAR_LARGURA) == IGNORAR_CAIXA | IGNORAR_LARGURA;
    // Diferença entre uma letra e a repetição dela: só perde para outra letra diferente.
    let mut copiada = Equal;
    let mut juntos = true;
    loop {
        if simbolo != Equal {
            for lado in [&mut a, &mut b] {
                while let Some(Passo::Pontuacao(_)) = lado.ver() {
                    lado.fila.pop_front();
                }
            }
        }
        let (Some(x), Some(y)) = (a.ver(), b.ver()) else {
            break;
        };
        let (mut u, mut v) = match (x, y) {
            (Passo::Marca(m), Passo::Marca(n)) if m == n => {
                a.fila.pop_front();
                b.fila.pop_front();
                continue;
            }
            (Passo::Marca(_), _) | (_, Passo::Marca(_)) => {
                juntos = false;
                if opcoes & PONTUACAO_COMO_SIMBOLO == 0 {
                    repeticao_contra_marca(x, &mut a, &mut b);
                    repeticao_contra_marca(y, &mut b, &mut a);
                }
                // Só somam os acentos colados: o que é pulado entre eles separa.
                let soma = |lado: &mut Andar, p| match p {
                    Passo::Marca(m) => {
                        lado.fila.pop_front();
                        Some(m.wrapping_add(lado.marcas_coladas()))
                    }
                    _ => None,
                };
                let (m, n) = (soma(&mut a, x), soma(&mut b, y));
                acento = no_acento(acento, m.cmp(&n));
                continue;
            }
            (Passo::Pontuacao(p), Passo::Pontuacao(q)) => {
                simbolo = simbolo.then(p.cmp(&q));
                a.fila.pop_front();
                b.fila.pop_front();
                continue;
            }
            (Passo::Pontuacao(_), _) => {
                juntos = false;
                simbolo = simbolo.then(Greater);
                a.fila.pop_front();
                continue;
            }
            (_, Passo::Pontuacao(_)) => {
                juntos = false;
                simbolo = simbolo.then(Less);
                b.fila.pop_front();
                continue;
            }
            (Passo::Unidade(u), Passo::Unidade(v)) => (u, v),
        };
        // Pedaço sem peso de letra, dentro de uma letra que vale por várias.
        let vazia = |u: &Unidade| u.uw.bytes[0] < 2;
        if vazia(&u) != vazia(&v) {
            juntos = false;
            let (lado, vazio, quem) = if vazia(&u) {
                (&mut a, u, Greater)
            } else {
                (&mut b, v, Less)
            };
            lado.fila.pop_front();
            if vazio.uw.bytes[0] != 0 && !sem_marca {
                acento = no_acento(acento, quem);
            }
            continue;
        }
        // Número contra letra: só o primeiro algarismo conta.
        match (u.numero, v.numero) {
            (Some(i), None) => u = a.desfazer_numero(i).unwrap_or(u),
            (None, Some(i)) => v = b.desfazer_numero(i).unwrap_or(v),
            _ => {}
        }
        a.fila.pop_front();
        b.fila.pop_front();
        let alinhados = juntos && a.pulou == b.pulou;
        (a.pulou, b.pulou, juntos) = (false, false, true);
        let letra = if u.copia_do_acento(&v) {
            let nova = u.uw.ver()[2].cmp(&v.uw.ver()[2]);
            acento = no_acento(acento, nova);
            copiada = copiada.then(nova);
            Equal
        } else {
            u.uw.ver().cmp(v.uw.ver())
        };
        if letra != Equal {
            return letra;
        }
        if u.dw != v.dw {
            let (m, n) = (a.marcas(), b.marcas());
            let nova = u.dw.wrapping_add(m).cmp(&v.dw.wrapping_add(n));
            acento = no_acento(acento, nova);
        }
        if !sem_caixa {
            caixa = caixa.then(u.cw.cmp(&v.cw));
        }
        if let (Some(p), Some(q)) = (u.kana, v.kana) {
            for (i, antes) in kana.iter_mut().enumerate() {
                *antes = antes.then(p[i].cmp(&q[i]));
            }
        }
        if let (Some(p), Some(q)) = (u.jamo, v.jamo) {
            if alinhados && p != q {
                return p.cmp(&q);
            }
        }
    }
    for (mut lado, quem) in [(a, Greater), (b, Less)] {
        while let Some(passo) = lado.ver() {
            lado.fila.pop_front();
            match passo {
                Passo::Marca(_) => acento = no_acento(acento, quem),
                Passo::Pontuacao(_) => simbolo = simbolo.then(quem),
                Passo::Unidade(u) if u.simbolo => simbolo = simbolo.then(quem),
                Passo::Unidade(_) => return copiada.then(quem),
            }
        }
    }
    if opcoes & IGNORAR_ACENTOS != 0 {
        // A letra contra a repetição dela só deixa de contar quando a repetição vem do lado esquerdo.
        acento = if copiada == Greater { Greater } else { Equal };
        (kana[0], kana[1]) = (Equal, Equal);
    }
    let kana = kana.into_iter().fold(Equal, Ordering::then);
    acento.then(caixa).then(kana).then(simbolo)
}

/// A repetição de ideograma ou de pontuação, quando a outra ponta tem um acento solto seguido de
/// outra coisa, deixa de valer como cópia.
fn repeticao_contra_marca(passo: Passo, lado: &mut Andar, outro: &mut Andar) {
    let Passo::Unidade(u) = passo else {
        return;
    };
    let Some(dw) = u.repete else {
        return;
    };
    while outro.fila.len() < 2 && outro.i < outro.texto.len() {
        outro.andar();
    }
    if outro.fila.len() < 2 {
        return;
    }
    let [grupo, peso, ..] = u.uw.bytes;
    let nova = if grupo == 6 {
        Passo::Pontuacao([peso, 0])
    } else {
        Passo::Unidade(Unidade::nova(&[0xfd, 0xff, peso, dw], COMUM, COMUM))
    };
    if let Some(primeiro) = lado.fila.front_mut() {
        *primeiro = nova;
    }
}

impl Andar<'_> {
    /// Se a letra não conta nada com as opções pedidas.
    fn ignoravel(&self, i: usize) -> bool {
        // Na busca, o zero vale como uma letra que só é igual a ela mesma.
        if self.texto[i] == 0 {
            return false;
        }
        if self.tem(DIGITOS_COMO_NUMEROS) && self.ordens.digitos.contains_key(&self.texto[i]) {
            return false;
        }
        match self.peso(i) {
            Peso::Nada => true,
            Peso::Marca(_) => self.tem(IGNORAR_ACENTOS | IGNORAR_ACENTOS_DO_IDIOMA),
            Peso::Pontuacao { .. }
            | Peso::Letra {
                uw: [6..=12, _], ..
            } => self.tem(IGNORAR_SIMBOLOS),
            _ => false,
        }
    }

    /// Se falta a letra `i` e ela não conta.
    fn na_ignoravel(&self) -> bool {
        self.fila.is_empty() && self.i < self.texto.len() && self.ignoravel(self.i)
    }

    fn no_zero(&self) -> bool {
        self.fila.is_empty() && self.texto.get(self.i) == Some(&0)
    }

    /// Lê a próxima letra se ela valer por várias ou fizer parte de um grupo.
    fn abrir(&mut self) -> bool {
        if !self.fila.is_empty() || self.i >= self.texto.len() {
            return false;
        }
        match self.peso(self.i) {
            Peso::Varios => self.ver().is_some(),
            peso @ Peso::Letra { .. } => self.grupo(peso),
            _ => false,
        }
    }

    fn na_marca(&self) -> bool {
        self.fila.is_empty()
            && self.i < self.texto.len()
            && !self.ignoravel(self.i)
            && matches!(self.peso(self.i), Peso::Marca(_))
    }

    fn acabou(&self) -> bool {
        self.fila.is_empty() && self.i >= self.texto.len()
    }

    /// Soma as marcas que vêm logo a seguir, sem olhar o que vem depois delas.
    fn marcas_coladas(&mut self) -> u8 {
        let mut soma = 0u8;
        while self.na_marca() {
            if let Peso::Marca(m) = self.peso(self.i) {
                soma = soma.wrapping_add(m);
            }
            self.i += 1;
        }
        soma
    }
}

/// Se `texto` começa com `valor`, onde este termina.
fn casar(a: &mut Andar, b: &mut Andar) -> Option<usize> {
    let opcoes = a.opcoes;
    loop {
        loop {
            let (na_a, na_b) = (a.na_ignoravel(), b.na_ignoravel());
            // As que não contam andam juntas, mesmo diferentes.
            if na_a && na_b {
                a.i += 1;
                b.i += 1;
            } else if na_b && a.no_zero() && b.peso(b.i) == Peso::Nada {
                return None;
            } else if na_b && a.abrir() {
                // Letra que vale por várias, ou várias que valem por uma: se o valor acabar aqui,
                // parou no meio dela.
            } else if na_b {
                b.i += 1;
            } else if na_a && !b.acabou() && !b.no_zero() {
                a.i += 1;
            } else {
                break;
            }
        }
        if b.acabou() {
            // Não para no meio de uma letra, nem antes dos acentos dela.
            return (a.fila.is_empty() && !a.na_marca()).then_some(a.i);
        }
        match (a.no_zero(), b.no_zero()) {
            (true, true) => {
                a.i += 1;
                b.i += 1;
                continue;
            }
            (false, false) => {}
            _ => return None,
        }
        let sem_caixa = IGNORAR_CAIXA | IGNORAR_LARGURA;
        match (a.ver()?, b.ver()?) {
            (Passo::Marca(_), Passo::Marca(_)) => {
                let soma = |lado: &mut Andar| {
                    let Some(Passo::Marca(m)) = lado.fila.pop_front() else {
                        return 0;
                    };
                    m.wrapping_add(lado.marcas_coladas())
                };
                if soma(a) != soma(b) {
                    return None;
                }
            }
            (Passo::Pontuacao(p), Passo::Pontuacao(q)) if p == q => {
                a.fila.pop_front();
                b.fila.pop_front();
            }
            (Passo::Unidade(u), Passo::Unidade(v)) => {
                a.fila.pop_front();
                b.fila.pop_front();
                let m = u.dw.wrapping_add(a.marcas_coladas());
                let n = v.dw.wrapping_add(b.marcas_coladas());
                // A repetição serve no texto, não no que se procura.
                let copia =
                    opcoes & IGNORAR_ACENTOS != 0 && u.copia_de_tres && u.copia_do_acento(&v);
                if u.uw.ver() != v.uw.ver() && !copia
                    || u.jamo != v.jamo
                    || opcoes & IGNORAR_ACENTOS == 0 && m != n
                    || opcoes & sem_caixa != sem_caixa && u.cw != v.cw
                    || u.kana != v.kana
                {
                    return None;
                }
            }
            _ => return None,
        }
    }
}

/// Onde procurar.
#[derive(Clone, Copy, PartialEq)]
pub enum Onde {
    DoComeco,
    DoFim,
    NoComeco,
    NoFim,
}

/// Procura `valor` em `texto`: a posição e o tamanho do trecho achado.
pub fn achar(
    ordem: &Ordem,
    texto: &[u16],
    valor: &[u16],
    opcoes: u32,
    onde: Onde,
) -> Option<(usize, usize)> {
    let olhar = Andar::novo(ordem, texto, opcoes, true);
    let procurado = Andar::novo(ordem, valor, opcoes, true);
    let so_ignoravel = (0..valor.len()).all(|i| procurado.ignoravel(i));
    if so_ignoravel {
        let fim = matches!(onde, Onde::DoFim | Onde::NoFim);
        return Some((if fim { texto.len() } else { 0 }, 0));
    }
    let comeca = |i: &usize| !olhar.ignoravel(*i);
    // Um achado não vê o que vem antes dele, nem começa no meio de um grupo de letras.
    let mut lado = Andar::novo(ordem, texto, opcoes, true);
    let mut outro = Andar::novo(ordem, valor, opcoes, true);
    let mut tentar = |i: usize| {
        lado.recomecar(&texto[i..]);
        outro.recomecar(valor);
        Some((i, casar(&mut lado, &mut outro)?))
    };
    let mut passo = Andar::novo(ordem, texto, opcoes & !DIGITOS_COMO_NUMEROS, true);
    let mut comecos = Vec::with_capacity(texto.len());
    while passo.i < texto.len() {
        comecos.push(passo.i);
        let peso = passo.peso(passo.i);
        if !(matches!(peso, Peso::Letra { .. } | Peso::Varios) && passo.grupo(peso)) {
            passo.i += 1;
        }
    }
    let mut todos = comecos.into_iter().filter(comeca);
    match onde {
        Onde::DoComeco => todos.find_map(tentar),
        Onde::NoComeco => todos.next().and_then(tentar),
        Onde::DoFim => todos.rev().find_map(tentar),
        Onde::NoFim => todos.rev().find_map(|i| {
            let (i, n) = tentar(i)?;
            let resto = i + n..texto.len();
            resto.clone().all(|j| olhar.ignoravel(j)).then_some((i, n))
        }),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn largo(t: &str) -> Vec<u16> {
        t.encode_utf16().collect()
    }
    fn chave_de(idioma: &str, texto: &str, opcoes: u32) -> Vec<u8> {
        let ordem = ordens().do_nome(idioma).0;
        let partes = chave(ordem, &largo(texto), opcoes);
        partes.into_iter().flat_map(|p| p.0).collect()
    }
    fn compara(idioma: &str, a: &str, b: &str, opcoes: u32) -> Ordering {
        comparar(ordens().do_nome(idioma).0, &largo(a), &largo(b), opcoes)
    }
    fn acha(idioma: &str, texto: &str, valor: &str) -> Option<(usize, usize)> {
        let ordem = ordens().do_nome(idioma).0;
        achar(ordem, &largo(texto), &largo(valor), 0, Onde::DoComeco)
    }

    // As respostas esperadas foram medidas no Windows.
    #[test]
    fn chaves() {
        assert_eq!(chave_de("", "a", 0), [0x0e, 2, 1, 1, 1, 1, 0]);
        assert_eq!(
            chave_de("", "e\u{301}", 0),
            [0x0e, 0x21, 1, 0x0e, 1, 1, 1, 0]
        );
        assert_eq!(
            chave_de("vi-vn", "e\u{301}", 0),
            [0x0e, 0x21, 1, 8, 1, 1, 1, 0]
        );
    }

    #[test]
    fn comparacoes() {
        assert_eq!(compara("pt-br", "co-op", "coop", 0), Ordering::Greater);
        assert_eq!(compara("pt-br", "co-op", "cot", 0), Ordering::Less);
        assert_eq!(compara("pt-br", "\u{e1}", "a\u{301}", 0), Ordering::Equal);
        assert_eq!(compara("pt-br", "a10", "a2", 0), Ordering::Less);
        let numeros = DIGITOS_COMO_NUMEROS;
        assert_eq!(compara("pt-br", "a10", "a2", numeros), Ordering::Greater);
    }

    #[test]
    fn buscas() {
        assert_eq!(acha("es-es-tradnl", "cch", "ch"), Some((1, 2)));
        assert_eq!(acha("es-es-tradnl", "ch", "h"), None);
        assert_eq!(acha("hu-hu", "ddzs", "dzs"), Some((0, 1)));
        assert_eq!(acha("", "xy", ""), Some((0, 0)));
    }
}
