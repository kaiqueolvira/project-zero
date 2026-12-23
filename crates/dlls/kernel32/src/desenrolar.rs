//! Desenrola a pilha pelas tabelas x64 documentadas em "x64 exception handling".

use crate::excecoes::Contexto;

/// Item da tabela de funções da imagem. Posições relativas à base.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Funcao {
    pub inicio: u32,
    pub fim: u32,
    pub dados: u32,
}

/// Onde cada registrador recuperado estava guardado: 16 de ponto flutuante e 16 gerais.
pub type Lugares = [u64; 32];

const RSP: usize = 4;
const ENCADEADA: u8 = 4;

/// # Safety
/// O endereço precisa ser legível.
unsafe fn ler<T: Copy>(endereco: u64) -> T {
    // SAFETY: garantido por quem chama.
    unsafe { (endereco as *const T).read_unaligned() }
}

/// Cabeçalho das informações de uma função.
#[derive(Clone, Copy)]
struct Dados {
    endereco: u64,
    opcoes: u8,
    prologo: u8,
    codigos: u8,
    registrador: usize,
    desvio: u64,
}

impl Dados {
    /// # Safety
    /// `f` precisa ser uma entrada válida da imagem em `base`.
    unsafe fn da_funcao(base: u64, f: Funcao) -> Self {
        let endereco = base + u64::from(f.dados);
        // SAFETY: garantido por quem chama.
        let c: [u8; 4] = unsafe { ler(endereco) };
        Self {
            endereco,
            opcoes: c[0] >> 3,
            prologo: c[1],
            codigos: c[2],
            registrador: usize::from(c[3] & 15),
            desvio: u64::from(c[3] >> 4) * 16,
        }
    }

    /// Logo depois dos códigos, que ocupam sempre uma quantidade par.
    fn depois(&self) -> u64 {
        self.endereco + 4 + u64::from(self.codigos).next_multiple_of(2) * 2
    }

    /// # Safety
    /// As informações precisam ser válidas.
    unsafe fn codigo(&self, i: usize) -> u16 {
        // SAFETY: garantido por quem chama.
        unsafe { ler(self.endereco + 4 + i as u64 * 2) }
    }
}

/// Quantos itens ocupa um código.
fn ocupa(operacao: u8, info: u8) -> usize {
    match operacao {
        1 if info != 0 => 3,
        1 | 4 | 8 => 2,
        5 | 7 | 9 => 3,
        _ => 1,
    }
}

/// Entrada direta: a tabela pode apontar para outra entrada em vez dos dados.
///
/// # Safety
/// `f` precisa ser uma entrada válida da imagem em `base`.
pub unsafe fn direta(base: u64, mut f: Funcao) -> Funcao {
    while f.dados & 1 != 0 {
        // SAFETY: garantido por quem chama.
        f = unsafe { ler(base + u64::from(f.dados & !1)) };
    }
    f
}

/// Se a função, ou alguma mãe na cadeia, desfaz algo. Observado: sem isso não há epílogo.
///
/// # Safety
/// As informações precisam ser válidas.
unsafe fn algum_codigo(base: u64, mut d: Dados) -> bool {
    while d.codigos == 0 && d.opcoes & ENCADEADA != 0 {
        // SAFETY: garantido por quem chama.
        d = unsafe { Dados::da_funcao(base, direta(base, ler(d.depois()))) };
    }
    d.codigos > 0
}

