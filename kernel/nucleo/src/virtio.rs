//! Dispositivos virtio 1.x por PCI: bloco, rede e vídeo (spec D02) e tela de toque (spec D08).
//!
//! O disco faz vários pedidos ao mesmo tempo. O vídeo só é testado no início.

use crate::celula::Celula;
use crate::cpu;
use crate::disco::{self, Disco, Meio};
use crate::dispositivo::{Registros, Resultado, Troca};
use crate::interrupcoes::{VETOR_DISCO, VETOR_REDE, VETOR_TOQUE};
use crate::memoria::mapear_dispositivo;
use crate::pci::{self, Acesso, Funcao, Lugar, Portas};
use crate::{diga, entrada, rede, relogio};
use alloc::vec::Vec;
use basculante_comum::discos::Pedido;
use basculante_comum::entrada::TelaDeToque;
use basculante_comum::PAGINA;
use core::sync::atomic::{fence, Ordering::*};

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

/// Disco virtio. Cada pedido usa uma vaga, com três itens da fila e um cabeçalho próprios; o disco
/// os termina na ordem que quiser.
pub struct Bloco {
    fila: Fila,
    m: Troca,
    itens: u16,
    /// Vagas sem pedido.
    livres: Vec<u16>,
}

impl Bloco {
    const ITENS: u16 = 64;
    const OFERTA: usize = 1024;
    const USADOS: usize = 2048;
    /// Pedidos ao mesmo tempo, se a fila do disco deixar.
    const VAGAS: u16 = 16;
    /// Bytes de cada cabeçalho, com a resposta do disco no meio.
    const CADA: usize = 32;
    const ESTADO: usize = 16;

    pub fn abrir(l: Lugar) -> Resultado<Disco> {
        let d = Dispositivo::abrir(l, 1 << 9)?;
        pci::ligar_msix(l, VETOR_DISCO)?;
        d.comum.gravar(22, 0u16);
        // O tamanho da fila é sempre uma potência de dois.
        let itens = d.comum.ler::<u16>(24).clamp(ITENS, Self::ITENS);
        let fila = d.fila_de(0, true, itens, Self::OFERTA, Self::USADOS)?;
        d.pronto();
        let p = d.proprio.ok_or("sem tamanho do disco")?;
        let setores = u64::from(p.ler::<u32>(0)) | u64::from(p.ler::<u32>(4)) << 32;
        let livres = (0..Self::VAGAS.min(itens / 3)).collect();
        let b = Bloco { fila, m: Troca::nova(PAGINA as usize)?, itens, livres };
        Disco::novo(Meio::Virtio(b), setores, d.aceitos & 1 << 9 != 0)
    }

    /// Quantos pedidos ainda cabem agora.
    pub fn vagas(&self) -> usize {
        self.livres.len()
    }

    /// Só com vaga.
    pub fn oferecer(&mut self, p: Pedido) {
        let (tipo, setor, dados) = match p {
            Pedido::Ler { setor, onde, bytes } => (0u32, setor, Some((onde, bytes, true))),
            Pedido::Gravar { setor, onde, bytes } => (1, setor, Some((onde, bytes, false))),
            Pedido::Guardar => (4, 0, None),
        };
        let vaga = self.livres.pop().expect("pedido sem vaga");
        let cabeca = usize::from(vaga) * Self::CADA;
        self.m.gravar(cabeca, tipo);
        self.m.gravar(cabeca + 4, 0u32);
        self.m.gravar(cabeca + 8, setor);
        self.m.gravar(cabeca + Self::ESTADO, 0xffu8);
        let e = self.m.fisico + cabeca as u64;
        let primeiro = vaga * 3;
        let (inicio, fim): (Pedaco, Pedaco) = ((e, 16, false), (e + Self::ESTADO as u64, 1, true));
        let f = &self.fila.m;
        let por = |item: u16, (e, n, escreve): Pedaco, segue: Option<u16>| {
            let i = usize::from(item) * 16;
            f.gravar(i, e);
            f.gravar(i + 8, n);
            f.gravar(i + 12, u16::from(segue.is_some()) | u16::from(escreve) << 1);
            f.gravar(i + 14, segue.unwrap_or(0));
        };
        por(primeiro, inicio, Some(primeiro + if dados.is_some() { 1 } else { 2 }));
        if let Some(d) = dados {
            por(primeiro + 1, d, Some(primeiro + 2));
        }
        por(primeiro + 2, fim, None);
        let vez: u16 = f.ler(Self::OFERTA + 2);
        f.gravar(Self::OFERTA + 4 + usize::from(vez % self.itens) * 2, primeiro);
        // O dispositivo só pode ver a contagem depois do pedido completo.
        fence(SeqCst);
        f.gravar(Self::OFERTA + 2, vez.wrapping_add(1));
        fence(SeqCst);
        self.fila.aviso.gravar(0, self.fila.numero);
    }

