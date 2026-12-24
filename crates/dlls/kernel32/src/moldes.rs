//! Datas, horas, durações, números, moedas e calendários no jeito de cada idioma. Requisitos em `specs/A06/SPEC.md`.

use crate::idiomas::{do_codigo, do_nome, entregar_em_bytes, pagina};
use crate::texto::{entregar, multi_byte_to_wide_char, tamanho};
use crate::*;
use basculante_formatos::nls::calendarios::*;
use basculante_formatos::nls::idiomas::{Idioma, GENITIVO};
use basculante_formatos::nls::moldes::{self, Moeda, Momento, Numero};

const COMO_NUMERO: u32 = 0x2000_0000;
/// Não muda nada aqui: só escolhe a página dos bytes, e isso é visto na hora de usar.
const PAGINA_DO_SISTEMA: u32 = 0x4000_0000;
/// O jeito de fábrica, sem o que a pessoa mudou. Aqui os dois são iguais.
const DE_FABRICA: u32 = 0x8000_0000;
const TODOS_OS_CALENDARIOS: u32 = 0xffff_ffff;

/// Letras de 16 bits ou bytes na página do idioma.
pub trait Letra: Copy + PartialEq + Default {
    const EM_BYTES: bool;
    /// # Safety
    /// `texto` terminado em zero.
    unsafe fn ler(texto: *const Self, pagina: u32) -> Vec<u16>;
    /// Entrega um texto que já traz o zero do fim.
    ///
    /// # Safety
    /// `para` com `cabe` letras.
    unsafe fn dar(texto: &[u16], pagina: u32, para: *mut Self, cabe: i32) -> i32;
}

impl Letra for u16 {
    const EM_BYTES: bool = false;
    unsafe fn ler(texto: *const u16, _: u32) -> Vec<u16> {
        // SAFETY: garantido por quem chama; o endereço pode não ser alinhado.
        unsafe { (0..tamanho(texto)).map(|i| texto.add(i).read_unaligned()) }.collect()
    }
    unsafe fn dar(texto: &[u16], _: u32, para: *mut u16, cabe: i32) -> i32 {
        // O que não cabe não é gravado nem em parte.
        if cabe != 0 && texto.len() > cabe as usize {
            return falhar(ERRO_BUFFER_PEQUENO, 0);
        }
        // SAFETY: garantido por quem chama.
        unsafe { entregar(texto, para, cabe) }
    }
}

impl Letra for u8 {
    const EM_BYTES: bool = true;
    unsafe fn ler(texto: *const u8, pagina: u32) -> Vec<u16> {
        // SAFETY: garantido por quem chama.
        let n = unsafe { tamanho(texto) } as i32;
        if n == 0 {
            return Vec::new();
        }
        let mut largo = vec![0; n as usize];
        // SAFETY: cada byte dá no máximo uma letra.
        let n = unsafe { multi_byte_to_wide_char(pagina, 0, texto, n, largo.as_mut_ptr(), n) };
        largo.truncate(n as usize);
        largo
    }
    unsafe fn dar(texto: &[u16], pagina: u32, para: *mut u8, cabe: i32) -> i32 {
        // SAFETY: garantido por quem chama.
        unsafe { entregar_em_bytes(pagina, texto, para, cabe) }
    }
}

/// Um idioma e a página em que ele lê e escreve bytes.
struct Pedido {
    idioma: Idioma,
    pagina: u32,
    opcoes: u32,
}

impl Pedido {
    fn novo(idioma: Option<Idioma>, opcoes: u32) -> Option<Self> {
        let idioma = idioma?;
        Some(Self {
            pagina: pagina(&idioma, opcoes),
            idioma,
            opcoes,
        })
    }

    /// Com um texto próprio, a opção de fábrica não faz sentido, e o Windows a recusa.
    fn so_tem(&self, opcoes: u32, texto_proprio: bool) -> bool {
        let fabrica = if texto_proprio { 0 } else { DE_FABRICA };
        self.opcoes & !(opcoes | PAGINA_DO_SISTEMA | fabrica) == 0
    }

    /// # Safety
    /// `texto` nulo ou terminado em zero.
    unsafe fn ler<T: Letra>(&self, texto: *const T) -> Option<Vec<u16>> {
        // SAFETY: não é nulo; o resto é garantido por quem chama.
        (!texto.is_null()).then(|| unsafe { T::ler(texto, self.pagina) })
    }
}

