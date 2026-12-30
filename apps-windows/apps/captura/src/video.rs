//! MP4 (H.264 + AAC) com o Media Foundation do próprio Windows: gravação com o
//! IMFSinkWriter (codificador de hardware quando houver) e leitura de um quadro
//! com o IMFSourceReader (miniatura da gravação e conferência nos testes).
//! Baseado no gravador do app Câmera.

use std::path::{Path, PathBuf};

use image::RgbaImage;
use windows::Win32::Media::MediaFoundation::*;
use windows::core::{HSTRING, Result};

fn pack(hi: u32, lo: u32) -> u64 {
    ((hi as u64) << 32) | lo as u64
}

/// Liga o COM (MTA) e o Media Foundation na thread atual enquanto viver.
pub struct MfGuard {
    com: bool,
}

impl MfGuard {
    pub fn new() -> Result<MfGuard> {
        unsafe {
            use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
                if com {
                    windows::Win32::System::Com::CoUninitialize();
                }
                return Err(e);
            }
            Ok(MfGuard { com })
        }
    }
}

impl Drop for MfGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            if self.com {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

pub struct Mp4Writer {
    writer: IMFSinkWriter,
    video: u32,
    audio: Option<u32>,
    width: u32,
    height: u32,
}

impl Mp4Writer {
    /// `width`/`height` precisam ser pares (exigência do H.264).
    pub fn new(path: &Path, width: u32, height: u32, fps: u32, audio: Option<(u32, u32)>) -> Result<Self> {
        unsafe {
            let mut attrs: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attrs, 2)?;
            let attrs = attrs.unwrap();
            attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            attrs.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
            let writer = MFCreateSinkWriterFromURL(&HSTRING::from(path.as_os_str()), None, &attrs)?;

            // Tela tem muito texto fino: taxa um pouco mais alta que a da câmera.
            let bitrate = ((width as f64 * height as f64 * fps as f64 * 0.2) as u32).clamp(2_000_000, 24_000_000);
            let out = MFCreateMediaType()?;
            out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
            out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
            out.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            out.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
            out.SetUINT64(&MF_MT_FRAME_SIZE, pack(width, height))?;
            out.SetUINT64(&MF_MT_FRAME_RATE, pack(fps, 1))?;
            out.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
            let video = match writer.AddStream(&out) {
                Ok(v) => v,
                Err(_) => {
                    // Alguns codificadores não aceitam o perfil High: tenta o Main.
                    out.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32)?;
                    writer.AddStream(&out)?
                }
            };

            let input = MFCreateMediaType()?;
            input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            input.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            input.SetUINT64(&MF_MT_FRAME_SIZE, pack(width, height))?;
            input.SetUINT64(&MF_MT_FRAME_RATE, pack(fps, 1))?;
            input.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
            // Linhas de cima para baixo (passo positivo).
            input.SetUINT32(&MF_MT_DEFAULT_STRIDE, width * 4)?;
            writer.SetInputMediaType(video, &input, None)?;

