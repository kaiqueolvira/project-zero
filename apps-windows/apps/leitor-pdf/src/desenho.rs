//! Quem desenha as páginas: o Windows (`Windows.Data.Pdf` para PDF, o rasterizador de XPS para
//! XPS), sempre numa thread só dele. A interface diz o que quer ver agora; pedidos velhos somem.

use crate::folha::Ret;
use crate::pdf::doc::{Doc, Erro};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Foundation::Rect;
use windows::Graphics::Imaging::BitmapEncoder;
use windows::Storage::Streams::{DataReader, DataWriter, IRandomAccessStream, InMemoryRandomAccessStream};
use windows::Win32::Graphics::Imaging::IWICBitmap;
use windows::Win32::Storage::Xps::{IXpsOMObjectFactory, IXpsOMPageReference, XpsOMObjectFactory};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::System::WinRT::CreateRandomAccessStreamOnFile;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{GUID, HRESULT, HSTRING, Interface};
use windows_core::{IUnknown, IUnknown_Vtbl};

/// Pontos por desenho: uma folha A4 a 250% cabe inteira; daí para cima, só o pedaço visível.
pub const MAX_PONTOS: u64 = 9_000_000;
/// Desenho para a impressora.
const MAX_IMPRESSO: u64 = 36_000_000;
/// Acima disto o Windows lê direto do arquivo, sem uma segunda cópia na memória.
const NA_MEMORIA: usize = 64 << 20;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo {
    Pdf,
    Xps,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Falha {
    /// Precisa de senha, ou a senha está errada.
    Senha,
    /// Este Windows está sem o componente de XPS.
    SemXps,
    Ruim(String),
}

/// Pontos RGB, de cima para baixo.
pub struct Quadro {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Quadro {
    /// Gira em quartos de volta, no sentido do relógio.
    pub fn girado(self, q: i32) -> Quadro {
        let q = q.rem_euclid(4);
        if q == 0 {
            return self;
        }
        let (w, h) = (self.w as usize, self.h as usize);
        let (nw, nh) = if q % 2 == 1 { (h, w) } else { (w, h) };
        let mut px = Vec::with_capacity(self.px.len());
        for y in 0..nh {
            for x in 0..nw {
                let (sx, sy) = match q {
                    1 => (y, h - 1 - x),
                    2 => (w - 1 - x, h - 1 - y),
                    _ => (w - 1 - y, x),
                };
                let i = (sy * w + sx) * 3;
                px.extend_from_slice(self.px.get(i..i + 3).unwrap_or(&[255; 3]));
            }
        }
        Quadro { w: nw as u32, h: nh as u32, px }
    }
}

// ------------------------------------------------------------ rasterizador de XPS (xpsrassvc.h)

const FABRICA_RASTER: GUID = GUID::from_u128(0x503E79BF_1D09_4764_9D72_1EB0C65967C6);

#[windows_core::interface("E094808A-24C6-482b-A3A7-C21AC9B55F17")]
unsafe trait IXpsRasterizationFactory: IUnknown {
    fn cria(&self, pagina: *mut c_void, dpi: f32, modo: i32, modo_texto: i32, saida: *mut *mut c_void) -> HRESULT;
}
#[windows_core::interface("7567CFC8-C156-47a8-9DAC-11A2AE5BDD6B")]
unsafe trait IXpsRasterizer: IUnknown {
    fn desenha(&self, x: i32, y: i32, w: i32, h: i32, aviso: *mut c_void, saida: *mut *mut c_void) -> HRESULT;
    fn traco_minimo(&self, w: i32) -> HRESULT;
}

// ------------------------------------------------------------ documento aberto

enum Por {
    Pdf(PdfDocument),
    Xps { fab: IXpsRasterizationFactory, pags: Vec<IXpsOMPageReference> },
}
pub struct Motor {
    por: Por,
    pub total: usize,
}

fn erro(e: windows::core::Error) -> Falha {
    // ERROR_WRONG_PASSWORD
    if e.code() == HRESULT(0x8007_052Bu32 as i32) {
        return Falha::Senha;
    }
    let m = e.message();
    let m = m.trim();
    Falha::Ruim(if m.is_empty() { format!("O Windows recusou o arquivo (código {:#010x}).", e.code().0) } else { format!("O Windows recusou o arquivo: {m}") })
}

/// Liga o COM/WinRT nesta thread (até ela acabar).
pub fn liga_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

impl Motor {
    pub fn abre(b: &[u8], caminho: &std::path::Path, tipo: Tipo, senha: &str) -> Result<Motor, Falha> {
        match tipo {
            Tipo::Pdf => Self::pdf(b, caminho, senha).map_err(erro).or_else(|e| Self::pdf_cifrado(b, senha, e)).and_then(|m| if m.total == 0 { Err(Falha::Ruim("O documento não tem páginas.".into())) } else { Ok(m) }),
            Tipo::Xps => Self::xps(b),
        }
    }
    /// O Windows não abre todo tipo de cifra (AES-256 ele recusa até sem dizer que falta a senha).
    /// Com a senha certa, o nosso leitor tira a cifra na memória e o Windows só desenha.
    fn pdf_cifrado(b: &[u8], senha: &str, e: Falha) -> Result<Motor, Falha> {
        match Doc::abre(Arc::new(b.to_vec()), senha) {
            Err(Erro::Senha) => Err(Falha::Senha),
            Ok(d) => match d.sem_cifra() {
                Some(c) => Self::pdf(&c, std::path::Path::new(""), "").map_err(erro),
                None => Err(e),
            },
            Err(_) => Err(e),
        }
    }
    fn pdf(b: &[u8], caminho: &std::path::Path, senha: &str) -> windows::core::Result<Motor> {
        let s: IRandomAccessStream = if b.len() <= NA_MEMORIA || caminho.as_os_str().is_empty() {
            let m = InMemoryRandomAccessStream::new()?;
            let w = DataWriter::CreateDataWriter(&m.GetOutputStreamAt(0)?)?;
            for p in b.chunks(8 << 20) {
                w.WriteBytes(p)?;
                w.StoreAsync()?.get()?;
            }
            w.FlushAsync()?.get()?;
            w.DetachStream()?;
            m.cast()?
        } else {
            unsafe { CreateRandomAccessStreamOnFile(&HSTRING::from(caminho), 0)? }
        };
        let d = if senha.is_empty() { PdfDocument::LoadFromStreamAsync(&s)?.get()? } else { PdfDocument::LoadFromStreamWithPasswordAsync(&s, &HSTRING::from(senha))?.get()? };
        let total = d.PageCount()? as usize;
        Ok(Motor { por: Por::Pdf(d), total })
    }
    fn xps(b: &[u8]) -> Result<Motor, Falha> {
        unsafe {
            let sem = |_| Falha::SemXps;
            let om: IXpsOMObjectFactory = CoCreateInstance(&XpsOMObjectFactory, None, CLSCTX_INPROC_SERVER).map_err(sem)?;
            let fab: IXpsRasterizationFactory = CoCreateInstance(&FABRICA_RASTER, None, CLSCTX_INPROC_SERVER).map_err(sem)?;
            let s = SHCreateMemStream(Some(b)).ok_or_else(|| Falha::Ruim("Sem memória para abrir o documento.".into()))?;
            let mut pags = vec![];
            let docs = om.CreatePackageFromStream(&s, false).and_then(|p| p.GetDocumentSequence()).and_then(|s| s.GetDocuments()).map_err(erro)?;
            for i in 0..docs.GetCount().map_err(erro)?.min(1000) {
                let refs = docs.GetAt(i).and_then(|d| d.GetPageReferences()).map_err(erro)?;
                for k in 0..refs.GetCount().map_err(erro)? {
                    if pags.len() < 50_000 {
                        pags.push(refs.GetAt(k).map_err(erro)?);
                    }
                }
            }
            if pags.is_empty() {
                return Err(Falha::Ruim("O documento não tem páginas.".into()));
            }
            Ok(Motor { total: pags.len(), por: Por::Xps { fab, pags } })
        }
    }

    /// Tamanho de uma página em pontos de tela a 100% (96 por polegada).
    pub fn tamanho(&self, i: usize) -> Result<(f32, f32), Falha> {
        let t = match &self.por {
            Por::Pdf(d) => d.GetPage(i as u32).and_then(|p| p.Size()).map(|s| (s.Width, s.Height)),
            Por::Xps { pags, .. } => unsafe {
                let Some(r) = pags.get(i) else { return Err(Falha::Ruim("página inexistente".into())) };
                // O tamanho anunciado evita abrir a página inteira.
                match r.GetAdvisoryPageDimensions() {
                    Ok(s) if s.width >= 1. && s.height >= 1. => Ok((s.width, s.height)),
                    _ => r.GetPage().and_then(|p| p.GetPageDimensions()).map(|s| {
                        let _ = r.DiscardPage();
                        (s.width, s.height)
                    }),
                }
            },
        };
        let (w, h) = t.map_err(erro)?;
        Ok(if w.is_finite() && h.is_finite() && w >= 1. && h >= 1. { (w.min(200_000.), h.min(200_000.)) } else { (816., 1056.) })
    }

    /// Desenha a página (ou só o `corte`, em fração) com `w` × `h` pontos, sem girar.
    pub fn desenha(&self, i: usize, w: u32, h: u32, corte: Option<Ret>) -> Result<Quadro, Falha> {
        let (w, h) = (w.clamp(1, 16_000), h.clamp(1, 16_000));
        if w as u64 * h as u64 > MAX_IMPRESSO {
            return Err(Falha::Ruim("Desenho grande demais.".into()));
        }
        let ruim = |s: &str| Falha::Ruim(s.to_string());
        match &self.por {
            Por::Pdf(d) => {
                let faz = || -> windows::core::Result<Vec<u8>> {
                    let p = d.GetPage(i as u32)?;
                    let o = PdfPageRenderOptions::new()?;
                    o.SetBitmapEncoderId(BitmapEncoder::BmpEncoderId()?)?;
                    o.SetIsIgnoringHighContrast(true)?;
                    if let Some(c) = corte {
                        let t = p.Size()?;
                        o.SetSourceRect(Rect { X: c[0] * t.Width, Y: c[1] * t.Height, Width: (c[2] - c[0]) * t.Width, Height: (c[3] - c[1]) * t.Height })?;
                    }
                    o.SetDestinationWidth(w)?;
                    o.SetDestinationHeight(h)?;
                    let s = InMemoryRandomAccessStream::new()?;
                    p.RenderWithOptionsToStreamAsync(&s, &o)?.get()?;
                    let _ = p.Close();
                    let n = s.Size()? as u32;
                    let r = DataReader::CreateDataReader(&s.GetInputStreamAt(0)?)?;
                    r.LoadAsync(n)?.get()?;
                    let mut b = vec![0u8; n as usize];
                    r.ReadBytes(&mut b)?;
                    Ok(b)
                };
                bmp(&faz().map_err(erro)?).ok_or_else(|| ruim("O desenho da página veio estragado."))
            }
            Por::Xps { fab, pags } => unsafe {
                let r = pags.get(i).ok_or_else(|| ruim("página inexistente"))?;
                let p = r.GetPage().map_err(erro)?;
                let t = p.GetPageDimensions().map_err(erro)?;
                let c = corte.unwrap_or([0., 0., 1., 1.]);
                let dpi = 96. * w as f32 / ((c[2] - c[0]) * t.width).max(0.01);
                let mut ras = std::ptr::null_mut();
                fab.cria(p.as_raw(), dpi, 0, 0, &mut ras).ok().map_err(erro)?;
                if ras.is_null() {
                    return Err(ruim("O Windows não desenhou a página."));
                }
                let ras = IXpsRasterizer::from_raw(ras);
                let _ = ras.traco_minimo(1);
                let (x, y) = (c[0] * t.width * dpi / 96., c[1] * t.height * dpi / 96.);
                let mut bm = std::ptr::null_mut();
                ras.desenha(x.round() as i32, y.round() as i32, w as i32, h as i32, std::ptr::null_mut(), &mut bm).ok().map_err(erro)?;
                if bm.is_null() {
                    return Err(ruim("O Windows não desenhou a página."));
                }
                let bm = IWICBitmap::from_raw(bm);
                let (mut bw, mut bh) = (0, 0);
                bm.GetSize(&mut bw, &mut bh).map_err(erro)?;
                if bw == 0 || bh == 0 || bw as u64 * bh as u64 > MAX_IMPRESSO {
                    return Err(ruim("O desenho da página veio estragado."));
                }
                let mut b = vec![0u8; bw as usize * bh as usize * 4];
                bm.CopyPixels(std::ptr::null(), bw * 4, &mut b).map_err(erro)?;
                drop((bm, ras, p));
                let _ = r.DiscardPage();
                Ok(Quadro { w: bw, h: bh, px: sobre_branco(&b) })
            },
        }
    }
}

/// BGRA (já multiplicado) sobre o papel branco, em RGB.
fn sobre_branco(b: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(b.len() / 4 * 3);
    for p in b.chunks_exact(4) {
        let falta = 255 - p[3];
        v.extend([p[2].saturating_add(falta), p[1].saturating_add(falta), p[0].saturating_add(falta)]);
    }
    v
}

fn bmp(b: &[u8]) -> Option<Quadro> {
    let u = |p: usize| Some(u32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?));
    if !b.starts_with(b"BM") {
        return None;
    }
    let (ini, w, h) = (u(10)? as usize, u(18)? as i32, u(22)? as i32);
    let bits = u16::from_le_bytes(b.get(28..30)?.try_into().ok()?);
    let n = match bits {
        24 => 3,
        32 => 4,
        _ => return None,
    };
    let (w, alt) = (usize::try_from(w).ok()?, h.unsigned_abs() as usize);
    if w == 0 || alt == 0 || w as u64 * alt as u64 > MAX_IMPRESSO {
        return None;
    }
    let passo = (w * n).div_ceil(4) * 4;
    let mut px = Vec::with_capacity(w * alt * 3);
    for y in 0..alt {
        let l = if h > 0 { alt - 1 - y } else { y };
        let i = ini.checked_add(l * passo)?;
        for p in b.get(i..i + w * n)?.chunks_exact(n) {
            px.extend([p[2], p[1], p[0]]);
        }
    }
    Some(Quadro { w: w as u32, h: alt as u32, px })
}

// ------------------------------------------------------------ a thread

#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub pag: usize,
    /// Tamanho do desenho em pontos físicos, antes de girar.
    pub w: u32,
    pub h: u32,
    pub giro: i32,
    /// Só um pedaço da página (antes de girar).
    pub corte: Option<Ret>,
    pub mini: bool,
}

