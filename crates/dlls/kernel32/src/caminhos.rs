//! Caminhos do Windows: forma completa, pasta atual e tradução para o hospedeiro.

use crate::*;
use basculante_plataforma::arquivos::{dados, listar, Caminho, Dados, Tipo};
use std::sync::{Mutex, OnceLock};

/// Com unidade e sem barra no fim, salvo na raiz.
static ATUAL: Mutex<String> = Mutex::new(String::new());

pub fn iniciar(pasta: &str) {
    *ATUAL.lock().unwrap_or_else(|e| e.into_inner()) = pasta.into();
}

pub fn atual() -> String {
    ATUAL.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe fn ler_nome(nome: *const u16) -> Option<String> {
    if nome.is_null() {
        return None;
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { std::slice::from_raw_parts(nome, texto::tamanho(nome)) };
    Some(String::from_utf16_lossy(nome))
}

/// Nome de dispositivo (`nul`, `con`...), se o último trecho for um. Só `nul` vale dentro de pasta.
pub fn dispositivo(nome: &str) -> Option<&str> {
    let (pasta, ultimo) = nome.rsplit_once(['\\', '/', ':']).unwrap_or(("", nome));
    // `lpt9:` termina com o separador; o nome é o que vem antes.
    let ultimo = match nome.strip_suffix(':') {
        Some(n) if !n.contains(['\\', '/']) => n,
        _ => ultimo,
    };
    let ultimo = ultimo.trim_end_matches([' ', '.']);
    let maiusculo = ultimo.to_ascii_uppercase();
    let numerado = maiusculo
        .strip_prefix("COM")
        .or_else(|| maiusculo.strip_prefix("LPT"))
        .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']));
    let solto = pasta.is_empty() || nome.ends_with(':');
    let vale =
        maiusculo == "NUL" || solto && (numerado || matches!(&*maiusculo, "CON" | "PRN" | "AUX"));
    vale.then_some(ultimo)
}

/// Forma completa, como `GetFullPathNameW`. `None` se o nome for vazio.
pub fn completar(nome: &str) -> Option<String> {
    if nome.is_empty() {
        return None;
    }
    if !nome.starts_with(['\\', '/']) || !nome[1..].starts_with(['\\', '/']) {
        if let Some(d) = dispositivo(nome) {
            return Some(format!("\\\\.\\{d}"));
        }
    }
    let nome = nome.replace('/', "\\");
    let atual = atual();
    let com_unidade = |n: &str| n.len() >= 2 && n.as_bytes()[1] == b':' && n.is_char_boundary(1);
    let (raiz, resto): (String, String) = if let Some(n) = nome.strip_prefix("\\\\") {
        if n.starts_with("?\\") || n.starts_with(".\\") {
            (nome[..4].into(), nome[4..].into())
        } else {
            // Servidor e pasta compartilhada formam a raiz.
            let fim = n
                .match_indices('\\')
                .nth(1)
                .map_or(nome.len(), |(i, _)| i + 2);
            (nome[..fim].into(), nome[fim..].into())
        }
    } else if com_unidade(&nome) {
        if nome[2..].starts_with('\\') {
            (nome[..3].into(), nome[3..].into())
        } else if nome[..1].eq_ignore_ascii_case(&atual[..1]) {
            // Só a unidade é a pasta atual dela, sem barra no fim.
            let separa = if nome.len() > 2 { "\\" } else { "" };
            (
                atual[..3].into(),
                format!("{}{separa}{}", &atual[3..], &nome[2..]),
            )
        } else {
            (format!("{}\\", &nome[..2]), nome[2..].into())
        }
    } else if let Some(n) = nome.strip_prefix('\\') {
        (atual[..3].into(), n.into())
    } else {
        (atual[..3].into(), format!("{}\\{nome}", &atual[3..]))
    };

    let partes: Vec<&str> = resto.split('\\').collect();
    let ultima = partes.len() - 1;
    let mut saida: Vec<&str> = Vec::new();
    let mut barra = false;
    for (i, parte) in partes.into_iter().enumerate() {
        match parte {
            "" => barra = i == ultima && !resto.is_empty(),
            "." => {}
            ".." => {
                saida.pop();
            }
            _ if i == ultima => match parte.trim_end_matches(['.', ' ']) {
                "" => barra = true,
                p => saida.push(p),
            },
            // No meio do caminho só sai um ponto final, e só se for único.
            _ => saida.push(match parte.strip_suffix('.') {
                Some(p) if !p.ends_with('.') => p,
                _ => parte,
            }),
        }
    }
    let mut completo = raiz;
    for parte in saida {
        if !completo.ends_with('\\') {
            completo.push('\\');
        }
        completo.push_str(parte);
    }
    if barra && !completo.ends_with('\\') {
        completo.push('\\');
    }
    Some(completo)
}

/// Lugar no hospedeiro que corresponde a um caminho do Windows.
pub struct Local {
    /// Se existe, com o nome gravado no disco; se não, a pasta que existe mais o nome pedido.
    pub caminho: Caminho,
    /// O nome pedido, com a caixa em que foi escrito.
    pub pedido: Caminho,
    pub dados: Option<Dados>,
    /// O caminho termina em barra.
    pub barra: bool,
}

pub enum Alvo {
    Nulo,
    Local(Local),
}

/// Chave de comparação: o Windows não diferencia maiúsculas em nomes de arquivo.
pub fn chave(nome: &str) -> Vec<u16> {
    nome.chars()
        .map(|c| {
            let mut m = c.to_uppercase();
            // Só trocas de um caractere por outro; `ß`, por exemplo, fica como está.
            match (m.next(), m.next()) {
                (Some(u), None) => u,
                _ => c,
            }
        })
        .collect::<String>()
        .encode_utf16()
        .collect()
}

/// Acha o caminho no hospedeiro. Erro se a pasta que o contém não existir.
pub fn localizar(nome: &str) -> Result<Alvo, u32> {
    let completo = completar(nome).ok_or(ERRO_CAMINHO_NAO_ACHADO)?;
    localizar_completo(&completo)
}

/// Como os programas veem a pasta das nossas DLLs.
pub const SISTEMA: &str = "C:\\Windows\\System32";

/// Pasta `system32` ao lado do carregador.
fn pasta_do_sistema() -> &'static Caminho {
    static PASTA: OnceLock<Caminho> = OnceLock::new();
    PASTA.get_or_init(|| {
        let nosso = std::env::current_exe().unwrap_or_default();
        nosso.with_file_name("system32")
    })
}

/// O que vem depois da pasta do sistema, se o caminho, já sem a unidade, passa por ela.
fn no_sistema(resto: &str) -> Option<&str> {
    let nome = &SISTEMA[3..];
    let comeco = resto.get(..nome.len())?;
    let depois = &resto[nome.len()..];
    (comeco.eq_ignore_ascii_case(nome) && (depois.is_empty() || depois.starts_with('\\')))
        .then_some(depois)
}

pub fn localizar_completo(completo: &str) -> Result<Alvo, u32> {
    let mut resto = completo;
    if let Some(n) = completo.strip_prefix("\\\\") {
        let Some(n) = n.strip_prefix("?\\").or_else(|| n.strip_prefix(".\\")) else {
            return Err(ERRO_REDE_NAO_ACHADA);
        };
        if n.eq_ignore_ascii_case("nul") {
            return Ok(Alvo::Nulo);
        }
        resto = n;
    }
    // Provisório: só existe a unidade C, que é a raiz do hospedeiro.
    let Some(resto) = resto
        .strip_prefix("C:\\")
        .or_else(|| resto.strip_prefix("c:\\"))
    else {
        return Err(ERRO_CAMINHO_NAO_ACHADO);
    };
    if resto.contains(|c: char| c < ' ' || "<>\"|?*:".contains(c)) {
        return Err(ERRO_NOME_INVALIDO);
    }
    let (mut caminho, dentro) = match no_sistema(resto) {
        Some(depois) => (pasta_do_sistema().clone(), depois),
        None => (Caminho::from("/"), resto),
    };
    let mut pedido = caminho.clone();
    let falhou = |_| ERRO_CAMINHO_NAO_ACHADO;
    let mut achados = Some(dados(&caminho).map_err(falhou)?);
    for parte in dentro.split('\\').filter(|p| !p.is_empty()) {
        if achados.is_none_or(|d| d.tipo != Tipo::Pasta) {
            return Err(ERRO_CAMINHO_NAO_ACHADO);
        }
        pedido = caminho.join(parte);
        let mut candidato = pedido.clone();
        achados = dados(&candidato).ok();
        if achados.is_none() {
            let procurada = chave(parte);
            let nomes = listar(&caminho).unwrap_or_default();
            if let Some(n) = nomes.iter().find(|n| chave(n) == procurada) {
                candidato = caminho.join(n);
                achados = dados(&candidato).ok();
            }
        }
        caminho = candidato;
    }
    Ok(Alvo::Local(Local {
        caminho,
        pedido,
        dados: achados,
        barra: resto.ends_with('\\'),
    }))
}

/// Copia o texto com o zero final. Devolve o tamanho sem o zero ou, se não couber, o necessário.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
unsafe fn devolver(texto: &str, para: *mut u16, cabe: u32) -> u32 {
    let largo: Vec<u16> = texto.encode_utf16().chain([0]).collect();
    if largo.len() > cabe as usize {
        return largo.len() as u32;
    }
    // SAFETY: garantido por quem chama.
    unsafe { para.copy_from_nonoverlapping(largo.as_ptr(), largo.len()) };
    largo.len() as u32 - 1
}

/// # Safety
/// Ponteiros e tamanhos como na documentação da função.
pub unsafe extern "win64" fn get_full_path_name(
    nome: *const u16,
    cabe: u32,
    para: *mut u16,
    fim: *mut *mut u16,
) -> u32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    let Some(completo) = nome.and_then(|n| completar(&n)) else {
        return falhar(ERRO_NOME_INVALIDO, 0);
    };
    // SAFETY: garantido por quem chama.
    unsafe {
        let n = devolver(&completo, para, cabe);
        if !fim.is_null() && n < cabe {
            let ultimo = completo.rfind('\\').map_or(0, |i| i + 1);
            let rede = completo.starts_with("\\\\");
            let so_raiz = rede && completo.matches('\\').count() <= 3;
            let aponta = if ultimo == completo.len() || so_raiz {
                std::ptr::null_mut()
            } else {
                para.add(completo[..ultimo].encode_utf16().count())
            };
            fim.write_unaligned(aponta);
        }
        n
    }
}

