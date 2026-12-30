//! Controlador de interrupções de cada processador, seu relógio e a hora do kernel (spec K01).

use crate::cpu::*;
use crate::celula::Celula;
use crate::interrupcoes::{indice, VETOR_AVISO, VETOR_ESPURIO, VETOR_RELOGIO};
use crate::memoria;
use basculante_comum::acpi::{Cronometro, CRONOMETRO_HZ};
use basculante_comum::estado::{Erro, Id, MAXIMO_CPUS};
use basculante_comum::pulso::{self, avanco, em_100_ns, Pedidos};
use basculante_comum::volume::Hora;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};

/// O tempo é contado pelo pulso mais curto que existe.
pub const PULSOS_POR_SEGUNDO: u64 = pulso::POR_SEGUNDO;
/// Quantos desses há entre duas interrupções quando ninguém pede mais: 15,625 ms, como no Windows.
pub const PULSO_COMUM: u64 = pulso::COMUM;

/// O que os programas pediram, e o intervalo entre interrupções que atende a todos.
static PEDIDOS: Celula<Pedidos> = Celula::nova(Pedidos::novo());
static INTERVALO: AtomicU64 = AtomicU64::new(PULSO_COMUM);
/// Intervalo com que o relógio de cada processador está programado.
static PROGRAMADOS: [AtomicU64; MAXIMO_CPUS] = [const { AtomicU64::new(PULSO_COMUM) }; MAXIMO_CPUS];
/// Hora do kernel, a mesma do estado dos processos.
static AGORA: AtomicU64 = AtomicU64::new(0);

static PULSOS: AtomicU64 = AtomicU64::new(0);
static LOCAL: AtomicU64 = AtomicU64::new(0);
/// Contagem do relógio local em um pulso comum; os processadores usam a mesma fonte.
static POR_PULSO: AtomicU32 = AtomicU32::new(0);
/// Número do controlador local de cada processador.
static LOCAIS: [AtomicU32; MAXIMO_CPUS] = [const { AtomicU32::new(0) }; MAXIMO_CPUS];
/// Modo x2APIC: os registradores são do processador, e não de uma página de memória.
static X2: AtomicBool = AtomicBool::new(false);

/// Cronômetro da ACPI: porta, ou zero sem ele, e os bits que ele conta.
static PORTA: AtomicU32 = AtomicU32::new(0);
static MASCARA: AtomicU32 = AtomicU32::new(0);
/// Última leitura e o que sobrou dela, em centésimos de pulso do cronômetro.
static ANTERIOR: AtomicU32 = AtomicU32::new(0);
static RESTO: AtomicU64 = AtomicU64::new(0);

// Posições dos registradores (manual da Intel, volume 3, capítulo do APIC).
const FIM: u64 = 0xb0;
const ESPURIO: u64 = 0xf0;
const TEMPORIZADOR: u64 = 0x320;
const LINHA_0: u64 = 0x350;
const LINHA_1: u64 = 0x360;
const INICIAL: u64 = 0x380;
const ATUAL: u64 = 0x390;
const DIVISOR: u64 = 0x3e0;
const IDENTIDADE: u64 = 0x20;
const COMANDO: u64 = 0x300;
const DESTINO: u64 = 0x310;
const MASCARADO: u32 = 1 << 16;
const PERIODICO: u32 = 1 << 17;

/// Número do registrador no modo x2APIC.
fn numero(r: u64) -> u32 {
    0x800 + (r >> 4) as u32
}

fn gravar(r: u64, v: u32) {
    if X2.load(Relaxed) {
        // SAFETY: os registradores usados aqui existem nos dois modos.
        return unsafe { gravar_msr(numero(r), v.into()) };
    }
    // SAFETY: `LOCAL` aponta para a página do controlador, mapeada em `iniciar`.
    unsafe { ((LOCAL.load(Relaxed) + r) as *mut u32).write_volatile(v) }
}
fn ler(r: u64) -> u32 {
    if X2.load(Relaxed) {
        // SAFETY: como em `gravar`.
        return unsafe { ler_msr(numero(r)) as u32 };
    }
    // SAFETY: como em `gravar`.
    unsafe { ((LOCAL.load(Relaxed) + r) as *const u32).read_volatile() }
}

