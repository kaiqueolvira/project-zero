//! Com que código termina o programa que faz algo proibido (spec K05).
//!
//! Os números são os públicos do Windows ("Exception codes", Microsoft Learn). Qual falha dá qual
//! número foi medido no Windows com `usuario/src/proibido.rs`; o comparador repete a medida.

pub const ACESSO: u32 = 0xc000_0005;
/// O disco não entregou a página de um arquivo na memória.
pub const PAGINA_NAO_VEIO: u32 = 0xc000_0006;
pub const INSTRUCAO: u32 = 0xc000_001d;
pub const DIVISAO: u32 = 0xc000_0094;
pub const ESTOURO: u32 = 0xc000_0095;
pub const PRIVILEGIADA: u32 = 0xc000_0096;
pub const PILHA: u32 = 0xc000_00fd;
pub const PARADA: u32 = 0x8000_0003;
pub const PASSO: u32 = 0x8000_0004;
pub const GUARDA: u32 = 0x8000_0001;

pub const VIRGULA_DIVISAO: u32 = 0xc000_008e;
pub const VIRGULA_INEXATA: u32 = 0xc000_008f;
pub const VIRGULA_INVALIDA: u32 = 0xc000_0090;
pub const VIRGULA_GRANDE: u32 = 0xc000_0091;
pub const VIRGULA_PEQUENA: u32 = 0xc000_0093;
pub const PARADA_PEDIDA: u32 = 0xc000_0409;
/// Faltou memória física e lugar em disco para uma página já prometida.
pub const SEM_MEMORIA: u32 = 0xc000_0017;

/// Casos de `proibido.rs`, na ordem, e o código com que o processo termina.
pub const CASOS: [(&str, u32); 36] = [
    ("ler perto do zero", ACESSO),
    ("ler o kernel", ACESSO),
    ("gravar no kernel", ACESSO),
    ("gravar no código", ACESSO),
    ("gravar em constante", ACESSO),
    ("executar a pilha", ACESSO),
    ("desligar interrupções", PRIVILEGIADA),
    ("usar porta de dispositivo", PRIVILEGIADA),
    ("estourar a pilha", PILHA),
    ("chamar interrupção de dispositivo", ACESSO),
    ("instrução inválida", INSTRUCAO),
    ("dividir por zero", DIVISAO),
    ("ler endereço impossível", ACESSO),
    ("trocar a tabela de páginas", PRIVILEGIADA),
    ("passo a passo", PASSO),
    ("ponto de parada", PARADA),
    ("divisão que não cabe", ESTOURO),
    ("SSE desalinhado", ACESSO),
    ("parar o processador", PRIVILEGIADA),
    ("prefixo inválido", INSTRUCAO),
    ("ler registrador do processador", PRIVILEGIADA),
    ("pilha em endereço impossível", ACESSO),
    ("segmento inválido", ACESSO),
    ("saltar para endereço impossível", ACESSO),
    ("SSE: dividir por zero", VIRGULA_DIVISAO),
    ("SSE: conta inválida", VIRGULA_INVALIDA),
    ("SSE: grande demais", VIRGULA_GRANDE),
    ("SSE: pequeno demais", VIRGULA_PEQUENA),
    ("SSE: inexato", VIRGULA_INEXATA),
    ("x87: dividir por zero", VIRGULA_DIVISAO),
    ("x87: conta inválida", VIRGULA_INVALIDA),
    ("parada pedida", PARADA_PEDIDA),
    ("dividir por zero na memória", DIVISAO),
    ("divisão que não cabe, na memória", ESTOURO),
    ("registrador de depuração", PRIVILEGIADA),
    ("trocar a tabela de segmentos", PRIVILEGIADA),
];

/// Código da exceção `vetor` do processador, menos a falha de página, que depende da memória.
/// `codigo` são os bytes da instrução; `ler` busca um número de até 8 bytes na memória do programa.
/// `sse` e `x87` são os avisos ligados que têm o erro marcado.
pub fn da_excecao(
    vetor: u8,
    codigo: &[u8],
    r: &Registradores,
    ler: impl Fn(u64, usize) -> Option<u64>,
    sse: u32,
    x87: u32,
) -> u32 {
    match vetor {
        0 => divisao(codigo, r, ler),
        1 => PASSO,
        3 => PARADA,
        6 => INSTRUCAO,
        13 if privilegiada(codigo) => PRIVILEGIADA,
        16 => virgula(x87),
        19 => virgula(sse),
        _ => ACESSO,
    }
}

/// Os bits são os mesmos no SSE e no x87.
fn virgula(erros: u32) -> u32 {
    const ORDEM: [(u32, u32); 5] = [
        (1, VIRGULA_INVALIDA),
        (4, VIRGULA_DIVISAO),
        (8, VIRGULA_GRANDE),
        (16, VIRGULA_PEQUENA),
        (32, VIRGULA_INEXATA),
    ];
    ORDEM.iter().find(|x| erros & x.0 != 0).map_or(VIRGULA_INVALIDA, |x| x.1)
}

