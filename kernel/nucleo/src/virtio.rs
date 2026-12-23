//! Dispositivos virtio 1.x por PCI: bloco, rede e vídeo (spec D02) e tela de toque (spec D08).
//!
//! Etapa básica: um pedido por vez em cada fila. Depois do início, só o disco da troca e a tela de toque são
//! usados.

use crate::cpu;
use crate::celula::Celula;
use crate::interrupcoes::{VETOR_DISCO, VETOR_TOQUE};
use crate::memoria::{espelho, mapear_dispositivo};
use crate::pci::{self, Acesso, Funcao, Lugar, Portas};
use crate::{diga, entrada, memoria, processos, relogio, troca};
use basculante_comum::entrada::TelaDeToque;
use basculante_comum::estado::Id;
use basculante_comum::PAGINA;
use core::ptr::NonNull;
use core::sync::atomic::{fence, AtomicU32, Ordering::*};

type Resultado<T> = Result<T, &'static str>;

static INTERRUPCOES: AtomicU32 = AtomicU32::new(0);

pub fn interrupcao() {
    INTERRUPCOES.fetch_add(1, Relaxed);
}

/// Registradores de um dispositivo, já mapeados.
#[derive(Clone, Copy)]
struct Registros(u64);

impl Registros {
    fn ler<T>(self, p: u64) -> T {
        // SAFETY: a área veio de `mapear_dispositivo`, e as posições usadas estão no padrão.
        unsafe { ((self.0 + p) as *const T).read_volatile() }
    }
    fn gravar<T>(self, p: u64, v: T) {
        // SAFETY: como em `ler`.
        unsafe { ((self.0 + p) as *mut T).write_volatile(v) }
    }
    /// O padrão manda gravar 64 bits em duas metades.
    fn gravar64(self, p: u64, v: u64) {
        self.gravar(p, v as u32);
        self.gravar(p + 4, (v >> 32) as u32);
    }
}

/// Memória física seguida, que o dispositivo também acessa. Nunca é devolvida.
struct Troca {
    fisico: u64,
    p: NonNull<u8>,
    tamanho: usize,
}

// SAFETY: a memória é só deste valor (e do dispositivo); o ponteiro não é de nenhum processador.
unsafe impl Send for Troca {}

impl Troca {
    fn nova(tamanho: usize) -> Resultado<Self> {
        let n = tamanho.div_ceil(PAGINA as usize);
        let fisico =
            memoria::com(|g| g.seguidos(n as u64)).ok_or("sem memória para o dispositivo")?;
        let p = espelho(fisico);
        // SAFETY: quadros recém-obtidos, no espelho.
        unsafe { p.write_bytes(0, n * PAGINA as usize) };
        let p = NonNull::new(p).ok_or("endereço nulo")?;
        Ok(Troca { fisico, p, tamanho: n * PAGINA as usize })
    }

    fn lugar<T>(&self, pos: usize) -> *mut T {
        assert!(pos + size_of::<T>() <= self.tamanho && pos.is_multiple_of(align_of::<T>()));
        // SAFETY: conferido acima.
        unsafe { self.p.as_ptr().add(pos).cast() }
    }

    fn ler<T: Copy>(&self, pos: usize) -> T {
        // SAFETY: `lugar` conferiu; o dispositivo pode mudar o valor, por isso é volátil. Só é
        // usada com inteiros.
        unsafe { self.lugar::<T>(pos).read_volatile() }
    }

    fn gravar<T>(&self, pos: usize, v: T) {
        // SAFETY: como em `ler`.
        unsafe { self.lugar::<T>(pos).write_volatile(v) }
    }

    fn por(&self, pos: usize, b: &[u8]) {
        b.iter().enumerate().for_each(|(i, x)| self.gravar(pos + i, *x));
    }

    fn igual(&self, pos: usize, b: &[u8]) -> bool {
        b.iter().enumerate().all(|(i, x)| self.ler::<u8>(pos + i) == *x)
    }
}

const ITENS: u16 = 8;
// Posições das três partes da fila dentro de uma página.
const OFERTA: usize = 256;
const USADOS: usize = 512;

/// Um pedaço de um pedido: endereço físico, tamanho e se é o dispositivo quem escreve.
type Pedaco = (u64, u32, bool);

struct Fila {
    m: Troca,
    aviso: Registros,
    numero: u16,
    feitos: u16,
}

