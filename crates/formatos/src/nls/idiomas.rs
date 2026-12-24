//! Idiomas e os dados de cada um: nomes, códigos, formatos, dias e meses. Requisitos em `specs/A06/SPEC.md`.
//!
//! A tabela sai de `ferramentas/idiomas.py`, que pergunta ao Windows por funções públicas. Todos os números são do
//! menor para o maior byte, e cada lista começa com a quantidade em dois bytes:
//! tipos de dado; textos; idiomas (nome, como aparece na lista, código, a quem resolve, o de cima e o que muda em
//! relação a ele); apelidos; regiões, e a região sem dados; direção por língua e por escrita; códigos na ordem da
//! lista antiga; códigos a mais.

use super::Tabela;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, OnceLock};

/// Código de quem tem nome, mas não tem código próprio.
pub const SEM_CODIGO: u32 = 0x1000;
/// Pede os meses como aparecem dentro de uma data.
pub const GENITIVO: u32 = 0x1000_0000;
const MESES: std::ops::Range<u32> = 0x38..0x50;
/// Dados traduzidos para a língua da tela. A tabela traz inglês e português.
const DA_TELA: [u32; 4] = [2, 6, 0x6f, 0x1013];
/// O tipo que são bytes, e não texto.
pub const ASSINATURA: u32 = 0x58;
/// Os que também podem ser pedidos como número.
const NUMEROS: [u32; 45] = [
    0x1, 0x5, 0x9, 0xa, 0xb, 0xd, 0x11, 0x12, 0x19, 0x1a, 0x1b, 0x1c, 0x21, 0x22, 0x23, 0x24, 0x25,
    0x26, 0x27, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x5b, 0x70, 0x71, 0x74, 0x75, 0x7d, 0x80,
    0x666, 0x999, 0x1004, 0x1005, 0x1009, 0x100a, 0x100b, 0x100c, 0x100d, 0x1010, 0x1011, 0x1012,
    0x1014,
];

/// Língua em que a pessoa vê o sistema, das que a tabela conhece.
#[derive(Clone, Copy, PartialEq)]
pub enum Tela {
    Ingles,
    Portugues,
}

struct Registro {
    nome: &'static str,
    /// Como aparece na lista do sistema; zero se não aparece.
    lista: u8,
    codigo: u32,
    resolvido: u16,
    /// Um texto por tipo, depois os meses no genitivo e os dados da tela em português.
    valores: Vec<u16>,
}

pub struct Idiomas {
    tipos: Vec<u16>,
    textos: Vec<&'static [u8]>,
    registros: Vec<Registro>,
    nomes: HashMap<String, u16>,
    codigos: HashMap<u32, u16>,
    regioes: HashMap<&'static str, [u16; 4]>,
    sem_regiao: [u16; 4],
    linguas: HashMap<&'static str, u8>,
    escritas: HashMap<&'static str, u8>,
    /// Os da lista antiga. De 0x10000 em diante, são ordens alternativas.
    pub listados_por_codigo: Vec<u32>,
}

/// Um idioma da tabela ou um nome bem escrito que ela não tem.
#[derive(Clone)]
pub struct Idioma {
    /// O da tabela, ou o que empresta os dados.
    base: u16,
    inventado: Option<Inventado>,
}

#[derive(Clone)]
struct Inventado {
    nome: String,
    /// Sem escrita e sem lugar quando o nome é particular (`x-`).
    lingua: String,
    escrita: String,
    lugar: String,
    outro_lugar: bool,
}

fn texto_curto(t: &mut Tabela) -> &'static str {
    let n = usize::from(t.u8());
    std::str::from_utf8(t.pegar(n)).expect("a tabela só tem nomes em ASCII")
}

