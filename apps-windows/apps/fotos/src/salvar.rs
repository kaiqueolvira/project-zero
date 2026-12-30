//! Salvar o resultado da edição: por padrão uma cópia; por cima do original, só a pedido.

use crate::arq::{self, Modo};
use crate::carrega::{self, Formato, Foto, Gravar};
use crate::exif;
use crate::receita::{Receita, rende};
use paint_motor::transforma::redimensiona;
use std::path::{Path, PathBuf};

pub enum Destino {
    /// `troca`: a pessoa já disse no diálogo do Windows que pode substituir o que existe lá.
    Copia { para: PathBuf, troca: bool },
    /// Só depois da confirmação.
    PorCima,
}

pub struct Pedido {
    pub receita: Receita,
    pub tamanho: Option<(i32, i32)>,
    pub formato: Formato,
    /// Só para JPEG. `None`: a melhor disponível, sem recomprimir quando não precisa.
    pub qualidade: Option<u8>,
    pub destino: Destino,
}

#[derive(Debug)]
pub struct Feito {
    pub caminho: PathBuf,
    pub aviso: String,
}

/// Dá para salvar por cima? Se não, o motivo.
pub fn pode_por_cima(f: &Foto) -> Result<Formato, String> {
    let n = arq::extensao(&f.caminho).to_uppercase();
    let Some(k) = f.formato else { return Err(format!("O app abre {n}, mas não grava nesse formato. Salve uma cópia.")) };
    if let Some(p) = f.perde {
        return Err(format!("Salvar por cima perderia {p}. Salve uma cópia."));
    }
    if !k.extensoes().contains(&arq::extensao(&f.caminho).as_str()) {
        return Err(format!("O conteúdo deste arquivo é {}, diferente da extensão. Salve uma cópia.", k.nome()));
    }
    Ok(k)
}

/// Roda fora da interface. A foto original só é tocada em `PorCima`.
pub fn executa(f: &Foto, p: &Pedido) -> Result<Feito, String> {
    let (para, modo) = match &p.destino {
        Destino::PorCima => {
            pode_por_cima(f)?;
            if carrega::marca(&f.caminho) != f.marca {
                return Err("O arquivo mudou depois que a foto foi aberta. Salve uma cópia para não perder nada.".into());
            }
            (f.caminho.clone(), Modo::Troca)
        }
        Destino::Copia { para, troca } => {
            if arq::mesmo(para, &f.caminho) {
                return Err("Esse é o arquivo original. Para trocar ele, use “Salvar por cima”.".into());
            }
            match (para.exists(), troca) {
                (true, true) => (para.clone(), Modo::Troca),
                (true, false) => (arq::nome_livre(para), Modo::Novo),
                _ => (para.clone(), Modo::Novo),
            }
        }
    };
    let formato = if matches!(p.destino, Destino::PorCima) { pode_por_cima(f)? } else { p.formato };
    // Nada mudou, ou só girou um JPEG: os dados da imagem vão como estão, sem perder qualidade.
    if p.tamanho.is_none() && p.qualidade.is_none() && f.formato == Some(formato) && p.receita.so_girou() && (p.receita.quartos == 0 || formato == Formato::Jpeg) {
        let b = std::fs::read(&f.caminho).map_err(|e| arq::erro_disco(&e))?;
        let b = if p.receita.quartos == 0 { Some(b) } else { exif::gira_jpeg(&b, p.receita.quartos) };
        if let Some(b) = b {
            arq::grava(&para, &b, modo)?;
            return Ok(Feito { caminho: para, aviso: String::new() });
        }
    }
    let mut i = rende(&f.img, &p.receita, true);
    if let Some((w, h)) = p.tamanho {
        paint_motor::tamanho_ok(w as i64, h as i64)?;
        i = redimensiona(&i, w, h, true);
    }
    let (b, tem) = carrega::codifica(&i, &Gravar { formato, qualidade: p.qualidade.unwrap_or(95), exif: f.exif.as_deref(), icc: f.icc.as_deref() })?;
    drop(i);
    arq::grava(&para, &b, modo)?;
    let mut avisos = vec![];
    if f.exif.is_some() && !tem {
        avisos.push(format!("O {} não guardou os dados da câmera (data, lente, local).", formato.nome()));
    }
    if f.animada {
        avisos.push("Só o primeiro quadro da animação foi salvo.".into());
    }
    if !formato.guarda_transparencia() && f.img.tem_transparencia() {
        avisos.push("O que era transparente ficou branco.".into());
    }
    Ok(Feito { caminho: para, aviso: avisos.join(" ") })
}

/// Sugestão de cópia, com a extensão do formato em que vai ser gravada.
pub fn sugestao(f: &Foto, formato: Formato) -> PathBuf {
    let e = arq::extensao(&f.caminho);
    let e = if formato.extensoes().contains(&e.as_str()) { e } else { formato.ext().into() };
    arq::nome_de_copia(&f.caminho, &e)
}
/// Formato de saída mais natural para esta foto.
pub fn formato_de(f: &Foto) -> Formato {
    f.formato.unwrap_or(if f.img.tem_transparencia() { Formato::Png } else { Formato::Jpeg })
}

/// Largura e altura digitadas: valida e, com `proporcao`, calcula a que falta.
pub fn medida(texto: &str, base: i32, por_cento: bool) -> Option<i32> {
    let v: f64 = texto.trim().trim_end_matches(['%', ' ']).replace(',', ".").parse().ok()?;
    let px = if por_cento { base as f64 * v / 100. } else { v };
    (px.is_finite() && px >= 0.5 && px <= paint_motor::MAX_LADO as f64).then_some((px.round() as i32).max(1))
}

