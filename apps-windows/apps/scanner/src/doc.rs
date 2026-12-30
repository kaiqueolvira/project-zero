//! As páginas digitalizadas que ainda não foram salvas. As imagens ficam em arquivos na pasta de
//! dados do app; girar e recortar são só anotações, então desfazer é trocar a lista.

use crate::arq;
use crate::folha::{Cor, Folha, Ret, cabe, limita};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Pagina {
    pub id: u64,
    /// Medidas da imagem guardada, antes de girar e recortar.
    pub w: u32,
    pub h: u32,
    pub cor: Cor,
    pub dpi: (f32, f32),
    #[serde(default)]
    pub giro: u8,
    #[serde(default)]
    pub recorte: Option<Ret>,
}

impl Pagina {
    pub fn arquivo(&self, pasta: &Path) -> PathBuf {
        pasta.join(format!("{:016x}.png", self.id))
    }
    /// Medidas em pontos como a pessoa vê.
    pub fn medidas(&self) -> (u32, u32) {
        let r = self.recorte.map_or((self.w, self.h), |r| (r.w, r.h));
        if self.giro % 2 == 1 { (r.1, r.0) } else { r }
    }
    pub fn dpi_vista(&self) -> (f32, f32) {
        if self.giro % 2 == 1 { (self.dpi.1, self.dpi.0) } else { self.dpi }
    }
    pub fn milimetros(&self) -> (f32, f32) {
        let ((w, h), d) = (self.medidas(), self.dpi_vista());
        (w as f32 / d.0 * 25.4, h as f32 / d.1 * 25.4)
    }
    /// A imagem pronta: recortada e girada.
    pub fn carrega(&self, pasta: &Path) -> Result<Folha, String> {
        let f = Folha::le_png(&self.arquivo(pasta), self.cor)?;
        if self.giro % 4 == 0 && self.recorte.is_none() { Ok(f) } else { f.arruma(self.recorte, self.giro) }
    }
    /// O recorte nas medidas de uma miniatura da imagem guardada.
    pub fn recorte_em(&self, w: u32, h: u32) -> Option<Ret> {
        let conta = |v: u32, de: u32, para: u32| (v as u64 * para as u64 / de.max(1) as u64) as u32;
        self.recorte.map(|r| {
            limita(Ret { x: conta(r.x, self.w, w), y: conta(r.y, self.h, h), w: conta(r.w, self.w, w), h: conta(r.h, self.h, h) }, w, h)
        })
    }
    fn arruma(mut self) -> Option<Pagina> {
        cabe(self.w, self.h, self.cor.canais()).ok()?;
        self.giro %= 4;
        let bom = |v: f32| (20. ..=20_000.).contains(&v);
        if !(bom(self.dpi.0) && bom(self.dpi.1)) {
            self.dpi = (300., 300.);
        }
        self.recorte = self.recorte.map(|r| limita(r, self.w, self.h));
        Some(self)
    }
}

type Lista = Vec<Pagina>;
const PASSOS: usize = 60;

pub struct Documento {
    pub pasta: PathBuf,
    pub paginas: Lista,
    passado: Vec<Lista>,
    futuro: Vec<Lista>,
    prox: u64,
    /// O que está na tela já foi salvo: a próxima digitalização começa outro documento.
    salvo: bool,
}