impl Fila {
    /// Entrega um pedido, que ocupa a fila inteira até terminar.
    fn oferecer(&mut self, pedacos: &[Pedaco]) {
        assert!(!pedacos.is_empty() && pedacos.len() <= usize::from(ITENS));
        for (i, (e, n, escreve)) in pedacos.iter().enumerate() {
            let ultimo = i + 1 == pedacos.len();
            self.m.gravar(i * 16, *e);
            self.m.gravar(i * 16 + 8, *n);
            self.m.gravar(i * 16 + 12, u16::from(!ultimo) | u16::from(*escreve) << 1);
            self.m.gravar(i * 16 + 14, if ultimo { 0 } else { i as u16 + 1 });
        }
        let vez: u16 = self.m.ler(OFERTA + 2);
        self.m.gravar(OFERTA + 4 + usize::from(vez % ITENS) * 2, 0u16);
        // O dispositivo só pode ver a contagem depois do pedido completo.
        fence(SeqCst);
        self.m.gravar(OFERTA + 2, vez.wrapping_add(1));
        fence(SeqCst);
        self.aviso.gravar(0, self.numero);
    }

    fn pronta(&self) -> bool {
        self.m.ler::<u16>(USADOS + 2) != self.feitos
    }

    /// Espera o pedido terminar, com limite, e devolve quantos bytes o dispositivo escreveu.
    /// Sem `dormir`, consulta sem parar: é o único jeito com as interrupções desligadas.
    fn terminar(&mut self, dormir: bool) -> Resultado<u32> {
        let pronto = || self.m.ler::<u16>(USADOS + 2) != self.feitos;
        let fim = relogio::pulsos() + 2 * relogio::PULSOS_POR_SEGUNDO;
        while dormir && !pronto() && relogio::pulsos() < fim {
            cpu::esperar_interrupcao();
        }
        if !relogio::aguardar(if dormir { 0 } else { 30_000 }, pronto) {
            return Err("o dispositivo não respondeu");
        }
        fence(SeqCst);
        let n = self.m.ler(USADOS + 4 + usize::from(self.feitos % ITENS) * 8 + 4);
        self.feitos = self.feitos.wrapping_add(1);
        Ok(n)
    }

    fn pedir(&mut self, pedacos: &[Pedaco], dormir: bool) -> Resultado<u32> {
        self.oferecer(pedacos);
        self.terminar(dormir)
    }
}

struct Dispositivo {
    comum: Registros,
    avisos: Registros,
    multiplicador: u32,
    proprio: Option<Registros>,
    /// Recursos extras combinados.
    aceitos: u32,
}

const ESTADO: u64 = 20;

impl Dispositivo {
    /// Acha os registradores, reinicia e combina os recursos. `extras` são os bits 0 a 31
    /// que aceitamos, se o dispositivo tiver.
    fn abrir(l: Lugar, extras: u32) -> Resultado<Self> {
        pci::ligar(l);
        let (mut comum, mut avisos, mut proprio, mut multiplicador) = (None, None, None, 0);
        for (p, id) in pci::capacidades(&mut Portas, l) {
            if id != 9 || p > 0xec {
                continue;
            }
            let tipo = (Portas.ler(l, p) >> 24) as u8;
            if !matches!(tipo, 1 | 2 | 4) {
                continue;
            }
            let Some(base) = pci::regiao(&mut Portas, l, Portas.ler(l, p + 4) as u8) else {
                continue;
            };
            let (inicio, n) = (Portas.ler(l, p + 8), Portas.ler(l, p + 12));
            if n == 0 || n > 1 << 20 {
                continue;
            }
            let e = mapear_dispositivo(base + u64::from(inicio), n.into())
                .map_err(|_| "não mapeou os registradores")?;
            // Vale a primeira de cada tipo.
            match tipo {
                1 if comum.is_none() && n >= 56 => comum = Some(Registros(e)),
                2 if avisos.is_none() => {
                    avisos = Some(Registros(e));
                    multiplicador = Portas.ler(l, p + 16);
                }
                4 if proprio.is_none() => proprio = Some(Registros(e)),
                _ => {}
            }
        }
        let d = Dispositivo {
            comum: comum.ok_or("sem interface virtio 1.x")?,
            avisos: avisos.ok_or("sem área de avisos")?,
            multiplicador,
            proprio,
            aceitos: 0,
        };
        let c = d.comum;
        c.gravar(ESTADO, 0u8);
        if !(0..1_000_000).any(|_| c.ler::<u8>(ESTADO) == 0) {
            return Err("não reiniciou");
        }
        c.gravar(ESTADO, 1u8);
        c.gravar(ESTADO, 3u8);
        c.gravar(0, 0u32);
        let baixos = c.ler::<u32>(4) & extras;
        c.gravar(0, 1u32);
        if c.ler::<u32>(4) & 1 == 0 {
            return Err("não aceita virtio 1.x");
        }
        c.gravar(8, 0u32);
        c.gravar(12, baixos);
        c.gravar(8, 1u32);
        c.gravar(12, 1u32);
        c.gravar(ESTADO, 11u8);
        if c.ler::<u8>(ESTADO) & 8 == 0 {
            return Err("recusou os recursos pedidos");
        }
        Ok(Dispositivo { aceitos: baixos, ..d })
    }

