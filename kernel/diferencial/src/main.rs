//! Executa as mesmas operações no Windows e no nosso kernel e compara os resultados.
//!
//! Só usa funções públicas do Windows e só olha o que elas devolvem.
//! Uso: `cargo run -p basculante-diferencial -- [sequências] [semente] [objetos|processos|memoria]`

#[cfg(windows)]
mod acessos;
mod falhas;
#[cfg(windows)]
mod afinidade;
#[cfg(windows)]
mod memoria;
#[cfg(windows)]
mod tempo;
mod nosso;
mod operacoes;
#[cfg(windows)]
mod processos;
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
    if a.get(1).is_some_and(|x| x == "filho") {
        falhas::filho(a[2].parse().expect("caso"));
    }
    let n = |i, padrao| std::env::args().nth(i).map_or(padrao, |a: String| a.parse().expect("número"));
    let (total, semente) = (n(1, 300), n(2, 1));
    if std::env::args().nth(3).as_deref() == Some("processos") {
        if !processos::rodar(total, semente) {
            std::process::exit(1);
        }
        println!("PROCESSOS IGUAIS AO WINDOWS: roteiros e {total} sequências sorteadas (semente {semente})");
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("tempo") {
        return tempo::rodar(total as usize);
    }
    if std::env::args().nth(3).as_deref() == Some("acessos") {
        if !acessos::rodar() {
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
    let Err(diferenca) = tentar(nome, ops) else { return true };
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
fn tentar(nome: &str, ops: &[(usize, operacoes::Op)]) -> Result<(), String> {
    use operacoes::THREADS;
    let mut n = nosso::Nosso::novo();
    let mut w = windows::Windows::novo();
    let mostrar = std::env::var_os("MOSTRAR").is_some();
    let mut historia = Vec::new();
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
        if esperado != visto {
            return Err(format!(
                "DIFERENÇA em {nome}\n{}\n  nosso:   {esperado:?}\n  Windows: {visto:?}",
                historia.join("\n")
            ));
        }
    }
    Ok(())
}
