//! Kernel do Basculante. K1: inicia, mostra texto, cuida da memória e conta o tempo.
#![no_std]
#![no_main]

mod celula;
mod console;
mod cpu;
mod firmware;
mod fonte;
mod interrupcoes;
mod memoria;
mod relogio;

use basculante_comum::entrega::*;

/// Nome mostrado no início; permite gerar dois kernels para a prova da B02.
const NOME: &str = match option_env!("BASCULANTE_NOME") {
    Some(n) => n,
    None => "principal",
};

/// Entrada dada pelo boot, com a pilha pronta e interrupções desligadas.
#[no_mangle]
extern "C" fn entrada_kernel(e: *const Entrega) -> ! {
    console::iniciar_serial();
    // SAFETY: o boot passa um endereço do espelho, em memória que ninguém reutiliza.
    let e = unsafe { &*e };
    if e.magica != MAGICA || e.versao != VERSAO {
        panic!("o boot entregou dados de outra versão");
    }
    interrupcoes::iniciar();
    if let Err(m) = memoria::iniciar(e) {
        panic!("memória: {m}");
    }
    if e.tela.endereco != 0 {
        // SAFETY: o boot conferiu o tamanho e incluiu a tela no espelho.
        unsafe { console::iniciar_tela(memoria::espelho(e.tela.endereco).cast(), e.tela) };
    }
    diga!("Basculante: kernel {NOME} no ar");
    diga!("tela: {} x {}", e.tela.largura, e.tela.altura);
    let livres = memoria::com(|g| g.livres());
    diga!("memória livre: {} MiB", livres / 256);

    if e.opcoes & OPCAO_FALHA != 0 {
        diga!("falha proposital: leitura de endereço inválido");
        // SAFETY: não é seguro, de propósito: prova que a falha é percebida e informada.
        unsafe { (0x10_0000 as *const u8).read_volatile() };
        panic!("a leitura inválida passou");
    }
    if let Err(m) = memoria::testar() {
        panic!("memória virtual: {m}");
    }
    diga!("memória virtual: ok");

    let a = firmware::ler(e.rsdp, e.limite_espelho);
    let Some(c) = a.controladores else { panic!("a ACPI não descreveu os controladores") };
    diga!("processadores: {} (usando 1)", c.processadores);
    if let Err(m) = relogio::iniciar(c.local) {
        panic!("relógio: {m}");
    }
    cpu::ligar_interrupcoes();
    match a.cronometro {
        Some(cr) => {
            let ms = relogio::medir(cr, relogio::PULSOS_POR_SEGUNDO);
            diga!("relógio: {} pulsos em {ms} ms", relogio::PULSOS_POR_SEGUNDO);
        }
        None => diga!("relógio: sem segunda medida"),
    }
    if e.opcoes & OPCAO_TESTE != 0 {
        encerrar(true);
    }
    diga!("Pronto. Nada mais a fazer nesta fase.");
    loop {
        cpu::esperar_interrupcao();
    }
}

/// Fim: avisa o resultado e, no QEMU com `isa-debug-exit`, desliga a máquina virtual.
pub fn encerrar(certo: bool) -> ! {
    diga!("{}", if certo { "RESULTADO: certo" } else { "RESULTADO: errado" });
    // SAFETY: a porta 0xf4 só existe no QEMU de teste; em outro lugar ninguém responde.
    unsafe { cpu::sair32(0xf4, if certo { 0x10 } else { 0x11 }) };
    cpu::parar()
}

#[panic_handler]
fn panico(i: &core::panic::PanicInfo) -> ! {
    cpu::desligar_interrupcoes();
    diga!("PÂNICO: {i}");
    encerrar(false)
}
