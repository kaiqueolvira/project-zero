//! Executa as mesmas operações no Windows e no nosso kernel e compara os resultados.
//!
//! Só usa funções públicas do Windows e só olha o que elas devolvem.
//! Uso: `cargo run -p basculante-diferencial -- [sequências] [semente] [objetos|processos|memoria]`

#[cfg(windows)]
mod acessos;
#[cfg(windows)]
mod arquivos;
#[cfg(windows)]
mod cancelar;
#[cfg(windows)]
mod partes;
#[cfg(windows)]
mod avisos;
#[cfg(windows)]
mod classes;
#[cfg(windows)]
mod emprestar;
mod mapas;
mod tunel;
mod falhas;
#[cfg(windows)]
mod afinidade;
#[cfg(windows)]
mod limites;
#[cfg(windows)]
mod memoria;
#[cfg(windows)]
#[path = "../../usuario/src/programas.rs"]
mod programas;
#[cfg(windows)]
mod pilha;
#[cfg(windows)]
mod tempo;
#[cfg(windows)]
mod donos;
#[cfg(windows)]
mod chaves;
mod registro;
mod seguranca;
mod nosso;
mod operacoes;
#[cfg(windows)]
mod processos;
#[cfg(windows)]
mod teclado;
#[cfg(windows)]
mod temporizadores;
#[cfg(windows)]
mod variaveis;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
fn main() {
    eprintln!("a comparação precisa rodar no Windows");
    std::process::exit(2);
}

