//! Leitor de códigos de barras de uma dimensão (EAN-13, EAN-8, UPC-A e Code 128), local.
//! Lê várias linhas e colunas do quadro, nos dois sentidos, e só aceita um código cujo dígito
//! de conferência bate e que apareceu igual em pelo menos duas linhas.

use crate::quadro::Gray;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Ean13,
    Ean8,
    UpcA,
    Code128,
}

impl Tipo {
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Ean13 => "EAN-13",
            Tipo::Ean8 => "EAN-8",
            Tipo::UpcA => "UPC-A",
            Tipo::Code128 => "Code 128",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lido {
    pub tipo: Tipo,
    pub texto: String,
    pub cantos: [(f32, f32); 4],
}

/// Larguras (espaço, barra, espaço, barra) dos dígitos do conjunto L do EAN.
pub const EAN_L: [[u8; 4]; 10] = [
    [3, 2, 1, 1],
    [2, 2, 2, 1],
    [2, 1, 2, 2],
    [1, 4, 1, 1],
    [1, 1, 3, 2],
    [1, 2, 3, 1],
    [1, 1, 1, 4],
    [1, 3, 1, 2],
    [1, 2, 1, 3],
    [3, 1, 1, 2],
];

/// Quais dos seis dígitos da esquerda usam o conjunto G, para cada primeiro dígito do EAN-13.
pub const EAN_PARIDADE: [u8; 10] =
    [0b000000, 0b001011, 0b001101, 0b001110, 0b010011, 0b011001, 0b011100, 0b010101, 0b010110, 0b011010];

/// Larguras dos símbolos 0 a 105 do Code 128 (o 106, de parada, tem sete).
pub const C128: [&[u8; 6]; 106] = [
    b"212222", b"222122", b"222221", b"121223", b"121322", b"131222", b"122213", b"122312", b"132212", b"221213",
    b"221312", b"231212", b"112232", b"122132", b"122231", b"113222", b"123122", b"123221", b"223211", b"221132",
    b"221231", b"213212", b"223112", b"312131", b"311222", b"321122", b"321221", b"312212", b"322112", b"322211",
    b"212123", b"212321", b"232121", b"111323", b"131123", b"131321", b"112313", b"132113", b"132311", b"211313",
    b"231113", b"231311", b"112133", b"112331", b"132131", b"113123", b"113321", b"133121", b"313121", b"211331",
    b"231131", b"213113", b"213311", b"213131", b"311123", b"311321", b"331121", b"312113", b"312311", b"332111",
    b"314111", b"221411", b"431111", b"111224", b"111422", b"121124", b"121421", b"141122", b"141221", b"112214",
    b"112412", b"122114", b"122411", b"142112", b"142211", b"241211", b"221114", b"413111", b"241112", b"134111",
    b"111242", b"121142", b"121241", b"114212", b"124112", b"124211", b"411212", b"421112", b"421211", b"212141",
    b"214121", b"412121", b"111143", b"111341", b"131141", b"114113", b"114311", b"411113", b"411311", b"113141",
    b"114131", b"311141", b"411131", b"211412", b"211214", b"211232",
];

const C128_FIM: [u8; 7] = [2, 3, 3, 1, 1, 1, 2];

/// Dígito de conferência do EAN/UPC para os dígitos anteriores a ele.
pub fn digito_ean(d: &[u8]) -> u8 {
    let s: u32 = d.iter().rev().enumerate().map(|(i, v)| *v as u32 * if i % 2 == 0 { 3 } else { 1 }).sum();
    ((10 - s % 10) % 10) as u8
}

/// Faixas alternadas (a primeira é clara) de uma linha: largura e começo de cada uma.
struct Faixas {
    larg: Vec<f32>,
    ini: Vec<f32>,
}

fn faixas(linha: &[f32], janela: usize) -> Faixas {
    let n = linha.len();
    let mut acum = vec![0f32; n + 1];
    for (i, v) in linha.iter().enumerate() {
        acum[i + 1] = acum[i] + v;
    }
    // Limiar: a média da vizinhança (luz desigual não atrapalha), um pouco abaixo.
    let limiar = |i: usize| {
        let (a, b) = (i.saturating_sub(janela), (i + janela + 1).min(n));
        (acum[b] - acum[a]) / (b - a) as f32 - 6.0
    };
    let mut ini = vec![0f32];
    let mut escuro = false;
    let mut antes = linha[0] - limiar(0);
    for i in 1..n {
        let d = linha[i] - limiar(i);
        if (d < 0.0) != escuro {
            // Fração de ponto onde a linha cruza o limiar.
            let t = if (d - antes).abs() > 1e-3 { (antes / (antes - d)).clamp(0.0, 1.0) } else { 0.5 };
            ini.push(i as f32 - 1.0 + t + 0.5);
            escuro = !escuro;
        }
        antes = d;
    }
    let larg = (0..ini.len()).map(|i| ini.get(i + 1).copied().unwrap_or(n as f32) - ini[i]).collect();
    Faixas { larg, ini }
}

/// Compara as larguras medidas com um padrão; devolve o erro em módulos.
fn erro(l: &[f32], padrao: impl Iterator<Item = u8>, total: f32) -> f32 {
    let e = total / l.iter().sum::<f32>().max(0.1);
    let mut pior = 0f32;
    let mut soma = 0f32;
    for (a, b) in l.iter().zip(padrao) {
        let d = (a * e - b as f32).abs();
        pior = pior.max(d);
        soma += d;
    }
    if pior > 0.75 { 99.0 } else { soma }
}

/// Dígito do EAN e se é do conjunto G (espelhado).
fn digito(l: &[f32]) -> Option<(u8, bool)> {
    let mut m = (1.7f32, 0, false);
    for (d, p) in EAN_L.iter().enumerate() {
        let e = erro(l, p.iter().copied(), 7.0);
        if e < m.0 {
            m = (e, d as u8, false);
        }
        let e = erro(l, p.iter().rev().copied(), 7.0);
        if e < m.0 {
            m = (e, d as u8, true);
        }
    }
    (m.0 < 1.7).then_some((m.1, m.2))
}

/// Lê um EAN que começa na faixa escura `i`; devolve o tipo, o texto e quantas faixas usou.
fn ean(l: &[f32], i: usize, lado: usize) -> Option<(Tipo, String, usize)> {
    let total = 3 + lado * 4 + 5 + lado * 4 + 3;
    if i == 0 || i + total > l.len() {
        return None;
    }
    let f = &l[i..i + total];
    let modulo = f.iter().sum::<f32>() / (lado * 14 + 11) as f32;
    let guarda = |g: &[f32]| g.iter().all(|x| (x / modulo - 1.0).abs() < 0.65);
    let meio = 3 + lado * 4;
    if modulo < 0.8 || l[i - 1] < modulo * 3.0 || !guarda(&f[..3]) || !guarda(&f[meio..meio + 5]) || !guarda(&f[total - 3..]) {
        return None;
    }
    let mut dig = Vec::with_capacity(13);
    let mut par = 0u8;
    for k in 0..lado {
        let (d, g) = digito(&f[3 + k * 4..7 + k * 4])?;
        par = par << 1 | g as u8;
        dig.push(d);
    }
    for k in 0..lado {
        // À direita as cores se invertem: o padrão é o mesmo do conjunto L.
        let (d, g) = digito(&f[meio + 5 + k * 4..meio + 9 + k * 4])?;
        if g {
            return None;
        }
        dig.push(d);
    }
    let tipo = if lado == 6 {
        dig.insert(0, EAN_PARIDADE.iter().position(|p| *p == par)? as u8);
        if dig[0] == 0 { Tipo::UpcA } else { Tipo::Ean13 }
    } else if par == 0 {
        Tipo::Ean8
    } else {
        return None;
    };
    let (ultimo, resto) = dig.split_last()?;
    if digito_ean(resto) != *ultimo {
        return None;
    }
    let texto: String = dig.iter().skip((tipo == Tipo::UpcA) as usize).map(|d| (b'0' + d) as char).collect();
    Some((tipo, texto, total))
}

fn code128(l: &[f32], i: usize) -> Option<(Tipo, String, usize)> {
    let simbolo = |p: usize| -> Option<usize> {
        let f = l.get(p..p + 6)?;
        let (mut m, mut q) = (1.9f32, None);
        for (v, s) in C128.iter().enumerate() {
            let e = erro(f, s.iter().map(|c| c - b'0'), 11.0);
            if e < m {
                (m, q) = (e, Some(v));
            }
        }
        q
    };
    if i == 0 {
        return None;
    }
    let comeco = simbolo(i)?;
    let modulo = l[i..i + 6].iter().sum::<f32>() / 11.0;
    if comeco < 103 || modulo < 0.8 || l[i - 1] < modulo * 3.0 {
        return None;
    }
    let mut vals = vec![comeco];
    let mut p = i + 6;
    loop {
        if let Some(f) = l.get(p..p + 7)
            && erro(f, C128_FIM.into_iter(), 13.0) < 1.9
        {
            break;
        }
        // Um símbolo não pode mudar de tamanho de repente.
        let v = simbolo(p)?;
        let m = l[p..p + 6].iter().sum::<f32>() / 11.0;
        if v >= 103 || !(0.7..1.4).contains(&(m / modulo)) || vals.len() > 80 {
            return None;
        }
        vals.push(v);
        p += 6;
    }
    let conf = vals.pop()?;
    if vals.len() < 2 || vals.iter().enumerate().map(|(k, v)| v * k.max(1)).sum::<usize>() % 103 != conf {
        return None;
    }
    let mut conj = comeco - 103; // 0 = A, 1 = B, 2 = C
    let mut troca = false;
    let mut t = String::new();
    for v in &vals[1..] {
        let c = if std::mem::take(&mut troca) { 1 - conj } else { conj };
        match (c, *v) {
            (2, v @ 0..=99) => t += &format!("{v:02}"),
            (2, 100) => conj = 1,
            (_, 101) => conj = 0,
            (0 | 1, 99) => conj = 2,
            (0, 100) => conj = 1,
            (0 | 1, 98) => troca = true,
            (0, v @ 0..=63) | (1, v @ 0..=95) => t.push((v as u8 + 32) as char),
            (0, v @ 64..=95) => t.push((v as u8 - 64) as char),
            _ => {} // FNC1 a FNC4: não são texto
        }
    }
    (!t.is_empty()).then_some((Tipo::Code128, t, p + 7 - i))
}

type Achado = (Tipo, String, f32, f32);

fn ler_linha(linha: &[f32]) -> Option<Achado> {
    let n = linha.len();
    for janela in [n / 24, n / 10] {
        let f = faixas(linha, janela.max(8));
        if f.larg.len() < 24 {
            continue;
        }
        let fim_de = |k: usize| f.ini.get(k).copied().unwrap_or(n as f32);
        for inverso in [false, true] {
            // No sentido contrário, a faixa 0 tem de continuar sendo clara.
            let l: Vec<f32> = if inverso { f.larg.iter().rev().copied().collect() } else { f.larg.clone() };
            let par = (inverso && f.larg.len() % 2 == 0) as usize;
            for i in (1..l.len()).step_by(2) {
                let i = i - par;
                let r = ean(&l, i, 6).or_else(|| ean(&l, i, 4)).or_else(|| code128(&l, i));
                if let Some((t, s, usadas)) = r {
                    let (a, b) = if inverso {
                        (f.ini[l.len() - i - usadas], fim_de(l.len() - i))
                    } else {
                        (f.ini[i], fim_de(i + usadas))
                    };
                    return Some((t, s, a / n as f32, b / n as f32));
                }
            }
        }
    }
    None
}

/// Procura um código de barras no quadro.
pub fn decodificar(g: &Gray) -> Option<Lido> {
    let (w, h) = (g.width, g.height);
    if w < 80 || h < 24 || g.data.len() < w * h {
        return None;
    }
    let le = |x: usize, y: usize| g.data[y * w + x] as f32;
    for deitado in [true, false] {
        let (comp, larg) = if deitado { (w, h) } else { (h, w) };
        let mut votos: Vec<(Tipo, String, usize, [f32; 4])> = Vec::new();
        const LINHAS: usize = 31;
        for k in 1..=LINHAS {
            let p = (k * larg / (LINHAS + 1)).clamp(1, larg - 2);
            let linha: Vec<f32> = (0..comp)
                .map(|i| if deitado { le(i, p - 1) + le(i, p) + le(i, p + 1) } else { le(p - 1, i) + le(p, i) + le(p + 1, i) } / 3.0)
                .collect();
            let Some((t, s, a, b)) = ler_linha(&linha) else { continue };
            let q = p as f32 / larg as f32;
            match votos.iter_mut().find(|v| v.0 == t && v.1 == s) {
                Some(v) => {
                    v.2 += 1;
                    v.3 = [v.3[0].min(a), v.3[1].max(b), v.3[2].min(q), v.3[3].max(q)];
                }
                None => votos.push((t, s, 1, [a, b, q, q])),
            }
        }
        if let Some((tipo, texto, _, [a, b, c, d])) = votos.into_iter().filter(|v| v.2 >= 2).max_by_key(|v| v.2) {
            let cantos = if deitado { [(a, c), (b, c), (b, d), (a, d)] } else { [(c, a), (d, a), (d, b), (c, b)] };
            return Some(Lido { tipo, texto, cantos });
        }
    }
    None
}

/// Módulos (`true` = barra) de um EAN-13, EAN-8 ou Code 128 B. Usado só pela câmera de teste e
/// pelos testes automáticos.
pub fn desenhar(tipo: Tipo, texto: &str) -> Vec<bool> {
    let mut v = Vec::new();
    let mut escuro = false;
    let mut faixa = |v: &mut Vec<bool>, n: u8| {
        v.extend(std::iter::repeat_n(escuro, n as usize));
        escuro = !escuro;
    };
    faixa(&mut v, 10);
    if tipo == Tipo::Code128 {
        let mut vals = vec![104usize];
        vals.extend(texto.bytes().map(|b| b.saturating_sub(32) as usize));
        vals.push(vals.iter().enumerate().map(|(k, x)| x * k.max(1)).sum::<usize>() % 103);
        for s in vals {
            C128[s].iter().for_each(|c| faixa(&mut v, c - b'0'));
        }
        C128_FIM.into_iter().for_each(|c| faixa(&mut v, c));
    } else {
        let mut d: Vec<u8> = texto.bytes().map(|b| b.wrapping_sub(b'0') % 10).collect();
        if tipo == Tipo::UpcA {
            d.insert(0, 0);
        }
        let (par, resto) = if tipo == Tipo::Ean8 { (0, &d[..]) } else { (EAN_PARIDADE[d[0] as usize], &d[1..]) };
        let lado = resto.len() / 2;
        (0..3).for_each(|_| faixa(&mut v, 1));
        for (i, x) in resto.iter().enumerate() {
            if i == lado {
                (0..5).for_each(|_| faixa(&mut v, 1));
            }
            let g = i < lado && par >> (lado - 1 - i) & 1 == 1;
            for k in 0..4 {
                faixa(&mut v, EAN_L[*x as usize][if g { 3 - k } else { k }]);
            }
        }
        (0..3).for_each(|_| faixa(&mut v, 1));
    }
    faixa(&mut v, 10);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Desenha o código com `m` pontos por módulo, luz desigual e um pouco de desfoque.
    fn imagem(tipo: Tipo, texto: &str, m: f32, em_pe: bool, inverso: bool) -> Gray {
        let mut mods = desenhar(tipo, texto);
        if inverso {
            mods.reverse();
        }
        let comp = (mods.len() as f32 * m) as usize + 120;
        let larg = 120;
        let (w, h) = if em_pe { (larg, comp) } else { (comp, larg) };
        let cor = |i: f32| {
            let k = (i - 60.0) / m;
            if k >= 0.0 && (k as usize) < mods.len() && mods[k as usize] { 45.0 } else { 215.0 }
        };
        let mut data = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let (i, p) = if em_pe { (y, x) } else { (x, y) };
                let v = if (20..100).contains(&p) {
                    (0..8).map(|s| cor(i as f32 - 0.35 + s as f32 * 0.24)).sum::<f32>() / 8.0
                } else {
                    215.0
                };
                let luz = 0.6 + 0.4 * i as f32 / comp as f32;
                data[y * w + x] = (v * luz + ((x * 7 + y * 13) % 5) as f32) as u8;
            }
        }
        Gray { width: w, height: h, data }
    }

    #[test]
    fn tabelas_certas() {
        for p in EAN_L {
            assert_eq!(p.iter().sum::<u8>(), 7);
        }
        let mut vistos = std::collections::HashSet::new();
        for s in C128 {
            assert_eq!(s.iter().map(|c| (c - b'0') as u32).sum::<u32>(), 11);
            // Barras somam sempre um número par de módulos.
            assert_eq!(s.iter().step_by(2).map(|c| (c - b'0') as u32).sum::<u32>() % 2, 0);
            assert!(vistos.insert(*s));
        }
        assert_eq!(digito_ean(&[7, 8, 9, 1, 0, 0, 0, 3, 1, 5, 5, 0]), 7);
        assert_eq!(digito_ean(&[4, 0, 0, 6, 3, 8, 1, 3, 3, 3, 9, 3]), 1);
    }

    #[test]
    fn le_cada_tipo_em_varios_tamanhos_e_sentidos() {
        for (t, s) in [
            (Tipo::Ean13, "7891000315507"),
            (Tipo::Ean13, "4006381333931"),
            (Tipo::Ean8, "96385074"),
            (Tipo::UpcA, "036000291452"),
            (Tipo::Code128, "PEDIDO-2026/ab 12"),
        ] {
            for m in [2.0, 3.3] {
                for (pe, inv) in [(false, false), (false, true), (true, false), (true, true)] {
                    let r = decodificar(&imagem(t, s, m, pe, inv)).unwrap_or_else(|| panic!("{s} {m} {pe} {inv}"));
                    assert_eq!((r.tipo, r.texto.as_str()), (t, s));
                    assert!(r.cantos.iter().all(|c| (0.0..=1.0).contains(&c.0) && (0.0..=1.0).contains(&c.1)));
                }
            }
        }
    }

    #[test]
    fn code128_com_conjunto_c() {
        // Começo C (105), 12, 34, troca para B (100), "X".
        let mut vals = vec![105usize, 12, 34, 100, (b'X' - 32) as usize];
        vals.push(vals.iter().enumerate().map(|(k, x)| x * k.max(1)).sum::<usize>() % 103);
        let mut l = vec![20.0f32];
        for v in vals {
            l.extend(C128[v].iter().map(|c| (c - b'0') as f32 * 2.0));
        }
        l.extend(C128_FIM.iter().map(|c| *c as f32 * 2.0));
        l.push(20.0);
        assert_eq!(code128(&l, 1).map(|r| r.1).as_deref(), Some("1234X"));
    }

    #[test]
    fn nao_inventa_codigo() {
        assert_eq!(decodificar(&crate::quadro::testes::textura(640, 360).cinza(640)), None);
        // Dígito de conferência errado: recusa.
        assert_eq!(decodificar(&imagem(Tipo::Ean13, "7891000315501", 3.0, false, false)), None);
    }
}
