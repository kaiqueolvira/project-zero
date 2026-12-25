use basculante_comum::config::{escolher_modo, Config, Entrada, Linha, Motivo, Tamanho};
use basculante_comum::elf::{Elf, Erro as ErroElf};
use basculante_comum::paginas::{self, Memoria, *};
use basculante_comum::quadros::Quadros;
use basculante_comum::{acpi, PAGINA};
use std::collections::HashMap;

// --- B02: configuração ---

fn motivo(t: &str) -> (usize, Motivo) {
    let e = Config::ler(t.as_bytes()).unwrap_err();
    (e.linha, e.motivo)
}

#[test]
fn config_completa() {
    let c = Config::ler(
        "\u{feff}# teste\r\npadrao = dois\r\nespera=3\r\n\r\n[um]\r\nkernel = \\a.elf\r\n[dois]\nnome = Segundo = 2\nkernel=\\b.elf\nopcoes = teste  falha\nmodulos = \\x.elf \\y.elf\n"
            .as_bytes(),
    )
    .unwrap();
    assert_eq!((c.padrao, c.espera, c.entradas().len()), (1, 3, 2));
    assert_eq!((c.entradas()[0].nome, c.entradas()[0].kernel), ("um", "\\a.elf"));
    assert_eq!(c.entradas()[1].nome, "Segundo = 2");
    assert_eq!((c.entradas()[0].modulos, c.entradas()[1].modulos), ("", "\\x.elf \\y.elf"));
    assert_eq!(motivo("[a]\nmodulos = 1 2 3 4 5 6 7 8 9 a b c d"), (2, Motivo::ValorInvalido));
    assert!(c.entradas()[1].teste && c.entradas()[1].falha && !c.entradas()[0].teste);
}

#[test]
fn config_ruim() {
    assert_eq!(motivo(""), (0, Motivo::SemEntradas));
    assert_eq!(motivo("espera = x"), (1, Motivo::ValorInvalido));
    assert_eq!(motivo("espera = 3601"), (1, Motivo::ValorInvalido));
    assert_eq!(motivo("espera=1\nespera=2"), (2, Motivo::ChaveRepetida));
    assert_eq!(motivo("outra = 1"), (1, Motivo::ChaveDesconhecida));
    assert_eq!(motivo("\nsolta"), (2, Motivo::LinhaSemIgual));
    assert_eq!(motivo("[a]\nnome = A"), (0, Motivo::SemKernel));
    assert_eq!(motivo("[a]\nkernel=x\n[a]"), (3, Motivo::EntradaRepetida));
    assert_eq!(motivo("[a]\nkernel=x\nkernel=y"), (3, Motivo::ChaveRepetida));
    assert_eq!(motivo("[a]\nkernel=x\nopcoes=nada"), (3, Motivo::ValorInvalido));
    assert_eq!(motivo("[ ]"), (1, Motivo::ValorInvalido));
    assert_eq!(motivo("padrao=b\n[a]\nkernel=x"), (1, Motivo::PadraoInexistente));
    assert_eq!(Config::ler(&[0xff]).unwrap_err().motivo, Motivo::NaoEUtf8);
    let muitas: String = (0..10).map(|i| format!("[e{i}]\nkernel=x\n")).collect();
    assert_eq!(motivo(&muitas), (19, Motivo::EntradasDemais));
}

#[test]
fn editar_uma_entrada() {
    let c = Config::ler("lembrar = sim\n[a]\nkernel = x\nopcoes = teste\ntela = 800x600".as_bytes()).unwrap();
    let mut e = c.entradas()[0];
    assert!(c.lembrar);
    assert_eq!(Entrada::CHAVES.map(|k| e.valor(k)), ["x", "", "teste", "800x600"]);
    assert_eq!((e.mudar("opcoes", "teste ruim"), e.mudar("kernel", ""), e.mudar("tela", "0x5")), (Err(Motivo::ValorInvalido), Err(Motivo::SemKernel), Err(Motivo::ValorInvalido)));
    assert_eq!(e, c.entradas()[0], "um erro não muda nada");
    assert_eq!((e.mudar("opcoes", "falha"), e.mudar("kernel", "y"), e.mudar("tela", "")), (Ok(()), Ok(()), Ok(())));
    assert_eq!((e.kernel, e.teste, e.falha, e.tela), ("y", false, true, None));
    for (t, m) in [("lembrar = talvez", Motivo::ValorInvalido), ("[a]\ntela = 800", Motivo::ValorInvalido), ("[a]\ntela = 800x99999", Motivo::ValorInvalido), ("lembrar=sim\nlembrar=sim", Motivo::ChaveRepetida)] {
        assert_eq!(motivo(t).1, m, "{t}");
    }
}

