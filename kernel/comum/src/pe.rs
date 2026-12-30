//! Drivers no formato do Windows (spec D09): leitura e montagem de PE32+ para x86-64.
//!
//! Fonte: "PE Format", na documentação pública da Microsoft. Diferente do carregador dos programas
//! comuns, este roda no kernel, e por isso recusa tudo o que não entende.

use crate::PAGINA;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Erro {
    Curto,
    NaoEPe,
    /// Outro processador, outro formato ou outro uso que não driver.
    TipoNaoAceito,
    /// Seção torta, sobreposta ou fora da imagem.
    SecaoInvalida,
    GravavelEExecutavel,
    RealocacaoInvalida,
    ImportacaoInvalida,
    EntradaInvalida,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Secao {
    pub inicio: u32,
    pub paginas: u32,
    pub gravavel: bool,
    pub executavel: bool,
}

/// Uma função que o driver usa, e onde ele espera o endereço dela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Importada {
    pub modulo: String,
    pub nome: String,
    pub onde: u32,
}

#[derive(Debug)]
pub struct Imagem {
    /// Tudo no lugar, ainda para o endereço preferido.
    pub bytes: Vec<u8>,
    pub secoes: Vec<Secao>,
    pub entrada: u32,
    pub importadas: Vec<Importada>,
    preferido: u64,
    realocacoes: (usize, usize),
}

const MAIOR: usize = 16 << 20;
const MAXIMO_IMPORTADAS: usize = 1024;

fn campo<const N: usize>(b: &[u8], p: usize) -> Result<[u8; N], Erro> {
    let fim = p.checked_add(N).ok_or(Erro::Curto)?;
    b.get(p..fim).and_then(|s| s.try_into().ok()).ok_or(Erro::Curto)
}
fn u16_em(b: &[u8], p: usize) -> Result<usize, Erro> {
    campo(b, p).map(|c| u16::from_le_bytes(c).into())
}
fn u32_em(b: &[u8], p: usize) -> Result<usize, Erro> {
    campo(b, p).map(|c| u32::from_le_bytes(c) as usize)
}
fn u64_em(b: &[u8], p: usize) -> Result<u64, Erro> {
    campo(b, p).map(u64::from_le_bytes)
}

fn texto(b: &[u8], p: usize) -> Result<String, Erro> {
    let r = b.get(p..).ok_or(Erro::ImportacaoInvalida)?;
    let n = r.iter().take(256).position(|c| *c == 0).ok_or(Erro::ImportacaoInvalida)?;
    let certo = n > 0 && r[..n].iter().all(u8::is_ascii_graphic);
    let t = core::str::from_utf8(&r[..n]).ok().filter(|_| certo);
    t.map(String::from).ok_or(Erro::ImportacaoInvalida)
}

