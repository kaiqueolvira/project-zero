//! Relatório de uma falha (spec K12), no formato público "minidump", que as ferramentas do Windows
//! abrem. Escreve em memória já separada: quem acabou de falhar não pode pedir mais.

/// Registradores, na ordem do processador: rax, rcx, rdx, rbx, rsp, rbp, rsi, rdi, r8 a r15.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Registradores {
    pub gerais: [u64; 16],
    pub rip: u64,
    pub indicadores: u64,
    pub cs: u16,
    pub ss: u16,
}

pub struct Falha<'a> {
    pub codigo: u32,
    /// Para falha de acesso: 0 leitura, 1 gravação, 8 execução; e o endereço.
    pub acesso: Option<(u64, u64)>,
    pub registradores: Registradores,
    pub thread: u32,
    pub processadores: u8,
    /// Segundos desde 1970.
    pub hora: u32,
    /// Nome, começo e tamanho do programa que falhou.
    pub modulo: (&'a str, u64, u32),
    /// Endereço e conteúdo da parte em uso da pilha.
    pub pilha: (u64, &'a [u8]),
    /// As últimas mensagens, em dois pedaços.
    pub texto: [&'a [u8]; 2],
}

/// Nosso, fora dos números reservados: os últimos acontecimentos, 32 bytes cada.
pub const EVENTOS: u32 = 0x1_0001;

const THREADS: u32 = 3;
const MODULOS: u32 = 4;
const MEMORIA: u32 = 5;
const EXCECAO: u32 = 6;
const SISTEMA: u32 = 7;
const COMENTARIO: u32 = 11;
const TIPOS: [u32; 7] = [THREADS, MODULOS, MEMORIA, EXCECAO, SISTEMA, COMENTARIO, EVENTOS];
const CONTEXTO: usize = 1232;

struct Saida<'a> {
    b: &'a mut [u8],
    n: usize,
}

impl Saida<'_> {
    fn por(&mut self, x: &[u8]) -> Option<usize> {
        let onde = self.n;
        self.b.get_mut(onde..onde + x.len())?.copy_from_slice(x);
        self.n += x.len();
        Some(onde)
    }
    fn n32(&mut self, v: &[u32]) -> Option<usize> {
        let onde = self.n;
        v.iter().try_for_each(|v| self.por(&v.to_le_bytes()).map(|_| ()))?;
        Some(onde)
    }
    fn n64(&mut self, v: u64) -> Option<usize> {
        self.por(&v.to_le_bytes())
    }
    fn alinhar(&mut self) -> Option<()> {
        while !self.n.is_multiple_of(16) {
            self.por(&[0])?;
        }
        Some(())
    }
    /// Texto em UTF-16 com um zero no fim. Devolve onde começa e quantos bytes tem, sem o zero.
    fn letras(&mut self, partes: &[&[u8]]) -> Option<(usize, usize)> {
        let onde = self.n;
        for p in partes {
            // O anel de mensagens pode começar no meio de uma letra.
            for t in p.utf8_chunks() {
                for l in t.valid().encode_utf16() {
                    self.por(&l.to_le_bytes())?;
                }
            }
        }
        let n = self.n - onde;
        self.por(&[0, 0])?;
        Some((onde, n))
    }
}

fn contexto(r: &Registradores) -> [u8; CONTEXTO] {
    let mut c = [0; CONTEXTO];
    let mut por = |onde: usize, b: &[u8]| c[onde..onde + b.len()].copy_from_slice(b);
    // Registradores de controle, segmentos e inteiros, em x64.
    por(0x30, &0x10_0007u32.to_le_bytes());
    por(0x38, &r.cs.to_le_bytes());
    por(0x42, &r.ss.to_le_bytes());
    por(0x44, &(r.indicadores as u32).to_le_bytes());
    r.gerais.iter().enumerate().for_each(|(i, v)| por(0x78 + i * 8, &v.to_le_bytes()));
    por(0xf8, &r.rip.to_le_bytes());
    c
}