pub fn idiomas() -> &'static Idiomas {
    static IDIOMAS: OnceLock<Idiomas> = OnceLock::new();
    IDIOMAS.get_or_init(|| {
        let t = &mut Tabela(include_bytes!("idiomas.bin"));
        let quatro = |t: &mut Tabela| std::array::from_fn(|_| t.u16());
        let tipos: Vec<u16> = t.lista(|t| t.u16());
        let textos = t.lista(|t| {
            let n = usize::from(t.u16());
            t.pegar(n * 2)
        });
        let quantos = tipos.len() + MESES.len() + DA_TELA.len();
        let mut registros: Vec<Registro> = Vec::new();
        for _ in 0..t.u16() {
            let (nome, lista, codigo) = (texto_curto(t), t.u8(), t.u32());
            let (resolvido, pai) = (t.u16(), t.u16());
            let mut valores = match registros.get(usize::from(pai)) {
                Some(pai) => pai.valores.clone(),
                None => vec![0; quantos],
            };
            for _ in 0..t.u16() {
                let i = usize::from(t.u8());
                valores[i] = t.u16();
            }
            registros.push(Registro {
                nome,
                lista,
                codigo,
                resolvido,
                valores,
            });
        }
        let com_indice = || (0u16..).zip(&registros);
        let mut nomes: HashMap<_, _> = com_indice()
            .map(|(i, r)| (r.nome.to_ascii_lowercase().replace('_', "-"), i))
            .collect();
        nomes.extend(t.lista::<_, Vec<_>>(|t| (texto_curto(t).to_owned(), t.u16())));
        let mut codigos: HashMap<_, _> = com_indice()
            .filter(|(_, r)| r.codigo != SEM_CODIGO)
            .map(|(i, r)| (r.codigo, i))
            .collect();
        let regioes = t.lista(|t| (texto_curto(t), quatro(t)));
        let sem_regiao = quatro(t);
        let linguas = t.lista(|t| (texto_curto(t), t.u8()));
        let escritas = t.lista(|t| (texto_curto(t), t.u8()));
        let listados_por_codigo = t.lista(|t| t.u32());
        codigos.extend(t.lista::<_, Vec<_>>(|t| (t.u32(), t.u16())));
        Idiomas {
            tipos,
            textos,
            registros,
            nomes,
            codigos,
            regioes,
            sem_regiao,
            linguas,
            escritas,
            listados_por_codigo,
        }
    })
}

/// Língua, escrita, lugar e o resto de um nome bem escrito.
fn partes(nome: &str) -> (&str, &str, &str, Vec<&str>) {
    let mut partes = nome.split('-').peekable();
    let lingua = partes.next().unwrap_or_default();
    let letras = |p: &str| p.bytes().all(|b| b.is_ascii_alphabetic());
    let escrita = partes.next_if(|p| p.len() == 4 && letras(p));
    let lugar =
        partes.next_if(|p| p.len() == 2 && letras(p) || p.len() == 3 && p.parse::<u16>().is_ok());
    let resto = partes.collect();
    (
        lingua,
        escrita.unwrap_or_default(),
        lugar.unwrap_or_default(),
        resto,
    )
}

/// Língua, escrita, lugar e o que vier depois, com sublinhado no lugar de hífen só depois do lugar.
fn nome_certo(nome: &str) -> bool {
    let baixo = nome.to_ascii_lowercase();
    let inteiro = baixo.replace('_', "-");
    let (lingua, escrita, lugar, resto) = partes(&inteiro);
    let pedaco =
        |p: &&str| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric());
    if !resto.iter().all(pedaco) {
        return false;
    }
    if particular(lingua) {
        return inteiro.len() > lingua.len();
    }
    let letras = |p: &str| p.bytes().all(|b| b.is_ascii_alphabetic());
    // O que separa a língua e a escrita do que vem depois só pode ser hífen.
    let comeco = [lingua, escrita].into_iter().filter(|p| !p.is_empty());
    let comeco = comeco.map(|p| p.len() + 1).sum::<usize>();
    let comeco = &baixo[..comeco.min(baixo.len())];
    matches!(lingua.len(), 2 | 3)
        && letras(lingua)
        && !comeco.contains('_')
        // Sem lugar, só pode vir um pedaço de uma letra, que abre o que é particular.
        && (!lugar.is_empty()
            || resto.is_empty()
            || resto.len() > 1 && resto[0].len() == 1 && letras(resto[0]))
}