            let audio = match audio {
                Some((channels, rate)) => {
                    let out = MFCreateMediaType()?;
                    out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                    out.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)?;
                    out.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                    out.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, rate)?;
                    out.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, channels)?;
                    out.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 24000)?;
                    let index = writer.AddStream(&out)?;

                    let input = MFCreateMediaType()?;
                    input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                    input.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
                    input.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                    input.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, rate)?;
                    input.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, channels)?;
                    input.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, channels * 2)?;
                    input.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, rate * channels * 2)?;
                    writer.SetInputMediaType(index, &input, None)?;
                    Some(index)
                }
                None => None,
            };

            writer.BeginWriting()?;
            Ok(Mp4Writer { writer, video, audio, width, height })
        }
    }

    /// Quadro BGRX de cima para baixo, `stride` bytes por linha. Tempos em 100 ns.
    pub fn write_video(&self, bgrx: &[u8], stride: usize, time: i64, duration: i64) -> Result<()> {
        unsafe {
            let row = self.width as usize * 4;
            let len = row * self.height as usize;
            let buffer = MFCreateMemoryBuffer(len as u32)?;
            let mut dst = std::ptr::null_mut();
            buffer.Lock(&mut dst, None, None)?;
            for y in 0..self.height as usize {
                let src = &bgrx[y * stride..y * stride + row];
                std::ptr::copy_nonoverlapping(src.as_ptr(), dst.add(y * row), row);
            }
            buffer.Unlock()?;
            buffer.SetCurrentLength(len as u32)?;
            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(time)?;
            sample.SetSampleDuration(duration)?;
            self.writer.WriteSample(self.video, &sample)
        }
    }

    /// PCM 16 bits intercalado.
    pub fn write_audio(&self, pcm: &[i16], time: i64, duration: i64) -> Result<()> {
        let Some(stream) = self.audio else { return Ok(()) };
        if pcm.is_empty() {
            return Ok(());
        }
        unsafe {
            let len = (pcm.len() * 2) as u32;
            let buffer = MFCreateMemoryBuffer(len)?;
            let mut dst = std::ptr::null_mut();
            buffer.Lock(&mut dst, None, None)?;
            std::ptr::copy_nonoverlapping(pcm.as_ptr() as *const u8, dst, len as usize);
            buffer.Unlock()?;
            buffer.SetCurrentLength(len)?;
            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(time)?;
            sample.SetSampleDuration(duration)?;
            self.writer.WriteSample(stream, &sample)
        }
    }

    pub fn finish(self) -> Result<()> {
        unsafe { self.writer.Finalize() }
    }
}

/// Dados de um vídeo: duração (100 ns), tamanho e um quadro.
pub struct VideoInfo {
    pub duration: i64,
    pub width: u32,
    pub height: u32,
    pub frame: Option<RgbaImage>,
}

pub const PRIMEIRO_VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const FONTE: u32 = MF_SOURCE_READER_MEDIASOURCE.0 as u32;

/// Leva o leitor para o quadro-chave em `at` (100 ns) ou antes dele.
pub fn buscar(reader: &IMFSourceReader, at: i64) -> Result<()> {
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::System::Variant::VT_I8;
    unsafe {
        let mut pos = PROPVARIANT::default();
        (*pos.Anonymous.Anonymous).vt = VT_I8;
        (*pos.Anonymous.Anonymous).Anonymous.hVal = at;
        reader.SetCurrentPosition(&windows::core::GUID::zeroed(), &pos)
    }
}

pub fn duracao(reader: &IMFSourceReader) -> Result<i64> {
    unsafe {
        let pv = reader.GetPresentationAttribute(FONTE, &MF_PD_DURATION)?;
        Ok(pv.Anonymous.Anonymous.Anonymous.uhVal as i64)
    }
}

/// Lê os quadros de um vídeo já decodificados (BGRX, de cima para baixo). Precisa de COM + MF
/// iniciados na thread (use `MfGuard`).
pub struct Quadros {
    reader: IMFSourceReader,
    pub duration: i64,
    pub width: u32,
    pub height: u32,
    /// Quadros por segundo declarados no arquivo.
    pub fps: f64,
}