/// Registradores de uso geral, na numeração do x86-64: rax, rcx, rdx, rbx, rsp, rbp, rsi, rdi, r8...
pub struct Registradores {
    pub gerais: [u64; 16],
    pub rip: u64,
}

/// Pula os prefixos. Devolve o REX e a posição do código da instrução.
fn prefixos(b: &[u8]) -> (u8, usize) {
    let mut i = 0;
    while matches!(b.get(i), Some(0x66 | 0x67 | 0xf0 | 0xf2 | 0xf3 | 0x26 | 0x2e | 0x36 | 0x3e | 0x64 | 0x65)) {
        i += 1;
    }
    match b.get(i) {
        Some(x @ 0x40..=0x4f) => (*x, i + 1),
        _ => (0, i),
    }
}

/// Se a instrução só pode ser usada pelo kernel.
pub fn privilegiada(b: &[u8]) -> bool {
    let (_, i) = prefixos(b);
    let meio = b.get(i + 2).map_or(0, |m| m >> 3 & 7);
    match (b.get(i), b.get(i + 1)) {
        // cli, sti, hlt e acesso a portas.
        (Some(0xfa | 0xfb | 0xf4 | 0x6c..=0x6f | 0xe4..=0xe7 | 0xec..=0xef), _) => true,
        (Some(0x0f), Some(0x00)) => matches!(meio, 2 | 3),
        (Some(0x0f), Some(0x01)) => matches!(meio, 2 | 3 | 6 | 7),
        // clts, sysret, invd, wbinvd, registradores de controle e de depuração, MSR, sysexit.
        (Some(0x0f), Some(0x06..=0x09 | 0x20..=0x23 | 0x30 | 0x32 | 0x33 | 0x35)) => true,
        _ => false,
    }
}

/// O processador usa a mesma exceção para dividir por zero e para resultado que não cabe.
fn divisao(b: &[u8], r: &Registradores, ler: impl Fn(u64, usize) -> Option<u64>) -> u32 {
    let (rex, i) = prefixos(b);
    let n = match b.get(i) {
        Some(0xf6) => 1,
        Some(0xf7) if rex & 8 != 0 => 8,
        Some(0xf7) if b[..i].contains(&0x66) => 2,
        Some(0xf7) => 4,
        _ => return DIVISAO,
    };
    let Some(&modrm) = b.get(i + 1) else { return DIVISAO };
    let (modo, rm) = (modrm >> 6, usize::from(modrm & 7));
    let valor = if modo == 3 {
        if n == 1 && rex == 0 && rm >= 4 {
            // ah, ch, dh e bh.
            Some(r.gerais[rm - 4] >> 8)
        } else {
            Some(r.gerais[rm | usize::from(rex & 1) << 3])
        }
    } else {
        endereco(b, i + 1, rex, r).and_then(|e| ler(e, n))
    };
    let mascara = u64::MAX >> (64 - 8 * n);
    if valor.is_some_and(|v| v & mascara != 0) { ESTOURO } else { DIVISAO }
}

/// Endereço do operando de memória descrito em `b[i..]`.
fn endereco(b: &[u8], i: usize, rex: u8, r: &Registradores) -> Option<u64> {
    let (modo, rm) = (b[i] >> 6, b[i] & 7);
    let mut p = i + 1;
    let desloca = |p: usize, n: usize| -> Option<i64> {
        Some(match n {
            1 => i64::from(*b.get(p)? as i8),
            _ => i64::from(i32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?)),
        })
    };
    let base = if rm == 4 {
        let sib = *b.get(p)?;
        p += 1;
        let indice = usize::from(sib >> 3 & 7 | (rex & 2) << 2);
        let escalado = if indice == 4 { 0 } else { r.gerais[indice] << (sib >> 6) };
        let base = if sib & 7 == 5 && modo == 0 {
            desloca(p, 4)? as u64
        } else {
            r.gerais[usize::from(sib & 7 | (rex & 1) << 3)]
        };
        base.wrapping_add(escalado)
    } else if rm == 5 && modo == 0 {
        // Relativo ao fim da instrução, que não tem mais nada depois do deslocamento.
        r.rip.wrapping_add(p as u64 + 4).wrapping_add(desloca(p, 4)? as u64)
    } else {
        r.gerais[usize::from(rm | (rex & 1) << 3)]
    };
    let d = match modo {
        1 => desloca(p, 1)?,
        2 => desloca(p, 4)?,
        _ => 0,
    };
    Some(base.wrapping_add(d as u64))
}