impl Imagem {
    pub fn ler(b: &[u8]) -> Result<Self, Erro> {
        let pe = u32_em(b, 0x3c)?;
        if campo::<2>(b, 0)? != *b"MZ" || pe > b.len() || campo::<4>(b, pe)? != *b"PE\0\0" {
            return Err(Erro::NaoEPe);
        }
        let op = pe + 24;
        let (maquina, total, tamanho_op, marcas) =
            (u16_em(b, pe + 4)?, u16_em(b, pe + 6)?, u16_em(b, pe + 20)?, u16_em(b, pe + 22)?);
        // Executável para x86-64, com realocações, e "nativo", como todo driver.
        let certo = maquina == 0x8664 && marcas & 2 != 0 && marcas & 1 == 0;
        if !certo || tamanho_op < 112 + 6 * 8 || u16_em(b, op)? != 0x20b || u16_em(b, op + 68)? != 1 {
            return Err(Erro::TipoNaoAceito);
        }
        let tamanho = u32_em(b, op + 56)?;
        let cabecalhos = u32_em(b, op + 60)?;
        if u32_em(b, op + 32)? != PAGINA as usize || tamanho > MAIOR || total == 0 || total > 96 {
            return Err(Erro::SecaoInvalida);
        }
        let tamanho = tamanho.next_multiple_of(PAGINA as usize);
        if cabecalhos > b.len() || cabecalhos > tamanho || u32_em(b, op + 108)? < 6 {
            return Err(Erro::Curto);
        }
        let mut bytes = alloc::vec![0; tamanho];
        bytes[..cabecalhos].copy_from_slice(&b[..cabecalhos]);
        let mut fim = cabecalhos.next_multiple_of(PAGINA as usize);
        let mut secoes = Vec::new();
        for i in 0..total {
            let s = op + tamanho_op + i * 40;
            let (na_memoria, inicio) = (u32_em(b, s + 8)?, u32_em(b, s + 12)?);
            let (no_arquivo, de) = (u32_em(b, s + 16)?, u32_em(b, s + 20)?);
            let marcas = u32_em(b, s + 36)?;
            let n = if na_memoria == 0 { no_arquivo } else { na_memoria };
            let acaba = inicio.checked_add(n).filter(|a| *a <= tamanho).ok_or(Erro::SecaoInvalida)?;
            if inicio < fim || !inicio.is_multiple_of(PAGINA as usize) {
                return Err(Erro::SecaoInvalida);
            }
            let (executavel, gravavel) = (marcas & 1 << 29 != 0, marcas & 1 << 31 != 0);
            if executavel && gravavel {
                return Err(Erro::GravavelEExecutavel);
            }
            let copiar = no_arquivo.min(n);
            let origem = de.checked_add(copiar).and_then(|f| b.get(de..f)).ok_or(Erro::Curto)?;
            bytes[inicio..inicio + copiar].copy_from_slice(origem);
            fim = acaba.next_multiple_of(PAGINA as usize);
            let paginas = ((fim - inicio) / PAGINA as usize) as u32;
            secoes.push(Secao { inicio: inicio as u32, paginas, gravavel, executavel });
        }
        let entrada = u32_em(b, op + 16)? as u32;
        if !dentro(&secoes, entrada, |s| s.executavel) {
            return Err(Erro::EntradaInvalida);
        }
        let pasta = |i: usize| Ok((u32_em(b, op + 112 + i * 8)?, u32_em(b, op + 116 + i * 8)?));
        let realocacoes = pasta(5)?;
        let importadas = importar(&bytes, pasta(1)?)?;
        Ok(Imagem { bytes, secoes, entrada, importadas, preferido: u64_em(b, op + 24)?, realocacoes })
    }

    /// Acerta os endereços para a imagem ficar em `base`.
    pub fn mudar_para(&mut self, base: u64) -> Result<(), Erro> {
        let diferenca = base.wrapping_sub(self.preferido);
        let (mut p, n) = self.realocacoes;
        let fim = p.checked_add(n).filter(|f| *f <= self.bytes.len()).ok_or(Erro::RealocacaoInvalida)?;
        if n == 0 && diferenca != 0 {
            return Err(Erro::RealocacaoInvalida);
        }
        while p < fim {
            let (pagina, bloco) = (u32_em(&self.bytes, p)?, u32_em(&self.bytes, p + 4)?);
            if bloco < 8 || !bloco.is_multiple_of(2) || p + bloco > fim {
                return Err(Erro::RealocacaoInvalida);
            }
            for i in (p + 8..p + bloco).step_by(2) {
                let v = u16_em(&self.bytes, i)?;
                match v >> 12 {
                    0 => {}
                    10 => {
                        let onde = pagina + (v & 0xfff);
                        let novo = u64_em(&self.bytes, onde)?.wrapping_add(diferenca);
                        self.bytes[onde..onde + 8].copy_from_slice(&novo.to_le_bytes());
                    }
                    _ => return Err(Erro::RealocacaoInvalida),
                }
            }
            p += bloco;
        }
        self.preferido = base;
        Ok(())
    }

    /// Põe o endereço de uma função importada. `onde` veio de `importadas`.
    pub fn ligar(&mut self, onde: u32, endereco: u64) {
        let i = onde as usize;
        self.bytes[i..i + 8].copy_from_slice(&endereco.to_le_bytes());
    }
}