/// Um nome que começa por uma letra só, como `x-`, não diz língua nem lugar.
fn particular(lingua: &str) -> bool {
    lingua.len() == 1 && lingua.as_bytes()[0].is_ascii_alphabetic()
}

/// O nome até o primeiro pedaço de uma letra ou, sem ele, sem o último pedaço.
fn de_cima(nome: &str) -> String {
    let partes: Vec<_> = nome.split('-').collect();
    let fim = partes.iter().position(|p| p.len() == 1);
    partes[..fim.unwrap_or(partes.len() - 1)].join("-")
}

impl Idiomas {
    /// O idioma da tabela com exatamente este nome, ou com um apelido dele.
    fn conhecido(&self, nome: &str) -> Option<u16> {
        let nome = nome.to_ascii_lowercase().replace('_', "-");
        self.nomes.get(&nome).copied()
    }

    fn registro(&self, i: u16) -> &Registro {
        &self.registros[usize::from(i)]
    }

    /// Quem empresta os dados a um nome: a língua com a escrita e o lugar, só com o lugar, só com a
    /// escrita ou sozinha. Vale para qualquer texto, mesmo mal escrito.
    fn mais_perto(&self, nome: &str) -> u16 {
        let nome = nome.to_ascii_lowercase().replace('_', "-");
        let inteiro = self.conhecido(&nome);
        let (l, e, r, _) = partes(&nome);
        let tentar = [
            (!e.is_empty() && !r.is_empty()).then(|| format!("{l}-{e}-{r}")),
            (!r.is_empty()).then(|| format!("{l}-{r}")),
            (!e.is_empty()).then(|| format!("{l}-{e}")),
            Some(l.to_owned()),
        ];
        let mut tentar = tentar.into_iter().flatten();
        let achado = inteiro.or_else(|| tentar.find_map(|n| self.conhecido(&n)));
        achado.unwrap_or(0)
    }

    fn resolver_indice(&self, nome: &str) -> u16 {
        self.registro(self.mais_perto(nome)).resolvido
    }