impl Quadros {
    pub fn abrir(path: &Path) -> Result<Quadros> {
        unsafe {
            let mut attrs: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attrs, 1)?;
            let attrs = attrs.unwrap();
            attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
            let reader = MFCreateSourceReaderFromURL(&HSTRING::from(path.as_os_str()), &attrs)?;
            let duration = duracao(&reader)?;
            // Só o vídeo: sem isto o leitor guarda na memória o áudio que ninguém pede.
            reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
            reader.SetStreamSelection(PRIMEIRO_VIDEO, true)?;

            let want = MFCreateMediaType()?;
            want.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            want.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            reader.SetCurrentMediaType(PRIMEIRO_VIDEO, None, &want)?;
            let cur = reader.GetCurrentMediaType(PRIMEIRO_VIDEO)?;
            let size = cur.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let f = cur.GetUINT64(&MF_MT_FRAME_RATE).unwrap_or(pack(30, 1));
            let fps = (f >> 32) as f64 / (f as u32).max(1) as f64;
            let fps = if (1.0..=240.0).contains(&fps) { fps } else { 30.0 };
            Ok(Quadros { reader, duration, width: (size >> 32) as u32, height: size as u32, fps })
        }
    }

    pub fn ir_para(&self, at: i64) -> Result<()> {
        buscar(&self.reader, at)
    }

    /// Próximo quadro (tempo em 100 ns, amostra). `None` = acabou.
    pub fn proximo(&self) -> Result<Option<(i64, IMFSample)>> {
        unsafe {
            loop {
                let mut flags = 0u32;
                let mut ts = 0i64;
                let mut sample: Option<IMFSample> = None;
                self.reader.ReadSample(PRIMEIRO_VIDEO, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample))?;
                if let Some(s) = sample {
                    return Ok(Some((ts, s)));
                }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    return Ok(None);
                }
            }
        }
    }

    /// Pixels BGRX sem espaço entre as linhas.
    pub fn pixels(&self, sample: &IMFSample) -> Result<Vec<u8>> {
        unsafe {
            let (width, height) = (self.width, self.height);
            // O decodificador costuma alinhar as linhas (ex.: 342 px → passo de 352 px):
            // use o passo real do buffer 2D; sem ele, deduz pelo tamanho do buffer.
            let buffer = if sample.GetBufferCount()? == 1 { sample.GetBufferByIndex(0)? } else { sample.ConvertToContiguousBuffer()? };
            let mut out = vec![0u8; width as usize * height as usize * 4];
            let row = width as usize * 4;
            if let Ok(b2) = windows::core::Interface::cast::<IMF2DBuffer>(&buffer) {
                let mut scan0 = std::ptr::null_mut();
                let mut pitch = 0i32;
                b2.Lock2D(&mut scan0, &mut pitch)?;
                for y in 0..height as usize {
                    let src = scan0.offset(y as isize * pitch as isize);
                    std::ptr::copy_nonoverlapping(src, out.as_mut_ptr().add(y * row), row);
                }
                b2.Unlock2D()?;
            } else {
                let mut p = std::ptr::null_mut();
                let mut len = 0u32;
                buffer.Lock(&mut p, None, Some(&mut len))?;
                let stride = flat_stride(len as usize, width as usize, height as usize);
                for y in 0..height as usize {
                    if y * stride + row > len as usize {
                        break;
                    }
                    std::ptr::copy_nonoverlapping(p.add(y * stride), out.as_mut_ptr().add(y * row), row);
                }
                buffer.Unlock()?;
            }
            Ok(out)
        }
    }

    pub fn imagem(&self, sample: &IMFSample) -> Result<Option<RgbaImage>> {
        let mut px = self.pixels(sample)?;
        for p in px.chunks_exact_mut(4) {
            p.swap(0, 2);
            p[3] = 255;
        }
        Ok(RgbaImage::from_raw(self.width, self.height, px))
    }
}

/// Lê duração, tamanho e o quadro mais próximo de `at` (100 ns).
pub fn probe(path: &Path, at: i64) -> Result<VideoInfo> {
    let q = Quadros::abrir(path)?;
    if at > 0 {
        let _ = q.ir_para(at);
    }
    let mut frame = None;
    // Perto do fim não há quadro depois de `at`: fica com o último que veio.
    let mut ultimo = None;
    while let Some((ts, s)) = q.proximo()? {
        // Depois de buscar, o leitor entrega a partir do quadro-chave anterior.
        if ts + 400_000 < at {
            ultimo = Some(s);
            continue;
        }
        frame = q.imagem(&s)?;
        break;
    }
    if frame.is_none()
        && let Some(s) = ultimo
    {
        frame = q.imagem(&s)?;
    }
    Ok(VideoInfo { duration: q.duration, width: q.width, height: q.height, frame })
}

/// Formato do áudio do arquivo (canais, amostras por segundo), se houver (testes).
#[cfg(test)]
pub fn audio_format(path: &Path) -> Option<(u32, u32)> {
    unsafe {
        let reader = MFCreateSourceReaderFromURL(&HSTRING::from(path.as_os_str()), None).ok()?;
        let t = reader.GetNativeMediaType(MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32, 0).ok()?;
        Some((t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).ok()?, t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).ok()?))
    }
}

