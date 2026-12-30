//! A gravação em andamento, no disco: imagens e lista de passos numa pasta própria, para não
//! encher a memória e para dar para recuperar se o app cair. Some ao descartar ou ao sair.

use crate::arq::{Modo, erro_disco, grava};
use crate::imagem;
use crate::passo::Passo;
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

const LISTA: &str = "passos.json";

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Guardado {
    versao: u32,
    passos: Vec<Passo>,
}

pub struct Pasta {
    dir: PathBuf,
    n: AtomicU32,
}

/// Só nomes que o próprio app cria: o que vem do disco não pode apontar para outro lugar.
fn nome_bom(n: &str) -> bool {
    n.strip_suffix(".png").is_some_and(|r| r.len() == 5 && r.bytes().all(|c| c.is_ascii_digit()))
}
fn da_mini(n: &str) -> String {
    n.replace(".png", "-m.png")
}

pub fn raiz() -> PathBuf {
    fluent::data_dir("gravador-de-passos").join("gravacoes")
}

impl Pasta {
    pub fn em(dir: &Path) -> Pasta {
        Pasta { dir: dir.into(), n: AtomicU32::new(0) }
    }

    pub fn nova(raiz: &Path) -> Result<Pasta, String> {
        std::fs::create_dir_all(raiz).map_err(|e| erro_disco(&e))?;
        let base = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
        for k in 0..100 {
            let d = raiz.join(format!("g-{base}-{k}"));
            match std::fs::create_dir(&d) {
                Ok(()) => return Ok(Pasta::em(&d)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(erro_disco(&e)),
            }
        }
        Err("Não consegui criar a pasta da gravação.".into())
    }

    /// Grava a imagem e a miniatura. Devolve o nome e a miniatura.
    pub fn guarda(&self, i: &RgbaImage) -> Result<(String, RgbaImage), String> {
        let nome = format!("{:05}.png", self.n.fetch_add(1, Ordering::SeqCst) + 1);
        let mini = imagem::miniatura(i);
        grava(&self.dir.join(&nome), &imagem::png(i)?, Modo::Novo)?;
        grava(&self.dir.join(da_mini(&nome)), &imagem::png(&mini)?, Modo::Novo)?;
        Ok((nome, mini))
    }

    pub fn abre(&self, nome: &str) -> Result<RgbaImage, String> {
        if !nome_bom(nome) {
            return Err("O nome da imagem não é deste app.".into());
        }
        imagem::abre(&self.dir.join(nome))
    }

    pub fn mini(&self, nome: &str) -> Option<RgbaImage> {
        if !nome_bom(nome) {
            return None;
        }
        imagem::abre(&self.dir.join(da_mini(nome))).or_else(|_| self.abre(nome).map(|i| imagem::miniatura(&i))).ok()
    }

    fn escreve(&self, passos: &[Passo]) -> Result<(), String> {
        let b = serde_json::to_vec(&Guardado { versao: 1, passos: passos.to_vec() }).map_err(|e| e.to_string())?;
        grava(&self.dir.join(LISTA), &b, Modo::Troca)
    }

    /// Os arquivos que o app pôs na pasta.
    fn nossos(&self) -> Vec<(PathBuf, String)> {
        let Ok(l) = std::fs::read_dir(&self.dir) else { return vec![] };
        let nosso = |n: &str| n == LISTA || nome_bom(&n.replace("-m.png", ".png")) || n.starts_with(".passos-") && n.ends_with(".tmp");
        l.flatten().map(|e| (e.path(), e.file_name().to_string_lossy().into_owned())).filter(|(_, n)| nosso(n)).collect()
    }

    /// Apaga só o que o app pôs ali, e a pasta se ficou vazia.
    pub fn apaga(&self) -> Result<(), String> {
        let mut r = Ok(());
        for (p, _) in self.nossos() {
            if let Err(e) = std::fs::remove_file(&p)
                && e.kind() != std::io::ErrorKind::NotFound
            {
                r = Err(format!("Sobrou um arquivo da gravação na pasta de dados do app. {}", erro_disco(&e)));
            }
        }
        let _ = std::fs::remove_dir(&self.dir);
        r
    }

    /// Apaga imagens que nenhum passo usa: as de antes de tapar ou recortar.
    pub fn faxina(&self, passos: &[Passo]) {
        for (p, n) in self.nossos() {
            let em_uso = n == LISTA || passos.iter().filter_map(|p| p.imagem.as_deref()).any(|i| i == n || da_mini(i) == n);
            if !em_uso {
                let _ = std::fs::remove_file(p);
            }
        }
    }

    /// Lê a lista, sem confiar nela: imagem que não existe vira aviso no passo.
    pub fn le(&self) -> Option<Vec<Passo>> {
        let b = std::fs::read(self.dir.join(LISTA)).ok()?;
        let mut v = serde_json::from_slice::<Guardado>(&b).ok()?.passos;
        v.truncate(1000);
        for (k, p) in v.iter_mut().enumerate() {
            p.id = k as u32 + 1;
            if let Some(i) = &p.imagem
                && !(nome_bom(i) && self.dir.join(i).is_file())
            {
                p.imagem = None;
                p.motivo = "Sem imagem: o arquivo dela se perdeu.".into();
            }
        }
        let maior = self.nossos().iter().filter_map(|(_, n)| n.get(..5)?.parse().ok()).max().unwrap_or(0);
        self.n.store(maior, Ordering::SeqCst);
        (!v.is_empty()).then_some(v)
    }
}

/// Gravações que ficaram para trás (só um gravador fica aberto por vez), da mais nova para a
/// mais velha. Pastas sem nenhum passo são apagadas.
pub fn sobras(raiz: &Path) -> Vec<(Pasta, Vec<Passo>)> {
    let Ok(l) = std::fs::read_dir(raiz) else { return vec![] };
    let nossa = |e: &std::fs::DirEntry| e.file_name().to_string_lossy().starts_with("g-") && e.file_type().is_ok_and(|t| t.is_dir());
    let mut d: Vec<PathBuf> = l.flatten().filter(nossa).map(|e| e.path()).collect();
    d.sort();
    d.reverse();
    let mut r = vec![];
    for d in d {
        let p = Pasta::em(&d);
        if let Some(v) = p.le() {
            r.push((p, v));
            continue;
        }
        // Uma lista ilegível não é o mesmo que uma vazia: essa fica lá.
        let lista = std::fs::read(d.join(LISTA));
        let vazia = match &lista {
            Ok(b) => serde_json::from_slice::<Guardado>(b).is_ok(),
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        };
        if vazia {
            let _ = p.apaga();
        }
    }
    r
}

/// Escreve a lista em segundo plano; se chegam várias, só a última interessa.
pub struct Salvador {
    fila: Option<Sender<Vec<Passo>>>,
    linha: Option<JoinHandle<()>>,
}

impl Salvador {
    pub fn novo(pasta: Arc<Pasta>, erro: impl Fn(String) + Send + 'static) -> Salvador {
        let (fila, rx) = channel::<Vec<Passo>>();
        let linha = std::thread::spawn(move || {
            while let Ok(mut v) = rx.recv() {
                while let Ok(n) = rx.try_recv() {
                    v = n;
                }
                if let Err(e) = pasta.escreve(&v) {
                    erro(format!("Se o app fechar agora, a gravação se perde: {e}"));
                }
            }
        });
        Salvador { fila: Some(fila), linha: Some(linha) }
    }
    pub fn salva(&self, v: &[Passo]) {
        if let Some(f) = &self.fila {
            let _ = f.send(v.to_vec());
        }
    }
}

impl Drop for Salvador {
    fn drop(&mut self) {
        self.fila.take();
        if let Some(l) = self.linha.take() {
            let _ = l.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(c: u8) -> RgbaImage {
        RgbaImage::from_pixel(300, 100, image::Rgba([c, 0, 0, 255]))
    }

    #[test]
    fn cai_volta_e_apaga() {
        let r = crate::teste::pasta("cofre");
        let p = Arc::new(Pasta::nova(&r).unwrap());
        let (a, _) = p.guarda(&img(1)).unwrap();
        let (b, m) = p.guarda(&img(2)).unwrap();
        assert_eq!((a.as_str(), b.as_str(), m.width()), ("00001.png", "00002.png", 240));
        let mut v = vec![
            Passo { imagem: Some(a), descricao: "um".into(), ..Default::default() },
            Passo { imagem: Some("99999.png".into()), ..Default::default() },
            Passo { imagem: Some(r"..\..\segredo.png".into()), ..Default::default() },
        ];
        let s = Salvador::novo(p.clone(), |e| panic!("{e}"));
        for _ in 0..20 {
            s.salva(&v);
        }
        drop(s);
        // "Caiu": outra execução acha a gravação.
        let mut achou = sobras(&r);
        assert_eq!(achou.len(), 1);
        let (q, w) = achou.remove(0);
        assert_eq!((w.len(), w[0].descricao.as_str()), (3, "um"));
        assert!(w[0].imagem.is_some() && w[1].imagem.is_none() && w[2].imagem.is_none() && w[2].motivo.contains("perdeu"));
        // E não escreve por cima das imagens que já existem.
        assert_eq!(q.guarda(&img(3)).unwrap().0, "00003.png");
        assert_eq!(q.abre("00003.png").unwrap().get_pixel(0, 0)[0], 3);
        assert!(q.abre(r"..\x.png").is_err());
        v.truncate(1);
        q.faxina(&v);
        assert!(q.abre("00002.png").is_err() && q.abre("00001.png").is_ok() && q.mini("00001.png").is_some());
        // Um arquivo que não é do app fica.
        std::fs::write(q.dir.join("da pessoa.txt"), "x").unwrap();
        q.apaga().unwrap();
        assert_eq!(std::fs::read_dir(&q.dir).unwrap().count(), 1);
    }

    #[test]
    fn pasta_vazia_some_e_a_estragada_fica() {
        let r = crate::teste::pasta("cofre2");
        let vazia = Pasta::nova(&r).unwrap();
        vazia.guarda(&img(1)).unwrap();
        let ruim = Pasta::nova(&r).unwrap();
        std::fs::write(ruim.dir.join(LISTA), "{").unwrap();
        assert!(sobras(&r).is_empty());
        assert!(!vazia.dir.exists() && ruim.dir.exists());
        assert!(sobras(&r.join("nada")).is_empty());
    }
}
