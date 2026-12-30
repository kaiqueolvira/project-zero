//! Abrir e gravar: descobre o tipo, traduz para o editor e só troca o arquivo depois de conferir
//! que nada do texto sumiu.

use crate::modelo::*;
use crate::{docx, odt, rtf};
use encoding_rs::{UTF_16BE, UTF_16LE, UTF_8, WINDOWS_1252};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const MAX: u64 = 300 << 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Letras {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    /// Os textos antigos do Windows.
    Ansi,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Rtf,
    Docx,
    Odt,
    /// Codificação e se as linhas terminam só com LF.
    Txt(Letras, bool),
}

impl Tipo {
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Rtf => "RTF",
            Tipo::Docx => "DOCX",
            Tipo::Odt => "ODT",
            Tipo::Txt(..) => "Texto simples",
        }
    }
    pub fn ext(self) -> &'static str {
        match self {
            Tipo::Rtf => "rtf",
            Tipo::Docx => "docx",
            Tipo::Odt => "odt",
            Tipo::Txt(..) => "txt",
        }
    }
    /// Pela extensão; `None` se não for uma das nossas.
    pub fn da_ext(p: &Path) -> Option<Tipo> {
        Some(match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "rtf" => Tipo::Rtf,
            "docx" => Tipo::Docx,
            "odt" => Tipo::Odt,
            "txt" | "log" | "ini" | "csv" | "md" | "text" => Tipo::Txt(Letras::Utf8, false),
            _ => return None,
        })
    }
}

/// O que vai para o editor.
pub enum Conteudo {
    Rtf(Vec<u8>),
    Texto(String),
}

pub struct Aberto {
    pub conteudo: Conteudo,
    pub tipo: Tipo,
    pub papel: Papel,
    pub perdas: Perdas,
    /// Letras e números do arquivo, em ordem, para comparar com o que o editor mostrou.
    pub essencia: String,
    pub mexido: Option<SystemTime>,
}

pub fn so_letras(t: &str) -> String {
    t.chars().filter(|c| c.is_alphanumeric()).collect()
}

fn erro(e: std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        NotFound => "O arquivo não foi encontrado.".into(),
        PermissionDenied => "O Windows não deixou mexer neste arquivo (sem permissão ou somente leitura).".into(),
        _ if e.raw_os_error() == Some(32) => "O arquivo está aberto em outro programa.".into(),
        StorageFull => "O disco está cheio.".into(),
        _ => format!("O Windows avisou: {e}"),
    }
}

pub fn mexido(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).ok()?.modified().ok()
}

pub fn abre(p: &Path) -> Result<Aberto, String> {
    let m = std::fs::metadata(p).map_err(erro)?;
    if m.is_dir() {
        return Err("Isto é uma pasta, não um documento.".into());
    }
    if m.len() > MAX {
        return Err("O arquivo passa de 300 MB, grande demais para o WordPad.".into());
    }
    let mut a = de_bytes(std::fs::read(p).map_err(erro)?)?;
    a.mexido = m.modified().ok();
    Ok(a)
}

/// O conteúdo decide o tipo; a extensão pode estar errada.
pub fn de_bytes(b: Vec<u8>) -> Result<Aberto, String> {
    let pronto = |conteudo, tipo, papel, perdas, essencia| Ok(Aberto { conteudo, tipo, papel, perdas, essencia, mexido: None });
    if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err("É um documento antigo do Word (.doc), que o WordPad não abre. Salve como .docx ou .rtf no programa de origem.".into());
    }
    if b.starts_with(b"%PDF") {
        return Err("É um PDF. Abra no Leitor de PDF.".into());
    }
    if b.starts_with(b"PK") {
        let z = pacote::zip::Zip::abrir(b.clone())?;
        let odt = z.tem("content.xml");
        if !odt && !z.tem("[Content_Types].xml") {
            return Err("É um arquivo ZIP, não um documento de texto.".into());
        }
        drop(z);
        let (d, p) = if odt { odt::ler(b)? } else { docx::ler(b)? };
        let e = d.essencia();
        return pronto(Conteudo::Rtf(rtf::grava(&d)), if odt { Tipo::Odt } else { Tipo::Docx }, d.papel, p, e);
    }
    if rtf::parece_rtf(&b) {
        let mut p = rtf::perdas(&b);
        let e = match rtf::ler(&b) {
            Ok((d, ruins)) => {
                if ruins > 0 {
                    p.insert("figuras de um tipo que não abrimos");
                }
                d.essencia()
            }
            Err(e) => return Err(e),
        };
        let papel = rtf::papel(&b);
        return pronto(Conteudo::Rtf(rtf::sem_objetos(&b)), Tipo::Rtf, papel, p, e);
    }
    let (t, letras) = texto(&b)?;
    let lf = t.contains('\n') && !t.contains('\r');
    let e = so_letras(&t);
    pronto(Conteudo::Texto(t.replace("\r\n", "\n").replace('\r', "\n")), Tipo::Txt(letras, lf), Papel::default(), Perdas::new(), e)
}