#[cfg(windows)]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(2).is_some_and(|x| x == "agente") {
        return processos::agente(a[1].parse().expect("número do processo"));
    }
    if a.get(1).is_some_and(|x| x == "trabalhador") {
        return limites::trabalhador();
    }
    if a.get(1).is_some_and(|x| x == "filho") {
        falhas::filho(a[2].parse().expect("caso"));
    }
    let n = |i, padrao| std::env::args().nth(i).map_or(padrao, |a: String| a.parse().expect("número"));
    let (total, semente) = (n(1, 300), n(2, 1));
    if std::env::args().nth(3).as_deref() == Some("processos") {
        let parte = a.get(4).map_or((0, 1), |p| {
            let (n, m) = p.split_once('/').expect("parte: n/m");
            (n.parse().expect("parte"), m.parse().expect("partes"))
        });
        if !processos::rodar(total, semente, parte) {
            std::process::exit(1);
        }
        println!("PROCESSOS IGUAIS AO WINDOWS: parte {parte:?} dos roteiros e de {total} sequências sorteadas (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("limites") {
        if !limites::rodar(total, semente, a.get(4).map(String::as_str)) {
            std::process::exit(1);
        }
        println!("LIMITES E AVISOS DE JOB IGUAIS AO WINDOWS (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("variaveis") {
        if !variaveis::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("VARIÁVEIS POR THREAD IGUAIS ÀS DO WINDOWS (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("gravar-seguranca") {
        let mut g = seguranca::Gravador::default();
        let certo = seguranca::rodar(total * 2, semente, Some(&mut g)) && donos::rodar(total, semente, Some(&mut g));
        assert!(certo, "só se gravam respostas iguais às nossas");
        return g.salvar(&a[4]);
    }
    if std::env::args().nth(3).as_deref() == Some("gravar-memoria") {
        return memoria::gravar(&a[4], total, semente);
    }
    if std::env::args().nth(3).as_deref() == Some("gravar-objetos") {
        return gravar_objetos(&a[4], total, semente);
    }
    if std::env::args().nth(3).as_deref() == Some("gravar-processos") {
        return processos::gravar(&a[4], total, semente);
    }
    if a.get(3).is_some_and(|x| x == "pilha") {
        if !pilha::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("PILHAS IGUAIS ÀS DO WINDOWS: {total} sequências sorteadas (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("arquivos") {
        if total == 0 {
            return arquivos::marcados();
        }
        if !arquivos::rodar(total, semente, a.get(4).map(String::as_str)) {
            std::process::exit(1);
        }
        println!("ARQUIVOS IGUAIS AO WINDOWS: {total} sequências sorteadas (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("chaves") {
        if !chaves::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("SEGURANÇA DAS CHAVES IGUAL À DO WINDOWS (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("registro") {
        if !registro::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("REGISTRO IGUAL AO DO WINDOWS (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("seguranca") {
        if !seguranca::rodar(total, semente, None) {
            std::process::exit(1);
        }
        println!("DECISÕES IGUAIS ÀS DO WINDOWS (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("donos") {
        if !donos::rodar(total, semente, None) {
            std::process::exit(1);
        }
        println!("OBJETOS GUARDADOS COMO NO WINDOWS (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("cancelar") {
        if !cancelar::rodar() {
            std::process::exit(1);
        }
        println!("CANCELAMENTO IGUAL AO WINDOWS");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("avisos") {
        // Sem sorteios, só mostra o que o Windows faz.
        if total == 0 {
            return if semente == 0 { avisos::medir() } else { avisos::casos() };
        }
        if !avisos::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("AVISOS IGUAIS AOS DO WINDOWS: {total} sequências sorteadas (semente {semente})");
        return;
    }
    // Só mostram o que o Windows faz.
    if std::env::args().nth(3).as_deref() == Some("classes") {
        return classes::medir();
    }
    if std::env::args().nth(3).as_deref() == Some("tunel") {
        return tunel::medir();
    }
    if std::env::args().nth(3).as_deref() == Some("mapas") {
        return mapas::medir();
    }
    if std::env::args().nth(3).as_deref() == Some("emprestar-filho") {
        emprestar::filho();
    }
    if std::env::args().nth(3).as_deref() == Some("emprestar") {
        return emprestar::medir(semente);
    }
    if std::env::args().nth(3).as_deref() == Some("partes-filho") {
        partes::filho(total as usize, semente);
    }
    if std::env::args().nth(3).as_deref() == Some("partes") {
        if !partes::rodar() {
            std::process::exit(1);
        }
        println!("PARTES TRAVADAS IGUAIS AO WINDOWS");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("teclado") {
        if !teclado::rodar() {
            std::process::exit(1);
        }
        println!("TECLADO IGUAL AO DO WINDOWS");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("temporizadores") {
        if !temporizadores::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("TEMPORIZADORES IGUAIS AOS DO WINDOWS: roteiros e {total} sequências sorteadas (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("tempo") {
        return tempo::rodar(total as usize);
    }
    if std::env::args().nth(3).as_deref() == Some("acessos") {
        if !acessos::rodar(a.get(4).map_or("", String::as_str)) {
            std::process::exit(1);
        }
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("afinidade") {
        if !afinidade::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("AFINIDADE E AUMENTO IGUAIS AO WINDOWS: {total} operações (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("falhas") {
        if !falhas::rodar() {
            std::process::exit(1);
        }
        println!("FALHAS E SAÍDAS IGUAIS AO WINDOWS");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("programas") {
        if !memoria::programas(semente, total) {
            std::process::exit(1);
        }
        println!("PROGRAMAS NA MEMÓRIA IGUAIS AO WINDOWS: {total}, a partir do número {semente}");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("memoria") {
        if !memoria::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("MEMÓRIA IGUAL AO WINDOWS: roteiros e {total} sequências sorteadas (semente {semente})");
        return;
    }
    let mut diferentes = 0;
    for (nome, ops) in operacoes::roteiros() {
        diferentes += u32::from(!comparar(&nome, &ops));
    }
    for i in 0..total {
        let ops = operacoes::sortear(semente * 1_000_003 + i);
        if !comparar(&format!("sorteio {i}"), &ops) {
            diferentes += 1;
            if diferentes >= 5 {
                break;
            }
        }
    }
    if diferentes > 0 {
        println!("{diferentes} sequência(s) com diferença");
        std::process::exit(1);
    }
    println!("IGUAL AO WINDOWS: roteiros e {total} sequências sorteadas (semente {semente})");
}

#[cfg(windows)]
fn comparar(nome: &str, ops: &[(usize, operacoes::Op)]) -> bool {
    let diferenca = match tentar(nome, ops) {
        Ok(_) => return true,
        Err(d) => d,
    };
    // Threads que disputam os mesmos objetos podem ganhar em ordem diferente a cada vez. Só vale
    // como igual se o próprio Windows também chegar ao nosso resultado.
    for vez in 1..=12 {
        if tentar(nome, ops).is_ok() {
            println!("VARIA NO WINDOWS: {nome} (igual ao nosso na repetição {vez})");
            return true;
        }
    }
    println!("{diferenca}");
    false
}

#[cfg(windows)]
type Passo = (usize, operacoes::Op, [Option<operacoes::Resultado>; operacoes::THREADS]);

/// Grava operações e respostas do Windows para o nosso kernel repetir. Formato: `usuario/src/bin/objetos.rs`.
#[cfg(windows)]
fn gravar_objetos(arquivo: &str, total: u64, semente: u64) {
    use operacoes::Op::*;
    let mut saida = Vec::new();
    let mut por = |v: u32| {
        let mut v = v;
        while v > 127 {
            saida.push(v as u8 | 128);
            v >>= 7;
        }
        saida.push(v as u8);
    };
    let sorteios = (0..total).map(|i| (format!("sorteio {i}"), operacoes::sortear(semente * 1_000_003 + i)));
    let mut n = 0;
    for (nome, ops) in operacoes::roteiros().into_iter().chain(sorteios) {
        // Quando a ordem varia no próprio Windows, guarda uma das ordens possíveis.
        let passos = (0..12).find_map(|_| tentar(&nome, &ops).ok()).expect("sequência diferente do Windows");
        por(255);
        for (quem, op, visto) in passos {
            let marca = |m: Option<bool>| m.map_or(2, u32::from);
            por(quem as u32);
            let a: Vec<u32> = match op {
                Evento { nome, manual, sinal } => vec![0, nome.into(), manual.into(), sinal.into()],
                Mutex { nome, dono } => vec![1, nome.into(), dono.into(), 0],
                Semaforo { nome, atual, maximo } => vec![2, nome.into(), atual as u32, maximo as u32],
                AbrirEvento(n) => vec![3, n.into(), 0, 0],
                AbrirMutex(n) => vec![3, n.into(), 1, 0],
                AbrirSemaforo(n) => vec![3, n.into(), 2, 0],
                Duplicar(o) => vec![4, o as u32, 0, 0],
                DuplicarCom(o, a) => vec![5, o as u32, a, 0],
                Marcar(o, x, y) => vec![6, o as u32, marca(x), marca(y)],
                LerMarca(o) => vec![7, o as u32, 0, 0],
                Fechar(o) => vec![8, o as u32, 0, 0],
                Ligar(o) => vec![9, o as u32, 1, 0],
                Desligar(o) => vec![9, o as u32, 0, 0],
                Pulsar(o) => vec![9, o as u32, 2, 0],
                SoltarMutex(o) => vec![10, o as u32, 0, 0],
                SoltarSemaforo(o, n) => vec![11, o as u32, n as u32, 0],
                SinalizarEEsperar { sinal, em, sempre } => vec![12, sinal as u32, em as u32, sempre.into()],
                Suspender(o) => vec![13, o as u32, 0, 0],
                Retomar(o) => vec![14, o as u32, 0, 0],
                Sair(c) => vec![15, c, 0, 0],
                Encerrar(o, c) => vec![16, o as u32, c, 0],
                Codigo(o) => vec![17, o as u32, 0, 0],
                Esperar { em, todos, sempre } => {
                    let mut v = vec![18, em.len() as u32, todos.into(), sempre.into()];
                    v.extend(em.iter().map(|o| *o as u32));
                    v
                }
            };
            a.into_iter().for_each(&mut por);
            for r in visto {
                match r {
                    None => por(0),
                    Some(Ok(v)) => [1, v].into_iter().for_each(&mut por),
                    Some(Err(v)) => [2, v].into_iter().for_each(&mut por),
                }
            }
            n += 1;
        }
    }
    std::fs::write(arquivo, &saida).expect("gravar o arquivo");
    println!("{n} operações gravadas em {arquivo} ({} bytes)", saida.len());
}

#[cfg(windows)]
fn tentar(nome: &str, ops: &[(usize, operacoes::Op)]) -> Result<Vec<Passo>, String> {
    use operacoes::THREADS;
    let mut n = nosso::Nosso::novo();
    let mut w = windows::Windows::novo();
    let mostrar = std::env::var_os("MOSTRAR").is_some();
    let (mut historia, mut passos) = (Vec::new(), Vec::new());
    for (quem, op) in ops {
        // Quem está bloqueado, suspenso ou encerrado não executa nada.
        if !n.livre(*quem) {
            continue;
        }
        n.executar(*quem, op);
        w.executar(*quem, op);
        let esperado: [_; THREADS] = std::array::from_fn(|t| n.colher(t));
        let visto = w.colher(&esperado);
        historia.push(format!("  t{quem} {op:?} -> {esperado:?}"));
        if mostrar && esperado == visto {
            println!("{nome}: t{quem} {op:?} -> {visto:?}");
        }
        // Só mostra o que o Windows faz, para descobrir uma regra.
        if std::env::var("MEDIR").is_ok_and(|m| nome.contains(&m)) {
            println!("t{quem} {op:?} -> {visto:?}{}", if esperado == visto { "" } else { " <<<" });
            continue;
        }
        if esperado != visto {
            return Err(format!(
                "DIFERENÇA em {nome}\n{}\n  nosso:   {esperado:?}\n  Windows: {visto:?}",
                historia.join("\n")
            ));
        }
        passos.push((*quem, op.clone(), visto));
    }
    Ok(passos)
}