#[test]
fn linha_editada() {
    let mut l = Linha::nova("aé");
    assert!(l.por('日') && !l.por('\n') && l.apagar() && l.apagar());
    assert_eq!(l.texto(), "a");
    assert!(l.apagar() && !l.apagar());
    let l = Linha::nova(&"é".repeat(Linha::MAXIMO));
    assert_eq!(l.texto().len(), Linha::MAXIMO);
    let mut l = Linha::nova(&format!("a{}", "é".repeat(Linha::MAXIMO)));
    assert!(l.texto().len() == Linha::MAXIMO - 1 && !l.por('é') && l.por('b'));
}

#[test]
fn modo_de_video() {
    let modos = [(1024, 768), (640, 480), (800, 600), (1280, 720), (800, 600)];
    let m = |l, a| escolher_modo(Tamanho { largura: l, altura: a }, (0..).zip(modos.map(|(l, a)| Tamanho { largura: l, altura: a })));
    assert_eq!([m(800, 600), m(1024, 768), m(1100, 700), m(9999, 9999), m(639, 480)], [Some(2), Some(0), Some(2), Some(3), None]);
}

// --- B01: leitor de ELF ---

type Item = (u32, u32, u64, u64, u64, u64);

fn elf(entrada: u64, itens: &[Item]) -> Vec<u8> {
    let mut b = vec![0u8; 64];
    b[..6].copy_from_slice(b"\x7fELF\x02\x01");
    b[16..18].copy_from_slice(&2u16.to_le_bytes());
    b[18..20].copy_from_slice(&62u16.to_le_bytes());
    b[24..32].copy_from_slice(&entrada.to_le_bytes());
    b[32..40].copy_from_slice(&64u64.to_le_bytes());
    b[54..56].copy_from_slice(&56u16.to_le_bytes());
    b[56..58].copy_from_slice(&(itens.len() as u16).to_le_bytes());
    for (tipo, op, pos, end, arq, mem) in itens {
        b.extend(tipo.to_le_bytes());
        b.extend(op.to_le_bytes());
        for v in [*pos, *end, *end, *arq, *mem, PAGINA] {
            b.extend(v.to_le_bytes());
        }
    }
    b.resize(1024, 7);
    b
}

const TUDO: (u64, u64) = (0x1000, 0x7fff_ffff_ffff);

fn erro_elf(b: &[u8]) -> ErroElf {
    Elf::ler(b, TUDO.0, TUDO.1).unwrap_err()
}

#[test]
fn elf_valido() {
    let b = elf(0x40_0010, &[(1, 5, 512, 0x40_0000, 100, 100), (4, 0, 0, 0, 0, 0), (1, 6, 612, 0x40_1000, 8, 5000)]);
    let e = Elf::ler(&b, TUDO.0, TUDO.1).unwrap();
    let t: Vec<_> = e.trechos().collect();
    assert_eq!(t.len(), 2);
    assert_eq!((t[1].dados.len(), t[1].tamanho, t[1].paginas()), (8, 5000, 2));
    assert!(t[0].executavel && !t[0].gravavel && t[1].gravavel);
}

