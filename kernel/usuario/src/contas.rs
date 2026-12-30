//! Contas, fichas de quem entra e conversa com o serviço de entrada (spec S05).

use crate::*;
use basculante_contas::{Bloco, Guardada, BLOCOS};

/// Bytes que crescem até caber.
pub struct Bytes(pub [u8; 512], pub usize);

impl Bytes {
    pub fn novo() -> Self {
        Bytes([0; 512], 0)
    }
    pub fn mais(&mut self, b: &[u8]) {
        self.0[self.1..self.1 + b.len()].copy_from_slice(b);
        self.1 += b.len();
    }
    pub fn numero(&mut self, n: u32) {
        self.mais(&n.to_le_bytes());
    }
    pub fn sid(&mut self, partes: &[u32]) {
        self.mais(&[1, partes.len() as u8, 0, 0, 0, 0, 0, 5]);
        partes.iter().for_each(|p| self.numero(*p));
    }
    /// Zera tudo, sem que o compilador possa achar a escrita inútil.
    pub fn apagar(&mut self) {
        self.0.fill(0);
        core::hint::black_box(&mut self.0);
    }
    pub fn ate_aqui(&self) -> &[u8] {
        &self.0[..self.1]
    }
}

/// Conta inventada, de número `n`.
pub fn conta(n: u32) -> [u32; 5] {
    [21, 11, 22, 33, n]
}

/// Descritor em que só a conta e o sistema podem tudo.
pub fn so_dela(n: u32) -> Bytes {
    let mut b = Bytes::novo();
    // Dono e grupo em 20 e 48; as permissões, em 76.
    b.mais(&[1, 0, 4, 0x80]);
    [20, 48, 0, 76].iter().for_each(|x| b.numero(*x));
    b.sid(&conta(n));
    b.sid(&conta(n));
    b.mais(&[2, 0, 64, 0, 2, 0, 0, 0]);
    for (tamanho, quem) in [(36, &conta(n)[..]), (20, &[18][..])] {
        b.mais(&[0, 0, tamanho, 0]);
        b.numero(0x1000_0000);
        b.sid(quem);
    }
    b
}

/// Ficha de uma conta comum, na sessão dada. Como no Windows, o único privilégio ligado é o de
/// atravessar pastas alheias para chegar ao que se pode abrir.
pub fn ficha(n: u32, sessao: u32) -> i64 {
    const ATRAVESSAR: u32 = 1 << 23;
    let mut b = Bytes::novo();
    [4 | sessao << 16, 0x2000, ATRAVESSAR, 0, ATRAVESSAR, 0, 3, 0].iter().for_each(|x| b.numero(*x));
    b.sid(&conta(n));
    // Grupos ligados: todos, quem entrou com senha e os usuários comuns.
    b.numero(7);
    b.mais(&[1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    for g in [&[11][..], &[32, 545]] {
        b.numero(7);
        b.sid(g);
    }
    b.mais(so_dela(n).ate_aqui());
    criar_ficha(b.ate_aqui())
}

/// Memória do cálculo das senhas, que começa com zeros.
pub fn blocos() -> &'static mut [Bloco] {
    let e = alocar((BLOCOS * size_of::<Bloco>()) as u64);
    assert!(e > 0, "memória das senhas: {e}");
    // SAFETY: área nova, só daqui, alinhada a uma página e cheia de zeros, que são blocos válidos.
    unsafe { core::slice::from_raw_parts_mut(e as *mut Bloco, BLOCOS) }
}

pub const CONTA_OU_SENHA: u32 = 1326;
pub const CONTA_DESLIGADA: u32 = 1331;

/// Guarda a conta `n` onde só o sistema lê.
pub fn criar_conta(contas: i64, nome: &str, n: u32, senha: &str, m: &mut [Bloco]) {
    let mut sorteio = [0; 16];
    sorteio.as_chunks_mut::<8>().0.iter_mut().for_each(|p| *p = sortear());
    let g = Guardada::nova(senha.as_bytes(), sorteio, m).expect("senha nova");
    let h = criar_chave(contas, nome);
    assert!(h > 0, "conta {nome}: {h}");
    assert_eq!(por_valor(h, "senha", 3, g.bytes()), 0);
    assert_eq!(por_valor(h, "numero", 4, &n.to_le_bytes()), 0);
    assert_eq!(por_valor(h, "desligada", 4, &0u32.to_le_bytes()), 0);
    fechar(h);
}

/// Confere a senha e devolve o número da conta, ou o código da recusa.
pub fn conferir_senha(contas: i64, nome: &str, senha: &[u8], m: &mut [Bloco]) -> Result<u32, u32> {
    let h = abrir_chave(contas, nome, 0x2_0019);
    let mut b = [0; 80];
    // Conta que não existe gasta o mesmo tempo e dá a mesma resposta.
    let guardada = if h > 0 && ler_valor(h, "senha", &mut b) == 0 { Guardada::ler(&b[16..]) } else { Ok(Guardada::de_ninguem()) };
    let certa = guardada.and_then(|g| g.confere(senha, m)).unwrap_or(false);
    let mut numero = |qual: &str| {
        assert_eq!(ler_valor(h, qual, &mut b), 0, "{qual}");
        u32::from_le_bytes([b[16], b[17], b[18], b[19]])
    };
    let r = match certa {
        false => Err(CONTA_OU_SENHA),
        true if numero("desligada") != 0 => Err(CONTA_DESLIGADA),
        true => Ok(numero("numero")),
    };
    if h > 0 {
        fechar(h);
    }
    r
}

/// Pedido ao serviço de entrada: argumento do programa, tamanhos, nome da conta, senha e programa.
pub fn pedir_entrada(canal: i64, nome: &str, senha: &str, programa: &str, argumento: u64) -> Result<(u32, i64), i64> {
    let mut b = Bytes::novo();
    b.mais(&argumento.to_le_bytes());
    b.mais(&[nome.len() as u8, senha.len() as u8]);
    [nome, senha, programa].iter().for_each(|t| b.mais(t.as_bytes()));
    let r = enviar(canal, b.ate_aqui(), &[]);
    b.apagar();
    if r < 0 {
        return Err(r);
    }
    receber_entrada(canal)
}

/// Resposta do serviço: a sessão nova e o primeiro processo dela, ou o código do Windows.
pub fn receber_entrada(canal: i64) -> Result<(u32, i64), i64> {
    let (mut b, mut h) = ([0; 8], [0; 1]);
    receber(canal, &mut b, &mut h)?;
    let n = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    if n(0) == 0 { Ok((n(4), h[0].into())) } else { Err(n(0).into()) }
}

/// Descritor sem dono em que todos têm estes direitos.
pub fn de_todos(acesso: u32) -> [u8; 52] {
    let mut g = [0u8; 52];
    g[0] = 48;
    g[4..24].copy_from_slice(&[1, 0, 4, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0]);
    g[24..40].copy_from_slice(&[2, 0, 28, 0, 1, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0]);
    g[36..40].copy_from_slice(&acesso.to_le_bytes());
    g[40..52].copy_from_slice(&[1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    g
}