/// Avisa o controlador que a interrupção foi tratada.
pub fn confirmar() {
    gravar(FIM, 0);
}

/// Número do controlador local deste processador.
pub fn identidade() -> u32 {
    let v = ler(IDENTIDADE);
    if X2.load(Relaxed) { v } else { v >> 24 }
}

/// Número do primeiro processador, a quem os dispositivos mandam interrupções. Cabe em 8 bits.
pub fn destino() -> u32 {
    LOCAIS[0].load(Relaxed)
}

/// Trata o pulso deste processador e devolve quantas partes de tempo se passaram desde o último
/// de qualquer um. Precisa da trava.
///
/// A hora vem do cronômetro da ACPI, que é um só: pulsos perdidos ou de processadores diferentes
/// não a atrasam nem adiantam.
pub fn pulso() -> u64 {
    let deste = PROGRAMADOS[indice()].load(Relaxed);
    let primeiro = indice() == 0;
    if primeiro {
        PULSOS.fetch_add(deste, Relaxed);
    }
    confirmar();
    let intervalo = INTERVALO.load(Relaxed);
    if deste != intervalo {
        programar(intervalo);
    }
    let passou = match cronometro() {
        Some(c) => {
            let passou = c.wrapping_sub(ANTERIOR.swap(c, Relaxed)) & MASCARA.load(Relaxed);
            u64::from(passou) * PULSOS_POR_SEGUNDO
        }
        None if primeiro => deste * CRONOMETRO_HZ,
        None => 0,
    };
    let total = RESTO.load(Relaxed) + passou;
    let anda = avanco(AGORA.load(Relaxed), total / CRONOMETRO_HZ, intervalo);
    RESTO.store(total - anda * CRONOMETRO_HZ, Relaxed);
    AGORA.fetch_add(anda, Relaxed);
    anda
}

/// Intervalo com que o relógio deste processador está programado.
pub fn programado() -> u64 {
    PROGRAMADOS[indice()].load(Relaxed)
}

/// Muda o intervalo entre as interrupções deste processador, contando a partir de agora.
fn programar(intervalo: u64) {
    PROGRAMADOS[indice()].store(intervalo, Relaxed);
    gravar(INICIAL, (u64::from(POR_PULSO.load(Relaxed)) * intervalo / PULSO_COMUM) as u32);
}

/// Adota o menor intervalo pedido. Os outros processadores mudam no próximo pulso deles.
fn atender_pedidos(p: &Pedidos) {
    let novo = p.atual();
    INTERVALO.store(novo, Relaxed);
    // Só encurta fora do pulso: recomeçar a contagem para um intervalo maior deixaria um programa
    // adiar para sempre o fim da própria vez.
    if novo < PROGRAMADOS[indice()].load(Relaxed) {
        programar(novo);
    }
}

fn mudar(f: impl FnOnce(&mut Pedidos) -> bool) -> Result<u64, Erro> {
    PEDIDOS.com(|p| {
        if !f(p) {
            return Err(Erro::Parametro);
        }
        atender_pedidos(p);
        Ok(0)
    })
}

/// O processo quer acordar com atraso de até `ms`.
pub fn pedir(processo: Id, ms: u32) -> Result<u64, Erro> {
    mudar(|p| p.pedir(processo, ms))
}

pub fn desistir(processo: Id, ms: u32) -> Result<u64, Erro> {
    mudar(|p| p.desistir(processo, ms))
}

/// Os pedidos de um processo morrem com ele.
pub fn acabou(processo: Id) {
    PEDIDOS.com(|p| {
        p.acabou(processo);
        atender_pedidos(p);
    });
}

/// Intervalo atual entre interrupções.
pub fn pulso_atual() -> u64 {
    INTERVALO.load(Relaxed)
}

/// Como `pulsos_ate`, para uma espera de programa: quem não pediu um pulso curto fica no comum.
pub fn espera_de(processo: Id, ms: u64) -> u64 {
    let agora = AGORA.load(Relaxed);
    let prazo = agora.saturating_add(pulsos_ate(ms));
    PEDIDOS.com(|p| p.prazo(processo, prazo)) - agora
}