    /// `aviso_msix`: usa a entrada 0 da tabela MSI-X para esta fila.
    fn fila(&self, numero: u16, aviso_msix: bool) -> Resultado<Fila> {
        self.fila_de(numero, aviso_msix, ITENS, OFERTA, USADOS)
    }

    /// Fila com o tamanho e as posições dadas, que precisam caber em uma página.
    fn fila_de(&self, numero: u16, aviso_msix: bool, itens: u16, oferta: usize, usados: usize) -> Resultado<Fila> {
        let c = self.comum;
        c.gravar(22, numero);
        if numero >= c.ler::<u16>(18) || c.ler::<u16>(24) < itens {
            return Err("fila ausente ou pequena");
        }
        c.gravar(24, itens);
        if aviso_msix {
            c.gravar(26, 0u16);
            if c.ler::<u16>(26) != 0 {
                return Err("recusou o MSI-X");
            }
        }
        let m = Troca::nova(PAGINA as usize)?;
        c.gravar64(32, m.fisico);
        c.gravar64(40, m.fisico + oferta as u64);
        c.gravar64(48, m.fisico + usados as u64);
        let posicao = u64::from(c.ler::<u16>(30)) * u64::from(self.multiplicador);
        c.gravar(28, 1u16);
        Ok(Fila { m, aviso: Registros(self.avisos.0 + posicao), numero, feitos: 0 })
    }

    fn pronto(&self) {
        self.comum.gravar(ESTADO, 15u8);
    }
}

const SETOR: usize = 512;

pub struct Disco {
    fila: Fila,
    m: Troca,
    pub setores: u64,
    /// Guarda dados em memória própria até receber `BARREIRA`.
    pub tem_barreira: bool,
    perdido: bool,
}

// Tipos de pedido.
pub const LER: u32 = 0;
pub const GRAVAR: u32 = 1;
pub const BARREIRA: u32 = 4;

impl Disco {
    fn abrir(l: Lugar) -> Resultado<Self> {
        let d = Dispositivo::abrir(l, 1 << 9)?;
        pci::ligar_msix(l, VETOR_DISCO)?;
        let fila = d.fila(0, true)?;
        d.pronto();
        let p = d.proprio.ok_or("sem tamanho do disco")?;
        let setores = u64::from(p.ler::<u32>(0)) | u64::from(p.ler::<u32>(4)) << 32;
        Ok(Disco { fila, m: Troca::nova(PAGINA as usize)?, setores, tem_barreira: d.aceitos & 1 << 9 != 0, perdido: false })
    }

    /// Dados na posição `DADOS` da memória de troca.
    fn pedir(&mut self, gravar: bool, setor: u64) -> Resultado<()> {
        self.pedir_em(gravar, setor, self.m.fisico + Self::DADOS as u64, SETOR as u32, true)
    }

    /// Lê ou grava `n` bytes direto na memória física dada.
    pub fn pedir_em(&mut self, gravar: bool, setor: u64, onde: u64, n: u32, dormir: bool) -> Resultado<()> {
        self.oferecer(u32::from(gravar), setor, Some((onde, n)));
        self.fila.terminar(dormir)?;
        self.resposta()
    }

    const ESTADO: usize = 16;

    fn oferecer(&mut self, tipo: u32, setor: u64, dados: Option<(u64, u32)>) {
        self.m.gravar(0, tipo);
        self.m.gravar(4, 0u32);
        self.m.gravar(8, setor);
        self.m.gravar(Self::ESTADO, 0xffu8);
        let f = self.m.fisico;
        let (inicio, fim) = ((f, 16, false), (f + Self::ESTADO as u64, 1, true));
        match dados {
            Some((onde, n)) => self.fila.oferecer(&[inicio, (onde, n, tipo == LER), fim]),
            None => self.fila.oferecer(&[inicio, fim]),
        }
    }