#[test]
fn elf_hostil() {
    let bom: Item = (1, 5, 512, 0x40_0000, 100, 100);
    assert_eq!(erro_elf(b"MZ"), ErroElf::NaoEElf);
    assert_eq!(erro_elf(&elf(0x40_0000, &[])), ErroElf::SemTrechos);
    assert_eq!(erro_elf(&elf(0x40_0064, &[bom])), ErroElf::EntradaInvalida);
    assert_eq!(erro_elf(&elf(0x40_0000, &[(1, 7, 512, 0x40_0000, 1, 1)])), ErroElf::GravavelEExecutavel);
    assert_eq!(erro_elf(&elf(0x40_0000, &[(1, 5, 512, 0x40_0001, 1, 1)])), ErroElf::TrechoDesalinhado);
    assert_eq!(erro_elf(&elf(0x40_0000, &[(1, 5, 512, 0x40_0000, 2, 1)])), ErroElf::TrechoInvalido);
    assert_eq!(erro_elf(&elf(0x40_0000, &[(1, 5, 1020, 0x40_0000, 5, 5)])), ErroElf::Curto);
    assert_eq!(erro_elf(&elf(0x40_0000, &[(1, 5, u64::MAX, 0x40_0000, 5, 5)])), ErroElf::Curto);
    assert_eq!(erro_elf(&elf(0, &[(1, 5, 512, u64::MAX - 4095, 0, 4097)])), ErroElf::TrechoInvalido);
    assert_eq!(erro_elf(&elf(0, &[(1, 5, 512, 0, 1, 1)])), ErroElf::ForaDaFaixa);
    assert_eq!(erro_elf(&elf(0x40_0000, &[bom, (1, 6, 512, 0x40_0000, 1, 1)])), ErroElf::TrechoSobreposto);
    // Nenhum corte nem byte trocado pode causar pânico.
    let b = elf(0x40_0010, &[bom, (1, 6, 612, 0x40_1000, 8, 5000)]);
    for n in 0..b.len() {
        let _ = Elf::ler(&b[..n], TUDO.0, TUDO.1);
    }
    for i in 0..180 {
        for v in [0, 1, 0x7f, 0x80, 0xff] {
            let mut c = b.clone();
            c[i] = v;
            if let Ok(e) = Elf::ler(&c, TUDO.0, TUDO.1) {
                e.trechos().for_each(|t| assert!(t.dados.len() as u64 <= t.tamanho));
            }
        }
    }
}

// --- K03: páginas e quadros ---

struct Falsa {
    tabelas: HashMap<u64, [u64; 512]>,
    limite: usize,
}
impl Falsa {
    fn nova(limite: usize) -> Self {
        Falsa { tabelas: HashMap::from([(0, [0; 512])]), limite }
    }
}
impl Memoria for Falsa {
    fn ler(&self, t: u64, i: usize) -> u64 {
        self.tabelas[&t][i]
    }
    fn gravar(&mut self, t: u64, i: usize, v: u64) {
        self.tabelas.get_mut(&t).unwrap()[i] = v;
    }
    fn nova_tabela(&mut self) -> Option<u64> {
        let e = self.tabelas.len() as u64 * PAGINA;
        (self.tabelas.len() <= self.limite).then(|| {
            self.tabelas.insert(e, [0; 512]);
            e
        })
    }
}

#[test]
fn paginas_ida_e_volta() {
    let mut m = Falsa::nova(100);
    let alto = 0xffff_ffff_8000_0000;
    mapear(&mut m, 0, alto, 0x5000, NAO_EXECUTAVEL).unwrap();
    mapear(&mut m, 0, 0x40_0000, 0x6000, GRAVAVEL | USUARIO).unwrap();
    mapear(&mut m, 0, 0x8000_0000, 0x20_0000, GRANDE | GRAVAVEL).unwrap();
    let t = traduzir(&m, 0, alto + 5).unwrap();
    assert_eq!((t.fisico, t.gravavel, t.usuario, t.executavel), (0x5005, false, false, false));
    let t = traduzir(&m, 0, 0x40_0fff).unwrap();
    assert_eq!((t.fisico, t.gravavel, t.usuario, t.executavel), (0x6fff, true, true, true));
    let t = traduzir(&m, 0, 0x8012_3456).unwrap();
    assert_eq!((t.fisico, t.usuario), (0x32_3456, false));
    assert_eq!(mapear(&mut m, 0, alto, 0x7000, 0), Err(paginas::Erro::JaMapeado));
    assert_eq!(mapear(&mut m, 0, 0x8000_1000, 0x7000, 0), Err(paginas::Erro::JaMapeado));
    assert_eq!(desmapear(&mut m, 0, 0x8000_0000), Err(paginas::Erro::NaoMapeado));
    assert_eq!(desmapear(&mut m, 0, alto), Ok(0x5000));
    assert_eq!(desmapear(&mut m, 0, alto), Err(paginas::Erro::NaoMapeado));
    assert_eq!(traduzir(&m, 0, alto), None);
}