pub fn existe_na_mesma_pasta(a: &Path, b: &Path) -> bool {
    a.parent().zip(b.parent()).is_some_and(|(a, b)| arq::mesmo(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carrega::abre;
    use crate::carrega::tests::{gif_animado, grava};
    use crate::teste::{foto, pasta};

    fn copia(para: &Path, r: Receita) -> Pedido {
        Pedido { receita: r, tamanho: None, formato: Formato::da_extensao(para).unwrap(), qualidade: None, destino: Destino::Copia { para: para.into(), troca: false } }
    }
    fn girada() -> Receita {
        Receita { quartos: 1, ..Default::default() }
    }

    #[test]
    fn copia_nunca_toca_o_original_nem_outro_arquivo() {
        let d = pasta("copia");
        let p = d.join("a.jpg");
        grava(&p, &foto(80, 60, 1), Some(&exif::tests::monta(false, 1, true)));
        let antes = std::fs::read(&p).unwrap();
        let f = abre(&p).unwrap();
        let r = Receita { filtro: 3, corte: [0., 0., 0.5, 0.5], ..girada() };
        let q = sugestao(&f, Formato::Jpeg);
        assert_eq!(q, d.join("a - Cópia.jpg"));
        let x = executa(&f, &copia(&q, r.clone())).unwrap();
        assert_eq!((x.caminho.clone(), x.aviso.as_str()), (q.clone(), ""));
        let g = abre(&q).unwrap();
        assert_eq!((g.img.w, g.img.h), (30, 40));
        let e = exif::cabecalho(&q).exif.unwrap();
        assert_eq!((e.lente.as_str(), e.orientacao), ("Lente 50 mm f/1.8", 1), "os dados da câmera foram junto");
        // de novo com o mesmo nome: outro arquivo, o primeiro fica
        let primeira = std::fs::read(&q).unwrap();
        assert_eq!(executa(&f, &copia(&q, girada())).unwrap().caminho, d.join("a - Cópia (2).jpg"));
        assert_eq!(std::fs::read(&q).unwrap(), primeira);
        // apontar a cópia para o próprio original é recusado, mesmo com outra escrita
        assert!(executa(&f, &copia(&d.join("A.JPG"), r.clone())).unwrap_err().contains("original"));
        let t = Pedido { destino: Destino::Copia { para: p.clone(), troca: true }, ..copia(&p, r) };
        assert!(executa(&f, &t).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), antes);
        // formato sem lugar para o EXIF avisa
        assert!(executa(&f, &copia(&d.join("a.bmp"), girada())).unwrap().aviso.contains("câmera"));
    }

    #[test]
    fn por_cima_so_quando_pode() {
        let d = pasta("cima");
        let p = d.join("a.png");
        grava(&p, &foto(80, 60, 1), None);
        let cima = |r| Pedido { receita: r, tamanho: Some((20, 30)), formato: Formato::Jpeg, qualidade: None, destino: Destino::PorCima };
        let f = abre(&p).unwrap();
        assert_eq!(executa(&f, &cima(girada())).unwrap().caminho, p);
        let g = abre(&p).unwrap();
        assert_eq!((g.img.w, g.img.h, g.formato), (20, 30, Some(Formato::Png)), "continua PNG");
        // `f` ficou velho: o arquivo mudou por fora
        assert!(executa(&f, &cima(girada())).unwrap_err().contains("mudou"));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        gif_animado(&d.join("a.gif"), 3);
        assert!(pode_por_cima(&abre(&d.join("a.gif")).unwrap()).unwrap_err().contains("animação"));
        std::fs::copy(&p, d.join("falso.jpg")).unwrap();
        assert!(pode_por_cima(&abre(&d.join("falso.jpg")).unwrap()).unwrap_err().contains("PNG"));
    }

    #[test]
    fn so_girar_um_jpeg_nao_perde_nada() {
        let d = pasta("semperda");
        let p = d.join("a.jpg");
        grava(&p, &foto(80, 60, 1), Some(&exif::tests::monta(true, 1, false)));
        let f = abre(&p).unwrap();
        let q = executa(&f, &copia(&d.join("g.jpg"), girada())).unwrap().caminho;
        let g = abre(&q).unwrap();
        assert_eq!(g.img, paint_motor::transforma::gira90(&f.img), "pixel por pixel");
        // sem mudança nenhuma, a cópia é idêntica (GIF animado continua animado)
        gif_animado(&d.join("m.gif"), 3);
        let m = abre(&d.join("m.gif")).unwrap();
        let q = executa(&m, &copia(&d.join("m2.gif"), Receita::default())).unwrap();
        assert_eq!(std::fs::read(q.caminho).unwrap(), std::fs::read(d.join("m.gif")).unwrap());
        assert!(executa(&m, &copia(&d.join("m3.gif"), girada())).unwrap().aviso.contains("primeiro quadro"));
    }

    #[test]
    fn medidas_digitadas() {
        assert_eq!(medida("1200", 10, false), Some(1200));
        assert_eq!(medida("50 %", 801, true), Some(401));
        assert_eq!(medida("12,5", 800, true), Some(100));
        for r in ["", "abc", "-3", "0", "999999", "inf", "nan"] {
            assert_eq!(medida(r, 100, false), None, "{r}");
        }
    }
}