    fn resposta(&self) -> Resultado<()> {
        match self.m.ler::<u8>(Self::ESTADO) {
            0 => Ok(()),
            _ => Err("o disco informou erro"),
        }
    }

    /// Faz um pedido com a thread parada até a interrupção ligar `sinal`. Um disco que passa de um
    /// minuto sem responder não é mais usado, porque ainda pode mexer na memória do pedido.
    pub fn pedir_dormindo(&mut self, tipo: u32, setor: u64, dados: Option<(u64, u32)>, sinal: Id) -> Resultado<()> {
        if self.perdido {
            return Err("o disco parou de responder");
        }
        self.oferecer(tipo, setor, dados);
        let fim = relogio::pulsos() + 60 * relogio::PULSOS_POR_SEGUNDO;
        while !self.fila.pronta() {
            if relogio::pulsos() > fim {
                self.perdido = true;
                return Err("o disco parou de responder");
            }
            processos::dormir(sinal, Some(relogio::PULSOS_POR_SEGUNDO));
        }
        self.fila.terminar(false)?;
        self.resposta()
    }
    const DADOS: usize = 512;
}

/// Disco com arquivos, até a thread dona dele o pegar.
static VOLUME: Celula<Option<Disco>> = Celula::nova(None);

pub fn ha_volume() -> bool {
    VOLUME.com(|v| v.is_some())
}
pub fn tomar_volume() -> Option<Disco> {
    VOLUME.com(Option::take)
}

/// Lê o começo, copia o setor 1 para o 2 e confere. Só acontece com o disco de teste, que
/// começa com uma marca nossa: outro disco é apenas lido.
fn testar_disco(l: Lugar) -> Resultado<()> {
    let mut d = Disco::abrir(l)?;
    let antes = INTERRUPCOES.load(Relaxed);
    d.pedir(false, 0)?;
    diga!("disco: {} setores, setor 0 lido", d.setores);
    if d.m.igual(Disco::DADOS, troca::MARCA) {
        let n = troca::instalar(d)?;
        diga!("disco: usado para a troca, com {n} páginas");
        return Ok(());
    }
    // Assinatura de boot e o nome do formato. A descrição inteira é conferida ao montar.
    let formato = d.m.igual(Disco::DADOS + 3, b"EXFAT   ") || d.m.igual(Disco::DADOS + 82, b"FAT32   ");
    if formato && d.m.igual(Disco::DADOS + 510, &[0x55, 0xaa]) && !ha_volume() {
        VOLUME.com(|v| *v = Some(d));
        return Ok(());
    }
    if !d.m.igual(Disco::DADOS, b"BASCULANTE DISCO DE TESTE") {
        return Ok(());
    }
    d.pedir(false, 1)?;
    let mut copia = [0u8; SETOR];
    copia.iter_mut().enumerate().for_each(|(i, b)| *b = d.m.ler(Disco::DADOS + i));
    d.pedir(true, 2)?;
    d.m.por(Disco::DADOS, &[0; SETOR]);
    d.pedir(false, 2)?;
    if !d.m.igual(Disco::DADOS, &copia) {
        return Err("o setor gravado voltou diferente");
    }
    if d.pedir(false, d.setores).is_ok() {
        return Err("leu além do fim do disco");
    }
    diga!("disco: leitura e gravação certas, {} interrupções", INTERRUPCOES.load(Relaxed) - antes);
    Ok(())
}

