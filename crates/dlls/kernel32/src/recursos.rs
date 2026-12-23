//! Recursos guardados nos módulos: procura, leitura e listagem. Requisitos em `specs/A03/SPEC.md`.

use crate::caminhos::chave;
use crate::*;

const ERRO_MODULO_SEM_RECURSOS: u32 = 1812;
const ERRO_TIPO_NAO_ACHADO: u32 = 1813;
const ERRO_NOME_NAO_ACHADO: u32 = 1814;
const ERRO_IDIOMA_NAO_ACHADO: u32 = 1815;
const ERRO_SEM_ARQUIVO_DE_IDIOMA: u32 = 15100;
const ERRO_PARADO_PELO_PROGRAMA: u32 = 15106;

/// Bytes de um módulo, lidos com conferência: o arquivo pode estar estragado.
#[derive(Clone, Copy)]
pub struct Bytes {
    pub base: usize,
    pub tamanho: usize,
    /// Está como no arquivo, e não como uma imagem carregada.
    pub plano: bool,
}

impl Bytes {
    fn ler<T: Copy>(&self, posicao: usize) -> Option<T> {
        let fim = posicao.checked_add(size_of::<T>())?;
        // SAFETY: cabe no módulo, que só sai da memória se o programa o soltar durante a chamada.
        (fim <= self.tamanho)
            .then(|| unsafe { ((self.base + posicao) as *const T).read_unaligned() })
    }

    /// Onde o endereço relativo fica dentro do módulo.
    fn posicao(&self, relativo: u32) -> Option<usize> {
        if !self.plano {
            return Some(relativo as usize);
        }
        let pe = self.ler::<u32>(0x3c)? as usize;
        let secoes = usize::from(self.ler::<u16>(pe + 6)?);
        let opcional = usize::from(self.ler::<u16>(pe + 20)?);
        (0..secoes).find_map(|i| {
            let s = pe + 24 + opcional + i * 40;
            let (inicio, tamanho) = (self.ler::<u32>(s + 12)?, self.ler::<u32>(s + 16)?);
            let dentro = relativo.checked_sub(inicio).filter(|d| *d < tamanho)?;
            Some(self.ler::<u32>(s + 20)? as usize + dentro as usize)
        })
    }

    /// Onde começa a árvore de recursos.
    fn arvore(&self) -> Option<usize> {
        let opcional = self.ler::<u32>(0x3c)? as usize + 24;
        let diretorios = match self.ler::<u16>(opcional)? {
            0x20b => 112,
            _ => 96,
        };
        if self.ler::<u32>(opcional + diretorios - 4)? < 3 {
            return None;
        }
        match self.ler::<u32>(opcional + diretorios + 16)? {
            0 => None,
            r => self.posicao(r),
        }
    }
}

/// Tipo ou nome de recurso.
#[derive(Clone, PartialEq, Debug)]
enum Id {
    Numero(u16),
    Texto(Vec<u16>),
}

