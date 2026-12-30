//! Salvar as páginas: PDF e TIFF (tudo num arquivo), PNG e JPEG (um arquivo por página).

use crate::arq::{self, Modo, Obra};
use crate::doc::Pagina;
use crate::folha::{Cor, Folha};
use crate::tiff::Tiff;
use image::codecs::jpeg::{JpegEncoder, PixelDensity, PixelDensityUnit};
use pacote::pdf::{self, Pdf};
use serde::{Deserialize, Serialize};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Formato {
    #[default]
    Pdf,
    Tiff,
    Png,
    Jpeg,
}
impl Formato {
    pub const TODOS: [Formato; 4] = [Formato::Pdf, Formato::Tiff, Formato::Png, Formato::Jpeg];
    pub fn extensao(self) -> &'static str {
        ["pdf", "tif", "png", "jpg"][self as usize]
    }
    pub fn um_so(self) -> bool {
        matches!(self, Formato::Pdf | Formato::Tiff)
    }
}

/// Os arquivos que vão ser criados.
pub fn destinos(pasta: &Path, nome: &str, f: Formato, paginas: usize) -> Vec<PathBuf> {
    let e = f.extensao();
    if f.um_so() || paginas <= 1 {
        return vec![pasta.join(format!("{nome}.{e}"))];
    }
    let casas = paginas.to_string().len().max(2);
    (1..=paginas).map(|n| pasta.join(format!("{nome} {n:0casas$}.{e}"))).collect()
}
/// O nome pedido ou, se algum dos arquivos já existir, o mesmo com "(2)", "(3)"...
pub fn nome_livre(pasta: &Path, nome: &str, f: Formato, paginas: usize) -> String {
    let livre = |n: &str| !destinos(pasta, n, f, paginas).iter().any(|p| arq::ocupado(p));
    if livre(nome) {
        return nome.into();
    }
    (2..10_000).map(|n| format!("{nome} ({n})")).find(|n| livre(n)).unwrap_or_else(|| nome.into())
}

pub struct Pedido {
    /// Onde estão as imagens das páginas.
    pub origem: PathBuf,
    pub paginas: Vec<Pagina>,
    pub formato: Formato,
    pub pasta: PathBuf,
    pub nome: String,
    pub qualidade: u8,
}

pub const PAROU: &str = "Você parou o salvamento. Nenhum arquivo foi criado.";

/// `anda` recebe quantas páginas já foram. Nada aparece com o nome final antes de estar pronto.
pub fn salva(p: &Pedido, modo: Modo, anda: &dyn Fn(usize), parar: &AtomicBool) -> Result<Vec<PathBuf>, String> {
    if p.paginas.is_empty() {
        return Err("Não há páginas para salvar.".into());
    }
    arq::nome_valido(&p.nome)?;
    std::fs::create_dir_all(&p.pasta).map_err(|e| format!("Não deu para usar a pasta “{}”. {}", p.pasta.display(), arq::erro_disco(&e)))?;
    let destinos = destinos(&p.pasta, &p.nome, p.formato, p.paginas.len());
    if modo == Modo::Novo
        && let Some(d) = destinos.iter().find(|d| arq::ocupado(d))
    {
        return Err(format!("Já existe um arquivo chamado “{}”.", arq::nome(d)));
    }
    let carrega = |i: usize| -> Result<Folha, String> {
        if parar.load(Ordering::Relaxed) {
            return Err(PAROU.into());
        }
        p.paginas[i].carrega(&p.origem).map_err(|e| format!("Página {}: {e}", i + 1))
    };
    let mut obras = vec![];
    if p.formato.um_so() {
        let mut o = Obra::nova(&destinos[0])?;
        let mut arquivo = o.arq.take().ok_or("O arquivo temporário sumiu.")?;
        // `&mut`: o arquivo volta para a obra, que confere a gravação no disco.
        let saida = BufWriter::with_capacity(1 << 20, &mut arquivo);
        if p.formato == Formato::Pdf {
            let mut d = Pdf::novo(saida)?;
            for (i, pag) in p.paginas.iter().enumerate() {
                pagina_pdf(&mut d, &carrega(i)?, pag, p.qualidade)?;
                anda(i + 1);
            }
            d.fim(&p.nome)?.flush().map_err(|e| arq::erro_disco(&e))?;
        } else {
            let mut t = Tiff::novo(saida, p.paginas.len())?;
            for (i, pag) in p.paginas.iter().enumerate() {
                t.pagina(&carrega(i)?, pag.dpi_vista())?;
                anda(i + 1);
            }
            t.fim()?.flush().map_err(|e| arq::erro_disco(&e))?;
        }
        o.arq = Some(arquivo);
        obras.push(o);
    } else {
        for (i, d) in destinos.iter().enumerate() {
            let f = carrega(i)?;
            let dpi = p.paginas[i].dpi_vista();
            let b = if p.formato == Formato::Png { png(&f, dpi)? } else { jpeg(&f, dpi, p.qualidade)? };
            let mut o = Obra::nova(d)?;
            if let Some(a) = &mut o.arq {
                a.write_all(&b).map_err(|e| arq::erro_disco(&e))?;
            }
            o.fecha()?;
            obras.push(o);
            anda(i + 1);
        }
    }
    if parar.load(Ordering::Relaxed) {
        return Err(PAROU.into());
    }
    let total = obras.len();
    for (i, o) in obras.into_iter().enumerate() {
        o.poe(modo).map_err(|e| if i == 0 { e } else { format!("{e} Só {i} de {total} arquivos foram salvos.") })?;
    }
    Ok(destinos)
}

