//! CD de áudio: lista as faixas (TOC), lê o som direto do disco e copia para arquivo.
//! O disco de verdade e o inventado (testes) passam pelo mesmo caminho.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDriveTypeW, GetLogicalDrives, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::core::HSTRING;

use crate::dsp::Quadro;
use crate::fonte::Fonte;
use crate::mf::Formato;

const IOCTL_CDROM_READ_TOC: u32 = 0x0002_4000;
const IOCTL_CDROM_RAW_READ: u32 = 0x0002_403E;
/// Bytes de som por setor (1/75 de segundo).
pub const SETOR: usize = 2352;
/// Quantos setores por leitura: cabe no limite de 64 KB dos leitores.
const POR_VEZ: u32 = 26;
const DRIVE_CDROM: u32 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct FaixaCd {
    pub numero: u8,
    pub inicio: u32,
    pub setores: u32,
}

impl FaixaCd {
    pub fn duracao(&self) -> f64 {
        self.setores as f64 / 75.0
    }
}

pub trait Disco: Send {
    fn toc(&self) -> Result<Vec<u8>, String>;
    fn ler(&self, setor: u32, n: u32) -> Result<Vec<u8>, String>;
}

// ---------------------------------------------------------------- leitor de verdade

struct Leitor(HANDLE);

unsafe impl Send for Leitor {}

impl Drop for Leitor {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[repr(C)]
struct LeituraCrua {
    deslocamento: i64,
    setores: u32,
    modo: u32,
}

impl Leitor {
    fn abrir(unidade: char) -> Result<Self, String> {
        unsafe {
            CreateFileW(
                &HSTRING::from(format!(r"\\.\{unidade}:")),
                GENERIC_READ.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
            .map(Leitor)
            .map_err(|e| e.message().to_string())
        }
    }
}

impl Disco for Leitor {
    fn toc(&self) -> Result<Vec<u8>, String> {
        let mut b = vec![0u8; 804];
        let mut n = 0u32;
        unsafe {
            DeviceIoControl(self.0, IOCTL_CDROM_READ_TOC, None, 0, Some(b.as_mut_ptr() as *mut _), b.len() as u32, Some(&mut n), None)
                .map_err(|e| e.message().to_string())?;
        }
        b.truncate(n as usize);
        Ok(b)
    }

    fn ler(&self, setor: u32, n: u32) -> Result<Vec<u8>, String> {
        let ped = LeituraCrua { deslocamento: setor as i64 * 2048, setores: n, modo: 2 };
        let mut b = vec![0u8; n as usize * SETOR];
        let mut lidos = 0u32;
        unsafe {
            DeviceIoControl(
                self.0,
                IOCTL_CDROM_RAW_READ,
                Some(&ped as *const _ as *const _),
                size_of::<LeituraCrua>() as u32,
                Some(b.as_mut_ptr() as *mut _),
                b.len() as u32,
                Some(&mut lidos),
                None,
            )
            .map_err(|e| e.message().to_string())?;
        }
        b.truncate(lidos as usize);
        Ok(b)
    }
}

// ---------------------------------------------------------------- disco inventado (testes)

/// Três faixas com tons puros, para os testes: 440, 660 e 880 Hz.
pub struct DiscoFalso {
    pub faixas: Vec<(u32, f64)>,
}

impl Default for DiscoFalso {
    fn default() -> Self {
        DiscoFalso { faixas: vec![(300, 440.0), (450, 660.0), (225, 880.0)] }
    }
}

impl Disco for DiscoFalso {
    fn toc(&self) -> Result<Vec<u8>, String> {
        let mut b = vec![0u8, 0, 1, self.faixas.len() as u8];
        let mut lba = 0u32;
        let mut por = |num: u8, lba: u32| {
            let t = lba + 150;
            b.extend_from_slice(&[0, 0x10, num, 0, 0, (t / 75 / 60) as u8, (t / 75 % 60) as u8, (t % 75) as u8]);
        };
        for (i, (n, _)) in self.faixas.iter().enumerate() {
            por(i as u8 + 1, lba);
            lba += n;
        }
        por(0xAA, lba);
        let n = b.len() as u16 - 2;
        b[..2].copy_from_slice(&n.to_be_bytes());
        Ok(b)
    }