/// Se o trecho pode ser um nome curto: até 8 letras, um ponto e até 3. Só esses são conferidos no
/// disco; os outros já são longos e ficam como foram escritos.
fn parece_curto(trecho: &str) -> bool {
    let (nome, extensao) = trecho.split_once('.').unwrap_or((trecho, ""));
    let conta = |t: &str| t.encode_utf16().count();
    (1..=8).contains(&conta(nome)) && conta(extensao) <= 3 && !extensao.contains('.')
}

/// Nome gravado no disco do último trecho de `caminho`.
fn nome_no_disco(caminho: &str, trecho: &str) -> Result<String, u32> {
    if trecho.trim_end_matches([' ', '.']).is_empty() {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    let completo = completar(caminho).ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
    if dispositivo(caminho).is_some() {
        return Ok(trecho.into());
    }
    // A pasta do sistema fica em outro lugar no hospedeiro; o nome dela é o que os programas veem.
    let visto = (["\\\\?\\", "\\\\.\\"].iter())
        .find_map(|p| completo.strip_prefix(p))
        .unwrap_or(&completo);
    if let (Some(c), Some(r)) = (SISTEMA.get(..visto.len()), SISTEMA.get(visto.len()..)) {
        if c.eq_ignore_ascii_case(visto) && (r.is_empty() || r.starts_with('\\')) {
            return Ok(c.rsplit('\\').next().unwrap_or(c).into());
        }
    }
    match localizar_completo(&completo).map_err(|_| ERRO_ARQUIVO_NAO_ACHADO)? {
        Alvo::Nulo => Ok(trecho.into()),
        Alvo::Local(Local { dados: None, .. }) => Err(ERRO_ARQUIVO_NAO_ACHADO),
        Alvo::Local(l) => Ok(match l.caminho.file_name() {
            Some(n) => n.to_string_lossy().into(),
            None => trecho.into(),
        }),
    }
}

/// Entrega a `por` cada pedaço do caminho, com os nomes gravados no disco e o resto como veio.
fn alongar(nome: &str, mut por: impl FnMut(&str)) -> Result<(), u32> {
    if nome.is_empty() {
        return Err(ERRO_CAMINHO_NAO_ACHADO);
    }
    arquivos::consultar(nome)?;
    let mut inicio = 0;
    if nome.starts_with("\\\\?\\") || nome.starts_with("\\\\.\\") {
        inicio = 4
    }
    if nome.as_bytes().get(inicio + 1) == Some(&b':') {
        inicio += 2
    }
    if inicio > 0 {
        por(&nome[..inicio])
    }
    while inicio < nome.len() {
        let resto = &nome[inicio..];
        let fim = resto.find(['\\', '/']).unwrap_or(resto.len());
        let trecho = &resto[..fim];
        if parece_curto(trecho) {
            por(&nome_no_disco(&nome[..inicio + fim], trecho)?)
        } else if fim > 0 {
            por(trecho)
        }
        inicio += fim;
        if inicio < nome.len() {
            por(&nome[inicio..inicio + 1]);
            inicio += 1
        }
    }
    Ok(())
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
unsafe fn devolver_longo<T: Copy + Default>(
    nome: Option<String>,
    para: *mut T,
    cabe: u32,
    letras: impl Fn(&str) -> Vec<T>,
) -> u32 {
    let Some(nome) = nome else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let mut tamanho = 0;
    // Observado: cada pedaço que cabe é copiado, mesmo que o todo não caiba ou acabe em erro.
    let mut por = |t: &[T], conta: usize| {
        let fim = tamanho + t.len();
        if !para.is_null() && tamanho + conta <= cabe as usize {
            // SAFETY: o pedaço cabe nos itens que quem chama garante.
            unsafe {
                para.add(tamanho)
                    .copy_from_nonoverlapping(t.as_ptr(), t.len())
            }
        }
        tamanho = fim;
    };
    if let Err(e) = alongar(&nome, |t| {
        let t = letras(t);
        por(&t, t.len() + 1)
    }) {
        return falhar(e, 0);
    }
    por(&[T::default()], 1);
    if tamanho <= cabe as usize {
        tamanho -= 1
    }
    tamanho as u32
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero; `para`, ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_long_path_name_w(
    nome: *const u16,
    para: *mut u16,
    cabe: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { devolver_longo(ler_nome(nome), para, cabe, |t| t.encode_utf16().collect()) }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero; `para`, ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_long_path_name_a(
    nome: *const u8,
    para: *mut u8,
    cabe: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { devolver_longo(objetos::ler_nome_curto(nome), para, cabe, |t| t.into()) }
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_current_directory(cabe: u32, para: *mut u16) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { devolver(&atual(), para, cabe) }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn set_current_directory(nome: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    verdade((|| {
        let nome = nome.ok_or(ERRO_CAMINHO_NAO_ACHADO)?;
        let completo = completar(&nome).ok_or(ERRO_CAMINHO_NAO_ACHADO)?;
        match localizar_completo(&completo)? {
            Alvo::Local(Local { dados: Some(d), .. }) if d.tipo == Tipo::Pasta => {}
            Alvo::Local(Local { dados: None, .. }) => return Err(ERRO_ARQUIVO_NAO_ACHADO),
            _ => return Err(ERRO_PASTA_INVALIDA),
        }
        let sem_barra = completo.trim_end_matches('\\');
        iniciar(if sem_barra.len() > 2 {
            sem_barra
        } else {
            &completo
        });
        Ok(())
    })())
}

/// Pasta para arquivos temporários, com a barra no fim: `TMP`, `TEMP` ou, sem elas, `C:\tmp`.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_temp_path(cabe: u32, para: *mut u16) -> u32 {
    let mut variaveis = ["TMP", "TEMP"].into_iter().filter_map(ambiente::valor);
    let pasta = variaveis
        .find(|v| !v.is_empty())
        .unwrap_or("C:\\tmp".into());
    let mut completa = completar(&pasta).unwrap_or(pasta);
    if !completa.ends_with('\\') {
        completa.push('\\');
    }
    // SAFETY: garantido por quem chama.
    unsafe { devolver(&completa, para, cabe) }
}

/// Provisório: só existe a unidade C.
pub extern "win64" fn get_logical_drives() -> u32 {
    1 << 2
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Resultados observados no Windows.
    #[test]
    fn completa_como_o_windows() {
        iniciar("C:\\p");
        for (nome, certo) in [
            ("x/y//z", "C:\\p\\x\\y\\z"),
            (".", "C:\\p"),
            (".\\", "C:\\p\\"),
            ("...", "C:\\p\\"),
            ("x. . ", "C:\\p\\x"),
            ("x.\\y", "C:\\p\\x\\y"),
            ("x..\\y", "C:\\p\\x..\\y"),
            ("x. .\\y", "C:\\p\\x. \\y"),
            ("x\\..\\", "C:\\p\\"),
            ("C:\\..", "C:\\"),
            ("c:/a//", "c:\\a\\"),
            ("C:\\a\\ ", "C:\\a\\"),
            ("C:\\x\\nul", "\\\\.\\nul"),
            ("lpt9:", "\\\\.\\lpt9"),
            ("nul.txt", "C:\\p\\nul.txt"),
            ("\\\\servidor\\pasta\\..\\..\\x", "\\\\servidor\\pasta\\x"),
            ("\\\\servidor", "\\\\servidor"),
            ("\\\\?\\C:\\a\\..\\b.", "\\\\?\\C:\\b"),
            ("C:x", "C:\\p\\x"),
            ("\\x", "C:\\x"),
        ] {
            assert_eq!(completar(nome).as_deref(), Some(certo), "{nome}");
        }
        assert_eq!(completar(""), None);
        for estranho in [
            "é",
            ":",
            "é:\\",
            "\\é",
            "\\\\",
            "\\\\?\\",
            "/",
            "C:",
            "\u{1f600}:x",
        ] {
            completar(estranho);
        }
    }
}

/// Confere a raiz pedida: precisa terminar em barra e ser mesmo uma raiz.
fn conferir_raiz(nome: Option<String>) -> Result<(), u32> {
    const NAO_E_RAIZ: u32 = 144;
    let nome = nome.unwrap_or("\\".into()).replace('/', "\\");
    if nome.is_empty() {
        return Err(ERRO_CAMINHO_NAO_ACHADO);
    }
    if !nome.ends_with('\\') {
        return Err(ERRO_NOME_INVALIDO);
    }
    let direto = ["\\\\?\\", "\\\\.\\"]
        .iter()
        .find_map(|p| nome.strip_prefix(p));
    let raiz = direto.unwrap_or(&nome);
    if raiz == "\\" || raiz.eq_ignore_ascii_case("c:\\") {
        return Ok(());
    }
    match localizar(&nome)? {
        Alvo::Local(Local { dados: Some(_), .. }) => Err(NAO_E_RAIZ),
        _ => Err(ERRO_ARQUIVO_NAO_ACHADO),
    }
}

/// O volume não tem nome. O número de série vem do disco do hospedeiro.
///
/// # Safety
/// `raiz` precisa ser nulo ou terminar em zero; os outros, nulos ou graváveis no tamanho dito.
pub unsafe extern "win64" fn get_volume_information(
    raiz: *const u16,
    nome: *mut u16,
    cabe: u32,
    serie: *mut u32,
    maior_nome: *mut u32,
    opcoes: *mut u32,
    sistema: *mut u16,
    cabe_sistema: u32,
) -> i32 {
    const ERRO_HA_MAIS: u32 = 234;
    // Guarda a caixa dos nomes e aceita qualquer letra.
    const GUARDA_CAIXA_E_UNICODE: u32 = 0x6;
    // SAFETY: garantido por quem chama.
    unsafe {
        if let Err(e) = conferir_raiz(ler_nome(raiz)) {
            return falhar(e, FALSO);
        }
        let quer_sistema = !sistema.is_null() && cabe_sistema > 0;
        if quer_sistema && cabe_sistema == 1 {
            return falhar(ERRO_HA_MAIS, FALSO);
        }
        if !nome.is_null() && cabe > 0 {
            nome.write_unaligned(0)
        }
        if !serie.is_null() {
            let disco = dados(&Caminho::from("/")).map_or(0, |d| d.identidade.0);
            serie.write_unaligned((disco as u32 + 1).wrapping_mul(0x9e37_79b1))
        }
        const TIPO: &str = "NTFS";
        if quer_sistema && devolver(TIPO, sistema, cabe_sistema) > TIPO.len() as u32 {
            return falhar(ERRO_TAMANHO_ERRADO, FALSO);
        }
        if !maior_nome.is_null() {
            maior_nome.write_unaligned(255)
        }
        if !opcoes.is_null() {
            opcoes.write_unaligned(GUARDA_CAIXA_E_UNICODE)
        }
    }
    VERDADEIRO
}
