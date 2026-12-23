//! Requisitos em `specs/F05/SPEC.md`. A comparação com o Windows está em
//! `testes/diferencial/hive_windows.py`.

mod apoio;

use basculante_formatos::hive::{gravar, Chave, Hive, Nova, Valor};
use basculante_formatos::maiusculas::maiuscula;

const DESCRITOR: &[u8] = &[1, 0, 4, 0x80, 0, 0, 0, 0];

fn u(texto: &str) -> Vec<u16> {
    texto.encode_utf16().collect()
}

fn valor(nome: &str, tipo: u32, dados: Vec<u8>) -> Valor<'static> {
    let nome = u(nome);
    let dados = dados.into();
    Valor { nome, tipo, dados }
}

fn exemplo(filhas: usize) -> Nova<'static> {
    let filha = |i: usize| Nova {
        nome: u(&format!("Chave {i:05}")),
        modificada: i as u64,
        valores: vec![valor("número", 4, vec![1, 2, 3, 4])],
        ..Nova::default()
    };
    Nova {
        nome: u("raiz"),
        classe: vec![b'c', 0],
        valores: vec![
            valor("", 1, vec![65, 0, 0, 0]),
            valor("vazio", 3, vec![]),
            valor("日本", 3, vec![7; 16344]),
            valor("grande", 3, vec![9; 40_000]),
        ],
        filhas: (0..filhas).map(filha).collect(),
        ..Nova::default()
    }
}

fn copiar<'a>(h: &Hive<'a>, c: &Chave) -> Nova<'a> {
    let filhas = h.filhas(c).unwrap();
    assert_eq!(h.seguranca(c).unwrap(), DESCRITOR);
    Nova {
        nome: c.nome.clone(),
        modificada: c.modificada,
        classe: c.classe.clone(),
        seguranca: 0,
        valores: h.valores(c).unwrap(),
        filhas: filhas.iter().map(|f| copiar(h, f)).collect(),
    }
}

#[test]
fn ida_e_volta() {
    for versao in 3..=6 {
        for filhas in [0, 1, 500, 501, 1300] {
            let original = exemplo(filhas);
            let dados = gravar(&original, &[DESCRITOR], versao, 5).unwrap();
            let h = Hive::abrir(&dados).unwrap();
            assert_eq!((h.versao, h.completo), (versao, true));
            assert_eq!(copiar(&h, &h.raiz().unwrap()), original);
        }
    }
}

#[test]
fn ordem_sem_diferenca_de_maiusculas() {
    let nomes = ["b", "_", "A", "ç", "Z", "ÿ", "a1"];
    let nova = |n: &&str| Nova {
        nome: u(n),
        ..Nova::default()
    };
    let raiz = Nova {
        filhas: nomes.iter().map(nova).collect(),
        ..Nova::default()
    };
    let dados = gravar(&raiz, &[DESCRITOR], 5, 0).unwrap();
    let h = Hive::abrir(&dados).unwrap();
    let filhas = h.filhas(&h.raiz().unwrap()).unwrap();
    let lidos: Vec<_> = filhas
        .iter()
        .map(|f| String::from_utf16_lossy(&f.nome))
        .collect();
    assert_eq!(lidos, ["A", "a1", "b", "Z", "_", "ç", "ÿ"]);
}

#[test]
fn maiusculas_medidas() {
    let casos = [
        ('a', 'A'),
        ('z', 'Z'),
        ('{', '{'),
        ('ç', 'Ç'),
        ('÷', '÷'),
        ('ÿ', 'Ÿ'),
        ('ı', 'ı'),
        ('ς', 'ς'),
        ('σ', 'Σ'),
        ('ж', 'Ж'),
        ('ა', 'ა'),
    ];
    for (de, para) in casos {
        assert_eq!(maiuscula(de as u16), para as u16, "{de}");
    }
}

#[test]
fn cabecalho_estragado() {
    let bom = gravar(&exemplo(1), &[DESCRITOR], 5, 5).unwrap();
    for (posicao, byte) in [(0, b'x'), (0x14, 2), (0x18, 7), (0x30, 1), (508, 0xAA)] {
        let mut d = bom.clone();
        d[posicao] = byte;
        assert!(Hive::abrir(&d).is_err(), "posição {posicao}");
    }
    assert!(Hive::abrir(&bom[..bom.len() - 1]).is_err());
    assert!(Hive::abrir(&[]).is_err());
}

#[test]
fn corrompidos() {
    fn andar(h: &Hive, c: &Chave, nivel: u32, restam: &mut u32) {
        let _ = (h.valores(c), h.seguranca(c));
        for f in h.filhas(c).unwrap_or_default() {
            if nivel == 20 || *restam == 0 {
                return;
            }
            *restam -= 1;
            andar(h, &f, nivel + 1, restam);
        }
    }
    let base = gravar(&exemplo(3), &[DESCRITOR], 5, 5).unwrap();
    // Os dados grandes ficam de fora: estragá-los não muda nada na leitura.
    let interessa = 4096 + 4096;
    apoio::corromper(&base[..interessa], 4096, |d| {
        let mut d = d.to_vec();
        d.resize(base.len(), 0xFF);
        d[interessa..].copy_from_slice(&base[interessa..]);
        let h = Hive::abrir(&d).unwrap();
        if let Ok(r) = h.raiz() {
            andar(&h, &r, 0, &mut 200);
        }
    });
}