    fn ler(&self, setor: u32, n: u32) -> Result<Vec<u8>, String> {
        let mut b = Vec::with_capacity(n as usize * SETOR);
        for s in setor..setor + n {
            let (mut ini, mut freq) = (0, None);
            for (tam, f) in &self.faixas {
                if s < ini + tam {
                    freq = Some(*f);
                    break;
                }
                ini += tam;
            }
            let f = freq.ok_or("setor fora do disco")?;
            for q in 0..588u64 {
                let t = ((s - ini) as u64 * 588 + q) as f64 / 44100.0;
                let v = ((2.0 * std::f64::consts::PI * f * t).sin() * 9000.0) as i16;
                b.extend_from_slice(&v.to_le_bytes());
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        Ok(b)
    }
}

fn falso() -> bool {
    fluent::em_teste() && std::env::var_os("MP_CD_FALSO").is_some()
}

fn abrir_disco(unidade: char) -> Result<Box<dyn Disco>, String> {
    if fluent::em_teste() || cfg!(test) {
        return if falso() || cfg!(test) { Ok(Box::new(DiscoFalso::default())) } else { Err("sem disco no teste".into()) };
    }
    Ok(Box::new(Leitor::abrir(unidade)?))
}

/// Letras das unidades de CD/DVD deste computador.
pub fn unidades() -> Vec<char> {
    if fluent::em_teste() {
        return if falso() { vec!['Z'] } else { Vec::new() };
    }
    let mapa = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mapa & (1 << i) != 0)
        .map(|i| (b'A' + i) as char)
        .filter(|c| unsafe { GetDriveTypeW(&HSTRING::from(format!("{c}:\\"))) } == DRIVE_CDROM)
        .collect()
}

/// Faixas de som a partir do índice do disco (formato MSF). Faixas de dados ficam de fora.
pub fn ler_toc(b: &[u8]) -> Vec<FaixaCd> {
    let Some(itens) = b.get(4..) else { return Vec::new() };
    let v: Vec<(u8, u8, u32)> = itens
        .chunks_exact(8)
        .map(|t| (t[2], t[1] & 0x0F, ((t[5] as u32 * 60 + t[6] as u32) * 75 + t[7] as u32).saturating_sub(150)))
        .take_while(|t| t.0 != 0)
        .collect();
    let mut out = Vec::new();
    for p in v.windows(2) {
        let ((num, ctl, ini), (_, ctl2, fim)) = (p[0], p[1]);
        if num == 0xAA || ctl & 4 != 0 {
            continue;
        }
        // CD com parte de dados no fim: entre as sessões há 11400 setores sem som.
        let fim = if ctl2 & 4 != 0 && p[1].0 != 0xAA { fim.saturating_sub(11400) } else { fim };
        if fim > ini {
            out.push(FaixaCd { numero: num, inicio: ini, setores: fim - ini });
        }
    }
    out
}

pub fn faixas(unidade: char) -> Result<Vec<FaixaCd>, String> {
    Ok(ler_toc(&abrir_disco(unidade)?.toc()?))
}

// ---------------------------------------------------------------- tocar

/// Endereço interno de uma faixa de CD na fila: `cd:E:3`.
pub fn endereco(unidade: char, numero: u8) -> String {
    format!("cd:{unidade}:{numero}")
}

pub fn caminho(p: &str) -> Option<(char, u8)> {
    let mut it = p.strip_prefix("cd:")?.split(':');
    Some((it.next()?.chars().next()?, it.next()?.parse().ok()?))
}

pub struct SomCd {
    disco: Box<dyn Disco>,
    faixa: FaixaCd,
    setor: u32,
    cortar: usize,
    falhas: u32,
}

pub fn abrir_faixa(unidade: char, numero: u8) -> Result<Box<dyn Fonte>, String> {
    let disco = abrir_disco(unidade)?;
    let faixa = ler_toc(&disco.toc()?).into_iter().find(|f| f.numero == numero).ok_or("esta faixa não está mais no disco")?;
    Ok(Box::new(SomCd { disco, faixa, setor: 0, cortar: 0, falhas: 0 }))
}

impl SomCd {
    fn bloco(&mut self) -> Option<Vec<u8>> {
        let n = (self.faixa.setores - self.setor).min(POR_VEZ);
        if n == 0 {
            return None;
        }
        let ini = self.faixa.inicio + self.setor;
        // Disco riscado: tenta de novo e, se não der, segue com silêncio no trecho.
        for _ in 0..3 {
            if let Ok(b) = self.disco.ler(ini, n) {
                if b.len() == n as usize * SETOR {
                    self.setor += n;
                    self.falhas = 0;
                    return Some(b);
                }
            }
        }
        self.falhas += 1;
        self.setor += n;
        // Muitos trechos seguidos sem leitura: o disco foi tirado.
        (self.falhas < 12).then(|| vec![0; n as usize * SETOR])
    }
}

impl Fonte for SomCd {
    fn taxa(&self) -> u32 {
        44100
    }
    fn duracao(&self) -> f64 {
        self.faixa.duracao()
    }
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool {
        let Some(b) = self.bloco() else { return false };
        let v = |a: u8, b: u8| i16::from_le_bytes([a, b]) as f32 / 32768.0;
        sai.extend(b.chunks_exact(4).skip(self.cortar).map(|c| [v(c[0], c[1]), v(c[2], c[3])]));
        self.cortar = 0;
        true
    }
    fn ir(&mut self, secs: f64) {
        let q = (secs.max(0.0) * 44100.0) as u64;
        self.setor = ((q / 588) as u32).min(self.faixa.setores);
        self.cortar = (q % 588) as usize;
    }
}

// ---------------------------------------------------------------- copiar

pub fn nome_arquivo(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let n = n.trim().trim_end_matches('.').trim().to_string();
    if n.is_empty() { "sem nome".into() } else { n }
}

pub struct Copia {
    pub unidade: char,
    pub numeros: Vec<u8>,
    pub album: String,
    pub artista: String,
    pub pasta: PathBuf,
    pub formato: Formato,
    pub kbps: u32,
}

/// Copia as faixas escolhidas. `andou` recebe (faixa atual, total, fração 0..1 do todo).
/// O arquivo só ganha o nome final depois de pronto; nunca troca um que já existe.
pub fn copiar(c: &Copia, parar: &Arc<AtomicBool>, mut andou: impl FnMut(usize, usize, f32)) -> Result<Vec<PathBuf>, String> {
    let pasta = c.pasta.join(nome_arquivo(if c.artista.is_empty() { "Artista desconhecido" } else { &c.artista })).join(nome_arquivo(&c.album));
    std::fs::create_dir_all(&pasta).map_err(|e| format!("não deu para criar a pasta: {e}"))?;
    let disco = abrir_disco(c.unidade)?;
    let toc = ler_toc(&disco.toc()?);
    drop(disco);
    let escolhidas: Vec<&FaixaCd> = toc.iter().filter(|f| c.numeros.contains(&f.numero)).collect();
    let total: u64 = escolhidas.iter().map(|f| f.setores as u64).sum::<u64>().max(1);
    let mut feito = 0u64;
    let mut prontos = Vec::new();
    for (i, f) in escolhidas.iter().enumerate() {
        let titulo = format!("Faixa {}", f.numero);
        let ext = c.formato.ext();
        let mut fim = pasta.join(format!("{:02} {titulo}.{ext}", f.numero));
        let mut k = 2;
        while fim.exists() {
            fim = pasta.join(format!("{:02} {titulo} ({k}).{ext}", f.numero));
            k += 1;
        }
        let tmp = pasta.join(format!("~copiando-{}-{:02}.{ext}", std::process::id(), f.numero));
        let mut s = SomCd { disco: abrir_disco(c.unidade)?, faixa: (*f).clone(), setor: 0, cortar: 0, falhas: 0 };
        let r = crate::mf::gravar(&tmp, c.formato, 44100, c.kbps, || {
            if parar.load(Ordering::Relaxed) {
                return Err("cancelado".into());
            }
            let antes = s.setor;
            let b = s.bloco();
            if b.is_none() && s.setor < s.faixa.setores {
                return Err("o disco parou de responder".into());
            }
            feito += (s.setor - antes) as u64;
            andou(i, escolhidas.len(), feito as f32 / total as f32);
            Ok(b)
        });
        let r = r.and_then(|()| {
            if c.formato != Formato::Wma {
                let info = crate::etiquetas::Info {
                    titulo,
                    artista: c.artista.clone(),
                    album: c.album.clone(),
                    faixa: f.numero.to_string(),
                    ..Default::default()
                };
                crate::etiquetas::gravar_direto(&tmp, &info)?;
            }
            std::fs::rename(&tmp, &fim).map_err(|e| e.to_string())
        });
        if let Err(e) = r {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        prontos.push(fim);
    }
    Ok(prontos)
}

/// Pasta onde as cópias entram: a primeira pasta de música da biblioteca.
pub fn pasta_padrao(musicas: &[String]) -> Option<PathBuf> {
    musicas.iter().map(Path::new).find(|p| p.is_dir()).map(|p| p.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::tests::{frequencia, rms};

    #[test]
    fn indice_do_disco() {
        let f = ler_toc(&DiscoFalso::default().toc().unwrap());
        assert_eq!(f.len(), 3);
        assert_eq!(f[1], FaixaCd { numero: 2, inicio: 300, setores: 450 });
        assert_eq!(f[0].duracao(), 4.0);
        assert!(ler_toc(&[]).is_empty() && ler_toc(&[0; 7]).is_empty());
        // Disco misto: a faixa de dados não aparece e a última de som perde o intervalo.
        let mut t = vec![0, 0, 1, 2];
        t.extend_from_slice(&[0, 0x10, 1, 0, 0, 0, 2, 0]);
        t.extend_from_slice(&[0, 0x14, 2, 0, 0, 10, 0, 0]);
        t.extend_from_slice(&[0, 0x14, 0xAA, 0, 0, 20, 0, 0]);
        let f = ler_toc(&t);
        assert_eq!(f, vec![FaixaCd { numero: 1, inicio: 0, setores: 45000 - 150 - 11400 }]);
    }

    #[test]
    fn enderecos() {
        assert_eq!(caminho(&endereco('E', 12)), Some(('E', 12)));
        assert_eq!(caminho(r"C:\Musicas\a.mp3"), None);
        assert_eq!(nome_arquivo("a/b: c?."), "a_b_ c_");
    }

    #[test]
    fn toca_e_vai_ao_ponto() {
        let mut s = abrir_faixa('Z', 2).unwrap();
        s.ir(5.5);
        let mut q = Vec::new();
        while s.ler(&mut q) {}
        assert_eq!(q.len(), 22050);
        assert!((frequencia(&q, 44100) - 660.0).abs() < 1.0);
    }

    #[test]
    fn copia_em_todos_os_formatos() {
        let dir = std::env::temp_dir().join(format!("mp-cd-{}", std::process::id()));
        for fm in Formato::TODOS {
            let c = Copia {
                unidade: 'Z',
                numeros: vec![1, 3],
                album: "Disco: teste".into(),
                artista: "Banda".into(),
                pasta: dir.join(format!("{fm:?}")),
                formato: fm,
                kbps: 192,
            };
            let mut fim = 0.0;
            let v = copiar(&c, &Default::default(), |_, _, f| fim = f).unwrap_or_else(|e| panic!("{fm:?}: {e}"));
            assert_eq!(v.len(), 2);
            assert_eq!(fim, 1.0);
            let mut s = crate::fonte::abrir(&v[1]).unwrap();
            let mut q = Vec::new();
            while s.ler(&mut q) {}
            let dur = q.len() as f64 / s.taxa() as f64;
            assert!((dur - 3.0).abs() < 0.12, "{fm:?} durou {dur}");
            let meio = &q[20000..100000];
            assert!((frequencia(meio, s.taxa()) - 880.0).abs() < 2.0, "{fm:?}");
            assert!((rms(meio) - 9000.0 / 32768.0 * 0.7071).abs() < 0.01, "{fm:?}: {}", rms(meio));
            if fm != Formato::Wma {
                let t = crate::library::read_track(&v[1]);
                assert_eq!((t.title.as_str(), t.artist.as_str(), t.track_no), ("Faixa 3", "Banda", Some(3)), "{fm:?}");
            }
            // De novo: não troca o que já existe.
            assert!(!v.contains(&copiar(&c, &Default::default(), |_, _, _| {}).unwrap()[0]));
        }
        // Cancelar não deixa arquivo pela metade.
        let c = Copia { unidade: 'Z', numeros: vec![1], album: "x".into(), artista: String::new(), pasta: dir.join("c"), formato: Formato::Flac, kbps: 192 };
        assert!(copiar(&c, &Arc::new(AtomicBool::new(true)), |_, _, _| {}).is_err());
        assert_eq!(std::fs::read_dir(dir.join(r"c\Artista desconhecido\x")).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