/// Se `rip` está no meio de um epílogo, termina de executá-lo.
///
/// # Safety
/// O código em `rip` e a pilha do contexto precisam ser legíveis.
unsafe fn epilogo(
    base: u64,
    rip: u64,
    f: Funcao,
    d: &Dados,
    c: &mut Contexto,
    l: &mut Lugares,
) -> bool {
    let fim = base + u64::from(f.fim);
    let byte = |p: u64| {
        if p < fim {
            // SAFETY: está dentro da função.
            unsafe { ler::<u8>(p) }
        } else {
            0xcc
        }
    };
    let inteiro = |p: u64| i32::from_le_bytes([0, 1, 2, 3].map(|i| byte(p + i)));
    let curto = |p: u64| i64::from(byte(p) as i8);
    let mut p = rip;
    let mut rsp = c.gerais[RSP];
    // Desfaz a reserva: `add rsp, n` ou `lea rsp, [quadro + n]`.
    let rex = byte(p);
    match (rex & 0xf8, byte(p + 1), byte(p + 2)) {
        (0x48, 0x83, 0xc4) if rex == 0x48 => {
            rsp = rsp.wrapping_add_signed(curto(p + 3));
            p += 4;
        }
        (0x48, 0x81, 0xc4) if rex == 0x48 => {
            rsp = rsp.wrapping_add_signed(inteiro(p + 3).into());
            p += 7;
        }
        (0x48, 0x8d, m) if rex & 0xfe == 0x48 && m & 0x38 == 0x20 && m & 7 != 4 => {
            let r = usize::from(m & 7) | usize::from(rex & 1) << 3;
            if d.registrador != 0 && r == d.registrador {
                match m >> 6 {
                    1 => {
                        rsp = c.gerais[r].wrapping_add_signed(curto(p + 3));
                        p += 4;
                    }
                    2 => {
                        rsp = c.gerais[r].wrapping_add_signed(inteiro(p + 3).into());
                        p += 7;
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    let mut tirados = [(0usize, 0u64); 16];
    let mut n = 0;
    loop {
        let (alto, q) = match byte(p) {
            b @ 0x40..=0x4f if byte(p + 1) & 0xf8 == 0x58 => (usize::from(b & 1) << 3, p + 1),
            _ => (0, p),
        };
        let b = byte(q);
        if b & 0xf8 != 0x58 || n == tirados.len() {
            break;
        }
        tirados[n] = (alto | usize::from(b & 7), rsp);
        n += 1;
        rsp += 8;
        p = q + 1;
    }
    let sai = |alvo: u64| {
        let r = alvo.wrapping_sub(base);
        r < f.inicio.into()
            || r >= f.fim.into()
            || r == f.inicio.into() && d.opcoes & ENCADEADA == 0
    };
    let termina = match (byte(p), byte(p + 1)) {
        (0xc3, _) | (0xf3, 0xc3) | (0xc2, _) => true,
        (0xeb, _) => sai((p + 2).wrapping_add_signed(curto(p + 1))),
        (0xe9, _) => sai((p + 5).wrapping_add_signed(inteiro(p + 1).into())),
        (0xff, 0x25) => true,
        (0x48..=0x4f, 0xff) => byte(p + 2) == 0x25 || byte(p + 2) & 0xf8 == 0xe0,
        _ => false,
    };
    if !termina {
        return false;
    }
    for (r, onde) in &tirados[..n] {
        // SAFETY: a pilha é legível, garantido por quem chama.
        c.gerais[*r] = unsafe { ler(*onde) };
        l[16 + r] = *onde;
    }
    // SAFETY: idem.
    c.rip = unsafe { ler(rsp) };
    c.gerais[RSP] = rsp + 8;
    true
}

/// Resultado de sair de uma função.
pub struct Saida {
    /// Função que trata exceções nesse quadro e os dados dela.
    pub tratador: Option<(u64, u64)>,
    pub quadro: u64,
}

/// Transforma o contexto no de quem chamou a função. `tipo` escolhe os tratadores que interessam:
/// 1 para exceção, 2 para finalização.
///
/// # Safety
/// `f` precisa descrever o código em `rip`, e a pilha do contexto precisa ser legível.
pub unsafe fn sair(
    tipo: u32,
    base: u64,
    rip: u64,
    f: Funcao,
    c: &mut Contexto,
    l: &mut Lugares,
) -> Saida {
    // SAFETY: as leituras seguem as tabelas da imagem e a pilha, garantidas por quem chama.
    unsafe {
        let mut f = direta(base, f);
        let mut d = Dados::da_funcao(base, f);
        let posicao = rip.wrapping_sub(base + u64::from(f.inicio));
        let no_prologo = posicao < d.prologo.into();
        let mut quadro = c.gerais[RSP];
        if d.registrador != 0 {
            // Durante o prólogo, o quadro só vale depois da instrução que o define.
            let mut definido = !no_prologo || d.opcoes & ENCADEADA != 0;
            let mut i = 0;
            while !definido && i < d.codigos.into() {
                let [quando, op] = d.codigo(i).to_le_bytes();
                definido = op & 15 == 3 && posicao >= quando.into();
                i += ocupa(op & 15, op >> 4);
            }
            if definido {
                quadro = c.gerais[d.registrador].wrapping_sub(d.desvio);
            }
        }
        if !no_prologo && algum_codigo(base, d) && epilogo(base, rip, f, &d, c, l) {
            // Com registrador de quadro, vale o topo da pilha logo antes do retorno.
            if d.registrador != 0 {
                quadro = c.gerais[RSP] - 8;
            }
            return Saida {
                tratador: None,
                quadro,
            };
        }
        let mut maquina = false;
        loop {
            // Dentro do prólogo, só conta o que já foi executado. Vale também para a função mãe.
            let posicao = rip.wrapping_sub(base + u64::from(f.inicio));
            let limite = if posicao < d.prologo.into() {
                posicao
            } else {
                u64::MAX
            };
            let mut i = 0;
            while i < d.codigos.into() {
                let [quando, op] = d.codigo(i).to_le_bytes();
                let (op, info) = (op & 15, op >> 4);
                let tamanho = ocupa(op, info);
                if u64::from(quando) <= limite {
                    let curto = || u64::from(d.codigo(i + 1));
                    let longo = || u64::from(d.codigo(i + 1)) | u64::from(d.codigo(i + 2)) << 16;
                    let r = usize::from(info);
                    let rsp = c.gerais[RSP];
                    match op {
                        0 => {
                            c.gerais[r] = ler(rsp);
                            l[16 + r] = rsp;
                            c.gerais[RSP] = rsp + 8;
                        }
                        1 if info == 0 => c.gerais[RSP] += curto() * 8,
                        1 => c.gerais[RSP] += longo(),
                        2 => c.gerais[RSP] += u64::from(info) * 8 + 8,
                        3 => c.gerais[RSP] = c.gerais[d.registrador].wrapping_sub(d.desvio),
                        4 | 5 => {
                            let onde = quadro + if op == 4 { curto() * 8 } else { longo() };
                            c.gerais[r] = ler(onde);
                            // Observado: a forma longa não informa o lugar.
                            if op == 4 {
                                l[16 + r] = onde;
                            }
                        }
                        8 | 9 => {
                            let onde = quadro + if op == 8 { curto() * 16 } else { longo() };
                            c.xmm[r] = ler(onde);
                            l[r] = onde;
                        }
                        10 => {
                            // Quadro posto pelo processador, com ou sem código de erro.
                            let onde = rsp + if info != 0 { 8 } else { 0 };
                            c.rip = ler(onde);
                            c.gerais[RSP] = ler(onde + 24);
                            maquina = true;
                        }
                        _ => {}
                    }
                }
                i += tamanho;
            }
            if d.opcoes & ENCADEADA == 0 {
                break;
            }
            f = direta(base, ler(d.depois()));
            d = Dados::da_funcao(base, f);
        }
        if !maquina {
            let rsp = c.gerais[RSP];
            c.rip = ler(rsp);
            c.gerais[RSP] = rsp + 8;
        }
        // Conta o prólogo da última função da cadeia, que é a dona do tratador.
        let no_prologo = rip.wrapping_sub(base + u64::from(f.inicio)) < d.prologo.into();
        let tratador = (!no_prologo && u32::from(d.opcoes) & tipo != 0).then(|| {
            let onde = d.depois();
            (base + u64::from(ler::<u32>(onde)), onde + 4)
        });
        Saida { tratador, quadro }
    }
}