#[test]
fn paginas_erros() {
    let mut m = Falsa::nova(2);
    assert_eq!(mapear(&mut m, 0, 1, 0, 0), Err(paginas::Erro::Desalinhado));
    assert_eq!(mapear(&mut m, 0, 0, 0x1000, GRANDE), Err(paginas::Erro::Desalinhado));
    assert_eq!(mapear(&mut m, 0, 0x8000_0000_0000, 0, 0), Err(paginas::Erro::EnderecoInvalido));
    assert_eq!(mapear(&mut m, 0, 0, 1 << 52, 0), Err(paginas::Erro::EnderecoInvalido));
    assert_eq!(mapear(&mut m, 0, 0, 0, 0), Err(paginas::Erro::SemMemoria));
    assert_eq!(traduzir(&m, 0, 0x8000_0000_0000), None);
}

#[test]
fn quadros() {
    let mut mapa = [0u64; 2];
    assert_eq!(Quadros::palavras(65), 2);
    let mut q = Quadros::novo(&mut mapa, 100);
    assert_eq!((q.livres(), q.pegar()), (0, None));
    for i in 10..100 {
        assert!(q.liberar(i));
    }
    assert!(!q.liberar(10) && !q.liberar(100) && !q.ocupar(9) && !q.ocupar(200));
    assert_eq!((q.pegar(), q.pegar(), q.livres()), (Some(10), Some(11), 88));
    assert!(q.ocupar(20));
    assert_eq!(q.pegar_seguidos(9), Some(21));
    assert_eq!((q.pegar_seguidos(0), q.pegar_seguidos(71)), (None, None));
    assert!(q.liberar(10));
    assert_eq!(q.pegar(), Some(10));
    let n = q.livres();
    assert_eq!((0..n).filter_map(|_| q.pegar()).count() as u64, n);
    assert_eq!((q.pegar(), q.livres()), (None, 0));
}

// --- K01: ACPI ---

fn fechar(mut b: Vec<u8>, soma_em: usize) -> Vec<u8> {
    b[soma_em] = 0;
    b[soma_em] = 0u8.wrapping_sub(b.iter().fold(0, |s: u8, x| s.wrapping_add(*x)));
    b
}

fn tabela(nome: &[u8; 4], corpo: &[u8]) -> Vec<u8> {
    let mut b = vec![0; 36];
    b[..4].copy_from_slice(nome);
    b[4..8].copy_from_slice(&(36 + corpo.len() as u32).to_le_bytes());
    b.extend(corpo);
    fechar(b, 9)
}

#[test]
fn acpi_raiz() {
    let mut b = vec![0u8; 20];
    b[..8].copy_from_slice(b"RSD PTR ");
    b[16..20].copy_from_slice(&0x1234u32.to_le_bytes());
    let antiga = fechar(b, 8);
    assert_eq!(acpi::raiz(&antiga), Some(acpi::Raiz { endereco: 0x1234, itens_de_8: false }));
    let mut b = antiga.clone();
    b[15] = 2;
    let mut b = fechar(b, 8);
    b.resize(36, 0);
    b[24..32].copy_from_slice(&0x5678u64.to_le_bytes());
    let nova = fechar(b, 32);
    assert_eq!(acpi::raiz(&nova), Some(acpi::Raiz { endereco: 0x5678, itens_de_8: true }));
    let mut ruim = antiga;
    ruim[9] ^= 1;
    assert_eq!(acpi::raiz(&ruim), None);
    assert_eq!(acpi::raiz(b"RSD"), None);
}