    /// Se algum pedido terminou.
    pub fn pronto(&self) -> bool {
        self.fila.m.ler::<u16>(Self::USADOS + 2) != self.fila.feitos
    }

    /// Resultado do próximo pedido terminado.
    pub fn colher(&mut self) -> Resultado<()> {
        fence(SeqCst);
        let onde = Self::USADOS + 4 + usize::from(self.fila.feitos % self.itens) * 8;
        let vaga = self.fila.m.ler::<u32>(onde) / 3;
        self.fila.feitos = self.fila.feitos.wrapping_add(1);
        let vaga = u16::try_from(vaga).ok().filter(|v| *v < Self::VAGAS && !self.livres.contains(v)).ok_or("o disco terminou o que ninguém pediu")?;
        self.livres.push(vaga);
        match self.m.ler::<u8>(usize::from(vaga) * Self::CADA + Self::ESTADO) {
            0 => Ok(()),
            _ => Err("o disco informou erro"),
        }
    }
}

/// Placa de rede: uma fila de vagas para o que chega e outra para o que sai.
pub struct PlacaVirtio {
    chegada: Fila,
    saida: Fila,
    quadros: Troca,
    mandados: Troca,
    comum: Registros,
    proprio: Registros,
    pub mac: [u8; 6],
    diz_o_cabo: bool,
    /// Pedidos entregues à fila de saída.
    foram: u16,
}

impl PlacaVirtio {
    const ITENS: u16 = 64;
    const OFERTA: usize = 1024;
    const USADOS: usize = 2048;
    const CADA: usize = 2048;
    /// O que o padrão põe antes de cada quadro.
    const CABECALHO: usize = 12;

    pub fn abrir(l: Lugar) -> Resultado<Self> {
        // Endereço próprio e situação do cabo.
        let d = Dispositivo::abrir(l, 1 << 5 | 1 << 16)?;
        let proprio = d.proprio.filter(|_| d.aceitos & 1 << 5 != 0).ok_or("sem endereço de rede")?;
        pci::ligar_msix(l, VETOR_REDE)?;
        // Mudanças do cabo avisam pelo mesmo caminho.
        d.comum.gravar(16, 0u16);
        let chegada = d.fila_de(0, true, Self::ITENS, Self::OFERTA, Self::USADOS)?;
        let saida = d.fila_de(1, false, Self::ITENS, Self::OFERTA, Self::USADOS)?;
        let memoria = || Troca::nova(usize::from(Self::ITENS) * Self::CADA);
        let (quadros, mandados) = (memoria()?, memoria()?);
        for i in 0..usize::from(Self::ITENS) {
            for (f, m, marca) in [(&chegada.m, &quadros, 2u16), (&saida.m, &mandados, 0)] {
                f.gravar(i * 16, m.fisico + (i * Self::CADA) as u64);
                f.gravar(i * 16 + 8, Self::CADA as u32);
                f.gravar(i * 16 + 12, marca);
            }
        }
        // Do que saiu ninguém precisa ser avisado.
        saida.m.gravar(Self::OFERTA, 1u16);
        d.pronto();
        let mut p = PlacaVirtio {
            mac: core::array::from_fn(|i| proprio.ler(i as u64)), diz_o_cabo: d.aceitos & 1 << 16 != 0,
            chegada, saida, quadros, mandados, comum: d.comum, proprio, foram: 0,
        };
        (0..Self::ITENS).for_each(|i| Self::oferecer(&mut p.chegada, i));
        p.chegada.aviso.gravar(0, p.chegada.numero);
        Ok(p)
    }

