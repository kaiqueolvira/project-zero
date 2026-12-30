//! Segurança: repete decisões gravadas no Windows e confere que um programa fraco não alcança o
//! resto do sistema.
//!
//! O arquivo é feito por `basculante-diferencial <casos> <semente> gravar-seguranca <arquivo>`:
//! fichas, decisões e objetos, em números de 4 bytes e blocos com o tamanho na frente.
#![no_std]
#![no_main]

use basculante_usuario::*;

static DADOS: &[u8] = include_bytes!("../seguranca.bin");
const NEGADO: i64 = -13;
const O_MAXIMO: u32 = 0x200_0000;
const FALTA_PRIVILEGIO: i64 = -18;

fn numero(i: &mut usize) -> u32 {
    *i += 4;
    u32::from_le_bytes([DADOS[*i - 4], DADOS[*i - 3], DADOS[*i - 2], DADOS[*i - 1]])
}
fn bloco(i: &mut usize) -> &'static [u8] {
    let n = numero(i) as usize;
    *i += n;
    &DADOS[*i - n..*i]
}
/// Descritor como as chamadas querem, ou nulo se o tamanho é zero.
fn guarda(i: &mut usize) -> Guarda {
    let onde = &DADOS[*i];
    if bloco(i).is_empty() { core::ptr::null() } else { onde }
}
fn resposta(i: &mut usize) -> Result<u32, u32> {
    let (erro, valor) = (numero(i), numero(i));
    if erro == 0 { Ok(valor) } else { Err(erro) }
}

/// Código do Windows para uma falha.
fn erro(r: i64) -> u32 {
    match r {
        NEGADO => 5,
        FALTA_PRIVILEGIO => 1314,
        -19 => 1307,
        -20 => 1338,
        -21 => 1299,
        ..=-1000 => (-r - 1000) as u32,
        r => panic!("erro inesperado {r}"),
    }
}
/// Direitos do handle, ou o erro. Quem não foi pedido fica com zero.
fn direitos(h: i64) -> Result<u32, u32> {
    if h < 0 { Err(erro(h)) } else { Ok(acesso_de(h & 0xffff_ffff) as u32) }
}

fn criar(especie: u32, g: Guarda) -> i64 {
    let n = "disputado";
    let (n, t, g) = (n.as_ptr() as u64, n.len() as u64, g as u64);
    match especie {
        0 => chamar5(5, [n, t, 0, 0, g]),
        1 => chamar5(6, [n, t, 0, 0, g]),
        2 => chamar5(7, [n, t, 0, 1, g]),
        3 => chamar5(39, [n, t, 0, 0, g]),
        _ => chamar5(27, [n, t, 4096, 4, g]),
    }
}

