//! Serviço de entrada (spec S05): recebe conta e senha, abre a sessão e começa o primeiro programa.
//! Só ele lê as contas. Atende uma pessoa por vez, o que também limita quantas senhas se chutam.
#![no_std]
#![no_main]

use basculante_contas::Bloco;
use basculante_usuario::contas::*;
use basculante_usuario::*;

const PARAMETRO: u32 = 87;
const NAO_ACHADO: u32 = 2;
/// Ligações abertas ao mesmo tempo.
const MAXIMO: usize = 16;
/// O que quem pediu pode fazer com o processo: esperar por ele e ver como terminou.
const ACOMPANHAR: u32 = 0x10_0400;

/// Sessão e processo, ou o código do Windows.
fn atender_pedido(contas: i64, b: &[u8], m: &mut [Bloco]) -> Result<(u32, i64), u32> {
    let (argumento, resto) = b.split_first_chunk::<8>().ok_or(PARAMETRO)?;
    let (n, resto) = resto.split_first_chunk::<2>().ok_or(PARAMETRO)?;
    let (nome, resto) = resto.split_at_checked(n[0].into()).ok_or(PARAMETRO)?;
    let (senha, programa) = resto.split_at_checked(n[1].into()).ok_or(PARAMETRO)?;
    let texto = |b| core::str::from_utf8(b).map_err(|_| PARAMETRO);
    let (nome, programa) = (texto(nome)?, texto(programa)?);
    // Uma barra levaria a outra chave que não a de uma conta.
    if nome.is_empty() || nome.contains('\\') {
        return Err(PARAMETRO);
    }
    let conta = conferir_senha(contas, nome, senha, m)?;
    if programa.is_empty() {
        return Ok((0, 0));
    }
    let sessao = nova_sessao();
    assert!(sessao > 0, "sessão: {sessao}");
    let f = ficha(conta, sessao as u32);
    assert!(f > 0, "ficha: {f}");
    let r = chamar5(14, [programa.as_ptr() as u64, programa.len() as u64, u64::from_le_bytes(*argumento), 0, f as u64]);
    fechar(f);
    if r < 0 {
        return Err(NAO_ACHADO);
    }
    fechar(r >> 32);
    Ok((sessao as u32, r & 0xffff_ffff))
}

/// Lê um pedido, se há, e responde. Falso se a ligação acabou.
fn servir(contas: i64, canal: i64, m: &mut [Bloco]) -> bool {
    let mut b = Bytes::novo();
    let n = match tentar_receber(canal, &mut b.0, &mut []) {
        Ok((n, _)) => n,
        Err(-10) => return true,
        Err(_) => return false,
    };
    let r = atender_pedido(contas, &b.0[..n], m);
    b.apagar();
    let (codigo, (sessao, processo)) = r.map_or_else(|e| (e, (0, 0)), |r| (0, r));
    let mut resposta = [0; 8];
    resposta[..4].copy_from_slice(&codigo.to_le_bytes());
    resposta[4..].copy_from_slice(&sessao.to_le_bytes());
    let anexo = [(processo as u32, ACOMPANHAR)];
    let foi = enviar(canal, &resposta, if processo > 0 { &anexo } else { &[] }) == 0;
    if processo > 0 {
        fechar(processo);
    }
    foi
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let contas = abrir_chave(0, "Contas", 0x2_0019);
    assert!(contas > 0, "contas: {contas}");
    let m = blocos();
    // Qualquer um pode se ligar; a senha é que decide.
    let g = de_todos(1);
    let porta = criar_porta("Global\\entrada", 8, g.as_ptr());
    assert!(porta > 0, "porta: {porta}");
    // A porta na posição zero e, depois, as ligações.
    let mut abertas = [0i64; MAXIMO + 1];
    abertas[0] = porta;
    let mut n = 1;
    loop {
        let quem = esperar(&abertas[..n], false, SEM_LIMITE);
        let Some(i) = usize::try_from(quem).ok().filter(|i| *i < n) else { sair(1) };
        if i == 0 {
            let c = atender(porta);
            if c < 0 {
                continue;
            }
            // Sem lugar, sai a mais antiga: quem se liga e fica calado não tranca os outros.
            if n > MAXIMO {
                fechar(abertas[1]);
                abertas.copy_within(2.., 1);
                n -= 1;
            }
            abertas[n] = c;
            n += 1;
        } else if !servir(contas, abertas[i], m) {
            fechar(abertas[i]);
            n -= 1;
            abertas.copy_within(i + 1.., i);
        }
    }
}