impl Id {
    /// Texto que começa com `#` é um número. Os outros são procurados em maiúsculas.
    fn de_texto(texto: &str) -> Result<Self, u32> {
        let Some(numero) = texto.strip_prefix('#') else {
            return Ok(Self::Texto(chave(texto)));
        };
        if numero.is_empty() {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        let numero = numero.trim_start();
        let digitos = numero.strip_prefix(['+', '-']).unwrap_or(numero);
        let digitos = digitos.bytes().take_while(u8::is_ascii_digit);
        let mut valor = digitos.fold(0u32, |v, d| {
            v.wrapping_mul(10).wrapping_add(u32::from(d - b'0'))
        });
        if numero.starts_with('-') {
            valor = valor.wrapping_neg();
        }
        let valor = u16::try_from(valor);
        valor.map(Self::Numero).map_err(|_| ERRO_PARAMETRO_INVALIDO)
    }

    /// # Safety
    /// `de` precisa ser um número de 16 bits ou texto terminado em zero.
    unsafe fn largo(de: *const u16) -> Result<Self, u32> {
        if de as usize <= 0xffff {
            return Ok(Self::Numero(de as u16));
        }
        // SAFETY: garantido por quem chama.
        Self::de_texto(&unsafe { caminhos::ler_nome(de) }.unwrap_or_default())
    }

    /// # Safety
    /// `de` precisa ser um número de 16 bits ou texto terminado em zero.
    unsafe fn curto(de: *const u8) -> Result<Self, u32> {
        if de as usize <= 0xffff {
            return Ok(Self::Numero(de as u16));
        }
        // SAFETY: garantido por quem chama.
        Self::de_texto(&unsafe { objetos::ler_nome_curto(de) }.unwrap_or_default())
    }
}

/// Um nível da árvore de recursos: o que cada galho é e para onde ele leva.
struct Nivel {
    bytes: Bytes,
    raiz: usize,
    itens: Vec<(Id, u32)>,
}

const E_GALHO: u32 = 1 << 31;

impl Nivel {
    fn ler(bytes: Bytes, raiz: usize, onde: u32) -> Option<Self> {
        let inicio = raiz + onde as usize;
        let com_nome = usize::from(bytes.ler::<u16>(inicio + 12)?);
        let quantos = com_nome + usize::from(bytes.ler::<u16>(inicio + 14)?);
        let mut itens = Vec::with_capacity(quantos.min(bytes.tamanho / 8));
        for i in 0..quantos {
            let [id, destino] = bytes.ler::<[u32; 2]>(inicio + 16 + i * 8)?;
            let id = if id & E_GALHO != 0 {
                let t = raiz + (id & !E_GALHO) as usize;
                let n = usize::from(bytes.ler::<u16>(t)?);
                let letras = (0..n).map(|j| bytes.ler::<u16>(t + 2 + j * 2));
                Id::Texto(letras.collect::<Option<_>>()?)
            } else {
                Id::Numero(id as u16)
            };
            itens.push((id, destino));
        }
        Some(Self { bytes, raiz, itens })
    }