pub struct Trabalho {
    /// HDC da impressora, já configurado pelo diálogo do Windows.
    pub hdc: isize,
    pub pags: Vec<usize>,
    pub ajusta: bool,
    pub titulo: String,
    pub cancela: Arc<AtomicBool>,
}

enum Ordem {
    Abre { ger: u64, b: Arc<Vec<u8>>, caminho: PathBuf, tipo: Tipo, senha: String },
    Fecha,
    Imprime(Trabalho),
}

pub enum Aviso {
    /// Os primeiros tamanhos de página e quantas são.
    Aberto { ger: u64, r: Result<(Vec<(f32, f32)>, usize), Falha> },
    Tamanhos { ger: u64, de: usize, v: Vec<(f32, f32)> },
    Pronto { ger: u64, ped: Pedido, r: Result<Quadro, Falha> },
    Imprimindo { feitas: usize, total: usize },
    Impresso(Result<usize, String>),
}

#[derive(Default)]
struct Fila {
    ordens: VecDeque<Ordem>,
    quer: Vec<Pedido>,
    /// Desenhos entregues ou em andamento que a interface ainda não recebeu.
    fazendo: Vec<Pedido>,
}

#[derive(Clone)]
pub struct Oficina(Arc<(Mutex<Fila>, Condvar)>);