fn repetir() {
    let mut i = 0;
    let quantas = numero(&mut i) as usize;
    let mut fichas = [0; 80];
    for f in &mut fichas[..quantas] {
        *f = criar_ficha(bloco(&mut i));
        assert!(*f > 0, "ficha: {f}");
    }
    let decisoes = numero(&mut i);
    for n in 0..decisoes {
        let (ficha, pedido) = (numero(&mut i) as usize, numero(&mut i));
        let mapa = [numero(&mut i), numero(&mut i), numero(&mut i), numero(&mut i)];
        let windows = resposta(&mut i);
        let r = conferir(fichas[ficha], guarda(&mut i), pedido, &mapa);
        let nosso = if r < 0 { Err(erro(r)) } else { Ok(r as u32) };
        assert_eq!(nosso, windows, "decisão {n}");
    }
    assert_eq!(regras_dos_nomes(guarda(&mut i)), 0);
    let objetos = numero(&mut i);
    let mut b = [0; 4096];
    let mut conferir_guarda = |h: i64, esperada: &[u8], n: u32| {
        let r = ler_guarda(h, 0x17, &mut b);
        assert_eq!(r, esperada.len() as i64, "objeto {n}: descritor");
        assert!(b[..r as usize] == *esperada, "objeto {n}: descritor");
    };
    for n in 0..objetos {
        let (a, outra) = (fichas[numero(&mut i) as usize], fichas[numero(&mut i) as usize]);
        let (especie, pedido, segundo, quais) = (numero(&mut i), numero(&mut i), numero(&mut i), numero(&mut i));
        let (dado, troca) = (guarda(&mut i), guarda(&mut i));
        let [criado, aberto, dobrado, de_novo] = core::array::from_fn(|_| (numero(&mut i), numero(&mut i)));
        // Erro e valor zerados: o passo não foi feito.
        let igual = |h: Option<i64>, (e, v): (u32, u32), passo: &str| match h {
            None => assert_eq!((e, v), (0, 0), "objeto {n}: {passo}"),
            Some(h) => assert_eq!(direitos(h), if e == 0 { Ok(v) } else { Err(e) }, "objeto {n}: {passo}"),
        };
        assert_eq!(agir_como(a), 0);
        let h1 = criar(especie, dado);
        igual(Some(h1), criado, "criar");
        assert_eq!(agir_como(outra), 0);
        let h2 = (especie < 4 && h1 > 0).then(|| abrir("disputado", especie.into(), pedido.into()));
        igual(h2, aberto, "abrir");
        let h4 = h2.filter(|h| *h > 0).map(|h| duplicar(h, Some(segundo)));
        igual(h4, dobrado, "duplicar");
        let h3 = (h1 > 0).then(|| criar(especie, core::ptr::null()));
        igual(h3, de_novo, "criar de novo");
        assert_eq!(agir_como(a), 0);
        let guardado = bloco(&mut i);
        let (e, _) = (numero(&mut i), numero(&mut i));
        let trocado = bloco(&mut i);
        if h1 > 0 {
            conferir_guarda(h1, guardado, n);
            let r = mudar_guarda(h1, quais, troca);
            assert_eq!(if r < 0 { erro(r) } else { 0 }, e, "objeto {n}: trocar");
            if r == 0 {
                conferir_guarda(h1, trocado, n);
            }
        }
        for h in [Some(h1), h2, h3, h4].into_iter().flatten().filter(|h| *h > 0) {
            assert_eq!(fechar(h & 0xffff_ffff), 0);
        }
        assert_eq!(agir_como(0), 0);
    }
    assert_eq!(i, DADOS.len());
    assert_eq!(regras_dos_nomes(core::ptr::null()), 0);
    fichas[..quantas].iter().for_each(|f| _ = fechar(*f));
    diga!("[quem] {decisoes} decisões e {objetos} objetos como no Windows, com {quantas} fichas");
}