/// Pergunta, por ARP, quem é 10.0.2.2, o roteador da rede interna do QEMU.
fn testar_rede(l: Lugar) -> Resultado<()> {
    const CABECALHO: usize = 12;
    const EU: [u8; 4] = [10, 0, 2, 15];
    const ELE: [u8; 4] = [10, 0, 2, 2];
    let d = Dispositivo::abrir(l, 1 << 5)?;
    let (mut chegada, mut saida) = (d.fila(0, false)?, d.fila(1, false)?);
    d.pronto();
    let p = d.proprio.ok_or("sem endereço de rede")?;
    let mac: [u8; 6] = core::array::from_fn(|i| p.ler(i as u64));
    let (r, e) = (Troca::nova(PAGINA as usize)?, Troca::nova(PAGINA as usize)?);
    chegada.oferecer(&[(r.fisico, 2048, true)]);
    let quadro = CABECALHO;
    e.por(quadro, &[0xff; 6]);
    e.por(quadro + 6, &mac);
    // Tipo ARP; Ethernet e IPv4; pergunta.
    e.por(quadro + 12, &[8, 6, 0, 1, 8, 0, 6, 4, 0, 1]);
    e.por(quadro + 22, &mac);
    e.por(quadro + 28, &EU);
    e.por(quadro + 38, &ELE);
    saida.pedir(&[(e.fisico, CABECALHO as u32 + 60, false)], true)?;
    diga!("rede: pacote enviado");
    for _ in 0..8 {
        let n = chegada.terminar(true)? as usize;
        // Resposta ARP vinda de quem perguntamos.
        if n >= quadro + 42 && r.igual(quadro + 12, &[8, 6]) && r.igual(quadro + 20, &[0, 2])
            && r.igual(quadro + 28, &ELE)
        {
            diga!("rede: resposta recebida");
            return Ok(());
        }
        chegada.oferecer(&[(r.fisico, 2048, true)]);
    }
    Err("nenhuma resposta ARP")
}

/// Mostra quatro faixas de cor na placa de vídeo virtio.
fn testar_video(l: Lugar) -> Resultado<()> {
    const LARGURA: u32 = 640;
    const ALTURA: u32 = 480;
    const CORES: [u32; 4] = [0xd0_4a_3a, 0x3a_a8_5a, 0x3a_6a_d0, 0xe0_b8_30];
    let d = Dispositivo::abrir(l, 0)?;
    let mut fila = d.fila(0, false)?;
    d.pronto();
    let imagem = Troca::nova((LARGURA * ALTURA * 4) as usize)?;
    for y in 0..ALTURA {
        for x in 0..LARGURA {
            imagem.gravar(((y * LARGURA + x) * 4) as usize, CORES[(y / (ALTURA / 4)) as usize]);
        }
    }
    let m = Troca::nova(PAGINA as usize)?;
    let mut mandar = |comando: u32, corpo: &[u32]| {
        m.por(0, &[0; 24]);
        m.gravar(0, comando);
        corpo.iter().enumerate().for_each(|(i, v)| m.gravar(24 + i * 4, *v));
        m.gravar(2048, 0u32);
        let n = 24 + corpo.len() as u32 * 4;
        fila.pedir(&[(m.fisico, n, false), (m.fisico + 2048, 24, true)], true)?;
        // 0x1100 = "certo, sem dados".
        if m.ler::<u32>(2048) == 0x1100 { Ok(()) } else { Err("a placa recusou um comando") }
    };
    let (f, n) = (imagem.fisico, LARGURA * ALTURA * 4);
    // Imagem 1, em azul-verde-vermelho; sua memória; a saída 0; copiar; mostrar.
    mandar(0x101, &[1, 2, LARGURA, ALTURA])?;
    mandar(0x106, &[1, 1, f as u32, (f >> 32) as u32, n, 0])?;
    mandar(0x103, &[0, 0, LARGURA, ALTURA, 0, 1])?;
    mandar(0x105, &[0, 0, LARGURA, ALTURA, 0, 0, 1, 0])?;
    mandar(0x104, &[0, 0, LARGURA, ALTURA, 1, 0])?;
    diga!("vídeo: imagem de {LARGURA} x {ALTURA} mostrada");
    Ok(())
}

/// Tela de toque: o aparelho enche os espaços da fila com avisos de 8 bytes.
struct TelaVirtio {
    fila: Fila,
    toque: TelaDeToque,
}

static TELA: Celula<Option<TelaVirtio>> = Celula::nova(None);

impl TelaVirtio {
    const ITENS: u16 = 64;
    const OFERTA: usize = 1024;
    const USADOS: usize = 2048;
    const AVISOS: usize = 3072;

