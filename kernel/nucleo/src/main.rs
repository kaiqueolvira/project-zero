//! Kernel do Basculante: partes K01 a K07, K09 e K10 (processadores, escalonador, memória, objetos,
//! processos, entrada e saída, cache de arquivos, segurança e
//! mensagens).
#![no_std]
#![no_main]

extern crate alloc;

mod ahci;
mod arquivos;
mod canais;
mod celula;
mod chamadas;
mod console;
mod cpu;
mod despejo;
mod disco;
mod dispositivo;
mod dispositivos;
mod drivers;
mod e1000;
mod energia;
mod entrada;
mod espaco;
mod excecoes;
mod fichas;
mod firmware;
mod fonte;
mod interrupcoes;
mod mapeados;
mod maquinas;
mod memoria;
mod monte;
mod nvme;
mod partida;
mod pci;
mod processos;
mod rastro;
mod rede;
mod registro;
mod relogio;
mod trava;
mod troca;
mod usb;
mod virtio;
mod xhci;

use basculante_comum::entrega::*;

/// Nome mostrado no início; permite gerar dois kernels para a prova da B02.
const NOME: &str = match option_env!("BASCULANTE_NOME") {
    Some(n) => n,
    None => "principal",
};

/// Entrada dada pelo boot, com a pilha pronta e interrupções desligadas.
#[no_mangle]
extern "C" fn entrada_kernel(e: *const Entrega) -> ! {
    // Fica com este processador durante todo o início.
    trava::pegar();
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
    if !interrupcoes::preparar_emergencia(0) {
        panic!("sem memória para as pilhas de emergência");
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
    let locais = &c.locais[..(c.processadores as usize).min(c.locais.len())];
    if let Err(m) = relogio::iniciar(c.local, locais.iter().copied().max().unwrap_or(0)) {
        panic!("relógio: {m}");
    }
    diga!("interrupções: modo {}", if relogio::em_x2() { "x2APIC" } else { "comum" });
    let (execucao, acesso) = cpu::proteger_do_usuario();
    diga!("proteção contra programas: execução {execucao}, acesso {acesso}");
    maquinas::iniciar();
    let teste = e.opcoes & OPCAO_TESTE != 0;
    let modulos = &e.modulos[..(e.total_modulos as usize).min(MAXIMO_MODULOS)];
    processos::iniciar(modulos, teste);
    match entrada::iniciar(&c, e.tela.largura, e.tela.altura) {
        Ok((t, m)) => diga!("teclado: {t}, mouse: {m}"),
        Err(m) => diga!("teclado e mouse: {m}"),
    }
    if let Err(m) = energia::iniciar(a.energia, &c) {
        diga!("energia: {m}");
    }
    cpu::ligar_interrupcoes();
    match a.cronometro {
        Some(cr) => {
            relogio::usar(cr);
            let n = relogio::PULSOS_POR_SEGUNDO / relogio::PULSO_COMUM;
            let (ms, maior) = relogio::medir(cr, n);
            diga!("relógio: {n} pulsos em {ms} ms, maior intervalo {maior} us");
        }
        None => diga!("relógio: sem segunda medida"),
    }
    let dispositivos = dispositivos::iniciar((e.tela.largura, e.tela.altura), a.configuracoes);
    if teste && !dispositivos {
        encerrar(false);
    }
    cpu::desligar_interrupcoes();
    let ligados = partida::ligar_outros(e, &c);
    diga!("processadores: {} ligados de {}", ligados, c.processadores);
    processos::com(|x| {
        x.estado.ligar_processadores(ligados);
        x.paginas.medir();
    });
    arquivos::iniciar();
    processos::com(usb::iniciar);
    processos::com(rede::iniciar);
    if modulos.is_empty() {
        if teste {
            encerrar(true);
        }
        diga!("Pronto. Nenhum programa para rodar.");
    } else if let Err(m) = processos::iniciar_primeiro() {
        panic!("programa inicial: {m:?}");
    }
    processos::ocioso()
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
    // Outro processador pode estar com a trava, e não vai mais importar.
    trava::tomar();
    diga!("PÂNICO: {i}");
    // SAFETY: só há números, e zero vale para todos.
    let mut q: interrupcoes::Quadro = unsafe { core::mem::zeroed() };
    // SAFETY: só lê registradores.
    unsafe {
        core::arch::asm!(
            "mov {}, rsp", "mov {}, rbp", "lea {}, [rip]",
            out(reg) q.rsp, out(reg) q.rbp, out(reg) q.rip, options(nomem, nostack)
        );
    }
    despejo::falhar(None, &q, None)
}