/// Descritor com o tamanho na frente: permissões e auditoria com uma regra cada, para todos.
fn auditada() -> [u8; 4 + 20 + 28 + 28] {
    let mut b = [0; 80];
    b[0] = 76;
    b[4..24].copy_from_slice(&[1, 0, 0x14, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 20, 0, 0, 0]);
    // Lista de 28 bytes; regra de 20, para S-1-1-0. Todos podem esperar pelo evento e nada mais.
    let mut lista = |i: usize, tipo: u8, sinais: u8, acesso: u32| {
        b[i..i + 12].copy_from_slice(&[2, 0, 28, 0, 1, 0, 0, 0, tipo, sinais, 20, 0]);
        b[i + 12..i + 16].copy_from_slice(&acesso.to_le_bytes());
        b[i + 16..i + 28].copy_from_slice(&[1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    };
    lista(24, 0, 0, 0x10_0000);
    lista(52, 2, 0x80, 0x1f_0003);
    b
}

/// O que o programa fraco tenta. O argumento é o número do processo forte.
fn fraco(forte: u64) -> ! {
    assert_eq!(abrir_processo(forte, 0x20), NEGADO, "gravar na memória do forte");
    assert_eq!(abrir_processo(forte, O_MAXIMO) & 0xf, 4, "o máximo possível");
    assert_eq!(acesso_de(4) & 0x30, 0, "o máximo não alcança a memória do forte");
    // O Windows deixa encerrar um processo do mesmo usuário, mesmo com integridade maior: o direito
    // conta como de execução. O comparador confirma.
    assert_eq!(acesso_de(4) & 1, 1);
    fechar(4);
    assert_eq!(abrir_processo(forte, 0x10), NEGADO, "ler a memória do forte");
    assert_eq!(abrir("do sistema", 0, 0x10_0000), NEGADO, "esperar o que é só do sistema");
    assert_eq!(abrir("de todos", 0, 2), NEGADO, "mudar o evento de todos");
    let h = abrir("de todos", 0, 0x10_0000);
    assert!(h > 0, "esperar o evento de todos: {h}");
    assert_eq!(mudar_evento(h, true), NEGADO, "usar um direito que o handle não tem");
    assert_eq!(duplicar(h, Some(0x1f_0003)), NEGADO, "ganhar direitos ao duplicar");
    assert_eq!(esperar_um(h, 0), 0);
    let mut b = [0; 1024];
    let minha = abrir_ficha(ESTE_PROCESSO, 0xf_01ff);
    assert!(minha > 0, "minha ficha: {minha}");
    let n = ler_ficha(minha, &mut b);
    assert!(n > 0);
    assert_eq!(criar_ficha(&b[..n as usize]), FALTA_PRIVILEGIO, "fazer uma ficha");
    assert_eq!(ajustar_ficha(minha, 2, 0x4000), FALTA_PRIVILEGIO, "subir a integridade");
    // Os 35 privilégios sumiram; só ficou o de atravessar pastas, que não se liga daqui.
    assert_eq!(ajustar_ficha(minha, 0, 1 << 20), 0, "ligar o que não tem");
    assert_eq!(ler_aviso(&mut b), FALTA_PRIVILEGIO, "ler a auditoria");
    assert_eq!(regras_dos_nomes(core::ptr::null()), FALTA_PRIVILEGIO);
    // Um filho do fraco nasce fraco, e o fraco manda no que é dele.
    let f = criar_processo("quem", 1 << 32);
    assert!(f > 0, "filho: {f}");
    assert_eq!(esperar_um(f, 5000), 0);
    assert_eq!(codigo(f), 7);
    let meu = criar_evento("do fraco", true, true);
    assert!(meu > 0);
    assert!(abrir("do fraco", 0, 0x1f_0003) > 0);
    sair(5)
}

fn separar() {
    let (eu, _) = quem_sou();
    // Só para administradores, que o programa fraco deixou de ser.
    let mut g = [0u8; 56];
    g[0] = 52;
    g[4..24].copy_from_slice(&[1, 0, 4, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0]);
    g[24..40].copy_from_slice(&[2, 0, 32, 0, 1, 0, 0, 0, 0, 0, 24, 0, 3, 0, 0x1f, 0]);
    g[40..56].copy_from_slice(&[1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 32, 2, 0, 0]);
    let n = "do sistema";
    let h = chamar5(5, [n.as_ptr() as u64, n.len() as u64, 3, 0, g.as_ptr() as u64]);
    assert!(h > 0, "evento do sistema: {h}");
    let g = auditada();
    let n = "de todos";
    let livre = chamar5(5, [n.as_ptr() as u64, n.len() as u64, 3, 0, g.as_ptr() as u64]);
    assert!(livre > 0, "evento auditado: {livre}");
    let minha = abrir_ficha(ESTE_PROCESSO, 0xf_01ff);
    // Sinais 1 (sem privilégios); administradores (S-1-5-32-544) só para negar.
    let mut pedido = [0u8; 28];
    pedido[0] = 1;
    pedido[4] = 1;
    pedido[12..].copy_from_slice(&[1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 32, 2, 0, 0]);
    let fraca = enfraquecer(minha, &pedido);
    assert!(fraca > 0, "ficha fraca: {fraca}");
    assert_eq!(ajustar_ficha(fraca, 2, 0x1000), 0);
    let r = chamar5(14, ["quem".as_ptr() as u64, 4, eu, 0, fraca as u64]);
    assert!(r > 0, "programa fraco: {r}");
    let h = r & 0xffff_ffff;
    fechar(r >> 32);
    assert_eq!(esperar_um(h, 20_000), 0);
    assert_eq!(codigo(h), 5, "o programa fraco falhou");
    fechar(h);
    // A recusa de mudar o evento de todos, feita pela conta do sistema, ficou anotada.
    let mut b = [0; 80];
    let n = ler_aviso(&mut b);
    assert_eq!(n, 24, "aviso");
    assert_eq!((b[4], b[8], &b[12..24]), (2, 0, &[1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0][..]));
    // A segunda é a tentativa de duplicar.
    assert_eq!(ler_aviso(&mut b), 24);
    assert_eq!(ler_aviso(&mut b), 0, "só as recusas são anotadas");
    diga!("[quem] o programa fraco não alcançou o resto, e as recusas foram anotadas");
}

#[no_mangle]
extern "C" fn inicio(argumento: u64) -> ! {
    if argumento == 1 << 32 {
        assert_eq!(abrir("do sistema", 0, 0x10_0000), NEGADO);
        sair(7)
    }
    if argumento != 0 {
        fraco(argumento)
    }
    repetir();
    let antes = sistema(12);
    repetir();
    // Os mapas do kernel podem guardar um pouco de folga.
    let sobra = sistema(12) - antes;
    assert!(sobra.abs() < 4096, "sobraram {sobra} bytes");
    separar();
    sair(0)
}