fn pagina_pdf<W: Write>(d: &mut Pdf<W>, f: &Folha, p: &Pagina, qualidade: u8) -> Result<(), String> {
    let fig = match f.cor {
        Cor::Pb => d.imagem(&pdf::Imagem::PretoEBranco { w: f.w, h: f.h, px: &f.bits() })?,
        // Qualidade máxima: sem perda.
        Cor::Cinza if qualidade >= 100 => d.imagem(&pdf::Imagem::Cinza { w: f.w, h: f.h, px: &f.px })?,
        Cor::Cores if qualidade >= 100 => d.imagem(&pdf::Imagem::Rgb { w: f.w, h: f.h, px: &f.px })?,
        _ => d.imagem(&pdf::Imagem::Jpeg(&jpeg(f, p.dpi_vista(), qualidade)?))?,
    };
    let dpi = p.dpi_vista();
    // Um PDF aceita páginas de até 200 polegadas.
    let lado = |n: u32, d: f32| (n as f32 / d * 72.).clamp(3., 14_400.);
    let (w, h) = (lado(f.w, dpi.0), lado(f.h, dpi.1));
    let mut pg = pdf::Pagina::nova((w, h));
    pg.figura(fig, 0., 0., w, h);
    d.pagina(pg)
}

fn jpeg(f: &Folha, dpi: (f32, f32), qualidade: u8) -> Result<Vec<u8>, String> {
    if f.w > 65_535 || f.h > 65_535 {
        return Err("A página é grande demais para JPEG.".into());
    }
    let mut v = vec![];
    let mut e = JpegEncoder::new_with_quality(&mut v, qualidade.clamp(1, 100));
    let d = |v: f32| v.round().clamp(1., 65_535.) as u16;
    e.set_pixel_density(PixelDensity { density: (d(dpi.0), d(dpi.1)), unit: PixelDensityUnit::Inches });
    let cor = if f.cor == Cor::Cores { image::ExtendedColorType::Rgb8 } else { image::ExtendedColorType::L8 };
    e.encode(&f.px, f.w, f.h, cor).map_err(|e| format!("Não deu para montar o JPEG: {e}"))?;
    Ok(v)
}