fn ha_lugar<T>(para: *const T, cabe: i32) -> bool {
    cabe == 0 || cabe > 0 && !para.is_null()
}

type Resposta = Result<Vec<u16>, u32>;

/// Confere o destino, faz o texto e o entrega com o zero do fim.
///
/// # Safety
/// `para` com `cabe` letras.
unsafe fn responder<T: Letra>(
    pedido: Option<Pedido>,
    para: *mut T,
    cabe: i32,
    fazer: impl FnOnce(&Pedido) -> Resposta,
) -> i32 {
    let Some(pedido) = pedido.filter(|_| ha_lugar(para, cabe)) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    match fazer(&pedido) {
        Ok(mut texto) => {
            texto.push(0);
            // SAFETY: garantido por quem chama.
            unsafe { T::dar(&texto, pedido.pagina, para, cabe) }
        }
        Err(SEM_AVISAR) => 0,
        Err(erro) => falhar(erro, 0),
    }
}

/// Falha que não mexe no erro do fio.
const SEM_AVISAR: u32 = 0;

/// Medido: quem só pergunta o tamanho de um resultado longo demais recebe zero, sem erro; em bytes, há erro sempre.
fn dentro_do_limite<T: Letra>(texto: Option<Vec<u16>>, cabe: i32) -> Resposta {
    let texto = texto.ok_or(ERRO_PARAMETRO_INVALIDO)?;
    if texto.len() <= moldes::MAIOR {
        Ok(texto)
    } else if cabe == 0 && !T::EM_BYTES {
        Err(SEM_AVISAR)
    } else {
        Err(ERRO_PARAMETRO_INVALIDO)
    }
}

/// O momento pedido ou, sem ele, agora.
///
/// # Safety
/// `quando` nulo ou com 16 bytes.
unsafe fn momento(quando: *const tempo::Data) -> Momento {
    let mut data = tempo::Data::default();
    // SAFETY: o destino é nosso; a origem é garantida por quem chama.
    unsafe {
        if quando.is_null() {
            tempo::get_local_time(&mut data);
        } else {
            data = quando.read_unaligned();
        }
    }
    let [ano, mes, _, dia, hora, minuto, segundo, milesimo] = data;
    Momento {
        ano,
        mes,
        dia,
        hora,
        minuto,
        segundo,
        milesimo,
    }
}

/// # Safety
/// `quando` nulo ou com 16 bytes; `molde` nulo ou terminado em zero; `para` com `cabe` letras.
unsafe fn datar<T: Letra>(
    pedido: Option<Pedido>,
    quando: *const tempo::Data,
    molde: *const T,
    para: *mut T,
    cabe: i32,
) -> i32 {
    use moldes::{
        CALENDARIO_ALTERNATIVO, DATA_ANO_E_MES, DATA_LONGA, DA_DIREITA, DA_ESQUERDA,
        DIRECAO_DO_TEXTO,
    };
    const CURTA: u32 = 1;
    const TIPOS: u32 = CURTA | DATA_LONGA | DATA_ANO_E_MES;
    const DIRECOES: u32 = DA_ESQUERDA | DA_DIREITA | DIRECAO_DO_TEXTO;
    let fazer = |p: &Pedido| {
        let proprio = !molde.is_null();
        let tipos = if proprio { 0 } else { TIPOS };
        let so_um = |quais: u32| (p.opcoes & quais).count_ones() <= 1;
        // Medido: em bytes, só o árabe e o hebraico têm as marcas de direção.
        let marcas = !T::EM_BYTES
            || p.opcoes & (DA_ESQUERDA | DA_DIREITA) == 0
            || matches!(p.pagina, 1255 | 1256);
        let certas = p.so_tem(tipos | CALENDARIO_ALTERNATIVO | DIRECOES, proprio);
        if !(certas && so_um(TIPOS) && so_um(DIRECOES) && marcas) {
            return Err(ERRO_OPCOES_INVALIDAS);
        }
        // SAFETY: garantido por quem chama.
        let (molde, quando) = unsafe { (p.ler(molde), momento(quando)) };
        dentro_do_limite::<T>(
            moldes::data(&p.idioma, molde.as_deref(), p.opcoes, &quando),
            cabe,
        )
    };
    // SAFETY: garantido por quem chama.
    unsafe { responder(pedido, para, cabe, fazer) }
}