fn texto(b: &[u8]) -> Result<(String, Letras), String> {
    let com = |c: &'static encoding_rs::Encoding, n: usize, l| {
        let (t, ruim) = c.decode_without_bom_handling(&b[n..]);
        if ruim { Err("O arquivo tem trechos que não são texto; abrir assim estragaria o conteúdo.".to_string()) } else { Ok((t.into_owned(), l)) }
    };
    let r = if b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        com(UTF_8, 3, Letras::Utf8Bom)
    } else if b.starts_with(&[0xFF, 0xFE]) {
        com(UTF_16LE, 2, Letras::Utf16Le)
    } else if b.starts_with(&[0xFE, 0xFF]) {
        com(UTF_16BE, 2, Letras::Utf16Be)
    } else if let Ok(t) = std::str::from_utf8(b) {
        Ok((t.to_string(), Letras::Utf8))
    } else {
        Ok((WINDOWS_1252.decode_without_bom_handling(b).0.into_owned(), Letras::Ansi))
    }?;
    if r.0.contains('\0') {
        return Err("Não parece um documento de texto.".into());
    }
    Ok(r)
}

pub struct Pronto {
    pub bytes: Vec<u8>,
    /// Pode mudar (ANSI vira UTF-8 quando aparece uma letra que não cabe).
    pub tipo: Tipo,
}

/// Monta o arquivo e confere, relendo, que o texto está todo lá.
/// `rtf_`: o documento como o editor entrega; `txt`: o mesmo, sem formatação.
pub fn monta(rtf_: &[u8], txt: &str, tipo: Tipo, papel: &Papel) -> Result<Pronto, String> {
    if let Tipo::Txt(l, lf) = tipo {
        let t = txt.replace("\r\n", "\n").replace('\r', "\n");
        let t = if lf { t } else { t.replace('\n', "\r\n") };
        let utf16 = |bom: [u8; 2], f: fn(u16) -> [u8; 2]| bom.into_iter().chain(t.encode_utf16().flat_map(f)).collect::<Vec<u8>>();
        let (bytes, l) = match l {
            Letras::Utf8 => (t.into_bytes(), l),
            Letras::Utf8Bom => ([&[0xEF, 0xBB, 0xBF], t.as_bytes()].concat(), l),
            Letras::Utf16Le => (utf16([0xFF, 0xFE], u16::to_le_bytes), l),
            Letras::Utf16Be => (utf16([0xFE, 0xFF], u16::to_be_bytes), l),
            Letras::Ansi => match WINDOWS_1252.encode(&t) {
                (b, _, false) => (b.into_owned(), l),
                _ => (t.into_bytes(), Letras::Utf8),
            },
        };
        return Ok(Pronto { bytes, tipo: Tipo::Txt(l, lf) });
    }
    let quer = so_letras(txt);
    let (d, _) = rtf::ler(rtf_)?;
    let n = d.imagens();
    let sumiu = || "Parte do texto se perderia ao gravar neste formato, então nada foi gravado. Tente salvar uma cópia em outro formato.".to_string();
    let d = Doc { papel: *papel, ..d };
    let (bytes, volta) = match tipo {
        Tipo::Docx => {
            let b = docx::grava(&d)?;
            let v = docx::ler(b.clone())?.0;
            (b, v)
        }
        Tipo::Odt => {
            let b = odt::grava(&d)?;
            let v = odt::ler(b.clone())?.0;
            (b, v)
        }
        _ => {
            let b = rtf::com_papel(rtf_, papel);
            let v = rtf::ler(&b)?.0;
            (b, v)
        }
    };
    if volta.essencia() != quer || volta.imagens() != n {
        return Err(sumiu());
    }
    Ok(Pronto { bytes, tipo })
}

