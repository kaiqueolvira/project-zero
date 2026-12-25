//! O que o Windows devolve a um arquivo que ganha um nome solto há pouco ("file tunneling",
//! Microsoft Learn), em uma pasta temporária nossa. Só mostra o que ele faz.

use std::fs;
use std::os::windows::fs::{FileTimesExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

const DIA: u64 = 864_000_000_000;

fn quando(dias: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(dias * 86_400)
}

/// Cria com as três datas em um dia conhecido, contado de 1970.
fn criar(p: &Path, dia: u64) {
    fs::write(p, "x").expect("criar");
    datar(p, dia);
}

fn datar(p: &Path, dia: u64) {
    // Uma pasta só abre com esta opção.
    let h = fs::OpenOptions::new().access_mode(0x100).custom_flags(0x0200_0000).open(p).expect("abrir");
    let t = fs::FileTimes::new().set_created(quando(dia)).set_modified(quando(dia + 1)).set_accessed(quando(dia + 2));
    h.set_times(t).expect("datas");
}

/// Os dias de criação e gravação; "agora" se for de hoje.
fn ver(p: &Path) -> String {
    let Ok(m) = fs::metadata(p) else { return "não existe".into() };
    let dia = |t: u64| {
        let d = (t / DIA) as i64 - 134_774;
        if d > 15_000 { "agora".into() } else { d.to_string() }
    };
    format!("criado {}, gravado {}", dia(m.creation_time()), dia(m.last_write_time()))
}

pub fn medir() {
    let raiz = std::env::temp_dir().join(format!("basculante-tunel-{}", std::process::id()));
    let mut n = 0;
    // Uma pasta nova para cada caso.
    let mut nova = || -> PathBuf {
        n += 1;
        let p = raiz.join(format!("c{n}"));
        fs::create_dir_all(&p).expect("pasta");
        p
    };
    let d = nova();
    criar(&d.join("f"), 1000);
    fs::remove_file(d.join("f")).unwrap();
    fs::write(d.join("f"), "y").unwrap();
    println!("excluir e criar: {}", ver(&d.join("f")));
    fs::remove_file(d.join("f")).unwrap();
    fs::write(d.join("f"), "y").unwrap();
    println!("  de novo: {}", ver(&d.join("f")));

    let d = nova();
    criar(&d.join("f"), 1000);
    fs::remove_file(d.join("f")).unwrap();
    fs::write(d.join("F"), "y").unwrap();
    println!("com outra caixa: {}", ver(&d.join("f")));

    let d = nova();
    criar(&d.join("f"), 1000);
    fs::rename(d.join("f"), d.join("g")).unwrap();
    println!("trocar o nome: {}", ver(&d.join("g")));
    fs::write(d.join("f"), "y").unwrap();
    println!("  e criar com o antigo: {}", ver(&d.join("f")));
    fs::rename(d.join("f"), d.join("h")).unwrap();
    fs::write(d.join("f"), "y").unwrap();
    println!("  tirar e criar mais uma vez: {}", ver(&d.join("f")));

    let d = nova();
    criar(&d.join("f"), 1000);
    criar(&d.join("h"), 2000);
    fs::rename(d.join("f"), d.join("g")).unwrap();
    fs::rename(d.join("h"), d.join("f")).unwrap();
    println!("guardar trocando nomes: {}; o que saiu: {}", ver(&d.join("f")), ver(&d.join("g")));
    fs::write(d.join("h"), "y").unwrap();
    println!("  criar com o nome do novo: {}", ver(&d.join("h")));

    let d = nova();
    criar(&d.join("f"), 1000);
    criar(&d.join("h"), 2000);
    fs::rename(d.join("h"), d.join("f")).unwrap();
    println!("pôr por cima: {}", ver(&d.join("f")));
    fs::remove_file(d.join("f")).unwrap();
    fs::write(d.join("f"), "y").unwrap();
    println!("  excluir e criar: {}", ver(&d.join("f")));

    let d = nova();
    criar(&d.join("f"), 1000);
    fs::remove_file(d.join("f")).unwrap();
    criar(&d.join("h"), 2000);
    fs::rename(d.join("h"), d.join("f")).unwrap();
    println!("excluir e trocar outro para o nome: {}", ver(&d.join("f")));

    let d = nova();
    fs::create_dir(d.join("p")).unwrap();
    datar(&d.join("p"), 1000);
    fs::remove_dir(d.join("p")).unwrap();
    fs::create_dir(d.join("p")).unwrap();
    println!("pasta removida e criada: {}", ver(&d.join("p")));
    datar(&d.join("p"), 1000);
    fs::rename(d.join("p"), d.join("q")).unwrap();
    fs::create_dir(d.join("p")).unwrap();
    println!("pasta que mudou de nome, e outra no lugar: {}", ver(&d.join("p")));

    let d = nova();
    criar(&d.join("f"), 1000);
    fs::remove_file(d.join("f")).unwrap();
    fs::create_dir(d.join("f")).unwrap();
    println!("arquivo excluído, pasta no lugar: {}", ver(&d.join("f")));
    datar(&d.join("f"), 1000);
    fs::remove_dir(d.join("f")).unwrap();
    fs::write(d.join("f"), "y").unwrap();
    println!("pasta removida, arquivo no lugar: {}", ver(&d.join("f")));

    let (d, o) = (nova(), nova());
    criar(&d.join("f"), 1000);
    fs::rename(d.join("f"), o.join("f")).unwrap();
    fs::write(d.join("f"), "y").unwrap();
    println!("mover para outra pasta e criar na antiga: {}; na outra {}", ver(&d.join("f")), ver(&o.join("f")));
    fs::remove_file(d.join("f")).unwrap();
    fs::remove_file(o.join("f")).unwrap();
    fs::remove_dir(&o).unwrap();
    fs::create_dir(&o).unwrap();
    fs::write(o.join("f"), "y").unwrap();
    println!("pasta de cima refeita: {}", ver(&o.join("f")));

    let d = nova();
    criar(&d.join("f"), 1000);
    drop(fs::OpenOptions::new().access_mode(0x1_0000).custom_flags(0x0400_0000).open(d.join("f")).unwrap());
    fs::write(d.join("f"), "y").unwrap();
    println!("excluir ao fechar e criar: {}", ver(&d.join("f")));

    // Duas saídas do mesmo nome, e várias outras no meio.
    let d = nova();
    criar(&d.join("f"), 1000);
    fs::rename(d.join("f"), d.join("a")).unwrap();
    criar(&d.join("f"), 2000);
    fs::rename(d.join("f"), d.join("b")).unwrap();
    fs::write(d.join("f"), "y").unwrap();
    println!("duas saídas com o mesmo nome: {}", ver(&d.join("f")));
    fs::rename(d.join("f"), d.join("c")).unwrap();
    for outros in [100, 255, 256, 300, 1023, 1024, 1100] {
        let d = nova();
        criar(&d.join("f"), 1000);
        (0..outros).for_each(|i| fs::write(d.join(format!("x{i}")), "").unwrap());
        fs::remove_file(d.join("f")).unwrap();
        (0..outros).for_each(|i| fs::remove_file(d.join(format!("x{i}"))).unwrap());
        fs::write(d.join("f"), "y").unwrap();
        println!("com {outros} saídas depois: {}", ver(&d.join("f")));
    }

    // Os outros programas do computador também ocupam a lista, então uma falta sozinha não prova
    // nada: a data que volta é que prova que o tempo ainda não acabou.
    let casos: Vec<_> = [1000, 4000, 8000, 12_000, 14_500, 15_500, 17_000].into_iter().map(|ms| (ms, nova())).collect();
    for (_, d) in &casos {
        (0..5).for_each(|i| criar(&d.join(format!("f{i}")), 1000));
    }
    let inicio = Instant::now();
    for (_, d) in &casos {
        (0..5).for_each(|i| fs::remove_file(d.join(format!("f{i}"))).unwrap());
    }
    for (ms, d) in &casos {
        std::thread::sleep(Duration::from_millis(*ms).saturating_sub(inicio.elapsed()));
        let voltou = (0..5).filter(|i| {
            let f = d.join(format!("f{i}"));
            fs::write(&f, "y").unwrap();
            ver(&f).starts_with("criado 1000")
        });
        println!("depois de {ms} ms: a data voltou em {} de 5", voltou.count());
    }
    let _ = fs::remove_dir_all(&raiz);
}