    fn oferecer(f: &mut Fila, item: u16) {
        let vez: u16 = f.m.ler(Self::OFERTA + 2);
        f.m.gravar(Self::OFERTA + 4 + usize::from(vez % Self::ITENS) * 2, item);
        fence(SeqCst);
        f.m.gravar(Self::OFERTA + 2, vez.wrapping_add(1));
        fence(SeqCst);
    }

    pub fn cabo(&self) -> bool {
        // Só vale se a descrição não mudou no meio da leitura.
        let _: u8 = self.comum.ler(21);
        !self.diz_o_cabo || self.proprio.ler::<u16>(6) & 1 != 0
    }

    pub fn receber(&mut self) -> Option<Vec<u8>> {
        let f = &mut self.chegada;
        if f.m.ler::<u16>(Self::USADOS + 2) == f.feitos {
            return None;
        }
        fence(SeqCst);
        let onde = Self::USADOS + 4 + usize::from(f.feitos % Self::ITENS) * 8;
        let item = f.m.ler::<u32>(onde) as u16 % Self::ITENS;
        let n = (f.m.ler::<u32>(onde + 4) as usize).clamp(Self::CABECALHO, Self::CADA);
        let b = self.quadros.copiar(usize::from(item) * Self::CADA + Self::CABECALHO, n - Self::CABECALHO);
        f.feitos = f.feitos.wrapping_add(1);
        Self::oferecer(f, item);
        f.aviso.gravar(0, f.numero);
        Some(b)
    }

    /// `false` se não há vaga agora.
    pub fn mandar(&mut self, b: &[u8]) -> bool {
        // A placa termina os pedidos na ordem em que os recebe, então cada vaga tem sua vez.
        let feitos: u16 = self.saida.m.ler(Self::USADOS + 2);
        if self.foram.wrapping_sub(feitos) >= Self::ITENS {
            return false;
        }
        if b.len() > Self::CADA - Self::CABECALHO {
            return true;
        }
        let i = self.foram % Self::ITENS;
        let onde = usize::from(i) * Self::CADA;
        self.mandados.por(onde, &[0; Self::CABECALHO]);
        self.mandados.por(onde + Self::CABECALHO, b);
        self.saida.m.gravar(usize::from(i) * 16 + 8, (Self::CABECALHO + b.len()) as u32);
        self.foram = self.foram.wrapping_add(1);
        Self::oferecer(&mut self.saida, i);
        self.saida.aviso.gravar(0, self.saida.numero);
        true
    }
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

/// Usa um dispositivo virtio, se for de um tipo conhecido.
pub fn iniciar(f: &Funcao, tela: (u32, u32)) -> Option<(&'static str, Resultado<()>)> {
    // Modelos novos são 0x1040 + tipo; os antigos têm número próprio.
    Some(match f.modelo {
        0x1042 | 0x1001 => ("disco", Bloco::abrir(f.lugar).and_then(|d| disco::estrear(d, "virtio"))),
        0x1041 | 0x1000 => ("rede", PlacaVirtio::abrir(f.lugar).and_then(|p| rede::estrear(rede::Aparelho::Virtio(p)))),
        0x1050 => ("vídeo", testar_video(f.lugar)),
        0x1052 => ("tela de toque", ligar_toque(f.lugar, tela)),
        _ => return None,
    })
}