/// # Safety
/// `quando` nulo ou com 16 bytes; `molde` nulo ou terminado em zero; `para` com `cabe` letras.
unsafe fn marcar_hora<T: Letra>(
    pedido: Option<Pedido>,
    quando: *const tempo::Data,
    molde: *const T,
    para: *mut T,
    cabe: i32,
) -> i32 {
    use moldes::{DE_24_HORAS, SEM_MARCADOR, SEM_MINUTOS, SEM_SEGUNDOS};
    let fazer = |p: &Pedido| {
        let opcoes = SEM_MINUTOS | SEM_SEGUNDOS | SEM_MARCADOR | DE_24_HORAS;
        if !p.so_tem(opcoes, !molde.is_null()) {
            return Err(ERRO_OPCOES_INVALIDAS);
        }
        // SAFETY: garantido por quem chama.
        let (molde, quando) = unsafe { (p.ler(molde), momento(quando)) };
        dentro_do_limite::<T>(
            moldes::hora(&p.idioma, molde.as_deref(), p.opcoes, &quando),
            cabe,
        )
    };
    // SAFETY: garantido por quem chama.
    unsafe { responder(pedido, para, cabe, fazer) }
}

/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `datar`.
pub unsafe extern "win64" fn get_date_format_ex(
    nome: *const u16,
    opcoes: u32,
    quando: *const tempo::Data,
    molde: *const u16,
    para: *mut u16,
    cabe: i32,
    calendario: *const u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let idioma = do_nome(nome).filter(|_| calendario.is_null());
        datar(Pedido::novo(idioma, opcoes), quando, molde, para, cabe)
    }
}

/// # Safety
/// Como em `datar`.
pub unsafe extern "win64" fn get_date_format_w(
    codigo: u32,
    opcoes: u32,
    quando: *const tempo::Data,
    molde: *const u16,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { datar(pedido, quando, molde, para, cabe) }
}

/// # Safety
/// Como em `datar`.
pub unsafe extern "win64" fn get_date_format_a(
    codigo: u32,
    opcoes: u32,
    quando: *const tempo::Data,
    molde: *const u8,
    para: *mut u8,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { datar(pedido, quando, molde, para, cabe) }
}

/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `marcar_hora`.
pub unsafe extern "win64" fn get_time_format_ex(
    nome: *const u16,
    opcoes: u32,
    quando: *const tempo::Data,
    molde: *const u16,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let pedido = Pedido::novo(do_nome(nome), opcoes);
        marcar_hora(pedido, quando, molde, para, cabe)
    }
}

/// # Safety
/// Como em `marcar_hora`.
pub unsafe extern "win64" fn get_time_format_w(
    codigo: u32,
    opcoes: u32,
    quando: *const tempo::Data,
    molde: *const u16,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { marcar_hora(pedido, quando, molde, para, cabe) }
}

/// # Safety
/// Como em `marcar_hora`.
pub unsafe extern "win64" fn get_time_format_a(
    codigo: u32,
    opcoes: u32,
    quando: *const tempo::Data,
    molde: *const u8,
    para: *mut u8,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { marcar_hora(pedido, quando, molde, para, cabe) }
}

/// A duração vem numa data, da qual só contam o dia e as horas, ou em centenas de nanossegundos.
///
/// # Safety
/// `quando` nulo ou com 16 bytes; `molde` nulo ou terminado em zero; `para` com `cabe` letras.
unsafe fn durar(
    pedido: Option<Pedido>,
    quando: *const tempo::Data,
    quanto: u64,
    molde: *const u16,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let um_so = quando.is_null() || quanto == 0;
    let Some(pedido) = pedido.filter(|_| um_so && ha_lugar(para, cabe)) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    if pedido.opcoes & !PAGINA_DO_SISTEMA != 0 {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let mut quanto = quanto;
    if !quando.is_null() {
        // SAFETY: garantido por quem chama.
        let m = unsafe { momento(quando) };
        let horas = u64::from(m.dia) * 24 + u64::from(m.hora);
        let segundos = (horas * 60 + u64::from(m.minuto)) * 60 + u64::from(m.segundo);
        quanto = (segundos * 1000 + u64::from(m.milesimo)) * 10_000;
    }
    // SAFETY: garantido por quem chama.
    let molde = unsafe { pedido.ler(molde) };
    let mut texto = moldes::duracao(&pedido.idioma, molde.as_deref(), quanto);
    texto.push(0);
    // SAFETY: garantido por quem chama. Aqui, sim, vai o começo do que não cabe.
    unsafe { entregar(&texto, para, cabe) }
}

/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `durar`.
pub unsafe extern "win64" fn get_duration_format_ex(
    nome: *const u16,
    opcoes: u32,
    quando: *const tempo::Data,
    quanto: u64,
    molde: *const u16,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let pedido = Pedido::novo(do_nome(nome), opcoes);
        durar(pedido, quando, quanto, molde, para, cabe)
    }
}