    fn descer(&self, id: &Id) -> Option<Self> {
        let (_, destino) = self.itens.iter().find(|(i, _)| i == id)?;
        let galho = (destino & E_GALHO != 0).then_some(destino & !E_GALHO)?;
        Self::ler(self.bytes, self.raiz, galho)
    }
}

fn tipos(modulo: usize) -> Result<Nivel, u32> {
    let bytes = modulos::bytes(modulo).ok_or(ERRO_MODULO_SEM_RECURSOS)?;
    let raiz = bytes.arvore().ok_or(ERRO_MODULO_SEM_RECURSOS)?;
    Nivel::ler(bytes, raiz, 0).ok_or(ERRO_MODULO_SEM_RECURSOS)
}

fn nomes(modulo: usize, tipo: &Id) -> Result<Nivel, u32> {
    tipos(modulo)?.descer(tipo).ok_or(ERRO_TIPO_NAO_ACHADO)
}

fn idiomas(modulo: usize, tipo: &Id, nome: &Id) -> Result<Nivel, u32> {
    let nomes = nomes(modulo, tipo)?;
    nomes.descer(nome).ok_or(ERRO_NOME_NAO_ACHADO)
}

const INGLES: u16 = 0x409;

/// Idioma do usuário, tirado das variáveis do hospedeiro. A lista completa é da A06.
fn do_usuario() -> u16 {
    /// Números publicados pela Microsoft em [MS-LCID].
    const IDIOMAS: [(&str, u16); 24] = [
        ("pt_BR", 0x416),
        ("pt_PT", 0x816),
        ("en_GB", 0x809),
        ("en", INGLES),
        ("es_MX", 0x80a),
        ("es", 0xc0a),
        ("fr_CA", 0xc0c),
        ("fr", 0x40c),
        ("de", 0x407),
        ("it", 0x410),
        ("nl", 0x413),
        ("pl", 0x415),
        ("ru", 0x419),
        ("uk", 0x422),
        ("tr", 0x41f),
        ("sv", 0x41d),
        ("da", 0x406),
        ("nb", 0x414),
        ("fi", 0x40b),
        ("cs", 0x405),
        ("ja", 0x411),
        ("ko", 0x412),
        ("zh_TW", 0x404),
        ("zh", 0x804),
    ];
    static USUARIO: std::sync::OnceLock<u16> = std::sync::OnceLock::new();
    *USUARIO.get_or_init(|| {
        let valor = |n| std::env::var(n).ok().filter(|v| !v.is_empty());
        let nome = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(valor);
        let nome = nome.unwrap_or_default();
        let achado = IDIOMAS.iter().find(|(n, _)| nome.starts_with(n));
        achado.map_or(INGLES, |(_, i)| *i)
    })
}

/// Medido: um idioma pedido só cede para o neutro da mesma língua e para o sem idioma. Os três
/// valores que querem dizer "o do usuário" passam pelo dele, pelo inglês e pelo primeiro que houver.
fn escolher(tem: &[u16], pedido: u16, usuario: u16) -> Option<usize> {
    let so_a_lingua = |i: u16| i & 0x3ff;
    let preferidos: &[u16] = if matches!(pedido, 0 | 0x400 | 0x800) {
        &[
            pedido,
            usuario,
            so_a_lingua(usuario),
            INGLES,
            so_a_lingua(INGLES),
        ]
    } else {
        &[pedido, so_a_lingua(pedido), 0]
    };
    let achar = |i: &u16| tem.iter().position(|t| t == i);
    let achado = preferidos.iter().find_map(achar);
    achado.or((preferidos.len() == 5 && !tem.is_empty()).then_some(0))
}

fn procurar(modulo: usize, tipo: Id, nome: Id, idioma: u16) -> Result<usize, u32> {
    let nivel = idiomas(modulo, &tipo, &nome)?;
    let numero = |(id, _): &(Id, u32)| match id {
        Id::Numero(n) => *n,
        Id::Texto(_) => u16::MAX,
    };
    let tem: Vec<u16> = nivel.itens.iter().map(numero).collect();
    let i = escolher(&tem, idioma, do_usuario()).ok_or(ERRO_IDIOMA_NAO_ACHADO)?;
    let onde = nivel.raiz + nivel.itens[i].1 as usize;
    // Quem recebe vai ler estes 16 bytes sem conferir.
    let cabe = nivel.bytes.ler::<[u32; 4]>(onde);
    cabe.ok_or(ERRO_IDIOMA_NAO_ACHADO)?;
    Ok(nivel.bytes.base + onde)
}

fn achado(r: Result<usize, u32>) -> usize {
    r.unwrap_or_else(|e| falhar(e, 0))
}

/// # Safety
/// `tipo` e `nome` precisam ser números de 16 bits ou textos terminados em zero.
pub unsafe extern "win64" fn find_resource_ex_w(
    modulo: usize,
    tipo: *const u16,
    nome: *const u16,
    idioma: u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    let ids = unsafe { Id::largo(tipo).and_then(|t| Ok((t, Id::largo(nome)?))) };
    achado(ids.and_then(|(t, n)| procurar(modulo, t, n, idioma)))
}

/// # Safety
/// `tipo` e `nome` precisam ser números de 16 bits ou textos terminados em zero.
pub unsafe extern "win64" fn find_resource_ex_a(
    modulo: usize,
    tipo: *const u8,
    nome: *const u8,
    idioma: u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    let ids = unsafe { Id::curto(tipo).and_then(|t| Ok((t, Id::curto(nome)?))) };
    achado(ids.and_then(|(t, n)| procurar(modulo, t, n, idioma)))
}

/// # Safety
/// `nome` e `tipo` precisam ser números de 16 bits ou textos terminados em zero.
pub unsafe extern "win64" fn find_resource_w(
    m: usize,
    nome: *const u16,
    tipo: *const u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { find_resource_ex_w(m, tipo, nome, 0) }
}

/// # Safety
/// `nome` e `tipo` precisam ser números de 16 bits ou textos terminados em zero.
pub unsafe extern "win64" fn find_resource_a(m: usize, nome: *const u8, tipo: *const u8) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { find_resource_ex_a(m, tipo, nome, 0) }
}

/// Onde o conteúdo começa. Não copia nada: ele já está na memória com o módulo.
///
/// # Safety
/// `recurso` precisa ser nulo ou ter vindo de `FindResource`.
pub unsafe extern "win64" fn load_resource(modulo: usize, recurso: *const u32) -> usize {
    if recurso.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    let relativo = unsafe { recurso.read_unaligned() };
    let bytes = modulos::bytes(modulo);
    let onde = bytes.and_then(|b| Some(b.base + b.posicao(relativo)?));
    achado(onde.ok_or(ERRO_MODULO_SEM_RECURSOS))
}