    fn abrir(l: Lugar, largura: u32, altura: u32) -> Resultado<Option<Self>> {
        let d = Dispositivo::abrir(l, 0)?;
        let p = d.proprio.ok_or("sem descrição do aparelho")?;
        // Pergunta um dado da descrição e devolve quantos bytes ele tem.
        let perguntar = |qual: u8, parte: u8| {
            p.gravar(0, qual);
            p.gravar(1, parte);
            p.ler::<u8>(2)
        };
        // Faixa dos eixos X e Y de vários toques. Quem não tem é outro tipo de aparelho.
        let mut faixa = [(0, 0); 2];
        for (f, eixo) in faixa.iter_mut().zip([0x35, 0x36]) {
            if perguntar(0x12, eixo) < 8 {
                return Ok(None);
            }
            *f = (p.ler::<u32>(8) as i32, p.ler::<u32>(12) as i32);
        }
        pci::ligar_msix(l, VETOR_TOQUE)?;
        let fila = d.fila_de(0, true, Self::ITENS, Self::OFERTA, Self::USADOS)?;
        d.pronto();
        let mut t = TelaVirtio { fila, toque: TelaDeToque::nova(faixa, largura, altura) };
        for i in 0..Self::ITENS {
            let m = &t.fila.m;
            let n = usize::from(i);
            m.gravar(n * 16, m.fisico + (Self::AVISOS + n * 8) as u64);
            m.gravar(n * 16 + 8, 8u32);
            // O aparelho é quem escreve.
            m.gravar(n * 16 + 12, 2u16);
            t.oferecer(i);
        }
        t.fila.aviso.gravar(0, t.fila.numero);
        Ok(Some(t))
    }

    fn oferecer(&mut self, item: u16) {
        let m = &self.fila.m;
        let vez: u16 = m.ler(Self::OFERTA + 2);
        m.gravar(Self::OFERTA + 4 + usize::from(vez % Self::ITENS) * 2, item);
        fence(SeqCst);
        m.gravar(Self::OFERTA + 2, vez.wrapping_add(1));
        fence(SeqCst);
    }

    fn atender(&mut self) {
        let mut algum = false;
        while self.fila.m.ler::<u16>(Self::USADOS + 2) != self.fila.feitos {
            fence(SeqCst);
            let feito = usize::from(self.fila.feitos % Self::ITENS);
            let item = self.fila.m.ler::<u32>(Self::USADOS + 4 + feito * 8) as u16 % Self::ITENS;
            let onde = Self::AVISOS + usize::from(item) * 8;
            let m = &self.fila.m;
            let (tipo, codigo, valor) = (m.ler(onde), m.ler(onde + 2), m.ler(onde + 4));
            self.toque.aviso(tipo, codigo, valor, entrada::toque);
            self.fila.feitos = self.fila.feitos.wrapping_add(1);
            self.oferecer(item);
            algum = true;
        }
        if algum {
            self.fila.aviso.gravar(0, self.fila.numero);
        }
    }
}

pub fn atender_toque() {
    TELA.com(|t| {
        if let Some(t) = t {
            t.atender();
        }
    });
}

fn ligar_toque(l: Lugar, (largura, altura): (u32, u32)) -> Resultado<()> {
    if let Some(t) = TelaVirtio::abrir(l, largura, altura)? {
        TELA.com(|x| *x = Some(t));
        diga!("tela de toque: pronta");
    }
    Ok(())
}

/// Lista o barramento e usa os dispositivos virtio que achar. Devolve se todos funcionaram.
pub fn iniciar(tela: (u32, u32)) -> bool {
    let mut achados = [None::<Funcao>; 32];
    let mut n = 0;
    pci::enumerar(&mut Portas, |_, f| {
        let Lugar { barramento: b, dispositivo: d, funcao: u } = f.lugar;
        let [c, s, i] = f.classe;
        diga!("pci {b:02x}:{d:02x}.{u} {:04x}:{:04x} classe {c:02x}{s:02x}{i:02x}", f.fabricante, f.modelo);
        if f.fabricante == 0x1af4 && n < achados.len() {
            achados[n] = Some(f);
            n += 1;
        }
    });
    let mut certo = true;
    for f in achados.into_iter().flatten() {
        // Modelos novos são 0x1040 + tipo; os antigos têm número próprio.
        let r = match f.modelo {
            0x1042 | 0x1001 => ("disco", testar_disco(f.lugar)),
            0x1041 | 0x1000 => ("rede", testar_rede(f.lugar)),
            0x1050 => ("vídeo", testar_video(f.lugar)),
            0x1052 => ("tela de toque", ligar_toque(f.lugar, tela)),
            _ => continue,
        };
        if let (nome, Err(m)) = r {
            diga!("{nome}: FALHOU: {m}");
            certo = false;
        }
    }
    certo
}