fn dentro(secoes: &[Secao], e: u32, f: impl Fn(&Secao) -> bool) -> bool {
    secoes.iter().any(|s| f(s) && e >= s.inicio && (e - s.inicio) / (PAGINA as u32) < s.paginas)
}

fn importar(b: &[u8], (pasta, tamanho): (usize, usize)) -> Result<Vec<Importada>, Erro> {
    let mut r = Vec::new();
    if pasta == 0 || tamanho == 0 {
        return Ok(r);
    }
    for i in 0.. {
        let p = pasta + i * 20;
        let (nomes, modulo, lugares) = (u32_em(b, p)?, u32_em(b, p + 12)?, u32_em(b, p + 16)?);
        if modulo == 0 {
            break;
        }
        let modulo = texto(b, modulo)?.to_ascii_lowercase();
        let nomes = if nomes == 0 { lugares } else { nomes };
        for k in 0.. {
            let v = u64_em(b, nomes + k * 8)?;
            if v == 0 {
                break;
            }
            // Os drivers comuns importam por nome.
            if v >> 31 != 0 || r.len() == MAXIMO_IMPORTADAS {
                return Err(Erro::ImportacaoInvalida);
            }
            let onde = lugares + k * 8;
            campo::<8>(b, onde)?;
            r.push(Importada { modulo: modulo.clone(), nome: texto(b, v as usize + 2)?, onde: onde as u32 });
        }
    }
    Ok(r)
}

/// O que um pedaço de `DbgPrint` pede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Texto {
    /// Terminado em zero, de 8 ou de 16 bits.
    Curto,
    Largo,
    /// Estruturas com tamanho e endereço.
    ContadoCurto,
    ContadoLargo,
}