/// # Safety
/// Como em `durar`.
pub unsafe extern "win64" fn get_duration_format(
    codigo: u32,
    opcoes: u32,
    quando: *const tempo::Data,
    quanto: u64,
    molde: *const u16,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { durar(pedido, quando, quanto, molde, para, cabe) }
}

/// `NUMBERFMT`: o jeito que o programa quer.
#[repr(C)]
pub struct FichaDeNumero<T> {
    casas: u32,
    zero_na_frente: u32,
    grupos: u32,
    decimal: *const T,
    milhar: *const T,
    negativo: u32,
}

/// `CURRENCYFMT`: o mesmo começo e mais dois campos.
#[repr(C)]
pub struct FichaDeMoeda<T> {
    casas: u32,
    zero_na_frente: u32,
    grupos: u32,
    decimal: *const T,
    milhar: *const T,
    negativo: u32,
    positivo: u32,
    simbolo: *const T,
}

/// # Safety
/// `valor` nulo ou terminado em zero; `ficha` nula ou como a documentada; `para` com `cabe` letras.
unsafe fn numerar<T: Letra>(
    pedido: Option<Pedido>,
    valor: *const T,
    ficha: *const FichaDeNumero<T>,
    para: *mut T,
    cabe: i32,
) -> i32 {
    let fazer = |p: &Pedido| {
        if !p.so_tem(0, !ficha.is_null()) {
            return Err(ERRO_OPCOES_INVALIDAS);
        }
        // SAFETY: garantido por quem chama.
        let como = unsafe {
            if ficha.is_null() {
                Numero::do_idioma(&p.idioma)
            } else {
                let f = ficha.read_unaligned();
                p.ler(f.decimal).zip(p.ler(f.milhar)).map(|(d, m)| Numero {
                    casas: f.casas,
                    zero_na_frente: f.zero_na_frente,
                    grupos: f.grupos,
                    decimal: d,
                    milhar: m,
                    negativo: f.negativo,
                })
            }
        };
        // SAFETY: garantido por quem chama.
        let valor = unsafe { p.ler(valor) };
        let texto = valor.zip(como).and_then(|(v, c)| moldes::numero(&v, &c));
        texto.ok_or(ERRO_PARAMETRO_INVALIDO)
    };
    let pedido = pedido.filter(|_| !valor.is_null());
    // SAFETY: garantido por quem chama.
    unsafe { responder(pedido, para, cabe, fazer) }
}

/// # Safety
/// Como em `numerar`.
unsafe fn cobrar<T: Letra>(
    pedido: Option<Pedido>,
    valor: *const T,
    ficha: *const FichaDeMoeda<T>,
    para: *mut T,
    cabe: i32,
) -> i32 {
    let fazer = |p: &Pedido| {
        if !p.so_tem(0, !ficha.is_null()) {
            return Err(ERRO_OPCOES_INVALIDAS);
        }
        // SAFETY: garantido por quem chama.
        let como = unsafe {
            if ficha.is_null() {
                Moeda::do_idioma(&p.idioma)
            } else {
                let f = ficha.read_unaligned();
                let sinais = p.ler(f.decimal).zip(p.ler(f.milhar));
                sinais.zip(p.ler(f.simbolo)).map(|((d, m), s)| Moeda {
                    numero: Numero {
                        casas: f.casas,
                        zero_na_frente: f.zero_na_frente,
                        grupos: f.grupos,
                        decimal: d,
                        milhar: m,
                        negativo: f.negativo,
                    },
                    positivo: f.positivo,
                    simbolo: s,
                })
            }
        };
        // SAFETY: garantido por quem chama.
        let valor = unsafe { p.ler(valor) };
        let texto = valor.zip(como).and_then(|(v, c)| moldes::moeda(&v, &c));
        texto.ok_or(ERRO_PARAMETRO_INVALIDO)
    };
    let pedido = pedido.filter(|_| !valor.is_null());
    // SAFETY: garantido por quem chama.
    unsafe { responder(pedido, para, cabe, fazer) }
}