impl Oficina {
    pub fn nova(avisa: impl Fn(Aviso) + Send + 'static) -> Oficina {
        let o = Oficina(Default::default());
        let eu = o.clone();
        let _ = std::thread::Builder::new().name("desenho".into()).spawn(move || eu.trabalha(avisa));
        o
    }
    fn fila(&self) -> MutexGuard<'_, Fila> {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn poe(&self, o: Ordem) {
        let mut f = self.fila();
        if matches!(o, Ordem::Abre { .. } | Ordem::Fecha) {
            f.quer.clear();
            f.fazendo.clear();
        }
        f.ordens.push_back(o);
        self.0.1.notify_one();
    }
    pub fn abre(&self, ger: u64, b: Arc<Vec<u8>>, caminho: PathBuf, tipo: Tipo, senha: String) {
        self.poe(Ordem::Abre { ger, b, caminho, tipo, senha });
    }
    pub fn fecha(&self) {
        self.poe(Ordem::Fecha);
    }
    pub fn imprime(&self, t: Trabalho) {
        self.poe(Ordem::Imprime(t));
    }
    /// Troca a lista do que falta desenhar, do mais urgente para o menos.
    pub fn quer(&self, v: Vec<Pedido>) {
        let mut f = self.fila();
        f.quer = v.into_iter().filter(|p| !f.fazendo.contains(p)).collect();
        self.0.1.notify_one();
    }
    pub fn recebi(&self, p: &Pedido) {
        self.fila().fazendo.retain(|q| q != p);
    }

    fn trabalha(self, avisa: impl Fn(Aviso)) {
        liga_com();
        let mut doc: Option<(u64, Motor)> = None;
        // Próxima página cujo tamanho falta medir.
        let mut mede = 0;
        loop {
            enum Vez {
                Ordem(Ordem),
                Desenho(Pedido),
                Mede,
            }
            let vez = {
                let mut f = self.fila();
                loop {
                    if let Some(o) = f.ordens.pop_front() {
                        break Vez::Ordem(o);
                    }
                    if !f.quer.is_empty() {
                        let p = f.quer.remove(0);
                        f.fazendo.push(p.clone());
                        break Vez::Desenho(p);
                    }
                    if doc.as_ref().is_some_and(|(_, m)| mede < m.total) {
                        break Vez::Mede;
                    }
                    f = self.0.1.wait(f).unwrap_or_else(|e| e.into_inner());
                }
            };
            match vez {
                Vez::Ordem(Ordem::Fecha) => doc = None,
                Vez::Ordem(Ordem::Abre { ger, b, caminho, tipo, senha }) => {
                    doc = None;
                    let r = Motor::abre(&b, &caminho, tipo, &senha).map(|m| {
                        let n = m.total.min(60);
                        let v: Vec<_> = (0..n).map(|i| m.tamanho(i).unwrap_or((816., 1056.))).collect();
                        let total = m.total;
                        mede = n;
                        doc = Some((ger, m));
                        (v, total)
                    });
                    avisa(Aviso::Aberto { ger, r });
                }
                Vez::Ordem(Ordem::Imprime(t)) => {
                    let r = match &doc {
                        Some((ger, m)) => crate::impressao::imprime(m, &t, &|feitas, total| {
                            avisa(Aviso::Imprimindo { feitas, total });
                            // Entre uma folha e outra, a tela continua sendo atendida.
                            for _ in 0..4 {
                                let p = {
                                    let mut f = self.fila();
                                    if f.quer.is_empty() {
                                        break;
                                    }
                                    let p = f.quer.remove(0);
                                    f.fazendo.push(p.clone());
                                    p
                                };
                                let r = m.desenha(p.pag, p.w, p.h, p.corte).map(|q| q.girado(p.giro));
                                avisa(Aviso::Pronto { ger: *ger, ped: p, r });
                            }
                        }),
                        None => {
                            crate::impressao::solta(t.hdc);
                            Err("O documento foi fechado.".into())
                        }
                    };
                    avisa(Aviso::Impresso(r));
                }
                Vez::Desenho(p) => {
                    let Some((ger, m)) = &doc else { continue };
                    let r = m.desenha(p.pag, p.w, p.h, p.corte).map(|q| q.girado(p.giro));
                    avisa(Aviso::Pronto { ger: *ger, ped: p, r });
                }
                Vez::Mede => {
                    let Some((ger, m)) = &doc else { continue };
                    let ate = (mede + 200).min(m.total);
                    let v = (mede..ate).map(|i| m.tamanho(i).unwrap_or((816., 1056.))).collect();
                    avisa(Aviso::Tamanhos { ger: *ger, de: mede, v });
                    mede = ate;
                }
            }
        }
    }
}