/// PNG com a resolução escrita nele (bloco pHYs, em pontos por metro).
fn png(f: &Folha, dpi: (f32, f32)) -> Result<Vec<u8>, String> {
    let mut v = f.png()?;
    // Assinatura (8) e IHDR (25) têm tamanho fixo; o pHYs vem logo depois.
    if v.len() < 33 {
        return Err("Não deu para montar o PNG.".into());
    }
    let mut b = b"pHYs".to_vec();
    for d in [dpi.0, dpi.1] {
        b.extend(((d / 0.0254).round() as u32).to_be_bytes());
    }
    b.push(1);
    let crc = crc32(&b);
    let bloco: Vec<u8> = 9u32.to_be_bytes().into_iter().chain(b).chain(crc.to_be_bytes()).collect();
    v.splice(33..33, bloco);
    Ok(v)
}
fn crc32(b: &[u8]) -> u32 {
    !b.iter().fold(!0u32, |c, x| (0..8).fold(c ^ *x as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folha::Ret;
    use crate::teste::{folha, pagina, pasta};

    fn pedido(n: &str, f: Formato) -> Pedido {
        let d = pasta(n);
        let origem = d.join("dentro");
        std::fs::create_dir_all(&origem).unwrap();
        // A4 a 50 ppp, em cores; A5 deitada em cinza; meia folha em preto e branco
        let mut v = vec![
            pagina(&origem, 1, &folha(413, 585, Cor::Cores), 50.),
            pagina(&origem, 2, &folha(292, 413, Cor::Cinza), 50.),
            pagina(&origem, 3, &folha(413, 585, Cor::Pb), 50.),
        ];
        v[1].giro = 1;
        v[2].recorte = Some(Ret { x: 0, y: 0, w: 413, h: 292 });
        Pedido { origem, paginas: v, formato: f, pasta: d.join("fora"), nome: "Contrato".into(), qualidade: 90 }
    }
    fn va(p: &Pedido, m: Modo) -> Result<Vec<PathBuf>, String> {
        salva(p, m, &|_| {}, &AtomicBool::new(false))
    }

    #[test]
    fn pdf_com_o_tamanho_da_folha() {
        let p = pedido("pdf", Formato::Pdf);
        let v = va(&p, Modo::Novo).unwrap();
        assert_eq!(v, [p.pasta.join("Contrato.pdf")]);
        let t: String = std::fs::read(&v[0]).unwrap().iter().map(|b| *b as char).collect();
        assert!(t.contains("/Count 3"));
        for caixa in ["[0 0 594.72 842.40]", "[0 0 594.72 420.48]"] {
            assert!(t.contains(caixa), "{caixa}");
        }
        assert_eq!(t.matches("/DCTDecode").count(), 2);
        assert!(t.contains("/BitsPerComponent 1"));
        // sem perda no máximo
        let p = Pedido { qualidade: 100, nome: "b".into(), ..p };
        let t: String = std::fs::read(&va(&p, Modo::Novo).unwrap()[0]).unwrap().iter().map(|b| *b as char).collect();
        assert!(!t.contains("/DCTDecode"));
    }

    #[test]
    fn tiff_de_tres_paginas() {
        let p = pedido("tiff", Formato::Tiff);
        let b = std::fs::read(&va(&p, Modo::Novo).unwrap()[0]).unwrap();
        let v = crate::tiff::tests::le_tudo(&b);
        assert_eq!(v.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>(), [(413, 585), (413, 292), (413, 292)]);
    }

    #[test]
    fn imagens_numeradas_com_a_resolucao() {
        let p = pedido("png", Formato::Png);
        let v = va(&p, Modo::Novo).unwrap();
        assert_eq!(v.iter().map(|p| arq::nome(p)).collect::<Vec<_>>(), ["Contrato 01.png", "Contrato 02.png", "Contrato 03.png"]);
        let b = std::fs::read(&v[0]).unwrap();
        assert_eq!(&b[37..41], b"pHYs");
        assert_eq!(u32::from_be_bytes(b[41..45].try_into().unwrap()), 1969);
        // o leitor confere a soma do bloco
        assert_eq!(Folha::le_png(&v[0], Cor::Cores).unwrap(), folha(413, 585, Cor::Cores));
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);

        let p = Pedido { formato: Formato::Jpeg, ..p };
        let v = va(&p, Modo::Novo).unwrap();
        let b = std::fs::read(&v[1]).unwrap();
        assert_eq!(&b[6..18], b"JFIF\0\x01\x02\x01\0\x32\0\x32");
        assert_eq!(pdf::medida_jpeg(&b), Some((413, 292, 1)));
    }

    #[test]
    fn nunca_passa_por_cima_sem_perguntar() {
        let p = pedido("cima", Formato::Png);
        std::fs::create_dir_all(&p.pasta).unwrap();
        std::fs::write(p.pasta.join("Contrato 02.png"), b"da pessoa").unwrap();
        assert!(va(&p, Modo::Novo).unwrap_err().contains("Contrato 02.png"));
        assert_eq!(std::fs::read_dir(&p.pasta).unwrap().count(), 1, "nada novo, nem temporário");
        assert_eq!(nome_livre(&p.pasta, "Contrato", Formato::Png, 3), "Contrato (2)");
        assert_eq!(nome_livre(&p.pasta, "Contrato", Formato::Png, 1), "Contrato");
        assert_eq!(nome_livre(&p.pasta, "Contrato", Formato::Pdf, 3), "Contrato");
        // com permissão, troca
        assert_eq!(va(&p, Modo::Troca).unwrap().len(), 3);
        assert_ne!(std::fs::read(p.pasta.join("Contrato 02.png")).unwrap(), b"da pessoa");
    }

    #[test]
    fn parar_e_erro_nao_deixam_sobras() {
        for f in Formato::TODOS {
            let mut p = pedido("parar", f);
            assert_eq!(salva(&p, Modo::Novo, &|_| {}, &AtomicBool::new(true)).unwrap_err(), PAROU);
            std::fs::remove_file(p.paginas[2].arquivo(&p.origem)).unwrap();
            assert!(va(&p, Modo::Novo).unwrap_err().starts_with("Página 3"));
            assert_eq!(std::fs::read_dir(&p.pasta).unwrap().count(), 0, "{f:?}");
            p.nome = "a/b".into();
            assert!(va(&p, Modo::Novo).is_err());
            p.paginas.clear();
            assert!(va(&p, Modo::Novo).is_err());
        }
    }
}
