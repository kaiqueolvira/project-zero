//! Conferência de assinaturas (spec B03): SHA-256 e RSA de 2048 bits.
//!
//! Fontes: FIPS 180-4 e RFC 8017, seção 8.2.2 (RSASSA-PKCS1-v1_5). Aqui só há contas com dados
//! públicos, então o tempo que elas levam não revela nada. Assinar fica fora do sistema.

/// Bytes de uma chave e de uma assinatura.
pub const TAMANHO: usize = 256;
const PARTES: usize = TAMANHO / 8;
type Numero = [u64; PARTES];

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 de um texto que chega aos pedaços.
pub struct Resumo {
    h: [u32; 8],
    bloco: [u8; 64],
    total: u64,
}

impl Default for Resumo {
    fn default() -> Self {
        let h = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
        ];
        Resumo { h, bloco: [0; 64], total: 0 }
    }
}

impl Resumo {
    pub fn juntar(&mut self, mut b: &[u8]) {
        while !b.is_empty() {
            let i = (self.total % 64) as usize;
            let n = b.len().min(64 - i);
            self.bloco[i..i + n].copy_from_slice(&b[..n]);
            self.total += n as u64;
            b = &b[n..];
            if i + n == 64 {
                self.misturar();
            }
        }
    }

    fn misturar(&mut self) {
        let mut w = [0u32; 64];
        for (w, b) in w.iter_mut().zip(self.bloco.as_chunks::<4>().0) {
            *w = u32::from_be_bytes(*b);
        }
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3;
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ b >> 10;
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for (w, k) in w.iter().zip(K) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = h.wrapping_add(s1).wrapping_add(e & f ^ !e & g).wrapping_add(k).wrapping_add(*w);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add(a & b ^ a & c ^ b & c);
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (x, y) in self.h.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *x = x.wrapping_add(y);
        }
    }

    pub fn acabar(mut self) -> [u8; 32] {
        let bits = self.total * 8;
        self.juntar(&[0x80]);
        while self.total % 64 != 56 {
            self.juntar(&[0]);
        }
        self.juntar(&bits.to_be_bytes());
        let mut r = [0; 32];
        r.as_chunks_mut::<4>().0.iter_mut().zip(self.h).for_each(|(r, h)| *r = h.to_be_bytes());
        r
    }
}

fn ler(b: &[u8; TAMANHO]) -> Numero {
    let mut n = [0; PARTES];
    n.iter_mut().rev().zip(b.as_chunks::<8>().0).for_each(|(n, b)| *n = u64::from_be_bytes(*b));
    n
}

fn menor(a: &Numero, b: &Numero) -> bool {
    a.iter().rev().lt(b.iter().rev())
}

/// `a - b`, sem o que faltar no fim.
fn tirar(a: &mut Numero, b: &Numero) {
    let mut falta = false;
    for (a, b) in a.iter_mut().zip(b) {
        let (x, f1) = a.overflowing_sub(*b);
        let (x, f2) = x.overflowing_sub(falta.into());
        (*a, falta) = (x, f1 | f2);
    }
}

/// Produto de Montgomery: `a * b / 2^2048`, módulo `n`. Os dois são menores que `n`.
fn vezes(a: &Numero, b: &Numero, n: &Numero, inverso: u64) -> Numero {
    let mut t = [0u64; PARTES + 2];
    let linha = |x: u64, y: &Numero, desce: bool, t: &mut [u64; PARTES + 2]| {
        let mut vai = 0u128;
        for (t, y) in t.iter_mut().zip(y) {
            let v = u128::from(*t) + u128::from(x) * u128::from(*y) + vai;
            (*t, vai) = (v as u64, v >> 64);
        }
        let v = u128::from(t[PARTES]) + vai;
        t[PARTES] = v as u64;
        t[PARTES + 1] += (v >> 64) as u64;
        if desce {
            t.copy_within(1.., 0);
            t[PARTES + 1] = 0;
        }
    };
    for x in a {
        linha(*x, b, false, &mut t);
        let m = t[0].wrapping_mul(inverso);
        linha(m, n, true, &mut t);
    }
    let mut r: Numero = t[..PARTES].try_into().expect("mesmo tamanho");
    if t[PARTES] != 0 || !menor(&r, n) {
        tirar(&mut r, n);
    }
    r
}