/// Passo (bytes por linha) de um quadro RGB32 contíguo de `len` bytes. O
/// decodificador entrega o quadro com largura e altura alinhadas (ex.: 342×252
/// vira 352×256) e o atributo de passo nem sempre reflete isso.
fn flat_stride(len: usize, width: usize, height: usize) -> usize {
    let row = width * 4;
    if len == row * height {
        return row;
    }
    for align in [16usize, 32, 64, 128, 256] {
        let stride = width.div_ceil(align) * align * 4;
        if len.is_multiple_of(stride) && len / stride >= height && len / stride < height + align {
            return stride;
        }
    }
    (len / height.max(1)).max(row)
}

/// Pasta "Vídeos" do usuário (respeita redirecionamento para o OneDrive).
fn videos_folder() -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Videos, KNOWN_FOLDER_FLAG, SHGetKnownFolderPath};
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Videos, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

/// `%USERPROFILE%\Videos\Gravações de Tela`. Em teste, dentro da pasta de dados de teste.
pub fn recordings_dir() -> PathBuf {
    if crate::sistema::em_teste() {
        return fluent::data_dir("captura").join("Gravações de Tela");
    }
    videos_folder()
        .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Videos")))
        .unwrap_or_else(std::env::temp_dir)
        .join("Gravações de Tela")
}

pub fn default_video_name() -> String {
    format!("Gravação de tela {}.mp4", chrono::Local::now().format("%Y-%m-%d %H%M%S"))
}

/// "m:ss" (ou "h:mm:ss").
pub fn format_duration(hns: i64) -> String {
    let s = (hns.max(0) / 10_000_000) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padded_decoder_stride() {
        assert_eq!(flat_stride(352 * 256 * 4, 342, 252), 352 * 4);
        assert_eq!(flat_stride(320 * 240 * 4, 320, 240), 320 * 4);
        assert_eq!(flat_stride(352 * 576 * 4, 342, 572), 352 * 4);
    }

    #[test]
    fn durations() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(65 * 10_000_000 + 9_999_999), "1:05");
        assert_eq!(format_duration(3_725 * 10_000_000), "1:02:05");
    }

    /// Grava 1 s de quadros sintéticos e confere com o leitor.
    #[test]
    fn writes_and_reads_back_an_mp4() {
        let _mf = MfGuard::new().unwrap();
        let path = std::env::temp_dir().join(format!("captura-teste-{}.mp4", std::process::id()));
        let (w, h) = (342u32, 252u32); // largura que não é múltipla de 16
        let w_ = Mp4Writer::new(&path, w, h, 30, Some((2, 48000))).expect("sink writer");
        let mut frame = vec![0u8; (w * h * 4) as usize];
        for i in 0..30i64 {
            for (n, px) in frame.chunks_exact_mut(4).enumerate() {
                let x = (n as u32 % w * 255 / w) as u8;
                px.copy_from_slice(&[x, (i * 8) as u8, 200, 255]); // B G R X
            }
            w_.write_video(&frame, (w * 4) as usize, i * 333_333, 333_333).unwrap();
            let pcm = vec![0i16; 1600 * 2];
            w_.write_audio(&pcm, i * 333_333, 333_333).unwrap();
        }
        w_.finish().unwrap();
        let info = probe(&path, 5_000_000).expect("probe");
        let _ = std::fs::remove_file(&path);
        assert_eq!((info.width, info.height), (w, h));
        assert!((9_000_000..=11_000_000).contains(&info.duration), "duração {}", info.duration);
        let f = info.frame.expect("quadro");
        // Gradiente horizontal no azul: confere que as linhas não saíram tortas.
        for y in [10u32, 120, 240] {
            let left = f.get_pixel(20, y).0;
            let right = f.get_pixel(300, y).0;
            assert!(left[0] > 150 && right[0] > 150, "vermelho deveria dominar: {left:?} {right:?}");
            assert!(right[2] as i32 - left[2] as i32 > 150, "gradiente perdido na linha {y}: {left:?} {right:?}");
        }
    }
}
