//! As funções do registro com texto curto. Guardam e leem as largas, e convertem no caminho.

use super::*;

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
unsafe fn curto(nome: *const u8) -> Option<Nome> {
    // SAFETY: garantido por quem chama.
    unsafe {
        (!nome.is_null()).then(|| {
            alargar(std::slice::from_raw_parts(
                nome,
                crate::texto::tamanho(nome),
            ))
        })
    }
}

fn alargar(t: &[u8]) -> Nome {
    crate::texto::ler_utf8(t).0.encode_utf16().collect()
}

fn encurtar(t: &[u16]) -> Vec<u8> {
    String::from_utf16_lossy(t).into_bytes()
}

/// Como a versão curta vê os dados: os de texto, convertidos.
fn dados_curtos((tipo, v): &Conteudo) -> Vec<u8> {
    if de_texto(*tipo) {
        encurtar(&letras(v))
    } else {
        v.clone()
    }
}

/// O destino como o Windows o deixa: primeiro os dados largos, se couberem, e a conversão por
/// cima. Texto sem zero no fim ganha um, se sobrar espaço.
///
/// # Safety
/// `para` precisa ter `cabe` bytes graváveis.
unsafe fn entregar_curtos(v: &Conteudo, curtos: &[u8], para: *mut u8, cabe: usize) {
    // SAFETY: cada cópia só acontece se couber.
    unsafe {
        if v.1.len() <= cabe {
            copiar(&v.1, para);
        }
        if curtos.len() <= cabe {
            copiar(curtos, para);
        }
        zero_no_fim(v.0, curtos.len(), para, cabe);
    }
}

/// # Safety
/// `para` precisa ter `cabe` bytes legíveis e graváveis.
unsafe fn zero_no_fim(tipo: u32, n: usize, para: *mut u8, cabe: usize) {
    // SAFETY: `n` é menor que `cabe`.
    unsafe {
        if de_texto(tipo) && n > 0 && n < cabe && para.add(n - 1).read() != 0 {
            para.add(n).write(0);
        }
    }
}

/// # Safety
/// Como `RegOpenKeyExW`.
pub unsafe extern "win64" fn reg_open_key_ex_a(
    h: Handle,
    nome: *const u8,
    opcoes: u32,
    acesso: u32,
    saida: *mut Handle,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { abrir_para(h, curto(nome), opcoes, acesso, saida) }
}

/// # Safety
/// Como `RegOpenKeyW`.
pub unsafe extern "win64" fn reg_open_key_a(h: Handle, nome: *const u8, saida: *mut Handle) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { abrir_simples(h, curto(nome), saida) }
}

/// # Safety
/// Como `RegCreateKeyExW`.
pub unsafe extern "win64" fn reg_create_key_ex_a(
    h: Handle,
    nome: *const u8,
    reservado: u32,
    classe: *const u8,
    opcoes: u32,
    acesso: u32,
    _seguranca: *const Seguranca,
    saida: *mut Handle,
    nova: *mut u32,
) -> u32 {
    if reservado != 0 {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let classe = &curto(classe).unwrap_or_default();
        let p = Pedido {
            classe,
            opcoes,
            acesso,
        };
        criar_para(h, curto(nome), &p, saida, nova)
    }
}

/// # Safety
/// Como `RegCreateKeyW`.
pub unsafe extern "win64" fn reg_create_key_a(
    h: Handle,
    nome: *const u8,
    saida: *mut Handle,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { criar_simples(h, curto(nome), saida) }
}

/// # Safety
/// Como `RegLoadAppKeyW`.
pub unsafe extern "win64" fn reg_load_app_key_a(
    arquivo: *const u8,
    saida: *mut Handle,
    acesso: u32,
    opcoes: u32,
    reservado: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { abrir_arquivo(curto(arquivo), saida, acesso, opcoes, reservado) }
}