/// Escreve o relatório e devolve o tamanho. `eventos` põe os seus em um pedaço da memória dada e
/// diz quantos bytes usou.
pub fn escrever(b: &mut [u8], f: &Falha, eventos: impl FnOnce(&mut [u8]) -> usize) -> Option<usize> {
    let mut s = Saida { b, n: 0 };
    s.n32(&[0x504d_444d, 0xa793, TIPOS.len() as u32, 32, 0, f.hora, 0, 0])?;
    let indice = s.n;
    s.por(&[0; TIPOS.len() * 12])?;
    s.alinhar()?;
    let contexto = s.por(&contexto(&f.registradores))? as u32;
    let nome = s.n as u32;
    s.n32(&[0])?;
    let (_, n) = s.letras(&[f.modulo.0.as_bytes()])?;
    s.b[nome as usize..][..4].copy_from_slice(&(n as u32).to_le_bytes());
    s.alinhar()?;
    let pilha = s.por(f.pilha.1)? as u32;
    let tamanho = f.pilha.1.len() as u32;

    let mut eventos = Some(eventos);
    let mut partes = [(0, 0); TIPOS.len()];
    for (parte, tipo) in partes.iter_mut().zip(TIPOS) {
        s.alinhar()?;
        let onde = s.n;
        let mut usados = None;
        match tipo {
            THREADS => {
                s.n32(&[1, f.thread, 0, 0, 0])?;
                s.n64(0)?;
                s.n64(f.pilha.0)?;
                s.n32(&[tamanho, pilha, CONTEXTO as u32, contexto])?;
            }
            MODULOS => {
                s.n32(&[1])?;
                s.n64(f.modulo.1)?;
                s.n32(&[f.modulo.2, 0, 0, nome])?;
                // Versão, que não temos, e os dois registros de depuração, vazios.
                s.por(&[0; 52 + 16 + 16])?;
            }
            MEMORIA => {
                s.n32(&[1])?;
                s.n64(f.pilha.0)?;
                s.n32(&[tamanho, pilha])?;
            }
            EXCECAO => {
                s.n32(&[f.thread, 0, f.codigo, 1])?;
                s.n64(0)?;
                s.n64(f.registradores.rip)?;
                s.n32(&[if f.acesso.is_some() { 2 } else { 0 }, 0])?;
                let (tipo, endereco) = f.acesso.unwrap_or_default();
                s.n64(tipo)?;
                s.n64(endereco)?;
                s.por(&[0; 13 * 8])?;
                s.n32(&[CONTEXTO as u32, contexto])?;
            }
            SISTEMA => {
                // x64; sem dizer que somos um Windows de verdade: versão 0.1 do nosso.
                s.por(&[9, 0, 6, 0, 0, 0, f.processadores, 1])?;
                s.n32(&[0, 1, 0, 2, nome, 0])?;
                s.por(&[0; 24])?;
            }
            COMENTARIO => usados = Some(s.letras(&f.texto)?.1 + 2),
            _ => s.n += eventos.take().map_or(0, |f| f(&mut s.b[onde..])),
        }
        *parte = (usados.unwrap_or(s.n - onde) as u32, onde as u32);
    }
    let n = s.n;
    s.n = indice;
    for (tipo, (tamanho, onde)) in TIPOS.into_iter().zip(partes) {
        s.n32(&[tipo, tamanho, onde])?;
    }
    Some(n)
}

/// Começo da área reservada: marca, tamanho e soma do relatório.
pub const MARCA: &[u8; 16] = b"BASCULA DESPEJO\0";

pub fn soma(b: &[u8]) -> u64 {
    // FNV-1a.
    b.iter().fold(0xcbf2_9ce4_8422_2325, |s, b| (s ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
}

pub fn cabeca(b: &[u8]) -> [u8; 32] {
    let mut c = [0; 32];
    c[..16].copy_from_slice(MARCA);
    c[16..24].copy_from_slice(&(b.len() as u64).to_le_bytes());
    c[24..].copy_from_slice(&soma(b).to_le_bytes());
    c
}

/// Tamanho e soma, se houver um relatório que caiba em `maximo`.
pub fn ler_cabeca(c: &[u8; 32], maximo: usize) -> Option<(usize, u64)> {
    let n = |i: usize| u64::from_le_bytes(core::array::from_fn(|k| c[i + k]));
    let tamanho = usize::try_from(n(16)).ok()?;
    (c[..16] == MARCA[..] && tamanho > 0 && tamanho <= maximo).then_some((tamanho, n(24)))
}
