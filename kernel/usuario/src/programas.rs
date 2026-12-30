//! Programas PE inventados, iguais no comparador do Windows e nos testes dentro do kernel.
//! Nenhum deles é feito para rodar: só para ser posto na memória.

/// Tamanho que cabe qualquer um deles.
pub const MAIOR: usize = 0x2_0000;
/// A partir daqui, um campo do arquivo é estragado.
pub const RUINS: u64 = 1000;

const LER: u32 = 1 << 30;
const GRAVAR: u32 = 1 << 31;
const EXECUTAR: u32 = 1 << 29;
const DIVIDIR: u32 = 1 << 28;

struct Escritor<'a>(&'a mut [u8]);

impl Escritor<'_> {
    fn por(&mut self, p: usize, v: u64, n: usize) {
        self.0[p..p + n].copy_from_slice(&v.to_le_bytes()[..n]);
    }
}

fn sorte(v: &mut u64, n: u64) -> u64 {
    *v ^= *v << 13;
    *v ^= *v >> 7;
    *v ^= *v << 17;
    (*v >> 20) % n
}

fn acima(v: usize, n: usize) -> usize {
    v.div_ceil(n) * n
}

/// Escreve o programa `n` em `b`, que começa zerado, e devolve o tamanho. `cheio` põe algo nas
/// seções; sem ele, executar qualquer página encontra só zeros.
pub fn programa(n: u64, cheio: bool, b: &mut [u8]) -> usize {
    let s = &mut (n.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    (0..4).for_each(|_| _ = sorte(s, 2));
    let qual = n % RUINS;
    let curta = qual == 3 || qual > 3 && sorte(s, 6) == 0;
    // Alinhamento na memória e no arquivo.
    let (na_memoria, no_arquivo) = match qual {
        0 | 3 => (0x1000, 0x200),
        1 => (0x2000, 0x200),
        2 => (0x200, 0x200),
        _ => [(0x1000, 0x200), (0x1000, 0x200), (0x1000, 0x1000), (0x1000, 0x400), (0x2000, 0x200), (0x200, 0x200), (0x400, 0x400)][sorte(s, 7) as usize],
    };
    let tudo = [LER | EXECUTAR, LER | GRAVAR, LER, LER | GRAVAR | EXECUTAR, LER | GRAVAR, LER | GRAVAR | DIVIDIR, 0, EXECUTAR, GRAVAR];
    let secoes = if qual == 0 { tudo.len() } else { 1 + sorte(s, 6) as usize };
    let inicio = if qual > 3 { [0x40, 0x48, 0x80][sorte(s, 3) as usize] } else { 0x40 };
    let opcional = if curta { 224 } else { 240 };
    let tabela = inicio + 24 + opcional;
    let minimo = acima(tabela + 40 * (secoes + 1), no_arquivo);
    let cabecalho = if qual > 3 && sorte(s, 5) == 0 { minimo + no_arquivo * sorte(s, 12) as usize } else { minimo };
    let base: u64 = if curta { 0x1000_0000 } else { 0x1_8000_0000 };
    let movel = qual == 0 || qual > 3 && sorte(s, 2) == 0;

    let mut w = Escritor(b);
    let (mut virtual_, mut arquivo) = (acima(cabecalho, na_memoria), cabecalho);
    let baixo = na_memoria < 0x1000;
    let mut gravavel = 0;
    for i in 0..=secoes {
        let relocar = i == secoes;
        let marcas = if relocar { LER } else if qual == 0 { tudo[i] } else {
            // Sem nenhum acesso, só no programa 0: o Windows deixa ler se outra visão usar a página.
            (1 + sorte(s, 7) as u32) << 29 | if sorte(s, 4) == 0 { DIVIDIR } else { 0 }
        };
        let tamanho = if relocar { 0x100 } else if qual == 0 { [0x1100, 0x1800, 0x100, 0x10, 0x2000, 0x10, 0x10, 0x10, 0x10][i] } else { 1 + sorte(s, 0x2800) as usize };
        let bytes = match qual {
            _ if relocar => no_arquivo.max(0x200),
            0 => [0x400, 0x200, 0x200, 0x200, 0, 0x200, 0x200, 0x200, 0x200][i],
            // Aqui o arquivo e a memória têm a mesma forma.
            _ if baixo => acima(tamanho, na_memoria),
            _ => (sorte(s, tamanho as u64 / no_arquivo as u64 + 2) as usize) * no_arquivo,
        };
        let c = tabela + 40 * i;
        w.0[c..c + 2].copy_from_slice(&[b'.', b'a' + i as u8]);
        for (p, v) in [(8, tamanho), (12, virtual_), (16, bytes), (20, if bytes == 0 { 0 } else { arquivo }), (36, marcas as usize)] {
            w.por(c + p, v as u64, 4);
        }
        if cheio && !relocar {
            w.0[arquivo..arquivo + bytes].iter_mut().enumerate().for_each(|(k, b)| *b = (k * 7 + i * 31 + 1) as u8);
        }
        if bytes > 0 && !relocar && gravavel == 0 {
            gravavel = virtual_;
        }
        if relocar {
            w.por(inicio + 24 + if curta { 96 } else { 112 } + 40, virtual_ as u64, 4);
            w.por(inicio + 24 + if curta { 96 } else { 112 } + 44, 16, 4);
            // Um acerto em 0x10 e, às vezes, outro que passa para a página seguinte.
            w.por(arquivo, (gravavel / 0x1000 * 0x1000) as u64, 4);
            w.por(arquivo + 4, 16, 4);
            let tipo = if curta { 0x3000 } else { 0xa000 };
            let segundo = if sorte(s, 3) == 0 { 0xffc } else { 0x20 };
            for (k, onde) in [gravavel % 0x1000 + 0x10, segundo].iter().enumerate() {
                let i = if *onde < 0x1000 && (gravavel >= 0x1000 || *onde >= cabecalho) { tipo | *onde } else { 0 };
                w.por(arquivo + 8 + 2 * k, i as u64, 2);
            }
        }
        // Às vezes a seção ocupa bem mais na memória do que no arquivo.
        let tamanho = if qual > 3 && !relocar && !baixo && sorte(s, 8) == 0 { tamanho + 0x1_2000 } else { tamanho };
        w.por(c + 8, tamanho as u64, 4);
        virtual_ = acima(virtual_ + tamanho, na_memoria);
        arquivo += bytes;
    }
    let sobra = if qual > 3 && sorte(s, 4) == 0 { 0x3000 } else { 0 };
    let o = inicio + 24;
    let maquina = if curta { [0x14c, 0x1c4][(n / 7 % 2) as usize] } else { [0x8664, 0xaa64][(n / 7 % 2) as usize] };
    w.0[..2].copy_from_slice(b"MZ");
    w.0[inicio..inicio + 2].copy_from_slice(b"PE");
    for (p, v, k) in [
        (0x3c, inicio, 4), (inicio + 4, maquina, 2), (inicio + 6, secoes + 1, 2), (inicio + 20, opcional, 2),
        (inicio + 22, 0x2022, 2), (o, if curta { 0x10b } else { 0x20b }, 2), (o + 32, na_memoria, 4), (o + 36, no_arquivo, 4),
        (o + 40, 6, 2), (o + 48, 6, 2), (o + 56, virtual_ + sobra, 4), (o + 60, cabecalho, 4), (o + 68, 3, 2),
        (o + 70, if movel || n / 7 % 2 == 1 { 0x140 } else { 0x100 }, 2), (o + if curta { 92 } else { 108 }, 16, 4),
    ] {
        w.por(p, v as u64, k);
    }
    w.por(o + if curta { 28 } else { 24 }, base, if curta { 4 } else { 8 });
    if n < RUINS {
        return arquivo;
    }
    // Um campo estragado: posição, bytes e valor.
    let r = arquivo - no_arquivo.max(0x200);
    let secao = tabela + 40 * sorte(s, secoes as u64 + 1) as usize;
    let campos = [
        (0, 2), (0x3c, 4), (inicio, 4), (inicio + 4, 2), (inicio + 6, 2), (inicio + 22, 2), (o, 2), (o + 28, 4),
        (o + 32, 4), (o + 36, 4), (o + 56, 4), (o + 60, 4), (o + 70, 2), (o + if curta { 92 } else { 108 }, 4),
        (o + if curta { 96 } else { 112 } + 40, 4), (o + if curta { 96 } else { 112 } + 44, 4),
        (secao + 8, 4), (secao + 12, 4), (secao + 16, 4), (secao + 20, 4), (secao + 36, 4),
        (r, 4), (r + 4, 4), (r + 8, 2), (r + 10, 2),
    ];
    let (onde, k) = campos[sorte(s, campos.len() as u64) as usize];
    let antes = (0..k).rev().fold(0, |v, i| v << 8 | u64::from(w.0[onde + i]));
    let novo = match sorte(s, 10) {
        0 => 0,
        1 => antes + 1,
        2 => antes.wrapping_sub(1),
        3 => antes * 2,
        4 => antes / 2,
        5 => antes + 0x1000,
        6 => antes.wrapping_sub(0x1000),
        7 => antes ^ 1 << sorte(s, 8 * k as u64),
        8 => sorte(s, 0x8000),
        _ => antes + 0x200,
    };
    w.por(onde, novo, k);
    // Às vezes, em vez disso, falta o fim do arquivo.
    if sorte(s, 6) == 0 {
        w.por(onde, antes, k);
        return sorte(s, arquivo as u64 + 1) as usize;
    }
    arquivo
}