/// # Safety
/// `recurso` precisa ser nulo ou ter vindo de `FindResource`.
pub unsafe extern "win64" fn sizeof_resource(_: usize, recurso: *const u32) -> u32 {
    if recurso.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    unsafe { recurso.add(1).read_unaligned() }
}

pub extern "win64" fn lock_resource(conteudo: usize) -> usize {
    conteudo
}

/// Não há o que soltar.
pub extern "win64" fn free_resource(_: usize) -> i32 {
    FALSO
}

/// Função do programa que recebe cada item. Os argumentos que sobram são ignorados por ela.
type Aviso = unsafe extern "win64" fn(usize, usize, usize, usize, usize) -> i32;

/// O que as listagens podem buscar fora do módulo. Aqui não há arquivos só de idioma.
fn conferir_opcoes(opcoes: u32, modulo: usize, de_idiomas: bool) -> Result<(), u32> {
    let existe = modulos::bytes(modulo).is_some();
    let fora = match opcoes {
        0 | 1 | 3 | 0x10 => None,
        2 | 0xa => Some(ERRO_SEM_ARQUIVO_DE_IDIOMA),
        8 | 9 | 0xb | 0x18 if existe => None,
        4 | 0xc if de_idiomas => Some(ERRO_SEM_ARQUIVO_DE_IDIOMA),
        5 | 8 | 9 | 0xb | 0xd if de_idiomas => None,
        _ => Some(ERRO_PARAMETRO_INVALIDO),
    };
    // Medido: só a listagem de idiomas reclama do módulo em si.
    if de_idiomas && !existe && opcoes <= 0xd && fora != Some(ERRO_PARAMETRO_INVALIDO) {
        return Err(ERRO_NAO_E_PROGRAMA);
    }
    fora.map_or(Ok(()), Err)
}

/// Um tipo ou nome como o programa o recebe: o número, ou o endereço de um texto.
struct Mostrado {
    numero: usize,
    largo: Vec<u16>,
    curto: Vec<u8>,
}

impl Mostrado {
    fn novo(id: &Id, e_largo: bool) -> Self {
        let (mut numero, mut largo, mut curto) = (0, Vec::new(), Vec::new());
        match id {
            Id::Numero(n) => numero = usize::from(*n),
            Id::Texto(t) if e_largo => largo = t.iter().copied().chain([0]).collect(),
            Id::Texto(t) => curto = [String::from_utf16_lossy(t).as_bytes(), &[0]].concat(),
        }
        Self {
            numero,
            largo,
            curto,
        }
    }

    fn valor(&self) -> usize {
        match (self.largo.is_empty(), self.curto.is_empty()) {
            (false, _) => self.largo.as_ptr() as usize,
            (_, false) => self.curto.as_ptr() as usize,
            _ => self.numero,
        }
    }
}

/// Avisa cada item. `antes` são os argumentos que vêm antes do item.
fn avisar(
    aviso: Option<Aviso>,
    modulo: usize,
    antes: &[usize],
    itens: impl Iterator<Item = Mostrado>,
    extra: usize,
) -> Result<(), u32> {
    let aviso = aviso.ok_or(ERRO_ACESSO_A_MEMORIA)?;
    for item in itens {
        let mut a = [0; 5];
        let todos = [modulo].into_iter().chain(antes.iter().copied());
        let todos = todos.chain([item.valor(), extra]);
        a.iter_mut().zip(todos).for_each(|(a, v)| *a = v);
        // SAFETY: a função é do programa, que garante a forma dela.
        if unsafe { aviso(a[0], a[1], a[2], a[3], a[4]) } == 0 {
            return Err(ERRO_PARADO_PELO_PROGRAMA);
        }
    }
    Ok(())
}

fn listar_tipos(m: usize, a: Option<Aviso>, x: usize, o: u32, largo: bool) -> i32 {
    let r = conferir_opcoes(o, m, false).and_then(|()| tipos(m));
    verdade(r.and_then(|n| {
        let itens = n.itens.iter().map(|(i, _)| Mostrado::novo(i, largo));
        avisar(a, m, &[], itens, x)
    }))
}