/// Grava ao lado e troca de uma vez: se faltar luz no meio, o arquivo antigo continua inteiro.
pub fn grava(p: &Path, b: &[u8]) -> Result<(), String> {
    use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
    use windows::core::{HSTRING, PCWSTR};
    if std::fs::metadata(p).is_ok_and(|m| m.permissions().readonly()) {
        return Err("O arquivo é somente leitura. Use Salvar como.".into());
    }
    let pasta = p.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let nome = p.file_name().ok_or("Falta o nome do arquivo.")?.to_string_lossy();
    let tmp: PathBuf = pasta.join(format!("~{}-{}.tmp", nome, std::process::id()));
    let r = (|| {
        let mut f = std::fs::File::create(&tmp).map_err(erro)?;
        f.write_all(b).map_err(erro)?;
        f.sync_all().map_err(erro)?;
        drop(f);
        // ReplaceFile mantém permissões e atributos do original.
        if p.exists() && unsafe { ReplaceFileW(&HSTRING::from(p), &HSTRING::from(tmp.as_path()), PCWSTR::null(), REPLACE_FILE_FLAGS(0), None, None) }.is_ok() {
            return Ok(());
        }
        std::fs::rename(&tmp, p).map_err(erro)
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textos_voltam_iguais() {
        let casos: [(&[u8], Letras); 5] = [
            ("olá\r\nfim".as_bytes(), Letras::Utf8),
            (b"\xEF\xBB\xBFol\xC3\xA1", Letras::Utf8Bom),
            (b"\xFF\xFEo\0i\0", Letras::Utf16Le),
            (b"\xFE\xFF\0o\0i", Letras::Utf16Be),
            (b"ol\xE1\nfim", Letras::Ansi),
        ];
        for (b, l) in casos {
            let a = de_bytes(b.to_vec()).unwrap();
            let Conteudo::Texto(t) = &a.conteudo else { panic!() };
            assert!(matches!(a.tipo, Tipo::Txt(x, _) if x == l));
            assert_eq!(monta(b"", &t.replace("\n", "\r"), a.tipo, &a.papel).unwrap().bytes, b);
        }
        let p = monta(b"", "日本", Tipo::Txt(Letras::Ansi, false), &Papel::default()).unwrap();
        assert_eq!((p.bytes, p.tipo), ("日本".as_bytes().to_vec(), Tipo::Txt(Letras::Utf8, false)));
    }

    #[test]
    fn recusa_o_que_nao_e_texto() {
        for b in [&b"\xD0\xCF\x11\xE0xxxx"[..], b"%PDF-1.7", b"PK\x03\x04lixo", b"a\0b\0\x01", b"\xFF\xFE\x00\xD8"] {
            assert!(de_bytes(b.to_vec()).is_err(), "{b:?}");
        }
        assert!(de_bytes(vec![]).is_ok(), "vazio é um texto vazio");
    }

    #[test]
    fn cada_formato_confere_antes_de_gravar() {
        let d = exemplo::completo();
        let r = rtf::grava(&d);
        let mut t = String::new();
        d.cada_par(&mut |p| {
            t += &p.texto();
            t.push('\r');
        });
        for tipo in [Tipo::Rtf, Tipo::Docx, Tipo::Odt] {
            let p = monta(&r, &t, tipo, &d.papel).unwrap();
            let a = de_bytes(p.bytes).unwrap();
            assert_eq!((a.tipo, a.papel), (tipo, d.papel));
            assert_eq!(a.essencia, d.essencia());
            // Se o editor tiver algo que o formato não levou, nada é gravado.
            assert!(monta(&r, &(t.clone() + "sumiu"), tipo, &d.papel).is_err());
        }
    }

    #[test]
    fn troca_o_arquivo_de_uma_vez() {
        let d = std::env::temp_dir().join(format!("wordpad-teste-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.rtf");
        grava(&p, b"um").unwrap();
        grava(&p, b"dois").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"dois");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "sem sobras");
        let mut m = std::fs::metadata(&p).unwrap().permissions();
        m.set_readonly(true);
        std::fs::set_permissions(&p, m.clone()).unwrap();
        assert!(grava(&p, b"x").is_err());
        #[allow(clippy::permissions_set_readonly_false)]
        m.set_readonly(false);
        std::fs::set_permissions(&p, m).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Documentos inventados para ver no palco; só grava se a pasta for pedida.
    #[test]
    fn gera_exemplos() {
        let Some(p) = std::env::var_os("WORDPAD_EXEMPLOS").map(PathBuf::from) else { return };
        let mut d = exemplo::completo();
        for i in 1..60 {
            d.blocos.push(Bloco::Par(exemplo::par(&format!("Parágrafo {i}: texto inventado para encher a página, com palavras suficientes para quebrar a linha duas vezes no papel."))));
        }
        std::fs::write(p.join("a.rtf"), rtf::grava(&d)).unwrap();
        std::fs::write(p.join("a.docx"), docx::grava(&d).unwrap()).unwrap();
        std::fs::write(p.join("a.odt"), odt::grava(&d).unwrap()).unwrap();
        let com = String::from_utf8(rtf::grava(&d)).unwrap().replacen("\\pard", "{\\header cabe\\par}\\pard", 1);
        std::fs::write(p.join("perde.rtf"), com).unwrap();
        std::fs::write(p.join("a.txt"), "linha um\r\nlinha dois é só texto\r\n").unwrap();
        std::fs::write(p.join("figura.png"), exemplo::PNG).unwrap();
    }
}