/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `numerar`.
pub unsafe extern "win64" fn get_number_format_ex(
    nome: *const u16,
    opcoes: u32,
    valor: *const u16,
    ficha: *const FichaDeNumero<u16>,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let pedido = Pedido::novo(do_nome(nome), opcoes);
        numerar(pedido, valor, ficha, para, cabe)
    }
}

/// # Safety
/// Como em `numerar`.
pub unsafe extern "win64" fn get_number_format_w(
    codigo: u32,
    opcoes: u32,
    valor: *const u16,
    ficha: *const FichaDeNumero<u16>,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { numerar(pedido, valor, ficha, para, cabe) }
}

/// # Safety
/// Como em `numerar`.
pub unsafe extern "win64" fn get_number_format_a(
    codigo: u32,
    opcoes: u32,
    valor: *const u8,
    ficha: *const FichaDeNumero<u8>,
    para: *mut u8,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { numerar(pedido, valor, ficha, para, cabe) }
}

/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `numerar`.
pub unsafe extern "win64" fn get_currency_format_ex(
    nome: *const u16,
    opcoes: u32,
    valor: *const u16,
    ficha: *const FichaDeMoeda<u16>,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let pedido = Pedido::novo(do_nome(nome), opcoes);
        cobrar(pedido, valor, ficha, para, cabe)
    }
}

/// # Safety
/// Como em `numerar`.
pub unsafe extern "win64" fn get_currency_format_w(
    codigo: u32,
    opcoes: u32,
    valor: *const u16,
    ficha: *const FichaDeMoeda<u16>,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { cobrar(pedido, valor, ficha, para, cabe) }
}

/// # Safety
/// Como em `numerar`.
pub unsafe extern "win64" fn get_currency_format_a(
    codigo: u32,
    opcoes: u32,
    valor: *const u8,
    ficha: *const FichaDeMoeda<u8>,
    para: *mut u8,
    cabe: i32,
) -> i32 {
    let pedido = Pedido::novo(do_codigo(codigo, false), opcoes);
    // SAFETY: garantido por quem chama.
    unsafe { cobrar(pedido, valor, ficha, para, cabe) }
}

/// Opções que podem vir junto do tipo de dado.
const DO_TIPO: u32 = COMO_NUMERO | PAGINA_DO_SISTEMA | DE_FABRICA;

/// Medido: a versão de bytes não conhece os tipos mais novos nem o genitivo, e vê isso antes do resto.
fn novo_para_bytes<T: Letra>(pedido: u32) -> bool {
    T::EM_BYTES && pedido & !DO_TIPO >= MES_E_DIA
}

/// O tipo de dado de um calendário e se é para vir no genitivo. Nada, se o pedido não vale.
fn tipo_de_calendario(pedido: u32) -> Option<(u32, bool)> {
    let tipo = pedido & !(GENITIVO | DO_TIPO);
    let vale = (1..=ULTIMO_TIPO).contains(&tipo);
    vale.then_some((tipo, pedido & GENITIVO != 0))
}