/// Quantas partes de tempo faltam até acabar `ms`, contando o que já passou desde o último pulso.
/// Quem espera acorda no primeiro pulso depois disso. No Windows, medimos o mesmo: a espera nunca
/// encurta e atrasa menos de um pulso.
/// Precisa da trava.
pub fn pulsos_ate(ms: u64) -> u64 {
    let total = u128::from(ms) * u128::from(PULSOS_POR_SEGUNDO * CRONOMETRO_HZ) / 1000 + u128::from(deste_pulso());
    // O pulso conta a partir do último atendido, por isso o que já passou entra na soma.
    total.div_ceil(CRONOMETRO_HZ.into()).try_into().unwrap_or(u64::MAX)
}

/// O que já passou desde o último pulso atendido; `CRONOMETRO_HZ` é uma parte inteira.
fn deste_pulso() -> u64 {
    // Sem cronômetro não dá para saber: conta o pulso atual como já gasto.
    cronometro().map_or(INTERVALO.load(Relaxed) * CRONOMETRO_HZ, |c| {
        let passou = c.wrapping_sub(ANTERIOR.load(Relaxed)) & MASCARA.load(Relaxed);
        RESTO.load(Relaxed) + u64::from(passou) * PULSOS_POR_SEGUNDO
    })
}

/// O mesmo, em unidades de 100 ns. Precisa da trava.
pub fn passou_do_pulso() -> u64 {
    // A soma cobre o que a conversão da hora do último pulso arredondou para baixo.
    em_100_ns(deste_pulso()).div_ceil(CRONOMETRO_HZ) + 1
}

fn cronometro() -> Option<u32> {
    let porta = PORTA.load(Relaxed) as u16;
    // SAFETY: a ACPI informou esta porta, e ler não tem efeito.
    (porta != 0).then(|| unsafe { entrar32(porta) })
}

/// Passa a contar a hora por este cronômetro.
pub fn usar(c: Cronometro) {
    MASCARA.store(if c.de_32_bits { u32::MAX } else { 0xff_ffff }, Relaxed);
    PORTA.store(c.porta.into(), Relaxed);
    ANTERIOR.store(cronometro().unwrap_or(0), Relaxed);
}

/// Espera, sem depender de interrupções, até `pronto` ou o fim do limite.
pub fn aguardar(ms: u64, mut pronto: impl FnMut() -> bool) -> bool {
    let limite = ms * CRONOMETRO_HZ / 1000;
    let (mut antes, mut total, mut voltas) = (cronometro(), 0u64, 0u64);
    loop {
        if pronto() {
            return true;
        }
        core::hint::spin_loop();
        match (antes, cronometro()) {
            (Some(a), Some(b)) => {
                total += u64::from(b.wrapping_sub(a) & MASCARA.load(Relaxed));
                antes = Some(b);
            }
            // Sem cronômetro, um limite grosseiro.
            _ => {
                voltas += 1;
                total = voltas / 100;
            }
        }
        if total > limite {
            return pronto();
        }
    }
}

fn comandar(local: u32, comando: u32) {
    if X2.load(Relaxed) {
        // Neste modo o comando não espera as gravações anteriores na memória; as barreiras, sim.
        // SAFETY: o registrador existe no modo x2APIC, e as barreiras não têm outro efeito.
        unsafe {
            core::arch::x86_64::_mm_mfence();
            core::arch::x86_64::_mm_lfence();
            gravar_msr(numero(COMANDO), u64::from(local) << 32 | u64::from(comando));
        }
        return;
    }
    while ler(COMANDO) & 1 << 12 != 0 {
        core::hint::spin_loop();
    }
    gravar(DESTINO, local << 24);
    gravar(COMANDO, comando);
}

/// Interrompe outro processador.
pub fn avisar(n: usize) {
    comandar(LOCAIS[n].load(Relaxed), 1 << 14 | u32::from(VETOR_AVISO));
}

/// Manda um processador parado começar na página dada, abaixo de 1 MiB. Fonte: manual da Intel,
/// volume 3, "MP Initialization".
pub fn acordar(n: usize, local: u32, pagina: u8) {
    LOCAIS[n].store(local, Relaxed);
    comandar(local, 5 << 8 | 1 << 14);
    esperar_10_ms();
    for _ in 0..2 {
        comandar(local, 6 << 8 | 1 << 14 | u32::from(pagina));
        aguardar(1, || false);
    }
}