/// # Safety
/// Como `RegQueryValueExW`.
pub unsafe extern "win64" fn reg_query_value_ex_a(
    h: Handle,
    nome: *const u8,
    reservado: *const u32,
    tipo: *mut u32,
    dados: *mut u8,
    tamanho: *mut u32,
) -> u32 {
    if !reservado.is_null() || !dados.is_null() && tamanho.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        match consultar(h, &curto(nome).unwrap_or_default()) {
            Ok(v) => {
                let cabe = tirar(tamanho);
                let curtos = dados_curtos(&v);
                por(tipo, v.0);
                por(tamanho, curtos.len() as u32);
                if dados.is_null() {
                    return 0;
                }
                if cabe < curtos.len() {
                    return ERRO_HA_MAIS;
                }
                entregar_curtos(&v, &curtos, dados, cabe);
                0
            }
            Err(e) => nao_achado(e, tipo, dados, tamanho),
        }
    }
}

/// Dados a gravar, já alargados se forem texto.
///
/// # Safety
/// `dados` precisa ser nulo ou ter `n` bytes.
unsafe fn a_gravar_curto(tipo: u32, dados: *const u8, n: u32) -> Result<Vec<u8>, u32> {
    // SAFETY: garantido por quem chama.
    let v = unsafe { a_gravar::<u8>(tipo, dados, n) }?;
    Ok(if de_texto(tipo) {
        bytes(&alargar(&v))
    } else {
        v
    })
}

/// # Safety
/// Como `RegSetValueExW`.
pub unsafe extern "win64" fn reg_set_value_ex_a(
    h: Handle,
    nome: *const u8,
    reservado: u32,
    tipo: u32,
    dados: *const u8,
    n: u32,
) -> u32 {
    if reservado != 0 {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let nome = curto(nome).unwrap_or_default();
        codigo(a_gravar_curto(tipo, dados, n).and_then(|d| gravar(h, &nome, tipo, d)))
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_value_a(h: Handle, nome: *const u8) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_valor(h, &unsafe { curto(nome) }.unwrap_or_default()))
}

/// # Safety
/// Os textos precisam ser nulos ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_key_value_a(
    h: Handle,
    sub: *const u8,
    nome: *const u8,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        codigo(apagar_valor_de(
            h,
            curto(sub),
            &curto(nome).unwrap_or_default(),
        ))
    }
}

/// # Safety
/// Como `RegSetKeyValueW`.
pub unsafe extern "win64" fn reg_set_key_value_a(
    h: Handle,
    sub: *const u8,
    nome: *const u8,
    tipo: u32,
    dados: *const u8,
    n: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let nome = curto(nome).unwrap_or_default();
        let dados = a_gravar_curto(tipo, dados, n);
        codigo(gravar_dentro(h, curto(sub), &nome, tipo, dados))
    }
}

/// # Safety
/// Como `RegSetValueW`.
pub unsafe extern "win64" fn reg_set_value_a(
    h: Handle,
    sub: *const u8,
    tipo: u32,
    dados: *const u8,
    _n: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let Some(texto) = curto(dados).filter(|_| tipo == TEXTO) else {
            return ERRO_PARAMETRO_INVALIDO;
        };
        let dados = bytes(&[&texto[..], &[0]].concat());
        codigo(gravar_dentro(h, curto(sub), &[], TEXTO, Ok(dados)))
    }
}

/// # Safety
/// Como `RegQueryValueW`.
pub unsafe extern "win64" fn reg_query_value_a(
    h: Handle,
    sub: *const u8,
    dados: *mut u8,
    tamanho: *mut i32,
) -> u32 {
    if !dados.is_null() && tamanho.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    let tamanho = tamanho.cast::<u32>();
    // SAFETY: garantido por quem chama.
    unsafe {
        let mut v = match padrao_de(h, curto(sub)) {
            Err(e) => return e,
            Ok(v) => v.unwrap_or((TEXTO, vec![0; 2])),
        };
        match v.0 {
            TEXTO => {}
            EXPANDIR => v = (TEXTO, bytes(&expandido(&v.1))),
            _ => return ERRO_TIPO_ERRADO,
        }
        let curtos = dados_curtos(&v);
        let cabe = tirar(tamanho);
        por(tamanho, curtos.len() as u32);
        if dados.is_null() {
            return 0;
        }
        if cabe < curtos.len() {
            return ERRO_HA_MAIS;
        }
        entregar_curtos(&v, &curtos, dados, cabe);
        0
    }
}