fn listar_nomes(
    m: usize,
    tipo: (Id, usize),
    a: Option<Aviso>,
    x: usize,
    o: u32,
    largo: bool,
) -> i32 {
    let r = conferir_opcoes(o, m, false).and_then(|()| nomes(m, &tipo.0));
    verdade(r.and_then(|n| {
        let itens = n.itens.iter().map(|(i, _)| Mostrado::novo(i, largo));
        avisar(a, m, &[tipo.1], itens, x)
    }))
}

fn listar_idiomas(m: usize, ids: [(Id, usize); 2], a: Option<Aviso>, x: usize, o: u32) -> i32 {
    let r = conferir_opcoes(o, m, true).and_then(|()| idiomas(m, &ids[0].0, &ids[1].0));
    let r = r.and_then(|n| {
        let itens = n.itens.iter().map(|(i, _)| Mostrado::novo(i, true));
        avisar(a, m, &[ids[0].1, ids[1].1], itens, x)
    });
    match r {
        Ok(()) => falhar(0, VERDADEIRO),
        Err(e) => falhar(e, FALSO),
    }
}

/// # Safety
/// `aviso` precisa ser nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_resource_types_w(m: usize, a: Option<Aviso>, x: usize) -> i32 {
    listar_tipos(m, a, x, 0, true)
}

/// # Safety
/// `aviso` precisa ser nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_resource_types_a(m: usize, a: Option<Aviso>, x: usize) -> i32 {
    listar_tipos(m, a, x, 0, false)
}

/// # Safety
/// `aviso` precisa ser nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_resource_types_ex_w(
    m: usize,
    aviso: Option<Aviso>,
    extra: usize,
    opcoes: u32,
    _: u16,
) -> i32 {
    listar_tipos(m, aviso, extra, opcoes, true)
}

/// # Safety
/// `aviso` precisa ser nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_resource_types_ex_a(
    m: usize,
    aviso: Option<Aviso>,
    extra: usize,
    opcoes: u32,
    _: u16,
) -> i32 {
    listar_tipos(m, aviso, extra, opcoes, false)
}

/// # Safety
/// `tipo` precisa ser um número de 16 bits ou texto terminado em zero, e `aviso`, nulo ou uma
/// função com a forma documentada.
pub unsafe extern "win64" fn enum_resource_names_ex_w(
    m: usize,
    tipo: *const u16,
    aviso: Option<Aviso>,
    extra: usize,
    opcoes: u32,
    _: u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    match unsafe { Id::largo(tipo) } {
        // Medido: o tipo volta para o programa do jeito que ele o passou.
        Ok(t) => listar_nomes(m, (t, tipo as usize), aviso, extra, opcoes, true),
        Err(e) => falhar(e, FALSO),
    }
}

/// # Safety
/// Como `enum_resource_names_ex_w`.
pub unsafe extern "win64" fn enum_resource_names_ex_a(
    m: usize,
    tipo: *const u8,
    aviso: Option<Aviso>,
    extra: usize,
    opcoes: u32,
    _: u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    match unsafe { Id::curto(tipo) } {
        Ok(t) => {
            // Medido: nesta forma o tipo volta já traduzido.
            let mostrado = Mostrado::novo(&t, false);
            listar_nomes(m, (t, mostrado.valor()), aviso, extra, opcoes, false)
        }
        Err(e) => falhar(e, FALSO),
    }
}

/// # Safety
/// Como `enum_resource_names_ex_w`.
pub unsafe extern "win64" fn enum_resource_names_w(
    m: usize,
    tipo: *const u16,
    aviso: Option<Aviso>,
    extra: usize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { enum_resource_names_ex_w(m, tipo, aviso, extra, 0, 0) }
}

/// # Safety
/// Como `enum_resource_names_ex_w`.
pub unsafe extern "win64" fn enum_resource_names_a(
    m: usize,
    tipo: *const u8,
    aviso: Option<Aviso>,
    extra: usize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { enum_resource_names_ex_a(m, tipo, aviso, extra, 0, 0) }
}