/// Liga o controlador e o relógio de um processador que não é o primeiro.
pub fn iniciar_local() {
    ligar();
    preparar();
    gravar(TEMPORIZADOR, PERIODICO | u32::from(VETOR_RELOGIO));
    gravar(INICIAL, POR_PULSO.load(Relaxed));
}

/// Liga o controlador deste processador, no modo escolhido.
fn ligar() {
    // SAFETY: o registrador 0x1b existe em todo x86-64. O modo x2APIC só é escolhido se o
    // processador o tem, e só pode ser ligado depois do comum.
    unsafe {
        let base = ler_msr(0x1b) | 1 << 11;
        gravar_msr(0x1b, base);
        if X2.load(Relaxed) {
            gravar_msr(0x1b, base | 1 << 10);
        }
    }
}

/// Se o modo x2APIC deve ser usado: quando o firmware já o ligou (sair dele exigiria desligar o
/// controlador), quando algum processador só é alcançado por ele e em máquina virtual, onde é mais
/// rápido. Em computador real, a Intel pede que ele venha com o remapeamento de interrupções.
fn escolher_x2(maior: u32) -> bool {
    // SAFETY: o registrador 0x1b existe em todo x86-64.
    let ligado = unsafe { ler_msr(0x1b) } & 1 << 10 != 0;
    let c = core::arch::x86_64::__cpuid(1).ecx;
    let (tem, virtual_) = (c & 1 << 21 != 0, c & 1 << 31 != 0);
    ligado || tem && (virtual_ || maior > 254)
}

fn preparar() {
    gravar(LINHA_0, MASCARADO);
    gravar(LINHA_1, MASCARADO);
    gravar(TEMPORIZADOR, MASCARADO);
    gravar(ESPURIO, 1 << 8 | u32::from(VETOR_ESPURIO));
    gravar(DIVISOR, 3); // divide por 16
}

pub fn pulsos() -> u64 {
    PULSOS.load(Relaxed)
}

/// Desliga o par antigo de controladores, já com os números longe das exceções.
fn desligar_antigos() {
    // SAFETY: sequência de início do 8259 seguida da máscara de todas as linhas.
    unsafe {
        for (porta, v) in [
            (0x20, 0x11), (0xa0, 0x11), (0x21, 0x20), (0xa1, 0x28), (0x21, 4), (0xa1, 2),
            (0x21, 1), (0xa1, 1), (0x21, 0xff), (0xa1, 0xff),
        ] {
            sair8(porta, v);
        }
    }
}

/// Espera 10 ms contados pelo temporizador antigo (1.193.182 Hz), canal 2, sem som.
fn esperar_10_ms() -> bool {
    const CONTAGEM: u16 = 11932;
    // SAFETY: a porta 0x61 liga o canal 2 e desliga o alto-falante; o modo 0 conta uma vez e
    // sobe o bit 5 ao terminar.
    unsafe {
        let antes = entrar8(0x61) & 0xfc;
        sair8(0x61, antes);
        sair8(0x43, 0xb0);
        sair8(0x42, CONTAGEM as u8);
        sair8(0x42, (CONTAGEM >> 8) as u8);
        sair8(0x61, antes | 1);
        let ok = (0..50_000_000u32).any(|_| entrar8(0x61) & 0x20 != 0);
        sair8(0x61, antes);
        ok
    }
}

/// Se o controlador está no modo x2APIC.
pub fn em_x2() -> bool {
    X2.load(Relaxed)
}