/// Confere a assinatura de um resumo. `chave` é o módulo; o expoente é sempre 65537.
pub fn conferir(chave: &[u8; TAMANHO], resumo: &[u8; 32], assinatura: &[u8; TAMANHO]) -> bool {
    let (n, s) = (ler(chave), ler(assinatura));
    // Uma chave de verdade é ímpar e usa os 2048 bits.
    if n[0] & 1 == 0 || n[PARTES - 1] >> 63 == 0 || !menor(&s, &n) {
        return false;
    }
    let mut inverso = 1u64;
    for _ in 0..6 {
        inverso = inverso.wrapping_mul(2u64.wrapping_sub(n[0].wrapping_mul(inverso)));
    }
    let inverso = inverso.wrapping_neg();
    // 2^4096 módulo n, dobrando a partir de 1.
    let mut r2 = [0; PARTES];
    r2[0] = 1;
    for _ in 0..2 * TAMANHO * 8 {
        let mut vai = 0;
        for x in &mut r2 {
            (*x, vai) = (*x << 1 | vai, *x >> 63);
        }
        if vai != 0 || !menor(&r2, &n) {
            tirar(&mut r2, &n);
        }
    }
    let base = vezes(&s, &r2, &n, inverso);
    let mut x = base;
    for _ in 0..16 {
        x = vezes(&x, &x, &n, inverso);
    }
    x = vezes(&x, &base, &n, inverso);
    let mut um = [0; PARTES];
    um[0] = 1;
    x = vezes(&x, &um, &n, inverso);

    // O bloco inteiro é refeito e comparado, em vez de interpretado: sobra nenhuma passa.
    const INICIO: [u8; 19] =
        [0x30, 0x31, 0x30, 0x0d, 6, 9, 0x60, 0x86, 0x48, 1, 0x65, 3, 4, 2, 1, 5, 0, 4, 0x20];
    let mut certo = [0xff; TAMANHO];
    (certo[0], certo[1]) = (0, 1);
    certo[TAMANHO - 52] = 0;
    certo[TAMANHO - 51..TAMANHO - 32].copy_from_slice(&INICIO);
    certo[TAMANHO - 32..].copy_from_slice(resumo);
    x == ler(&certo)
}

/// Resumo de um arquivo de boot. O caminho faz parte: um arquivo assinado não serve no lugar de
/// outro.
pub fn resumo_de_boot(caminho: &str, dados: &[u8]) -> [u8; 32] {
    let mut r = Resumo::default();
    r.juntar(b"Basculante boot 1\0");
    for b in caminho.bytes() {
        r.juntar(&[if b == b'/' { b'\\' } else { b.to_ascii_lowercase() }]);
    }
    r.juntar(&[0]);
    r.juntar(dados);
    r.acabar()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resumir(b: &[u8]) -> [u8; 32] {
        let mut r = Resumo::default();
        // Pedaços tortos.
        b.chunks(7).for_each(|p| r.juntar(p));
        r.acabar()
    }

    #[test]
    fn resumos_da_norma() {
        let hex = |t: &str| -> [u8; 32] {
            core::array::from_fn(|i| u8::from_str_radix(&t[i * 2..i * 2 + 2], 16).unwrap())
        };
        // Exemplos publicados pelo NIST para a FIPS 180-4.
        assert_eq!(resumir(b"abc"), hex("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        assert_eq!(resumir(b""), hex("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"));
        assert_eq!(
            resumir(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            hex("248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1")
        );
    }

    /// Feita com o OpenSSL por `testes/assinar.py amostra`, com uma chave jogada fora em seguida.
    const AMOSTRA: &[u8] = include_bytes!("assinatura.bin");

    #[test]
    fn assinatura_do_openssl() {
        let (chave, resto) = AMOSTRA.split_first_chunk::<TAMANHO>().unwrap();
        let (assinatura, dados) = resto.split_first_chunk::<TAMANHO>().unwrap();
        let resumo = resumo_de_boot("\\Bascula/KERNEL.elf", dados);
        assert!(conferir(chave, &resumo, assinatura));
        assert!(!conferir(chave, &resumo_de_boot("\\bascula\\boot.cfg", dados), assinatura));
        for i in 0..TAMANHO {
            let mut a = *assinatura;
            a[i] ^= 1 << (i % 8);
            assert!(!conferir(chave, &resumo, &a), "byte {i} da assinatura");
            let mut c = *chave;
            c[i] ^= 1 << (i % 8);
            assert!(!conferir(&c, &resumo, assinatura), "byte {i} da chave");
        }
        for i in 0..32 {
            let mut r = resumo;
            r[i] ^= 0x80;
            assert!(!conferir(chave, &r, assinatura));
        }
        assert!(!conferir(&[0xff; TAMANHO], &resumo, &[0; TAMANHO]));
        assert!(!conferir(chave, &resumo, &[0; TAMANHO]));
        assert!(!conferir(chave, &resumo, &[0xff; TAMANHO]));
    }
}
