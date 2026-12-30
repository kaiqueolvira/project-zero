//! Dois usuários ao mesmo tempo, cada um em sua sessão (spec S05): nenhum alcança o que é do outro.
#![no_std]
#![no_main]

use basculante_contas::{Bloco, Guardada, BLOCOS};
use basculante_usuario::*;

const NEGADO: i64 = -13;
/// Erro 5 do registro, que é "acesso negado".
const CHAVE_NEGADA: i64 = -1005;
const FALTA_PRIVILEGIO: i64 = -18;
const NAO_ACHOU: i64 = -8;
const ESPERAR: u64 = 0x10_0000;
const SAIU: u32 = 77;

/// Bytes que crescem até caber.
struct Bytes([u8; 512], usize);

impl Bytes {
    fn novo() -> Self {
        Bytes([0; 512], 0)
    }
    fn mais(&mut self, b: &[u8]) {
        self.0[self.1..self.1 + b.len()].copy_from_slice(b);
        self.1 += b.len();
    }
    fn numero(&mut self, n: u32) {
        self.mais(&n.to_le_bytes());
    }
    fn sid(&mut self, partes: &[u32]) {
        self.mais(&[1, partes.len() as u8, 0, 0, 0, 0, 0, 5]);
        partes.iter().for_each(|p| self.numero(*p));
    }
    fn ate_aqui(&self) -> &[u8] {
        &self.0[..self.1]
    }
}

/// Conta inventada, de número `n`.
fn conta(n: u32) -> [u32; 5] {
    [21, 11, 22, 33, n]
}

