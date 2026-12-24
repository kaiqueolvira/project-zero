//! Um arquivo base mais um diário de mudanças, partilhados por vários processos.
//!
//! Quem muda anota no fim do diário, com a trava tomada; os outros leem o que falta antes de
//! consultar. Só quem está sozinho troca a base e recomeça o diário.

use std::fs::{File, OpenOptions};
use std::io::Result;
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub struct Diario {
    pasta: PathBuf,
    trava: File,
    /// Cada processo a segura, partilhada, enquanto existir.
    uso: File,
    anotado: File,
    lido: u64,
}

fn abrir(caminho: &Path) -> Result<File> {
    let mut o = OpenOptions::new();
    o.read(true).write(true).create(true).truncate(false);
    o.mode(0o600).open(caminho)
}

impl Diario {
    /// Volta com a trava tomada, e verdadeiro se nenhum outro processo o usa.
    pub fn abrir(pasta: &Path) -> Result<(Self, bool)> {
        std::fs::create_dir_all(pasta)?;
        let d = Self {
            trava: abrir(&pasta.join("registro.trava"))?,
            uso: abrir(&pasta.join("registro.uso"))?,
            anotado: abrir(&pasta.join("registro.diario"))?,
            pasta: pasta.into(),
            lido: 0,
        };
        d.trava.lock()?;
        let sozinho = d.uso.try_lock().is_ok();
        Ok((d, sozinho))
    }

    /// Passa a contar como mais um processo que usa o diário.
    pub fn entrar(&self) -> Result<()> {
        self.uso.lock_shared()
    }

    pub fn trancar(&self) -> Result<()> {
        self.trava.lock()
    }

    pub fn trancar_para_ler(&self) -> Result<()> {
        self.trava.lock_shared()
    }

    pub fn soltar(&self) {
        // Só falha se o descritor não existir, e ele existe.
        let _ = self.trava.unlock();
    }

    /// Vazia se ainda não existir.
    pub fn base(&self) -> Result<Vec<u8>> {
        match std::fs::read(self.pasta.join("registro.dat")) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            r => r,
        }
    }

    pub fn tem_novidade(&self) -> bool {
        self.anotado.metadata().is_ok_and(|m| m.len() != self.lido)
    }

    /// O que ainda não foi lido. `leu` diz quanto foi aproveitado.
    pub fn novidades(&self) -> Result<Vec<u8>> {
        let falta = self.anotado.metadata()?.len().saturating_sub(self.lido);
        let mut v = vec![0; falta as usize];
        self.anotado.read_exact_at(&mut v, self.lido)?;
        Ok(v)
    }

    pub fn leu(&mut self, bytes: usize) {
        self.lido += bytes as u64;
    }

    /// Com a trava tomada e tudo lido. O que sobrar no fim é de alguém que parou no meio.
    pub fn anotar(&mut self, bytes: &[u8]) -> Result<()> {
        if self.tem_novidade() {
            self.anotado.set_len(self.lido)?;
        }
        self.anotado.write_all_at(bytes, self.lido)?;
        self.leu(bytes.len());
        Ok(())
    }

    /// Só para quem está sozinho. Se parar entre os dois passos, o diário velho não casa com a
    /// base nova, e quem o lê percebe pelo começo.
    pub fn recomecar(&mut self, base: &[u8], comeco: &[u8]) -> Result<()> {
        gravar_inteiro(&self.pasta.join("registro.dat"), base)?;
        self.lido = 0;
        self.anotado.set_len(0)?;
        self.anotar(comeco)
    }

    /// Espera o que foi anotado chegar ao disco.
    pub fn despejar(&self) -> Result<()> {
        self.anotado.sync_data()
    }
}

/// Troca o arquivo de uma vez: quem ler vê o velho ou o novo, nunca um pedaço.
fn gravar_inteiro(caminho: &Path, dados: &[u8]) -> Result<()> {
    let novo = caminho.with_extension("novo");
    let f = abrir(&novo)?;
    f.set_len(0)?;
    f.write_all_at(dados, 0)?;
    f.sync_all()?;
    std::fs::rename(novo, caminho)
}

/// Muda quando a máquina liga de novo.
pub fn desta_ligacao() -> [u8; 36] {
    let mut id = [0; 36];
    let texto = std::fs::read("/proc/sys/kernel/random/boot_id").unwrap_or_default();
    let n = texto.len().min(id.len());
    id[..n].copy_from_slice(&texto[..n]);
    id
}

/// Arquivo de um processo só, regravado no lugar.
pub struct Exclusivo(File);

impl Exclusivo {
    /// Cria se não existir.
    pub fn abrir(caminho: &Path) -> Result<Self> {
        abrir(caminho).map(Self)
    }

    /// Falso se outro o estiver usando.
    pub fn segurar(&self) -> bool {
        self.0.try_lock().is_ok()
    }

    pub fn ler(&self) -> Result<Vec<u8>> {
        let mut v = vec![0; self.0.metadata()?.len() as usize];
        self.0.read_exact_at(&mut v, 0)?;
        Ok(v)
    }

    pub fn gravar(&self, dados: &[u8]) -> Result<()> {
        self.0.write_all_at(dados, 0)?;
        self.0.set_len(dados.len() as u64)?;
        self.0.sync_data()
    }

    pub fn identidade(&self) -> Result<(u64, u64)> {
        use std::os::unix::fs::MetadataExt;
        let m = self.0.metadata()?;
        Ok((m.dev(), m.ino()))
    }
}

/// Pasta onde ficam os dados do usuário deste sistema.
pub fn pasta_de_dados() -> Option<PathBuf> {
    let da = |n| {
        std::env::var_os(n)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    da("BASCULANTE_DADOS")
        .or_else(|| Some(da("XDG_DATA_HOME")?.join("basculante")))
        .or_else(|| Some(da("HOME")?.join(".local/share/basculante")))
}