/// # Safety
/// Como `RegGetValueW`.
pub unsafe extern "win64" fn reg_get_value_a(
    h: Handle,
    sub: *const u8,
    nome: *const u8,
    opcoes: u32,
    tipo: *mut u32,
    dados: *mut u8,
    tamanho: *mut u32,
) -> u32 {
    let obtido = |v: &Conteudo, cabe: Option<usize>| {
        let curtos = dados_curtos(v);
        let inteiro = || encurtar(&expandido(&v.1));
        let mut o = obter(opcoes, (v.0, &curtos), cabe, 1, inteiro);
        // Os dados largos passam pelo destino antes, se couberem.
        let resto = v.1.get(o.escrito.len()..);
        if let Some(resto) = resto.filter(|_| cabe.is_some_and(|c| v.1.len() <= c)) {
            o.escrito.extend(resto);
        }
        o
    };
    // SAFETY: garantido por quem chama.
    unsafe {
        obter_para(
            h,
            curto(sub),
            curto(nome),
            opcoes,
            (tipo, dados, tamanho),
            obtido,
        )
    }
}

/// # Safety
/// Como `RegEnumKeyExW`.
pub unsafe extern "win64" fn reg_enum_key_ex_a(
    h: Handle,
    i: u32,
    nome: *mut u8,
    tamanho: *mut u32,
    reservado: *const u32,
    classe: *mut u8,
    tamanho_da_classe: *mut u32,
    quando: *mut u64,
) -> u32 {
    let sem_tamanho = !classe.is_null() && tamanho_da_classe.is_null();
    if tamanho.is_null() || !reservado.is_null() || sem_tamanho {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let (n, c, t) = match filha(h, i) {
            Ok(f) => f,
            Err(e) => return e,
        };
        let (n, c) = (encurtar(&n), encurtar(&c));
        let cabe = if nome.is_null() { 0 } else { tirar(tamanho) };
        if cabe < n.len() || cabe == 0 {
            return ERRO_HA_MAIS;
        }
        cortar(&n, nome, cabe);
        if cabe == n.len() {
            return ERRO_HA_MAIS;
        }
        por(tamanho, n.len() as u32);
        if !classe.is_null() {
            let cabe = tirar(tamanho_da_classe);
            cortar(&c, classe, cabe);
            if cabe <= c.len() {
                return ERRO_HA_MAIS;
            }
        }
        por(tamanho_da_classe, c.len() as u32);
        por(quando, t);
        0
    }
}

/// Copia o que couber, sempre com um zero no fim.
///
/// # Safety
/// `para` precisa ter `cabe` bytes graváveis.
unsafe fn cortar(texto: &[u8], para: *mut u8, cabe: usize) {
    if let Some(n) = cabe.checked_sub(1) {
        let n = n.min(texto.len());
        // SAFETY: `n + 1` não passa de `cabe`.
        unsafe {
            copiar(&texto[..n], para);
            para.add(n).write(0);
        }
    }
}

/// # Safety
/// `nome` precisa ser nulo ou ter `cabe` bytes.
pub unsafe extern "win64" fn reg_enum_key_a(h: Handle, i: u32, nome: *mut u8, cabe: u32) -> u32 {
    let mut cabe = cabe;
    let sem = null_mut::<u32>();
    // SAFETY: garantido por quem chama.
    unsafe { reg_enum_key_ex_a(h, i, nome, &mut cabe, sem, null_mut(), sem, null_mut()) }
}