/// # Safety
/// `tipo` e `nome` precisam ser números de 16 bits ou textos terminados em zero, e `aviso`, nulo
/// ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_resource_languages_ex_w(
    m: usize,
    tipo: *const u16,
    nome: *const u16,
    aviso: Option<Aviso>,
    extra: usize,
    opcoes: u32,
    _: u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    match unsafe { Id::largo(tipo).and_then(|t| Ok((t, Id::largo(nome)?))) } {
        Ok((t, n)) => {
            let ids = [(t, tipo as usize), (n, nome as usize)];
            listar_idiomas(m, ids, aviso, extra, opcoes)
        }
        Err(e) => falhar(e, FALSO),
    }
}

/// # Safety
/// Como `enum_resource_languages_ex_w`.
pub unsafe extern "win64" fn enum_resource_languages_ex_a(
    m: usize,
    tipo: *const u8,
    nome: *const u8,
    aviso: Option<Aviso>,
    extra: usize,
    opcoes: u32,
    _: u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    match unsafe { Id::curto(tipo).and_then(|t| Ok((t, Id::curto(nome)?))) } {
        Ok((t, n)) => {
            let (mt, mn) = (Mostrado::novo(&t, false), Mostrado::novo(&n, false));
            listar_idiomas(m, [(t, mt.valor()), (n, mn.valor())], aviso, extra, opcoes)
        }
        Err(e) => falhar(e, FALSO),
    }
}

/// # Safety
/// Como `enum_resource_languages_ex_w`.
pub unsafe extern "win64" fn enum_resource_languages_w(
    m: usize,
    tipo: *const u16,
    nome: *const u16,
    aviso: Option<Aviso>,
    extra: usize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { enum_resource_languages_ex_w(m, tipo, nome, aviso, extra, 0, 0) }
}

/// # Safety
/// Como `enum_resource_languages_ex_w`.
pub unsafe extern "win64" fn enum_resource_languages_a(
    m: usize,
    tipo: *const u8,
    nome: *const u8,
    aviso: Option<Aviso>,
    extra: usize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { enum_resource_languages_ex_a(m, tipo, nome, aviso, extra, 0, 0) }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn numeros_em_texto() {
        let n = |t: &str| Id::de_texto(t);
        assert_eq!(n("#0002x"), Ok(Id::Numero(2)));
        assert_eq!(n("# +2"), Ok(Id::Numero(2)));
        assert_eq!(n("#4294967298"), Ok(Id::Numero(2)));
        assert_eq!(n("#nome"), Ok(Id::Numero(0)));
        for ruim in ["#", "#-1", "#65536"] {
            assert_eq!(n(ruim), Err(ERRO_PARAMETRO_INVALIDO), "{ruim}");
        }
        assert_eq!(n("ação"), Ok(Id::Texto("AÇÃO".encode_utf16().collect())));
    }

    #[test]
    fn escolhe_o_idioma() {
        let e = |tem: &[u16], pedido| escolher(tem, pedido, 0x416).map(|i| tem[i]);
        assert_eq!(e(&[0, 0x409, 0x416], 0), Some(0));
        assert_eq!(e(&[0, 0x409, 0x416], 0x400), Some(0x416));
        assert_eq!(e(&[0x407, 0x809], 0), Some(0x407));
        assert_eq!(e(&[9, 0x407], 0x409), Some(9));
        assert_eq!(e(&[0x407, 0x809], 0x409), None);
        assert_eq!(e(&[], 0), None);
    }

    /// Lixo em qualquer lugar nunca lê fora do módulo.
    #[test]
    fn aguenta_modulo_estragado() {
        let mut semente = 7u32;
        let mut sorte = || {
            semente = semente.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            semente >> 8
        };
        for _ in 0..3000 {
            let mut m: Vec<u8> = (0..512).map(|_| (sorte() % 5) as u8).collect();
            m[0x3c..0x40].copy_from_slice(&64u32.to_le_bytes());
            m[64 + 24 + 108] = 16;
            m[64 + 24 + 112 + 16] = sorte() as u8;
            let bytes = Bytes {
                base: m.as_ptr() as usize,
                tamanho: m.len(),
                plano: sorte() % 2 == 0,
            };
            if let Some(raiz) = bytes.arvore() {
                if let Some(n) = Nivel::ler(bytes, raiz, 0) {
                    n.itens.iter().for_each(|(i, _)| {
                        n.descer(i);
                    });
                }
            }
        }
    }
}