    pub fn resolver(&self, nome: &str) -> &'static str {
        self.registro(self.resolver_indice(nome)).nome
    }

    /// O idioma de um nome, se ele for bem escrito. Como no Windows, um nome que a tabela não tem
    /// fica guardado: depois disso, ele vale com hífen ou sublinhado e volta como foi escrito primeiro.
    pub fn procurar(&self, nome: &str) -> Option<Idioma> {
        static VISTOS: Mutex<BTreeMap<String, Idioma>> = Mutex::new(BTreeMap::new());
        if self.conhecido(nome).is_some() {
            return Some(self.do_nome(nome));
        }
        let mut vistos = VISTOS.lock().unwrap_or_else(|e| e.into_inner());
        let chave = nome.to_ascii_lowercase().replace('_', "-");
        if let Some(visto) = vistos.get(&chave) {
            return Some(visto.clone());
        }
        let novo = nome_certo(nome).then(|| self.do_nome(nome))?;
        vistos.insert(chave, novo.clone());
        Some(novo)
    }

    /// O idioma de um nome que se sabe que é bem escrito.
    pub fn do_nome(&self, nome: &str) -> Idioma {
        if let Some(base) = self.conhecido(nome) {
            return Idioma {
                base,
                inventado: None,
            };
        }
        let baixo = nome.to_ascii_lowercase().replace('_', "-");
        let base = self.resolver_indice(&baixo);
        let (l, e, r, resto) = partes(&baixo);
        let inventado = if particular(l) {
            Inventado {
                nome: nome.replace('_', "-"),
                lingua: "und".to_owned(),
                escrita: String::new(),
                lugar: String::new(),
                outro_lugar: false,
            }
        } else {
            let mut escrita = e.to_owned();
            if let Some(primeira) = escrita.get_mut(..1) {
                primeira.make_ascii_uppercase();
            }
            let lugar = r.to_ascii_uppercase();
            let pedacos = [l, &escrita, &lugar];
            let pedacos = pedacos.into_iter().chain(resto).filter(|p| !p.is_empty());
            Inventado {
                nome: pedacos.collect::<Vec<_>>().join("-"),
                lingua: l.to_owned(),
                outro_lugar: base != 0 && self.lugar_de(base) != lugar,
                escrita,
                lugar,
            }
        };
        Idioma {
            base,
            inventado: Some(inventado),
        }
    }

    fn lugar_de(&self, i: u16) -> &'static str {
        let nome = self.registro(i).nome;
        partes(nome.split('_').next().unwrap_or_default()).2
    }

    /// Com `neutro`, um código só de língua fica nela; sem, vai para o lugar mais comum.
    pub fn do_codigo(&self, codigo: u32, neutro: bool) -> Option<Idioma> {
        let mut base = *self.codigos.get(&codigo)?;
        let r = self.registro(base);
        if !neutro && !r.nome.contains('_') {
            base = r.resolvido;
        }
        Some(Idioma {
            base,
            inventado: None,
        })
    }

    /// Se o código vale por si: os menores são só de língua, menos o de quem não tem idioma.
    pub fn codigo_valido(&self, codigo: u32) -> bool {
        self.codigos.contains_key(&codigo) && (codigo >= 0x400 || codigo == 0x7f)
    }

    /// Nome e jeito de todos os que aparecem na lista, em ordem alfabética.
    pub fn listados(&self) -> Vec<(&'static str, u32)> {
        let listados = self.registros.iter().filter(|r| r.lista != 0);
        let mut listados: Vec<_> = listados.map(|r| (r.nome, u32::from(r.lista))).collect();
        listados.sort_by_cached_key(|(n, _)| n.to_ascii_lowercase());
        listados
    }

    #[cfg(test)]
    pub fn nomes(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.registros.iter().map(|r| r.nome)
    }

    /// Se existe um dado deste tipo.
    pub fn tem_tipo(&self, tipo: u32) -> bool {
        self.coluna(tipo).is_some()
    }

    fn coluna(&self, tipo: u32) -> Option<usize> {
        self.tipos.binary_search(&u16::try_from(tipo).ok()?).ok()
    }

    fn texto(&self, i: u16) -> Vec<u16> {
        let (pares, _) = self.textos[usize::from(i)].as_chunks();
        pares.iter().map(|p| u16::from_le_bytes(*p)).collect()
    }

    fn valor(&self, base: u16, tipo: u32, genitivo: bool, tela: Tela) -> Option<Vec<u16>> {
        let coluna = self.coluna(tipo)?;
        let da_tela = DA_TELA.iter().position(|t| *t == tipo);
        let coluna = match da_tela {
            Some(i) if tela == Tela::Portugues => self.tipos.len() + MESES.len() + i,
            _ if genitivo && MESES.contains(&tipo) => {
                self.tipos.len() + (tipo - MESES.start) as usize
            }
            _ => coluna,
        };
        Some(self.texto(self.registro(base).valores[coluna]))
    }
}

impl Idioma {
    pub fn nome(&self) -> &str {
        match &self.inventado {
            Some(i) => &i.nome,
            None => idiomas().registro(self.base).nome,
        }
    }

