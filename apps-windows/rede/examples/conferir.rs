//! Confere na internet, de verdade, se cada endereço responde: `cargo run -p rede --example conferir -- <url>...`
use std::time::{Duration, Instant};

fn main() {
    for u in std::env::args().skip(1) {
        let t = Instant::now();
        match rede::baixar(&u, "*/*", 8 << 20, Duration::from_secs(15), None) {
            Ok(r) => {
                let ini: String = String::from_utf8_lossy(&r.corpo[..r.corpo.len().min(90)]).replace(['\n', '\r'], " ");
                println!("ok   {:>8} bytes {:>5} ms  {u}  [{}] {ini}", r.corpo.len(), t.elapsed().as_millis(), r.tipo);
            }
            Err(e) => println!("ERRO {u}: {e}"),
        }
    }
}