/// Escreve como `DbgPrint`. `proximo` dá o argumento seguinte e `ler` busca um texto.
/// Fonte: "Format specification syntax", na documentação da linguagem C da Microsoft.
pub fn formatar(modelo: &[u8], mut proximo: impl FnMut() -> u64, mut ler: impl FnMut(Texto, u64, usize) -> String) -> String {
    use core::fmt::Write;
    let mut s = String::new();
    let mut i = 0;
    let em = |i: usize| modelo.get(i).copied().unwrap_or(0);
    while i < modelo.len() {
        if em(i) != b'%' {
            let fim = modelo[i..].iter().position(|c| *c == b'%').map_or(modelo.len(), |n| i + n);
            s.push_str(&String::from_utf8_lossy(&modelo[i..fim]));
            i = fim;
            continue;
        }
        i += 1;
        let (mut esquerda, mut zeros, mut marca) = (false, false, false);
        loop {
            match em(i) {
                b'-' => esquerda = true,
                b'0' => zeros = true,
                b'#' => marca = true,
                b'+' | b' ' => {}
                _ => break,
            }
            i += 1;
        }
        let mut numero = |i: &mut usize| {
            if em(*i) == b'*' {
                *i += 1;
                return proximo() as u32 as usize;
            }
            let mut n = 0usize;
            while em(*i).is_ascii_digit() {
                n = n.saturating_mul(10).saturating_add(usize::from(em(*i) - b'0'));
                *i += 1;
            }
            n
        };
        let largura = numero(&mut i).min(512);
        let mut precisao = None;
        if em(i) == b'.' {
            i += 1;
            precisao = Some(numero(&mut i).min(512));
        }
        let (mut longo, mut largo, mut curto) = (false, false, 0);
        loop {
            let resto = &modelo[i.min(modelo.len())..];
            if resto.starts_with(b"I64") || resto.starts_with(b"I32") {
                longo = resto[1] == b'6';
                i += 3;
                continue;
            }
            match em(i) {
                b'l' if em(i + 1) == b'l' => {
                    longo = true;
                    i += 1;
                }
                b'l' | b'w' => largo = true,
                b'h' => curto += 1,
                b'z' | b'I' | b'j' | b't' => longo = true,
                _ => break,
            }
            i += 1;
        }
        let tipo = em(i);
        i += 1;
        let cortar = |v: u64| match (longo, curto) {
            (true, _) => v,
            (_, 0) => v & 0xffff_ffff,
            (_, 1) => v & 0xffff,
            _ => v & 0xff,
        };
        let mut t = String::new();
        let mut de_numero = true;
        let _ = match tipo {
            b'd' | b'i' => {
                let v = proximo();
                let v = match (longo, curto) {
                    (true, _) => v as i64,
                    (_, 0) => (v as i32).into(),
                    (_, 1) => (v as i16).into(),
                    _ => (v as i8).into(),
                };
                write!(t, "{v}")
            }
            b'u' => write!(t, "{}", cortar(proximo())),
            b'x' if marca => write!(t, "{:#x}", cortar(proximo())),
            b'x' => write!(t, "{:x}", cortar(proximo())),
            b'X' => write!(t, "{:X}", cortar(proximo())),
            b'o' => write!(t, "{:o}", cortar(proximo())),
            b'p' => write!(t, "{:016X}", proximo()),
            b'c' | b'C' => {
                de_numero = false;
                let v = proximo() as u16;
                let v = if tipo == b'C' || largo { v } else { v & 0xff };
                t.push(char::from_u32(v.into()).unwrap_or('?'));
                Ok(())
            }
            b's' | b'S' | b'Z' => {
                de_numero = false;
                let qual = match (tipo, largo) {
                    (b'Z', true) => Texto::ContadoLargo,
                    (b'Z', false) => Texto::ContadoCurto,
                    (b's', false) => Texto::Curto,
                    _ => Texto::Largo,
                };
                match proximo() {
                    0 => t.push_str("(null)"),
                    e => t = ler(qual, e, precisao.unwrap_or(512)),
                }
                Ok(())
            }
            b'%' => {
                s.push('%');
                continue;
            }
            // Pedido desconhecido: mostra a letra e não gasta argumento.
            c => {
                s.push('%');
                s.extend((c != 0).then_some(char::from(c)));
                continue;
            }
        };
        if de_numero {
            // A precisão de um número é o mínimo de dígitos.
            let sinal = usize::from(t.starts_with('-'));
            let falta = |n: usize| n.saturating_sub(t.len() - sinal);
            let n = match precisao {
                Some(p) => falta(p),
                None if zeros && !esquerda => falta(largura.saturating_sub(sinal)),
                None => 0,
            };
            t.insert_str(sinal, &"0".repeat(n));
        }
        let falta = " ".repeat(largura.saturating_sub(t.chars().count()));
        s += &if esquerda { t + &falta } else { falta + &t };
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um driver mínimo, montado campo a campo.
    fn modelo() -> Vec<u8> {
        let mut b = alloc::vec![0u8; 0x800];
        let mut p = |onde: usize, v: &[u8]| b[onde..onde + v.len()].copy_from_slice(v);
        let d = |v: u32| v.to_le_bytes();
        let w = |v: u16| v.to_le_bytes();
        p(0, b"MZ");
        p(0x3c, &d(0x80));
        p(0x80, b"PE\0\0");
        p(0x84, &w(0x8664));
        p(0x86, &w(2));
        p(0x94, &w(240));
        p(0x96, &w(0x22));
        let op = 0x98;
        p(op, &w(0x20b));
        p(op + 16, &d(0x1000));
        p(op + 24, &0x1_4000_0000u64.to_le_bytes());
        p(op + 32, &d(0x1000));
        p(op + 36, &d(0x200));
        p(op + 56, &d(0x3000));
        p(op + 60, &d(0x400));
        p(op + 68, &w(1));
        p(op + 108, &d(16));
        p(op + 120, &d(0x2000));
        p(op + 124, &d(40));
        p(op + 152, &d(0x2100));
        p(op + 156, &d(12));
        for (i, (inicio, de, marcas)) in [(0x1000, 0x400, 0x6000_0020u32), (0x2000, 0x600, 0xc000_0040)].iter().enumerate() {
            let s = op + 240 + i * 40;
            p(s + 8, &d(0x200));
            p(s + 12, &d(*inicio));
            p(s + 16, &d(0x200));
            p(s + 20, &d(*de));
            p(s + 36, &d(*marcas));
        }
        // Importa `DbgPrint` de `ntoskrnl.exe`.
        p(0x600, &d(0x2040));
        p(0x60c, &d(0x2060));
        p(0x610, &d(0x2050));
        p(0x640, &d(0x2080));
        p(0x650, &d(0x2080));
        p(0x660, b"NTOSKRNL.exe\0");
        p(0x682, b"DbgPrint\0");
        // Um endereço a acertar em 0x20c0.
        p(0x6c0, &0x1_4000_1010u64.to_le_bytes());
        p(0x700, &d(0x2000));
        p(0x704, &d(12));
        p(0x708, &w(10 << 12 | 0xc0));
        b
    }

    #[test]
    fn monta_e_liga() {
        let mut i = Imagem::ler(&modelo()).unwrap();
        assert_eq!(i.entrada, 0x1000);
        assert_eq!(i.importadas, [Importada { modulo: "ntoskrnl.exe".into(), nome: "DbgPrint".into(), onde: 0x2050 }]);
        i.mudar_para(0xffff_c040_0000_0000).unwrap();
        assert_eq!(u64_em(&i.bytes, 0x20c0), Ok(0xffff_c040_0000_1010));
        i.ligar(0x2050, 7);
        assert_eq!(u64_em(&i.bytes, 0x2050), Ok(7));
        assert_eq!(i.secoes[0], Secao { inicio: 0x1000, paginas: 1, gravavel: false, executavel: true });
    }

    #[test]
    fn recusa_sem_cair() {
        let certo = modelo();
        for n in 0..certo.len() {
            if let Ok(mut i) = Imagem::ler(&certo[..n]) {
                let _ = i.mudar_para(0x1000);
            }
        }
        // Cada byte dos cabeçalhos e das tabelas com valores extremos.
        for p in (0..0x190).chain(0x600..0x710) {
            for v in [0, 1, 0x7f, 0x80, 0xff] {
                let mut b = certo.clone();
                b[p] = v;
                if let Ok(mut i) = Imagem::ler(&b) {
                    let _ = i.mudar_para(0xffff_f800_0000_0000);
                }
            }
        }
        let com = |p: usize, v: &[u8]| {
            let mut b = certo.clone();
            b[p..p + v.len()].copy_from_slice(v);
            Imagem::ler(&b).err()
        };
        assert_eq!(com(0x98 + 68, &[3]), Some(Erro::TipoNaoAceito), "programa comum");
        assert_eq!(com(0x98 + 240 + 39, &[0xe0]), Some(Erro::GravavelEExecutavel));
        assert_eq!(com(0x98 + 16, &0x2000u32.to_le_bytes()), Some(Erro::EntradaInvalida));
        assert_eq!(com(0x98 + 240 + 40 + 12, &0x1000u32.to_le_bytes()), Some(Erro::SecaoInvalida));
    }

    #[test]
    fn dbgprint() {
        let f = |m: &str, a: &[u64]| {
            let mut a = a.iter();
            formatar(m.as_bytes(), || *a.next().unwrap(), |t, e, n| alloc::format!("<{t:?} {e} {n}>"))
        };
        assert_eq!(f("a %d %u %x%%", &[u64::MAX, 5, 255]), "a -1 5 ff%");
        assert_eq!(f("%08X|%-6d|%6d|%.3d", &[0xbeef, 12, 12, 7]), "0000BEEF|12    |    12|007");
        assert_eq!(f("%p %I64x %lld", &[1, 1 << 40, u64::MAX]), "0000000000000001 10000000000 -1");
        assert_eq!(f("%s %wZ %ws %S %Z", &[1, 2, 3, 4, 5]),
            "<Curto 1 512> <ContadoLargo 2 512> <Largo 3 512> <Largo 4 512> <ContadoCurto 5 512>");
        assert_eq!(f("%s %c %05d %", &[0, 65, -42i64 as u64]), "(null) A -0042 %");
        assert_eq!(f("%hhu %hx %*d", &[0x1ff, 0x12345, 4, 9]), "255 2345    9");
    }
}