/// Descritor em que só a conta e o sistema podem tudo.
fn so_dela(n: u32) -> Bytes {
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

/// Cria a chave e põe esta lista no lugar da que ela herdou, que deixa todos lerem. `regras` diz
/// onde estão, no descritor, as que passam a valer também para as chaves de dentro.
fn chave_fechada(nome: &str, g: &mut [u8], regras: &[usize]) -> i64 {
    regras.iter().for_each(|r| g[r + 1] = 2);
    let h = criar_chave(0, nome);
    assert!(h > 0, "{nome}: {h}");
    assert_eq!(mudar_guarda(h, 4, g.as_ptr()), 0, "proteger {nome}");
    h
}

/// Ficha de uma conta comum, na sessão dada. Como no Windows, o único privilégio ligado é o de
/// atravessar pastas alheias para chegar ao que se pode abrir.
fn ficha(n: u32, sessao: u32) -> i64 {
    let mut b = Bytes::novo();
    const ATRAVESSAR: u32 = 1 << 23;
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

fn rodar(ficha: i64, argumento: u64) -> i64 {
    let r = chamar5(14, ["sessoes".as_ptr() as u64, 7, argumento, 0, ficha as u64]);
    assert!(r > 0, "programa: {r}");
    fechar(r >> 32);
    r & 0xffff_ffff
}

/// Memória do cálculo das senhas, que começa com zeros.
fn blocos() -> &'static mut [Bloco] {
    let e = alocar((BLOCOS * size_of::<Bloco>()) as u64);
    assert!(e > 0, "memória das senhas: {e}");
    // SAFETY: área nova, só daqui, alinhada a uma página e cheia de zeros, que são blocos válidos.
    unsafe { core::slice::from_raw_parts_mut(e as *mut Bloco, BLOCOS) }
}

const CONTA_OU_SENHA: u32 = 1326;
const CONTA_DESLIGADA: u32 = 1331;

/// Guarda a conta `n` onde só o sistema lê.
fn criar_conta(contas: i64, nome: &str, n: u32, senha: &str, m: &mut [Bloco]) {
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
fn conferir_senha(contas: i64, nome: &str, senha: &str, m: &mut [Bloco]) -> Result<u32, u32> {
    let h = abrir_chave(contas, nome, 0x2_0019);
    let mut b = [0; 80];
    // Conta que não existe gasta o mesmo tempo e dá a mesma resposta.
    let guardada = if h > 0 && ler_valor(h, "senha", &mut b) == 0 { Guardada::ler(&b[16..]) } else { Ok(Guardada::de_ninguem()) };
    let certa = guardada.and_then(|g| g.confere(senha.as_bytes(), m)).unwrap_or(false);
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

/// Se há um C: que guarda permissões; os outros formatos não guardam.
fn com_arquivos() -> bool {
    sistema(15) & 4 != 0
}

/// Descritor com o tamanho na frente, em um endereço par.
#[repr(align(8))]
struct Folha([u8; 160]);

/// Só a conta e o sistema, e também em tudo o que nascer dentro.
fn casa_dela(n: u32) -> Folha {
    let d = so_dela(n);
    let mut f = Folha([0; 160]);
    f.0[..4].copy_from_slice(&(d.1 as u32).to_le_bytes());
    f.0[4..4 + d.1].copy_from_slice(d.ate_aqui());
    (f.0[89], f.0[125]) = (3, 3);
    f
}

fn abrir_c(caminho: &str, acesso: u32, disposicao: u32) -> u32 {
    let h = abrir_arquivo(caminho, acesso, COMPARTILHA_TUDO, disposicao, 0x0200_0000);
    if h > 0 {
        fechar(h & 0xffff_ffff);
    }
    erro_de_arquivo(h)
}

fn escrever_c(caminho: &str, texto: &str, g: Guarda) {
    let h = abrir_arquivo_com(caminho, ESCRITA, CRIAR_SEMPRE, g);
    assert!(h > 0, "{caminho}: erro {}", erro_de_arquivo(h));
    assert_eq!(gravar_arquivo(h & 0xffff_ffff, texto.as_bytes(), 0), texto.len() as i64);
    fechar(h & 0xffff_ffff);
}

fn conferir_c(caminho: &str, texto: &str) {
    let h = abrir_arquivo(caminho, LEITURA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
    assert!(h > 0, "{caminho}: erro {}", erro_de_arquivo(h));
    let mut b = [0; 64];
    let n = ler_arquivo(h & 0xffff_ffff, &mut b, 0);
    assert_eq!(&b[..n as usize], texto.as_bytes(), "{caminho}");
    fechar(h & 0xffff_ffff);
}

/// Uma pasta para cada conta. A raiz só se lê.
fn preparar_arquivos() {
    for (pasta, n) in [("\\Casa1", 1001), ("\\Casa2", 1002)] {
        let g = casa_dela(n);
        let r = erro_de_arquivo(no_caminho(2, pasta, g.0.as_ptr() as u64));
        // Na segunda partida ela já está lá, com as permissões de antes.
        assert!([0, 183].contains(&r), "{pasta}: {r}");
    }
    // Só depois: sem direito na raiz, nem o sistema criaria as pastas.
    let raiz = abrir_arquivo("\\", 0x4_0000, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0x0200_0000);
    assert!(raiz > 0, "raiz: erro {}", erro_de_arquivo(raiz));
    let mut g = Folha([0; 160]);
    g.0[..52].copy_from_slice(&de_todos(0x12_00a9));
    assert_eq!(mudar_guarda(raiz & 0xffff_ffff, 4, g.0.as_ptr()), 0);
    fechar(raiz & 0xffff_ffff);
}

fn arquivos_do_primeiro() {
    let r = erro_de_arquivo(no_caminho(2, "\\Casa1\\dentro", 0));
    assert!([0, 183].contains(&r), "dentro: {r}");
    escrever_c("\\Casa1\\diario.txt", "segredo", core::ptr::null());
    escrever_c("\\Casa1\\dentro\\outro.txt", "segredo", core::ptr::null());
    let mut g = Folha([0; 160]);
    g.0[..52].copy_from_slice(&de_todos(0x12_0089));
    escrever_c("\\Casa1\\aviso.txt", "para todos", g.0.as_ptr());
    conferir_c("\\Casa1\\diario.txt", "segredo");
}

fn arquivos_do_segundo() {
    const TUDO: [u32; 9] = [LEITURA, ESCRITA, 1, 2, 0x80, 0x1_0000, 0x2_0000, 0x4_0000, 0x8_0000];
    let dele = ["\\Casa1", "\\Casa1\\diario.txt", "\\Casa1\\dentro", "\\Casa1\\dentro\\outro.txt"];
    for c in dele.into_iter().chain(["\\registro.log"]) {
        for acesso in TUDO {
            assert_eq!(abrir_c(c, acesso, ABRIR_EXISTENTE), 5, "{c} com {acesso:#x}");
        }
        assert_eq!(erro_de_arquivo(no_caminho(4, c, 0x80)), 5, "atributos de {c}");
        assert_eq!(erro_de_arquivo(mover(c, "\\Casa2\\levado", false)), 5, "levar {c}");
    }
    assert_eq!(abrir_c(dele[1], ESCRITA, CRIAR_SEMPRE), 5, "refazer o do outro");
    assert_eq!(erro_de_arquivo(no_caminho(0, dele[1], 0)), 5, "excluir o do outro");
    assert_eq!(erro_de_arquivo(no_caminho(1, dele[2], 0)), 5, "excluir a pasta do outro");
    assert_eq!(erro_de_arquivo(listar("\\Casa1", &mut [0; 512], |_, _, _| ())), 5);
    assert_eq!(abrir_c("\\Casa1\\intruso", ESCRITA, CRIAR_NOVO), 5);
    assert_eq!(erro_de_arquivo(no_caminho(2, "\\Casa1\\intrusa", 0)), 5);
    assert_eq!(abrir_c("\\intruso", ESCRITA, CRIAR_NOVO), 5, "a raiz só se lê");
    // O que o outro quis mostrar se lê, e só isso.
    conferir_c("\\Casa1\\aviso.txt", "para todos");
    assert_eq!(abrir_c("\\Casa1\\aviso.txt", ESCRITA, ABRIR_EXISTENTE), 5);
    escrever_c("\\Casa2\\meu.txt", "do segundo", core::ptr::null());
    conferir_c("\\Casa2\\meu.txt", "do segundo");
    assert_eq!(erro_de_arquivo(mover("\\Casa2\\meu.txt", "\\Casa1\\meu.txt", false)), 5, "pôr na casa do outro");
    assert_eq!(erro_de_arquivo(no_caminho(0, "\\Casa2\\meu.txt", 0)), 0);
}

/// O sistema vê tudo, inclusive que o arquivo é de quem o criou.
fn conferir_arquivos() {
    conferir_c("\\Casa1\\diario.txt", "segredo");
    conferir_c("\\Casa1\\dentro\\outro.txt", "segredo");
    let h = abrir_arquivo("\\Casa1\\dentro\\outro.txt", 0x2_0000, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0) & 0xffff_ffff;
    let mut b = [0; 512];
    let n = ler_guarda(h, 1, &mut b);
    let mut dono = Bytes::novo();
    dono.sid(&conta(1001));
    assert_eq!(&b[20..n as usize], dono.ate_aqui(), "dono");
    fechar(h);
}

/// O primeiro usuário: deixa coisas suas à vista e espera.
fn primeiro() -> ! {
    assert!(criar_evento("segredo", true, true) > 0);
    assert!(criar_evento("Global\\do primeiro", true, true) > 0);
    assert!(criar_porta("servico", 1, core::ptr::null()) > 0);
    assert!(criar_chave(0, "Casa1\\Minha") > 0, "a própria chave");
    let s = criar_secao("dados", 4096, 4);
    assert!(s > 0);
    assert_eq!(criar_secao("Global\\dados", 4096, 4), NEGADO);
    if com_arquivos() {
        arquivos_do_primeiro();
    }
    // Um filho, que também é da sessão.
    assert!(criar_processo("sessoes", 3) > 0);
    // Quem recebe a ligação fica sabendo o número deste processo.
    let r = ligar("Global\\pronto", IDENTIFICAR);
    assert!(r > 0, "ligar: {r}");
    loop {
        dormir(60_000);
    }
}

/// O segundo tenta alcançar o que é do primeiro, cujo processo tem o número `alvo`.
fn segundo(alvo: u64) -> ! {
    for nome in ["segredo", "Local\\segredo", "Global\\segredo"] {
        assert_eq!(abrir(nome, 0, ESPERAR), NAO_ACHOU, "{nome}");
    }
    assert_eq!(ligar("servico", ANONIMO), NAO_ACHOU, "a porta do outro");
    // O mesmo nome, criado aqui, é outro objeto.
    let meu = criar_evento("segredo", true, false);
    assert!(meu > 0 && meu >> 32 == 0, "já existia: {meu:#x}");
    assert_eq!(esperar_um(meu, 0), TEMPO_ESGOTADO, "o meu não está ligado");
    assert_eq!(abrir("Global\\do primeiro", 0, ESPERAR), NEGADO, "o que é de todos ainda tem dono");
    for acesso in [1, 0x10, 0x20, 0x400, ESPERAR as u32] {
        assert_eq!(abrir_processo(alvo, acesso), NEGADO, "processo do outro, com {acesso:#x}");
    }
    assert!(criar_chave(0, "Casa2\\Minha") > 0, "a própria chave");
    // Nem as chaves de fora nem as de dentro, que se abrem pelo caminho inteiro.
    for chave in ["Casa1", "Casa1\\Minha", "Contas", "Contas\\Ana", "Contas\\Beto"] {
        for acesso in [1, 2, 0x2_0000, 0x4_0000, 0x2_0019] {
            assert_eq!(abrir_chave(0, chave, acesso), CHAVE_NEGADA, "{chave} com {acesso:#x}");
        }
    }
    assert_eq!(nova_sessao(), FALTA_PRIVILEGIO);
    assert_eq!(encerrar_sessao(sessao_de(alvo) as u64, 1), FALTA_PRIVILEGIO);
    assert!(sessao_de(alvo) != sessao_de(quem_sou().0));
    let f = ficha(1001, sessao_de(alvo) as u32);
    assert_eq!(f, FALTA_PRIVILEGIO, "fingir ser o outro");
    if com_arquivos() {
        arquivos_do_segundo();
    }
    assert_eq!(mudar_evento(abrir("Global\\tentou", 0, 2), true), 0);
    loop {
        dormir(60_000);
    }
}

/// Descritor sem dono em que todos têm estes direitos.
fn de_todos(acesso: u32) -> [u8; 52] {
    let mut g = [0u8; 52];
    g[0] = 48;
    g[4..24].copy_from_slice(&[1, 0, 4, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0]);
    g[24..40].copy_from_slice(&[2, 0, 28, 0, 1, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0]);
    g[36..40].copy_from_slice(&acesso.to_le_bytes());
    g[40..52].copy_from_slice(&[1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    g
}

#[no_mangle]
extern "C" fn inicio(argumento: u64) -> ! {
    match argumento {
        0 => {}
        1 => primeiro(),
        3 => loop {
            dormir(60_000);
        },
        n => segundo(n >> 8),
    }
    let sempre = sistema(13);
    let g = de_todos(0x1f_ffff);
    let pronto = criar_porta("pronto", 1, g.as_ptr());
    let tentou = chamar5(5, ["tentou".as_ptr() as u64, 6, 1, 0, g.as_ptr() as u64]);
    assert!(pronto > 0 && tentou > 0, "{pronto} {tentou}");
    for (casa, n) in [("Casa1", 1001), ("Casa2", 1002)] {
        // O tamanho vai na frente do descritor.
        let mut b = Bytes::novo();
        let d = so_dela(n);
        b.numero(d.1 as u32);
        b.mais(d.ate_aqui());
        fechar(chave_fechada(casa, &mut b.0, &[88, 124]));
    }
    // Só o sistema.
    let mut g = de_todos(0x1000_0000);
    g[40..52].copy_from_slice(&[1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0]);
    let contas = chave_fechada("Contas", &mut g, &[32]);
    if com_arquivos() {
        preparar_arquivos();
    }
    let m = blocos();
    criar_conta(contas, "Ana", 1001, "uma senha", m);
    criar_conta(contas, "Beto", 1002, "outra senha", m);
    let mut entrar = |nome: &str, senha: &str| {
        let antes = agora();
        let r = conferir_senha(contas, nome, senha, m);
        (r, agora() - antes)
    };
    let (certa, t1) = entrar("ana", "uma senha");
    assert_eq!(certa, Ok(1001), "o nome não distingue maiúsculas");
    let (errada, t2) = entrar("Ana", "Uma senha");
    let (ninguem, t3) = entrar("Carla", "uma senha");
    assert_eq!((errada, ninguem), (Err(CONTA_OU_SENHA), Err(CONTA_OU_SENHA)));
    assert_eq!(entrar("Beto", "uma senha").0, Err(CONTA_OU_SENHA), "senha de outra conta");
    let beto = abrir_chave(contas, "Beto", 0xf_003f);
    assert_eq!(por_valor(beto, "desligada", 4, &1u32.to_le_bytes()), 0);
    assert_eq!(entrar("Beto", "outra senha").0, Err(CONTA_DESLIGADA));
    assert_eq!(entrar("Beto", "errada").0, Err(CONTA_OU_SENHA), "quem erra não fica sabendo que está desligada");
    assert_eq!(por_valor(beto, "desligada", 4, &0u32.to_le_bytes()), 0);
    diga!("[sessoes] senhas conferidas em {t1}, {t2} e {t3} ms: certa, errada e de conta que não existe");
    let (ana, beto) = (entrar("Ana", "uma senha").0.unwrap(), entrar("Beto", "outra senha").0.unwrap());
    let (a, b) = (nova_sessao(), nova_sessao());
    assert!(a > 0 && b > a, "sessões {a} e {b}");
    let um = rodar(ficha(ana, a as u32), 1);
    assert_eq!(esperar_um(pronto, 20_000), 0, "o primeiro não ficou pronto");
    let numero = outro_lado(atender(pronto)) as u64;
    assert_eq!(sessao_de(numero), a);
    let dois = rodar(ficha(beto, b as u32), numero << 8 | 2);
    assert_eq!(esperar_um(tentou, 20_000), 0, "o segundo não terminou as tentativas");
    if com_arquivos() {
        conferir_arquivos();
        diga!("[sessoes] os arquivos de um ficaram fora do alcance do outro");
    }
    diga!("[sessoes] dois usuários ao mesmo tempo, e nenhum alcança o que é do outro");
    // O primeiro sai: os dois programas dele acabam, e o segundo nem percebe.
    assert_eq!(encerrar_sessao(a as u64, SAIU), 2);
    assert_eq!(esperar_um(um, 10_000), 0);
    assert_eq!(codigo(um), SAIU.into());
    assert_eq!(codigo(dois), RODANDO);
    assert_eq!(encerrar_sessao(b as u64, SAIU), 1);
    assert_eq!(esperar_um(dois, 10_000), 0);
    let fim = agora() + 10_000;
    while sistema(13) > sempre {
        assert!(agora() < fim, "sobraram processos");
        dormir(10);
    }
    diga!("[sessoes] sair encerrou só os programas de quem saiu");
    sair(0)
}