#[test]
fn acpi_tabelas() {
    let mut c = Vec::new();
    c.extend(0xfee0_0000u32.to_le_bytes());
    c.extend(1u32.to_le_bytes());
    for (local, ligado) in [(0, 1u8), (1, 1), (2, 0)] {
        c.extend([0, 8, 0, local, ligado, 0, 0, 0]);
    }
    c.extend([1, 12, 0, 0, 0, 0, 0xc0, 0xfe, 0, 0, 0, 0]);
    c.extend([2, 10, 0, 9, 9, 0, 0, 0, 13, 0]);
    let t = tabela(b"APIC", &c);
    let r = acpi::controladores(&t).unwrap();
    assert_eq!((r.local, r.processadores), (0xfee0_0000, 2));
    assert_eq!(r.entrada_saida, Some((0xfec0_0000, 0)));
    assert_eq!(r.trocas[0], acpi::Troca { irq: 9, entrada: 9, ativo_baixo: false, por_nivel: true });
    // Número de 32 bits: um repetido, um desligado e um novo.
    for (local, ligado) in [(0u32, 1u32), (299, 0), (300, 1)] {
        c.extend([9, 16, 0, 0]);
        [local, ligado, 7].iter().for_each(|v| c.extend(v.to_le_bytes()));
    }
    let r = acpi::controladores(&tabela(b"APIC", &c)).unwrap();
    assert_eq!((r.processadores, &r.locais[..3]), (3, &[0, 1, 300][..]));
    // Item de tamanho zero não pode prender o leitor.
    assert_eq!(acpi::controladores(&tabela(b"APIC", &[0; 12])), None);

    let mut f = vec![0u8; 90];
    f[40..44].copy_from_slice(&0x608u32.to_le_bytes());
    f[77] = 1;
    assert_eq!(
        acpi::cronometro(&tabela(b"FACP", &f)),
        Some(acpi::Cronometro { porta: 0x608, de_32_bits: true })
    );
    let x = tabela(b"XSDT", &[1, 0, 0, 0, 0, 0, 0, 0, 2]);
    assert_eq!(acpi::itens(&x, true).collect::<Vec<_>>(), [1]);
    assert_eq!(acpi::itens(&x, false).collect::<Vec<_>>(), [1, 0]);
    assert_eq!(acpi::tamanho(&x), Some(45));
}

#[test]
fn acpi_energia() {
    let mut c = vec![0u8; 112];
    let mut por = |onde: usize, v: u32| c[onde - 36..][..4].copy_from_slice(&v.to_le_bytes());
    for (onde, v) in [(40, 0x7000), (48, 0xb2), (56, 0x600), (64, 0x604), (112, 1 << 10), (120, 0xcf9)] {
        por(onde, v);
    }
    (c[46 - 36], c[52 - 36], c[88 - 36], c[116 - 36], c[128 - 36]) = (9, 2, 4, 1, 15);
    let (e, onde) = acpi::energia(&tabela(b"FACP", &c)).unwrap();
    assert_eq!((onde, e.controle, e.avisos, e.metade, e.pedido), (0x7000, [0x604, 0], [0x600, 0], 2, (0xb2, 2)));
    assert_eq!((e.botao, e.linha, e.reinicio), (true, 9, Some((acpi::Lugar::Porta(0xcf9), 15))));
    // Botão descrito de outro jeito, e placa sem estes registradores.
    let com = |opcoes: u32| {
        let mut c = c.clone();
        c[112 - 36..][..4].copy_from_slice(&opcoes.to_le_bytes());
        acpi::energia(&tabela(b"FACP", &c))
    };
    assert_eq!(com(1 << 4).map(|e| (e.0.botao, e.0.reinicio)), Some((false, None)));
    assert_eq!(com(1 << 20), None);
    for n in 0..112 {
        acpi::energia(&tabela(b"FACP", &c[..n]));
    }

    let s5 = b"xx\x08_S5_\x12\x06\x04\x0a\x05\x01\0\0";
    assert_eq!(acpi::desligado(s5), Some([5, 1]));
    assert_eq!(acpi::desligado(b"\x08_S5_\x12\x46\0\x04\0\0\0\0"), Some([0, 0]));
    assert_eq!(acpi::desligado(b"\x08_S5_\x12\x06\x04\x0a\x09\0"), None);
    assert!((0..s5.len() - 2).all(|n| acpi::desligado(&s5[..n]).is_none()));
}
