//! Miniaturas: feitas em threads de fundo, guardadas em disco (com limite) e, as que estão perto
//! da tela, em memória (também com limite).

use crate::arq::{self, fnv};
use crate::carrega::{self, cabe};
use paint_motor::Img;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::SystemTime;

/// Lado da miniatura guardada em disco.
pub const LADO_DISCO: i32 = 400;
const MAX_DISCO: u64 = 200 << 20;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Pedido {
    pub caminho: Arc<Path>,
    pub mudou: i64,
    pub tamanho: u64,
    /// Maior lado pedido, em px da tela.
    pub lado: i32,
}

impl Pedido {
    fn chave(&self) -> String {
        let s = format!("{}|{}|{}", self.caminho.to_string_lossy().to_lowercase(), self.mudou, self.tamanho);
        format!("{:016x}{:08x}.mini", fnv(s.as_bytes()), fnv(s.chars().rev().collect::<String>().as_bytes()) as u32)
    }
}

// ------------------------------------------------------------ disco

pub struct Disco {
    pasta: PathBuf,
}

impl Disco {
    pub fn novo(pasta: PathBuf) -> Disco {
        let _ = std::fs::create_dir_all(&pasta);
        Disco { pasta }
    }
    pub fn le(&self, p: &Pedido) -> Option<Img> {
        let b = std::fs::read(self.pasta.join(p.chave())).ok()?;
        carrega::decodifica(&b).ok().map(|f| f.img).filter(|i| i.w <= 2 * LADO_DISCO && i.h <= 2 * LADO_DISCO)
    }
    pub fn poe(&self, p: &Pedido, i: &Img) {
        let formato = if i.tem_transparencia() { carrega::Formato::Png } else { carrega::Formato::Jpeg };
        if let Ok((b, _)) = carrega::codifica(i, &carrega::Gravar { formato, qualidade: 82, exif: None, icc: None }) {
            let _ = arq::grava(&self.pasta.join(p.chave()), &b, arq::Modo::Troca);
        }
    }
    /// Apaga as mais antigas até caber em 3/4 do limite. Só mexe nos arquivos que ela criou.
    pub fn enxuga(&self, max: u64) -> u64 {
        let mut v: Vec<(SystemTime, u64, PathBuf)> = std::fs::read_dir(&self.pasta)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "mini"))
            .filter_map(|e| e.metadata().ok().and_then(|m| Some((m.modified().ok()?, m.len(), e.path()))))
            .collect();
        let mut total: u64 = v.iter().map(|x| x.1).sum();
        if total > max {
            v.sort();
            for (_, n, p) in v {
                if total <= max / 4 * 3 {
                    break;
                }
                if std::fs::remove_file(p).is_ok() {
                    total -= n;
                }
            }
        }
        total
    }
}

/// Faz a miniatura, do disco se já existir.
fn faz(d: &Disco, p: &Pedido) -> Option<Img> {
    // Arquivo pequeno (ícone, figurinha): decodificar de novo custa menos do que guardar.
    let guarda = p.tamanho > 60_000 || arq::e_video(&p.caminho);
    if guarda && let Some(i) = d.le(p) {
        return Some(cabe(&i, p.lado));
    }
    let i = if arq::e_video(&p.caminho) {
        cabe(&crate::sistema::quadro_de_video(&p.caminho, LADO_DISCO)?, LADO_DISCO)
    } else {
        cabe(&carrega::abre(&p.caminho).ok()?.img, LADO_DISCO)
    };
    if guarda {
        d.poe(p, &i);
    }
    Some(cabe(&i, p.lado))
}

// ------------------------------------------------------------ fila

#[derive(Default)]
struct Fila {
    espera: VecDeque<Pedido>,
    fim: bool,
}

/// Quem faz as miniaturas. Os pedidos novos vão na frente: é o que está na tela agora.
pub struct Oficina {
    f: Arc<(Mutex<Fila>, Condvar)>,
}

impl Oficina {
    /// `pronta` roda na thread de fundo.
    pub fn nova(pasta: PathBuf, threads: usize, pronta: impl Fn(Pedido, Option<Img>) + Send + Sync + 'static) -> Oficina {
        let f = Arc::new((Mutex::new(Fila::default()), Condvar::new()));
        let disco = Arc::new(Disco::novo(pasta));
        let pronta = Arc::new(pronta);
        for k in 0..threads {
            let (f, disco, pronta) = (f.clone(), disco.clone(), pronta.clone());
            let _ = std::thread::Builder::new().name("miniaturas".into()).spawn(move || {
                let _com = crate::sistema::Com::novo();
                if k == 0 {
                    disco.enxuga(MAX_DISCO);
                }
                let mut feitas = 0u32;
                loop {
                    let p = {
                        let mut g = f.0.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if g.fim {
                                return;
                            }
                            if let Some(p) = g.espera.pop_front() {
                                break p;
                            }
                            g = f.1.wait(g).unwrap_or_else(|e| e.into_inner());
                        }
                    };
                    // Um arquivo estragado não pode derrubar a fila.
                    let i = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| faz(&disco, &p))).ok().flatten();
                    pronta(p, i);
                    feitas += 1;
                    if feitas.is_multiple_of(500) {
                        disco.enxuga(MAX_DISCO);
                    }
                }
            });
        }
        Oficina { f }
    }
    /// Troca a fila: o que já saiu da tela e ainda não começou é esquecido.
    pub fn pede(&self, v: Vec<Pedido>) {
        self.f.0.lock().unwrap_or_else(|e| e.into_inner()).espera = v.into();
        self.f.1.notify_all();
    }
}