    /// Nome do idioma da tabela que empresta os dados: ele mesmo, se a tabela o conhece.
    pub fn nome_da_base(&self) -> &'static str {
        idiomas().registro(self.base).nome
    }

    /// Se o nome é bem escrito, mas a tabela não o conhece.
    pub fn inventado(&self) -> bool {
        self.inventado.is_some()
    }

    /// O mesmo, com o lugar mais comum se for só uma língua.
    pub fn com_lugar(&self) -> Self {
        let r = idiomas().registro(self.base);
        if self.inventado.is_some() || r.nome.contains('_') {
            return self.clone();
        }
        Self {
            base: r.resolvido,
            inventado: None,
        }
    }

    /// Sem `neutro`, uma língua sem lugar dá o código do lugar mais comum.
    pub fn codigo(&self, neutro: bool) -> u32 {
        if self.inventado.is_some() {
            return SEM_CODIGO;
        }
        let r = idiomas().registro(self.base);
        if neutro || r.nome.contains('_') {
            r.codigo
        } else {
            idiomas().registro(r.resolvido).codigo
        }
    }

    /// O dado como texto, sem o zero do fim. Nada, se o tipo não existe.
    pub fn dado(&self, tipo: u32, genitivo: bool, tela: Tela) -> Option<Vec<u16>> {
        let todos = idiomas();
        let comum = |base| todos.valor(base, tipo, genitivo, tela);
        let Some(i) = &self.inventado else {
            return comum(self.base);
        };
        if let Some(texto) = i.dado(tipo, tela) {
            return todos.tem_tipo(tipo).then(|| texto.encode_utf16().collect());
        }
        let da_regiao = |k: usize| {
            let regiao = todos.regioes.get(i.lugar.as_str());
            let sem = regiao.is_none() && !i.lugar.is_empty();
            match (regiao, sem) {
                (Some(r), _) => Some(todos.texto(r[k])),
                (_, true) => Some(todos.texto(todos.sem_regiao[k])),
                _ => comum(0),
            }
        };
        let sem_base = self.base == 0;
        match tipo {
            // A sigla da língua é a do nome que casou, antes de ir para um lugar.
            3 => comum(todos.mais_perto(&i.nome)),
            0x5b if i.lugar == "IV" && !sem_base => Some(todos.texto(todos.sem_regiao[3])),
            5 | 0x14 | 0x15 | 0x5b if i.outro_lugar || sem_base => {
                da_regiao([5, 0x14, 0x15, 0x5b].iter().position(|t| *t == tipo)?)
            }
            0xa | 0xd | 0x19 | 0x1a | 0x1007 | 0x1008 | 0x100a if i.outro_lugar => comum(0),
            _ => comum(self.base),
        }
    }

    /// O símbolo que os valores usam. Medido: num lugar que não é o do idioma, é o sinal geral, e não o do lugar.
    pub fn simbolo_da_moeda(&self) -> Option<Vec<u16>> {
        const SIMBOLO: u32 = 0x14;
        let de_fora = |i: &Inventado| i.outro_lugar || self.base == 0;
        if self.inventado.as_ref().is_some_and(de_fora) {
            return idiomas().valor(0, SIMBOLO, false, Tela::Ingles);
        }
        self.dado(SIMBOLO, false, Tela::Ingles)
    }

    /// O dado como número. Nada, se ele só existe como texto.
    pub fn numero(&self, tipo: u32) -> Option<u32> {
        if !NUMEROS.contains(&tipo) {
            return None;
        }
        let texto = String::from_utf16_lossy(&self.dado(tipo, false, Tela::Ingles)?);
        let base = if matches!(tipo, 1 | 9) { 16 } else { 10 };
        u32::from_str_radix(&texto, base).ok()
    }
}