impl Documento {
    /// Abre a pasta, trazendo de volta o que ficou sem salvar.
    pub fn abre(pasta: PathBuf) -> Result<Documento, String> {
        std::fs::create_dir_all(&pasta).map_err(|e| arq::erro_disco(&e))?;
        let agora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_micros() as u64);
        let mut d = Documento { paginas: vec![], passado: vec![], futuro: vec![], prox: agora, salvo: false, pasta };
        let lido = std::fs::read(d.lista()).ok().and_then(|b| serde_json::from_slice::<Lista>(&b).ok());
        d.paginas = match lido {
            Some(v) => {
                let mut vistos = HashSet::new();
                v.into_iter().filter(|p| p.arquivo(&d.pasta).is_file() && vistos.insert(p.id)).filter_map(Pagina::arruma).collect()
            }
            // Sem lista (ou estragada) mas com páginas: volta tudo o que der para ler.
            None => d.orfas(),
        };
        d.prox = d.prox.max(d.paginas.iter().map(|p| p.id + 1).max().unwrap_or(0));
        d.limpa();
        Ok(d)
    }
    fn lista(&self) -> PathBuf {
        self.pasta.join("paginas.json")
    }
    fn orfas(&self) -> Lista {
        let mut v: Lista = self
            .arquivos()
            .filter_map(|p| {
                let id = u64::from_str_radix(p.file_stem()?.to_str()?, 16).ok()?;
                let f = Folha::le_png(&p, Cor::Cinza).ok()?;
                Some(Pagina { id, w: f.w, h: f.h, cor: f.cor, dpi: (300., 300.), giro: 0, recorte: None })
            })
            .collect();
        v.sort_by_key(|p| p.id);
        v
    }
    /// Só os nomes que o próprio app cria.
    fn arquivos(&self) -> impl Iterator<Item = PathBuf> + use<> {
        std::fs::read_dir(&self.pasta).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| {
            let n = arq::nome(p);
            n.strip_suffix(".png").is_some_and(|r| r.len() == 16 && r.bytes().all(|b| b.is_ascii_hexdigit()))
        })
    }
    /// Apaga as imagens que nenhuma página (nem o desfazer) usa mais, e sobras de digitalização.
    fn limpa(&self) {
        let usados: HashSet<PathBuf> = self.passado.iter().chain(&self.futuro).chain([&self.paginas]).flatten().map(|p| p.arquivo(&self.pasta)).collect();
        for p in self.arquivos().filter(|p| !usados.contains(p)) {
            let _ = std::fs::remove_file(p);
        }
        for e in std::fs::read_dir(&self.pasta).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("folha-") && n.ends_with(".bmp") || n.starts_with(".scanner-") && n.ends_with(".tmp") {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    fn guarda(&self) -> Result<(), String> {
        let v: &[Pagina] = if self.salvo { &[] } else { &self.paginas };
        let b = serde_json::to_vec(v).map_err(|e| e.to_string())?;
        arq::grava(&self.lista(), &b, arq::Modo::Troca).map_err(|e| format!("Não gravei a lista de páginas. {e}"))
    }

    pub fn novo_id(&mut self) -> u64 {
        self.prox += 1;
        self.prox - 1
    }
    pub fn sujo(&self) -> bool {
        !self.salvo && !self.paginas.is_empty()
    }
    pub fn da_desfazer(&self) -> bool {
        !self.passado.is_empty()
    }
    pub fn da_refazer(&self) -> bool {
        !self.futuro.is_empty()
    }
    pub fn onde(&self, id: u64) -> Option<usize> {
        self.paginas.iter().position(|p| p.id == id)
    }

    fn muda(&mut self, f: impl FnOnce(&mut Lista)) -> Result<(), String> {
        let antes = self.paginas.clone();
        f(&mut self.paginas);
        if antes == self.paginas {
            return Ok(());
        }
        self.passado.push(antes);
        if self.passado.len() > PASSOS {
            self.passado.remove(0);
        }
        self.futuro.clear();
        self.salvo = false;
        self.guarda()
    }

    /// Antes de digitalizar: se o documento da tela já foi salvo, começa outro.
    pub fn comeca(&mut self) {
        if self.salvo {
            (self.paginas, self.passado, self.futuro, self.salvo) = (vec![], vec![], vec![], false);
            self.limpa();
        }
    }
    /// Página nova no fim. Ela entra também nos passos do desfazer: voltar atrás numa edição não
    /// pode sumir com uma folha que acabou de sair do aparelho.
    pub fn junta(&mut self, p: Pagina) -> Result<(), String> {
        self.prox = self.prox.max(p.id.saturating_add(1));
        self.passado.iter_mut().chain(&mut self.futuro).for_each(|v| v.push(p.clone()));
        self.paginas.push(p);
        self.salvo = false;
        self.guarda()
    }
    /// Digitalizada de novo: entra no lugar da antiga (se ela ainda existir). Dá para desfazer.
    pub fn substitui(&mut self, id: u64, p: Pagina) -> Result<(), String> {
        self.prox = self.prox.max(p.id.saturating_add(1));
        match self.onde(id) {
            Some(i) => self.muda(|v| v[i] = p),
            None => self.junta(p),
        }
    }
    pub fn apaga(&mut self, i: usize) -> Result<(), String> {
        self.muda(|v| {
            if i < v.len() {
                v.remove(i);
            }
        })
    }
    pub fn move_(&mut self, de: usize, para: usize) -> Result<(), String> {
        self.muda(|v| {
            if de < v.len() {
                let p = v.remove(de);
                v.insert(para.min(v.len()), p);
            }
        })
    }
    pub fn gira(&mut self, i: usize, voltas: u8) -> Result<(), String> {
        self.muda(|v| {
            if let Some(p) = v.get_mut(i) {
                p.giro = (p.giro + voltas) % 4;
            }
        })
    }
    pub fn recorta(&mut self, i: usize, r: Option<Ret>) -> Result<(), String> {
        self.muda(|v| {
            if let Some(p) = v.get_mut(i) {
                p.recorte = r.map(|r| limita(r, p.w, p.h)).filter(|r| (r.w, r.h) != (p.w, p.h));
            }
        })
    }
    pub fn desfaz(&mut self) -> Result<(), String> {
        let Some(v) = self.passado.pop() else { return Ok(()) };
        self.futuro.push(std::mem::replace(&mut self.paginas, v));
        self.salvo = false;
        self.guarda()
    }
    pub fn refaz(&mut self) -> Result<(), String> {
        let Some(v) = self.futuro.pop() else { return Ok(()) };
        self.passado.push(std::mem::replace(&mut self.paginas, v));
        self.salvo = false;
        self.guarda()
    }
    /// Salvou: some da lista de pendentes. As imagens ficam até a próxima digitalização ou o app
    /// fechar, para dar tempo de salvar em outro formato. `v` é o que foi salvo.
    pub fn salvou(&mut self, v: &[Pagina]) -> Result<(), String> {
        if v != self.paginas {
            return Ok(());
        }
        self.salvo = true;
        self.guarda()
    }
    /// Joga tudo fora, inclusive o desfazer.
    pub fn descarta(&mut self) -> Result<(), String> {
        (self.paginas, self.passado, self.futuro, self.salvo) = (vec![], vec![], vec![], false);
        let r = self.guarda();
        self.limpa();
        r
    }
    /// Ao fechar guardando: o que não foi salvo fica para a próxima vez.
    pub fn fecha(&mut self) {
        if self.salvo {
            self.paginas.clear();
        }
        self.passado.clear();
        self.futuro.clear();
        self.limpa();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste::{folha, pasta, pagina};

    fn poe(d: &mut Documento, w: u32) -> u64 {
        let id = d.novo_id();
        let p = pagina(&d.pasta, id, &folha(w, 20, Cor::Cores), 100.);
        d.junta(p).unwrap();
        id
    }
    fn ids(d: &Documento) -> Vec<u64> {
        d.paginas.iter().map(|p| p.id).collect()
    }
    fn imagens(d: &Path) -> usize {
        std::fs::read_dir(d).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "png")).count()
    }

    #[test]
    fn editar_e_desfazer() {
        let mut d = Documento::abre(pasta("doc")).unwrap();
        let (a, b, c) = (poe(&mut d, 10), poe(&mut d, 11), poe(&mut d, 12));
        assert!(!d.da_desfazer() && d.sujo());
        d.move_(0, 2).unwrap();
        assert_eq!(ids(&d), [b, c, a]);
        d.apaga(0).unwrap();
        assert_eq!(ids(&d), [c, a]);
        assert!(d.pasta.join(format!("{b:016x}.png")).exists(), "a imagem fica para o desfazer");
        // uma folha nova não some ao desfazer
        let e = poe(&mut d, 13);
        d.desfaz().unwrap();
        assert_eq!(ids(&d), [b, c, a, e]);
        d.refaz().unwrap();
        assert_eq!(ids(&d), [c, a, e]);
        d.desfaz().unwrap();
        d.desfaz().unwrap();
        assert_eq!(ids(&d), [a, b, c, e]);
        d.desfaz().unwrap();
        d.gira(0, 1).unwrap();
        assert_eq!(d.paginas[0].medidas(), (20, 10));
        assert!(!d.da_refazer());
        d.gira(0, 3).unwrap();
        assert_eq!(d.paginas[0].medidas(), (10, 20));
        d.recorta(0, Some(Ret { x: 5, y: 5, w: 99, h: 5 })).unwrap();
        assert_eq!(d.paginas[0].medidas(), (5, 5));
        assert_eq!(d.paginas[0].carrega(&d.pasta).unwrap().px.len(), 75);
        d.recorta(0, None).unwrap();
        d.move_(9, 0).unwrap();
        d.apaga(9).unwrap();
        assert_eq!(d.paginas.len(), 4);
        // digitalizar de novo troca só aquela, e dá para voltar
        let id = d.novo_id();
        let p = pagina(&d.pasta, id, &folha(30, 20, Cor::Cinza), 100.);
        d.substitui(b, p).unwrap();
        assert_eq!(ids(&d), [a, id, c, e]);
        d.desfaz().unwrap();
        assert_eq!(ids(&d), [a, b, c, e]);
    }

    #[test]
    fn recupera_e_limpa() {
        let p = pasta("recupera");
        let mut d = Documento::abre(p.clone()).unwrap();
        let (a, b) = (poe(&mut d, 10), poe(&mut d, 11));
        d.gira(1, 1).unwrap();
        let igual = d.paginas.clone();
        // o app caiu: nada foi chamado ao sair
        std::fs::write(p.join("folha-1.bmp"), b"sobra").unwrap();
        std::fs::write(p.join("da-pessoa.png"), b"fica").unwrap();
        drop(d);
        let mut d = Documento::abre(p.clone()).unwrap();
        assert_eq!(d.paginas, igual);
        assert!(!p.join("folha-1.bmp").exists() && p.join("da-pessoa.png").exists());
        d.apaga(0).unwrap();
        d.fecha();
        assert!(!p.join(format!("{a:016x}.png")).exists());
        // lista estragada: as imagens voltam mesmo assim
        std::fs::write(p.join("paginas.json"), b"{{{").unwrap();
        let mut d = Documento::abre(p.clone()).unwrap();
        assert_eq!(ids(&d), [b]);
        // salvar tira das pendentes, mas a tela continua até a próxima digitalização
        let v = d.paginas.clone();
        d.salvou(&v).unwrap();
        assert!(!d.sujo() && d.paginas.len() == 1);
        assert!(Documento::abre(p.clone()).unwrap().paginas.is_empty());
        let _ = std::fs::write(p.join("da-pessoa.png"), b"fica");
        d.comeca();
        assert!(d.paginas.is_empty());
        poe(&mut d, 9);
        d.descarta().unwrap();
        assert_eq!(imagens(&p), 1, "só a que não é do app");
        // lista com medidas absurdas ou arquivo que não existe é ignorada
        std::fs::write(p.join("paginas.json"), br#"[{"id":1,"w":4000000000,"h":4000000000,"cor":"Cores","dpi":[1,1]}]"#).unwrap();
        assert!(Documento::abre(p).unwrap().paginas.is_empty());
    }
}