/// # Safety
/// `para` com `cabe` letras; `numero` nulo ou com quatro bytes.
unsafe fn dado_de_calendario<T: Letra>(
    idioma: Option<Idioma>,
    qual: u32,
    pedido: u32,
    para: *mut T,
    cabe: i32,
    numero: *mut u32,
) -> i32 {
    if novo_para_bytes::<T>(pedido) && ha_lugar(para, cabe) {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let como_numero = pedido & COMO_NUMERO != 0;
    let certo = if como_numero {
        para.is_null() && cabe == 0 && !numero.is_null()
    } else {
        ha_lugar(para, cabe) && numero.is_null()
    };
    let Some(idioma) = idioma.filter(|_| certo) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let tipo = tipo_de_calendario(pedido);
    let ano_curto = tipo.is_some_and(|(t, _)| t == MAIOR_ANO_CURTO);
    let solto = maior_ano_curto(qual).filter(|_| ano_curto);
    let mut texto = match (idioma.calendario(qual), tipo) {
        (None, _) if solto.is_some() => solto.unwrap_or_default().encode_utf16().collect(),
        (None, _) => return falhar(ERRO_PARAMETRO_INVALIDO, 0),
        (Some(c), None) if pedido & !(GENITIVO | DO_TIPO) == PRIMEIRO_ANO_DA_ERA => {
            if c.numero != JAPONES {
                return falhar(ERRO_PARAMETRO_INVALIDO, 0);
            }
            let texto = das_eras(PRIMEIRO_ANO_DA_ERA).unwrap_or_default().concat();
            texto.encode_utf16().collect()
        }
        (_, None) => return falhar(ERRO_OPCOES_INVALIDAS, 0),
        (Some(calendario), Some((tipo, genitivo))) => calendario.valor(tipo, genitivo),
    };
    let tipo = tipo.map_or(0, |(t, _)| t);
    if tipo == PRIMEIROS_ANOS && texto.is_empty() {
        texto.push(u16::from(b'0'));
    }
    if como_numero {
        if !matches!(tipo, NUMERO | PRIMEIROS_ANOS | MAIOR_ANO_CURTO) {
            return falhar(ERRO_OPCOES_INVALIDAS, 0);
        }
        let valor = String::from_utf16_lossy(&texto).parse().unwrap_or(0);
        // SAFETY: garantido por quem chama.
        unsafe { numero.write_unaligned(valor) };
        // Quanto ocupa um número de quatro bytes, na unidade de cada versão.
        return (4 / size_of::<T>()) as i32;
    }
    texto.push(0);
    // SAFETY: garantido por quem chama.
    unsafe { T::dar(&texto, pagina(&idioma, pedido), para, cabe) }
}

/// O sexto campo existe para o futuro, e o Windows nem o olha.
///
/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `dado_de_calendario`.
pub unsafe extern "win64" fn get_calendar_info_ex(
    nome: *const u16,
    qual: u32,
    _reservado: *const u16,
    pedido: u32,
    para: *mut u16,
    cabe: i32,
    numero: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { dado_de_calendario(do_nome(nome), qual, pedido, para, cabe, numero) }
}

/// # Safety
/// Como em `dado_de_calendario`.
pub unsafe extern "win64" fn get_calendar_info_w(
    codigo: u32,
    qual: u32,
    pedido: u32,
    para: *mut u16,
    cabe: i32,
    numero: *mut u32,
) -> i32 {
    let idioma = do_codigo(codigo, false);
    // SAFETY: garantido por quem chama.
    unsafe { dado_de_calendario(idioma, qual, pedido, para, cabe, numero) }
}

/// # Safety
/// Como em `dado_de_calendario`.
pub unsafe extern "win64" fn get_calendar_info_a(
    codigo: u32,
    qual: u32,
    pedido: u32,
    para: *mut u8,
    cabe: i32,
    numero: *mut u32,
) -> i32 {
    let idioma = do_codigo(codigo, false);
    // SAFETY: garantido por quem chama.
    unsafe { dado_de_calendario(idioma, qual, pedido, para, cabe, numero) }
}

/// As funções que o programa dá para receber cada valor. As que recebem menos coisas têm só o começo desta forma.
type Aviso<T, R> = unsafe extern "win64" fn(*const T, R) -> i32;
type AvisoReservado = unsafe extern "win64" fn(*const u16, u32, *const u16, isize) -> i32;
type AvisoExtra = unsafe extern "win64" fn(*const u16, u32, isize) -> i32;

/// O texto com o zero do fim, na largura pedida.
fn pronto<T: Letra>(mut texto: Vec<u16>, pagina: u32) -> Vec<T> {
    texto.push(0);
    let nada = std::ptr::null_mut();
    // SAFETY: a primeira chamada só mede; a segunda grava no nosso, que tem o tamanho medido.
    unsafe {
        let n = T::dar(&texto, pagina, nada, 0);
        let mut saida = vec![T::default(); n as usize];
        T::dar(&texto, pagina, saida.as_mut_ptr(), n);
        saida
    }
}

/// Mostra cada valor até o programa pedir para parar.
fn mostrar<T: Letra>(
    valores: impl Iterator<Item = (Vec<u16>, u32)>,
    pagina: u32,
    mut avisar: impl FnMut(*const T, u32) -> i32,
) -> i32 {
    for (texto, calendario) in valores {
        if avisar(pronto(texto, pagina).as_ptr(), calendario) == 0 {
            break;
        }
    }
    VERDADEIRO
}

fn listar_calendarios<T: Letra>(
    idioma: Option<Idioma>,
    qual: u32,
    pedido: u32,
    avisar: Option<impl FnMut(*const T, u32) -> i32>,
) -> i32 {
    if novo_para_bytes::<T>(pedido) {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    let (Some(idioma), Some(avisar)) = (idioma, avisar) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let todos = qual == TODOS_OS_CALENDARIOS;
    if !todos && idioma.calendario(qual).is_none() {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let Some((tipo, genitivo)) = tipo_de_calendario(pedido) else {
        // O primeiro ano da era não se lista.
        let tipo = Some(pedido & !(GENITIVO | DO_TIPO));
        let tipo = tipo.filter(|t| qual == u32::from(JAPONES) && *t != PRIMEIRO_ANO_DA_ERA);
        let Some(eras) = tipo.and_then(das_eras) else {
            return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
        };
        let eras = eras.iter().map(|e| (e.encode_utf16().collect(), qual));
        return mostrar(eras, pagina(&idioma, pedido), avisar);
    };
    let quais = idioma.calendarios();
    let quais = quais.filter(|c| todos || u32::from(c.numero) == qual);
    let valores = quais.flat_map(|c| {
        let valores = c.valores(tipo, genitivo);
        valores.map(|v| (v, u32::from(c.numero)))
    });
    // Medido: pedir como número, que aqui não faz sentido, leva à página do sistema.
    let do_sistema = if pedido & COMO_NUMERO != 0 {
        PAGINA_DO_SISTEMA
    } else {
        pedido
    };
    mostrar(valores, pagina(&idioma, do_sistema), avisar)
}

/// # Safety
/// `nome` nulo ou terminado em zero; `aviso` nulo ou como documentado.
pub unsafe extern "win64" fn enum_calendar_info_ex_ex(
    aviso: Option<AvisoReservado>,
    nome: *const u16,
    qual: u32,
    reservado: *const u16,
    pedido: u32,
    extra: isize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let idioma = unsafe { do_nome(nome) }.filter(|_| reservado.is_null());
    let nulo = std::ptr::null();
    // SAFETY: a função é garantida por quem chama.
    let avisar = aviso.map(|f| move |t: *const u16, c| unsafe { f(t, c, nulo, extra) });
    listar_calendarios(idioma, qual, pedido, avisar)
}

macro_rules! listas_de_calendario {
    ($($nome:ident $letra:ty)*) => {$(
        /// # Safety
        /// `aviso` nulo ou uma função com a forma documentada.
        pub unsafe extern "win64" fn $nome(
            aviso: Option<Aviso<$letra, u32>>,
            codigo: u32,
            qual: u32,
            pedido: u32,
        ) -> i32 {
            // SAFETY: a função é garantida por quem chama.
            let avisar = aviso.map(|f| move |t: *const $letra, c| unsafe { f(t, c) });
            listar_calendarios(do_codigo(codigo, false), qual, pedido, avisar)
        }
    )*};
}

// As que não dizem o calendário o recebem a mais, o que esta forma de chamada permite.
listas_de_calendario! {
    enum_calendar_info_a u8
    enum_calendar_info_ex_a u8
    enum_calendar_info_w u16
    enum_calendar_info_ex_w u16
}

fn listar_datas<T: Letra>(
    idioma: Option<Idioma>,
    opcoes: u32,
    avisar: Option<impl FnMut(*const T, u32) -> i32>,
) -> i32 {
    let (Some(idioma), Some(avisar)) = (idioma, avisar) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let tipo = match opcoes & !PAGINA_DO_SISTEMA {
        0 | 1 => DATAS_CURTAS,
        moldes::DATA_LONGA => DATAS_LONGAS,
        moldes::DATA_ANO_E_MES => ANO_E_MES,
        0x80 => MES_E_DIA,
        _ => return falhar(ERRO_OPCOES_INVALIDAS, FALSO),
    };
    // O gregoriano vem primeiro, mesmo quando não é o padrão.
    let (comum, outros): (Vec<_>, Vec<_>) =
        idioma.calendarios().partition(|c| c.numero == GREGORIANO);
    let valores = comum.into_iter().chain(outros).flat_map(|c| {
        let valores = c.valores(tipo, false);
        valores.map(|v| (v, u32::from(c.numero)))
    });
    mostrar(valores, pagina(&idioma, opcoes), avisar)
}

/// # Safety
/// `nome` nulo ou terminado em zero; `aviso` nulo ou como documentado.
pub unsafe extern "win64" fn enum_date_formats_ex_ex(
    aviso: Option<AvisoExtra>,
    nome: *const u16,
    opcoes: u32,
    extra: isize,
) -> i32 {
    // SAFETY: a função é garantida por quem chama.
    let avisar = aviso.map(|f| move |t: *const u16, c| unsafe { f(t, c, extra) });
    // SAFETY: garantido por quem chama.
    listar_datas(unsafe { do_nome(nome) }, opcoes, avisar)
}

macro_rules! listas_de_datas {
    ($($nome:ident $letra:ty)*) => {$(
        /// # Safety
        /// `aviso` nulo ou uma função com a forma documentada.
        pub unsafe extern "win64" fn $nome(
            aviso: Option<Aviso<$letra, u32>>,
            codigo: u32,
            opcoes: u32,
        ) -> i32 {
            // SAFETY: a função é garantida por quem chama.
            let avisar = aviso.map(|f| move |t: *const $letra, c| unsafe { f(t, c) });
            listar_datas(do_codigo(codigo, false), opcoes, avisar)
        }
    )*};
}

listas_de_datas! {
    enum_date_formats_a u8
    enum_date_formats_ex_a u8
    enum_date_formats_w u16
    enum_date_formats_ex_w u16
}

fn listar_horas<T: Letra>(
    idioma: Option<Idioma>,
    opcoes: u32,
    avisar: Option<impl FnMut(*const T, u32) -> i32>,
) -> i32 {
    // Medido: a versão de bytes não conhece as horas sem segundos, e vê isso antes de tudo.
    let sem_segundos = opcoes & moldes::SEM_SEGUNDOS != 0;
    if T::EM_BYTES && sem_segundos {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    let (Some(idioma), Some(avisar)) = (idioma, avisar) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    if opcoes & !(PAGINA_DO_SISTEMA | moldes::SEM_SEGUNDOS) != 0 {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    let valores = idioma.horas(sem_segundos).map(|v| (v, 0));
    mostrar(valores, pagina(&idioma, opcoes), avisar)
}

/// # Safety
/// `nome` nulo ou terminado em zero; `aviso` nulo ou como documentado.
pub unsafe extern "win64" fn enum_time_formats_ex(
    aviso: Option<Aviso<u16, isize>>,
    nome: *const u16,
    opcoes: u32,
    extra: isize,
) -> i32 {
    // SAFETY: a função é garantida por quem chama.
    let avisar = aviso.map(|f| move |t: *const u16, _| unsafe { f(t, extra) });
    // SAFETY: garantido por quem chama.
    listar_horas(unsafe { do_nome(nome) }, opcoes, avisar)
}

/// # Safety
/// `aviso` nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_time_formats_w(
    aviso: Option<Aviso<u16, u32>>,
    codigo: u32,
    opcoes: u32,
) -> i32 {
    // SAFETY: a função é garantida por quem chama.
    let avisar = aviso.map(|f| move |t: *const u16, c| unsafe { f(t, c) });
    listar_horas(do_codigo(codigo, false), opcoes, avisar)
}

/// # Safety
/// `aviso` nulo ou uma função com a forma documentada.
pub unsafe extern "win64" fn enum_time_formats_a(
    aviso: Option<Aviso<u8, u32>>,
    codigo: u32,
    opcoes: u32,
) -> i32 {
    // SAFETY: a função é garantida por quem chama.
    let avisar = aviso.map(|f| move |t: *const u8, c| unsafe { f(t, c) });
    listar_horas(do_codigo(codigo, false), opcoes, avisar)
}
