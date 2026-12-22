/// Corrompe cópias de `base` a partir de `inicio` e entrega cada uma a `ler`, que não pode entrar em pânico.
pub fn corromper(base: &[u8], inicio: usize, ler: impl Fn(&[u8])) {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut sorteio = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    let rodadas = std::env::var("RODADAS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(20_000);
    for _ in 0..rodadas {
        let mut d = base.to_vec();
        for _ in 0..1 + sorteio() % 6 {
            let i = inicio + sorteio() % (d.len() - inicio);
            d[i] = match sorteio() % 4 {
                0 => 0xFF,
                1 => 0,
                2 => sorteio() as u8 % 8,
                _ => sorteio() as u8,
            };
        }
        d.truncate(d.len() - sorteio() % (d.len() / 8));
        ler(&d);
    }
}