impl Drop for Oficina {
    fn drop(&mut self) {
        self.f.0.lock().unwrap_or_else(|e| e.into_inner()).fim = true;
        self.f.1.notify_all();
    }
}

// ------------------------------------------------------------ memória

/// Guarda até `max` bytes; sai primeiro o que foi usado há mais tempo.
pub struct Memoria<T> {
    m: HashMap<Pedido, (Option<T>, usize, u64)>,
    bytes: usize,
    max: usize,
    vez: u64,
}

impl<T: Clone> Memoria<T> {
    pub fn nova(max: usize) -> Memoria<T> {
        Memoria { m: HashMap::new(), bytes: 0, max, vez: 0 }
    }
    /// `None`: ainda não há. `Some(None)`: não dá para fazer miniatura deste arquivo.
    pub fn pega(&mut self, p: &Pedido) -> Option<Option<T>> {
        self.vez += 1;
        let v = self.vez;
        self.m.get_mut(p).map(|x| {
            x.2 = v;
            x.0.clone()
        })
    }
    pub fn poe(&mut self, p: Pedido, t: Option<T>, bytes: usize) {
        self.vez += 1;
        if let Some(v) = self.m.insert(p, (t, bytes, self.vez)) {
            self.bytes -= v.1;
        }
        self.bytes += bytes;
        if self.bytes > self.max || self.m.len() > 20_000 {
            let mut v: Vec<(u64, Pedido)> = self.m.iter().map(|(k, x)| (x.2, k.clone())).collect();
            v.sort_by_key(|x| x.0);
            for (_, k) in v {
                if self.bytes <= self.max / 4 * 3 && self.m.len() <= 15_000 {
                    break;
                }
                if let Some(x) = self.m.remove(&k) {
                    self.bytes -= x.1;
                }
            }
        }
    }
    /// Qualquer tamanho já pronto deste arquivo: serve de espera enquanto a foto abre.
    pub fn qualquer(&self, p: &Path) -> Option<T> {
        self.m.iter().filter(|(k, _)| *k.caminho == *p).max_by_key(|(k, _)| k.lado).and_then(|(_, x)| x.0.clone())
    }
    pub fn limpa(&mut self) {
        self.m.clear();
        self.bytes = 0;
    }
    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carrega::tests::grava;
    use crate::teste::{foto, pasta};
    use std::sync::mpsc::channel;
    use std::time::Duration;

    fn pedido(p: &Path, lado: i32) -> Pedido {
        let i = crate::biblioteca::Item::de(p).unwrap();
        Pedido { caminho: i.caminho, mudou: i.mudou, tamanho: i.tamanho, lado }
    }

    #[test]
    fn memoria_tem_limite() {
        let mut m: Memoria<u32> = Memoria::nova(1000);
        let p = |i: i32| Pedido { caminho: Path::new("a").into(), mudou: 0, tamanho: 0, lado: i };
        for i in 0..100 {
            m.poe(p(i), Some(i as u32), 100);
            assert_eq!(m.pega(&p(0)), Some(Some(0)), "a que está em uso não sai");
            assert!(m.bytes() <= 1000);
        }
        assert_eq!(m.pega(&p(50)), None);
        assert_eq!(m.qualquer(Path::new("a")), Some(99));
        m.poe(p(0), None, 10);
        assert_eq!(m.pega(&p(0)), Some(None));
        m.limpa();
        assert_eq!(m.bytes(), 0);
    }

    #[test]
    fn oficina_faz_guarda_e_nao_cai_com_arquivo_ruim() {
        let d = pasta("oficina");
        grava(&d.join("a.bmp"), &foto(600, 300, 2), None);
        std::fs::write(d.join("ruim.jpg"), b"nada").unwrap();
        let (tx, rx) = channel();
        let tx = Mutex::new(tx);
        let o = Oficina::nova(d.join("minis"), 2, move |p, i| tx.lock().unwrap().send((p, i)).unwrap());
        let (a, r) = (pedido(&d.join("a.bmp"), 120), pedido(&d.join("ruim.jpg"), 120));
        o.pede(vec![a.clone(), r.clone()]);
        let mut v: Vec<(Pedido, Option<Img>)> = (0..2).map(|_| rx.recv_timeout(Duration::from_secs(60)).unwrap()).collect();
        v.sort_by_key(|x| x.0 != a);
        let i = v[0].1.as_ref().unwrap();
        assert_eq!((i.w, i.h), (120, 60));
        assert!(v[1].1.is_none());
        // ficou no disco: some o original e a miniatura continua saindo
        std::fs::remove_file(d.join("a.bmp")).unwrap();
        o.pede(vec![Pedido { lado: 80, ..a }]);
        let (_, i) = rx.recv_timeout(Duration::from_secs(60)).unwrap();
        assert_eq!(i.unwrap().w, 80);
        let disco = Disco::novo(d.join("minis"));
        std::fs::write(d.join("minis/de-outro.txt"), vec![0; 5000]).unwrap();
        assert!(disco.enxuga(MAX_DISCO) > 0);
        assert_eq!(disco.enxuga(10), 0);
        assert!(d.join("minis/de-outro.txt").exists(), "só apaga o que é dela");
    }
}
