//! Testes da spec F01. As amostras são montadas aqui, sem arquivos de terceiros.

use basculante_formatos::lnk::{ler, Atalho, Janela};
use basculante_formatos::Erro;

const GUID: [u8; 16] = [1, 0x14, 2, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

fn ansi(b: &[u8]) -> String {
    b.iter().map(|b| char::from(*b)).collect()
}

fn abrir(d: &[u8]) -> Result<Atalho, Erro> {
    ler(d, ansi)
}

fn cabecalho(opcoes: u32, janela: u32) -> Vec<u8> {
    let mut d = 0x4Cu32.to_le_bytes().to_vec();
    d.extend(GUID);
    d.extend(opcoes.to_le_bytes());
    d.extend(0x20u32.to_le_bytes());
    for data in [11u64, 22, 33] {
        d.extend(data.to_le_bytes());
    }
    d.extend(339_968u32.to_le_bytes());
    d.extend((-2i32).to_le_bytes());
    d.extend(janela.to_le_bytes());
    d.extend(0x064Bu16.to_le_bytes());
    d.extend([0; 10]);
    assert_eq!(d.len(), 0x4C);
    d
}

fn texto16(d: &mut Vec<u8>, t: &str) {
    let u: Vec<u16> = t.encode_utf16().collect();
    d.extend((u.len() as u16).to_le_bytes());
    d.extend(u.iter().flat_map(|c| c.to_le_bytes()));
}

fn local(base: &[u8], sufixo: &[u8]) -> Vec<u8> {
    let (b, s) = (0x1C, 0x1C + base.len() as u32 + 1);
    let total = s + sufixo.len() as u32 + 1;
    let mut d: Vec<u8> = [total, 0x1C, 1, 0, b, 0, s]
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect();
    d.extend(base);
    d.push(0);
    d.extend(sufixo);
    d.push(0);
    d
}

/// Mesma forma do experimento E1: todos os campos presentes.
fn completo() -> Vec<u8> {
    let mut d = cabecalho(0xFF, 3);
    d.extend([3, 0, 9, 8, 7]);
    d.extend(local(b"C:\\pasta\\", b"app.exe"));
    for t in [
        "descrição",
        "..\\app.exe",
        "C:\\",
        "/k echo oi",
        "C:\\i.ico",
    ] {
        texto16(&mut d, t);
    }
    d.extend(12u32.to_le_bytes());
    d.extend(0xDEAD_BEEFu32.to_le_bytes());
    d.extend([1, 2, 3, 4]);
    d.extend([0; 4]);
    d
}

#[test]
fn r1_rejeita_o_que_nao_e_atalho() {
    assert!(abrir(b"").is_err());
    let bom = cabecalho(0, 1);
    assert!(abrir(&bom).is_ok());
    assert!(abrir(&bom[..0x4B]).is_err());
    for posicao in [0, 4] {
        let mut ruim = bom.clone();
        ruim[posicao] ^= 0xFF;
        assert_eq!(abrir(&ruim).unwrap_err().posicao, posicao);
    }
}

#[test]
fn cabecalho_e_modos_de_janela() {
    let a = abrir(&cabecalho(0, 7)).unwrap();
    assert_eq!((a.criacao, a.acesso, a.escrita), (11, 22, 33));
    assert_eq!(
        (a.atributos, a.tamanho_destino, a.indice_icone, a.tecla),
        (0x20, 339_968, -2, 0x064B)
    );
    assert_eq!(a.janela, Janela::Minimizada);
    assert_eq!(abrir(&cabecalho(0, 3)).unwrap().janela, Janela::Maximizada);
    assert_eq!(abrir(&cabecalho(0, 99)).unwrap().janela, Janela::Normal);
}

#[test]
fn r2_a_r7_atalho_completo() {
    let a = abrir(&completo()).unwrap();
    assert_eq!(a.lista_ids.as_deref(), Some(&[9, 8, 7][..]));
    assert_eq!(a.destino_local.as_deref(), Some("C:\\pasta\\app.exe"));
    assert_eq!(a.nome.as_deref(), Some("descrição"));
    assert_eq!(a.caminho_relativo.as_deref(), Some("..\\app.exe"));
    assert_eq!(a.pasta_trabalho.as_deref(), Some("C:\\"));
    assert_eq!(a.argumentos.as_deref(), Some("/k echo oi"));
    assert_eq!(a.local_icone.as_deref(), Some("C:\\i.ico"));
    assert_eq!(a.extras.len(), 1);
    assert_eq!(
        (a.extras[0].assinatura, &a.extras[0].dados[..]),
        (0xDEAD_BEEF, &[1, 2, 3, 4][..])
    );
}

#[test]
fn r4_so_os_textos_presentes() {
    let mut d = cabecalho(1 << 5 | 1 << 7, 1);
    texto16(&mut d, "x");
    let a = abrir(&d).unwrap();
    assert_eq!((a.nome, a.argumentos.as_deref()), (None, Some("x")));
}

#[test]
fn r5_texto_antigo_usa_conversor_de_quem_chama() {
    let mut d = cabecalho(1 << 2, 1);
    d.extend([2, 0, 0xE7, b'a']);
    assert_eq!(abrir(&d).unwrap().nome.as_deref(), Some("ça"));
}

#[test]
fn r8_todo_corte_e_seguro() {
    let d = completo();
    // Antes dos blocos extras (os 16 bytes finais), qualquer corte é erro.
    for n in 0..d.len() - 16 {
        assert!(abrir(&d[..n]).is_err(), "corte em {n}");
    }
    for n in d.len() - 16..d.len() {
        let _ = abrir(&d[..n]);
    }
}

#[test]
fn r8_mutacoes_nao_causam_panico() {
    let base = completo();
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
        .unwrap_or(200_000);
    for _ in 0..rodadas {
        let mut d = base.clone();
        for _ in 0..1 + sorteio() % 6 {
            // Preserva o identificador, senão quase tudo pararia no R1.
            let i = 0x14 + sorteio() % (d.len() - 0x14);
            d[i] = match sorteio() % 4 {
                0 => 0,
                1 => 0xFF,
                _ => sorteio() as u8,
            };
        }
        d.truncate(d.len() - sorteio() % 8);
        let _ = abrir(&d);
    }
}