/// Liga o relógio periódico. As interrupções ainda precisam ser permitidas. `maior` é o maior
/// número de controlador local da máquina.
pub fn iniciar(endereco: u64, maior: u32) -> Result<(), &'static str> {
    desligar_antigos();
    let x2 = escolher_x2(maior);
    X2.store(x2, Relaxed);
    if !x2 {
        let v = memoria::mapear_dispositivo(endereco, 4096)
            .map_err(|_| "não mapeou o controlador local")?;
        LOCAL.store(v, Relaxed);
    }
    ligar();
    preparar();
    LOCAIS[0].store(identidade(), Relaxed);
    // Dispositivos só sabem mandar interrupções a números de 8 bits, e 255 quer dizer todos.
    if destino() > 254 {
        return Err("o número do primeiro processador não cabe nas interrupções dos dispositivos");
    }
    // Qualquer atraso nosso só aumenta a contagem, então a menor medida é a mais certa.
    let mut em_10_ms = u32::MAX;
    for _ in 0..8 {
        gravar(INICIAL, u32::MAX);
        if !esperar_10_ms() {
            return Err("o temporizador de referência não respondeu");
        }
        em_10_ms = em_10_ms.min(u32::MAX - ler(ATUAL));
    }
    if em_10_ms == 0 {
        return Err("o relógio local não anda");
    }
    let por_pulso = (u64::from(em_10_ms) * 100 * PULSO_COMUM / PULSOS_POR_SEGUNDO).min(u32::MAX.into()) as u32;
    POR_PULSO.store(por_pulso, Relaxed);
    gravar(TEMPORIZADOR, PERIODICO | u32::from(VETOR_RELOGIO));
    gravar(INICIAL, por_pulso);
    Ok(())
}

/// Milissegundos que `n` pulsos levam e o maior intervalo entre dois deles, em microssegundos,
/// medidos por um relógio independente.
pub fn medir(c: Cronometro, n: u64) -> (u64, u64) {
    // SAFETY: a ACPI informou esta porta, e ler não tem efeito.
    let agora = || u64::from(unsafe { entrar32(c.porta) });
    let mascara = if c.de_32_bits { 0xffff_ffff } else { 0xff_ffff };
    let mudar = || {
        let p = pulsos();
        while pulsos() == p {
            esperar_interrupcao();
        }
    };
    mudar();
    let (mut anterior, mut total, mut maior) = (agora(), 0, 0);
    for _ in 0..n {
        mudar();
        // Somar trecho a trecho evita perder a volta do contador de 24 bits.
        let a = agora();
        let intervalo = a.wrapping_sub(anterior) & mascara;
        total += intervalo;
        maior = maior.max(intervalo);
        anterior = a;
    }
    (total * 1000 / CRONOMETRO_HZ, maior * 1_000_000 / CRONOMETRO_HZ)
}

/// Hora em que o kernel ligou, em unidades de 100 ns desde 1601. O relógio com bateria só é lido
/// na primeira vez, para a hora nunca pular. Precisa da trava.
pub fn partida_em_1601(pulsos: u64) -> u64 {
    static PARTIDA: AtomicU64 = AtomicU64::new(0);
    if PARTIDA.load(Relaxed) == 0 {
        PARTIDA.store(hora().desde_1601().saturating_sub(em_100_ns(pulsos)), Relaxed);
    }
    PARTIDA.load(Relaxed)
}

/// Hora do pulso `pulsos`, nas mesmas unidades.
pub fn desde_1601(pulsos: u64) -> u64 {
    partida_em_1601(pulsos) + em_100_ns(pulsos)
}

/// Data e hora do relógio com bateria do computador.
pub fn hora() -> Hora {
    let ler = |r: u8| {
        // SAFETY: portas do relógio com bateria; escolher o registrador e ler não muda a hora.
        unsafe {
            sair8(0x70, r);
            entrar8(0x71)
        }
    };
    let todos = || {
        // Durante a virada do segundo os números não valem; ela dura menos de 2 ms.
        let _ = (0..100_000).find(|_| ler(10) & 0x80 == 0);
        [0, 2, 4, 7, 8, 9].map(ler)
    };
    let mut v = todos();
    for _ in 0..4 {
        let outra = todos();
        if outra == v {
            break;
        }
        v = outra;
    }
    let formato = ler(11);
    let tarde = formato & 2 == 0 && v[2] & 0x80 != 0;
    v[2] &= 0x7f;
    if formato & 4 == 0 {
        v = v.map(|b| (b >> 4) * 10 + (b & 15));
    }
    if formato & 2 == 0 {
        v[2] = v[2] % 12 + if tarde { 12 } else { 0 };
    }
    let [segundo, minuto, hora, dia, mes, ano] = v;
    Hora { ano: 2000 + u16::from(ano), mes, dia, hora, minuto, segundo }
}