impl Inventado {
    /// O que não vem de nenhum idioma conhecido.
    fn dado(&self, tipo: u32, tela: Tela) -> Option<String> {
        let desconhecido = |pt: &str, en: &str, nome: &str| match tela {
            Tela::Portugues => format!("{pt} ({nome}"),
            Tela::Ingles => format!("{en} ({nome}"),
        };
        let fechado = |n: &str| format!("{n})");
        // Sem lugar, o parêntese fica aberto.
        let lugar = || {
            if self.lugar.is_empty() {
                String::new()
            } else {
                fechado(&self.lugar)
            }
        };
        let de_cima_oficial = || {
            if self.lingua == "und" {
                return String::new();
            }
            let nome = de_cima(&self.nome);
            match idiomas().conhecido(&nome) {
                Some(i) => idiomas().registro(i).nome.to_owned(),
                None => nome,
            }
        };
        let lingua = || {
            if self.lugar.is_empty() {
                self.nome.clone()
            } else {
                de_cima_oficial()
            }
        };
        let sem_base = !self.outro_lugar && idiomas().resolver_indice(&self.nome) == 0;
        let texto = match tipo {
            1 => "1000".to_owned(),
            2 | 0x73 => desconhecido(
                "Localidade Desconhecida",
                "Unknown Locale",
                &fechado(&self.nome),
            ),
            0x72 => format!("Unknown Locale ({})", self.nome),
            4 | 0x6f => desconhecido(
                "Idioma Desconhecido",
                "Unknown Language",
                &fechado(&lingua()),
            ),
            0x1001 => format!("Unknown Language ({})", lingua()),
            6 | 8 => desconhecido("Região Desconhecida", "Unknown Region", &lugar()),
            0x1002 => format!("Unknown Region ({}", lugar()),
            0x5c | 0x7b => self.nome.clone(),
            0x6d => {
                // Como foi escrito, sem trocar um apelido pelo nome principal.
                if self.lingua == "und" {
                    String::new()
                } else {
                    de_cima(&self.nome)
                }
            }
            0x7d => "1".to_owned(),
            0x71 => u8::from(self.lugar.is_empty()).to_string(),
            0x5a if self.lugar.is_empty() => "ZZ".to_owned(),
            0x5a => self.lugar.clone(),
            0x6c if !self.escrita.is_empty() => format!("{};", self.escrita),
            0x70 => {
                let todos = idiomas();
                let achado = if self.escrita.is_empty() {
                    todos.linguas.get(self.lingua.as_str())
                } else {
                    todos.escritas.get(self.escrita.as_str())
                };
                achado.copied().unwrap_or(0).to_string()
            }
            0x1013 if tela == Tela::Portugues => "Padrão".to_owned(),
            0x1013 => "Default".to_owned(),
            7 | 0x68 if sem_base && self.lugar == "IV" => String::new(),
            3 | 7 | 0x68 if sem_base => "ZZZ".to_owned(),
            7 | 0x68 if self.outro_lugar => "ZZZ".to_owned(),
            0x59 | 0x67 if sem_base => self.lingua.clone(),
            _ => return None,
        };
        Some(texto)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn dado(nome: &str, tipo: u32) -> String {
        let dado = idiomas().do_nome(nome).dado(tipo, false, Tela::Ingles);
        String::from_utf16(&dado.unwrap()).unwrap()
    }

    #[test]
    fn conhecidos() {
        assert_eq!(dado("PT_br", 0x5c), "pt-BR");
        assert_eq!(dado("pt-BR", 0x1f), "dd/MM/yyyy");
        assert_eq!(dado("prs", 0x5c), "fa");
        assert_eq!(idiomas().do_nome("pt").codigo(false), 0x416);
        assert_eq!(idiomas().do_nome("pt").codigo(true), 0x16);
        assert_eq!(idiomas().resolver("sr-RS"), "sr-Latn-RS");
    }

    #[test]
    fn inventados() {
        assert_eq!(dado("en-BR", 0x15), "BRL");
        assert_eq!(dado("en-BR", 0x2a), "Monday");
        assert_eq!(dado("ig-Latn-DM", 0x1001), "Unknown Language (ig)");
        assert_eq!(dado("xx", 0x1002), "Unknown Region (");
        assert_eq!(idiomas().do_nome("en-BR").codigo(true), SEM_CODIGO);
    }

    #[test]
    fn todo_numero_se_le() {
        let todos = idiomas();
        for (nome, _) in todos.listados() {
            for tipo in NUMEROS {
                assert!(
                    todos.do_nome(nome).numero(tipo).is_some(),
                    "{nome} {tipo:x}"
                );
            }
        }
    }
}