/// # Safety
/// Como `RegEnumValueW`, com todos os tamanhos em bytes.
pub unsafe extern "win64" fn reg_enum_value_a(
    h: Handle,
    i: u32,
    nome: *mut u8,
    tamanho: *mut u32,
    reservado: *const u32,
    tipo: *mut u32,
    dados: *mut u8,
    tamanho_dos_dados: *mut u32,
) -> u32 {
    let sem_nome = nome.is_null() || tamanho.is_null();
    if sem_nome || !reservado.is_null() || !dados.is_null() && tamanho_dos_dados.is_null() {
        return ERRO_PARAMETRO_INVALIDO;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let (n, v) = match valor_numero(h, i) {
            Ok(v) => v,
            Err(e) => return e,
        };
        let (n, curtos) = (encurtar(&n), dados_curtos(&v));
        let (cabe_nome, cabe) = (tirar(tamanho), tirar(tamanho_dos_dados));
        por(tipo, v.0);
        por(tamanho_dos_dados, curtos.len() as u32);
        let cabem = dados.is_null() || curtos.len() <= cabe;
        let nome_serve = cabe_nome >= n.len() && cabe_nome > 0;
        if !dados.is_null() {
            if nome_serve && cabem {
                entregar_curtos(&v, &curtos, dados, cabe);
            } else {
                // Medido: o zero final é escrito mesmo sem os dados.
                zero_no_fim(v.0, curtos.len(), dados, cabe);
            }
        }
        if !nome_serve || !cabem {
            return ERRO_HA_MAIS;
        }
        cortar(&n, nome, cabe_nome);
        if cabe_nome == n.len() {
            return ERRO_HA_MAIS;
        }
        por(tamanho, n.len() as u32);
        0
    }
}

/// # Safety
/// Como `RegQueryInfoKeyW`.
pub unsafe extern "win64" fn reg_query_info_key_a(
    h: Handle,
    classe: *mut u8,
    tamanho: *mut u32,
    reservado: *const u32,
    filhas: *mut u32,
    maior_filha: *mut u32,
    maior_classe: *mut u32,
    valores: *mut u32,
    maior_valor: *mut u32,
    maior_dado: *mut u32,
    seguranca: *mut u32,
    quando: *mut u64,
) -> u32 {
    let para = [
        filhas,
        maior_filha,
        maior_classe,
        valores,
        maior_valor,
        maior_dado,
        seguranca,
    ];
    // SAFETY: garantido por quem chama.
    unsafe {
        informar(
            h,
            classe.is_null(),
            tamanho,
            reservado,
            para,
            quando,
            |c, cabe| {
                let c = encurtar(&c);
                cortar(&c, classe, cabe);
                if cabe > c.len() {
                    (0, c.len(), true)
                } else {
                    (ERRO_HA_MAIS, cabe - 1, true)
                }
            },
        )
    }
}

/// # Safety
/// Como `RegQueryMultipleValuesW`.
pub unsafe extern "win64" fn reg_query_multiple_values_a(
    h: Handle,
    pedidas: *mut Pedida<u8>,
    n: u32,
    dados: *mut u8,
    tamanho: *mut u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        varios(
            h,
            pedidas,
            n,
            dados,
            tamanho,
            |p| curto(p),
            |v| dados_curtos(&v),
        )
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_key_ex_a(
    h: Handle,
    nome: *const u8,
    visao: u32,
    reservado: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_chave(h, unsafe { curto(nome) }, visao, reservado))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_key_a(h: Handle, nome: *const u8) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_chave(h, unsafe { curto(nome) }, 0, 0))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn reg_delete_tree_a(h: Handle, nome: *const u8) -> u32 {
    // SAFETY: garantido por quem chama.
    codigo(apagar_arvore(h, unsafe { curto(nome) }))
}