pub fn cancelado(t: &Trabalho) -> bool {
    t.cancela.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn gira_e_le_bmp() {
        // 2 × 1: vermelho, verde
        let q = || Quadro { w: 2, h: 1, px: vec![255, 0, 0, 0, 255, 0] };
        let r = q().girado(1);
        assert_eq!((r.w, r.h, r.px), (1, 2, vec![255, 0, 0, 0, 255, 0]));
        let r = q().girado(3);
        assert_eq!((r.w, r.h, r.px), (1, 2, vec![0, 255, 0, 255, 0, 0]));
        assert_eq!(q().girado(2).px, [0, 255, 0, 255, 0, 0]);
        assert!(bmp(b"BM").is_none() && bmp(&[0; 100]).is_none());
        assert_eq!(sobre_branco(&[0, 0, 0, 0, 1, 2, 3, 255]), [255, 255, 255, 3, 2, 1]);
    }

    #[test]
    fn pdf_pelo_windows() {
        liga_com();
        let mut d = pacote::pdf::Pdf::novo(vec![]).unwrap();
        let mut p = pacote::pdf::Pagina::nova((300., 400.));
        p.retangulo(0., 0., 150., 200., [255, 0, 0]);
        d.pagina(p).unwrap();
        d.pagina(pacote::pdf::Pagina::nova((400., 300.))).unwrap();
        let b = d.fim("x").unwrap();
        let m = Motor::abre(&b, Path::new(""), Tipo::Pdf, "").unwrap();
        assert_eq!(m.total, 2);
        let (w, h) = m.tamanho(0).unwrap();
        assert!((w - 400.).abs() < 1. && (h - 533.3).abs() < 1., "{w} {h}");
        let q = m.desenha(0, 300, 400, None).unwrap();
        assert_eq!((q.w, q.h), (300, 400));
        let em = |q: &Quadro, x: usize, y: usize| q.px[(y * q.w as usize + x) * 3..][..3].to_vec();
        assert_eq!((em(&q, 50, 50), em(&q, 250, 350)), (vec![255, 0, 0], vec![255; 3]));
        // Só o quarto de baixo à direita da metade vermelha
        let q = m.desenha(0, 200, 200, Some([0.25, 0.25, 0.75, 0.75])).unwrap();
        assert_eq!((em(&q, 20, 20), em(&q, 180, 180)), (vec![255, 0, 0], vec![255; 3]));
        assert!(matches!(Motor::abre(b"lixo", Path::new(""), Tipo::Pdf, ""), Err(Falha::Ruim(_))));
    }

    #[test]
    fn xps_pelo_windows() {
        liga_com();
        let Ok(f) = std::fs::read(r"C:\Windows\Fonts\arial.ttf") else { return };
        let b = crate::xps::tests::exemplo(Some(&f));
        if let Some(d) = std::env::var_os("LEITOR_TESTE_PASTA") {
            std::fs::write(Path::new(&d).join("exemplo.xps"), &b).unwrap();
        }
        match Motor::abre(&b, Path::new(""), Tipo::Xps, "") {
            Ok(m) => {
                assert_eq!(m.total, 2);
                assert_eq!(m.tamanho(1).unwrap(), (816., 1056.));
                let q = m.desenha(0, 816, 1056, None).unwrap();
                assert_eq!((q.w, q.h), (816, 1056));
                let em = |x: usize, y: usize| q.px[(y * q.w as usize + x) * 3..][..3].to_vec();
                assert_eq!((em(200, 320), em(600, 900)), (vec![0x33, 0x66, 0xCC], vec![255; 3]));
                println!("XPS desenhado pelo Windows");
            }
            Err(Falha::SemXps) => println!("ESTE WINDOWS NÃO TEM O COMPONENTE DE XPS"),
            Err(e) => panic!("{e:?}"),
        }
        assert!(Motor::abre(b"PK lixo", Path::new(""), Tipo::Xps, "").is_err());
    }
}
