//! Os diálogos da janela: redimensionar, propriedades, cores, imprimir e papel de parede.

use crate::janela::{Janela, cor_px, cor_slint, imagem, nome_de, numero, tamanho_disco};
use crate::{App, Est, sistema};
use paint_motor::arquivo::{self, Formato};
use paint_motor::documento::Doc;
use paint_motor::impressao::{Pagina, leiaute};
use paint_motor::{Img, Px, cor, tamanho_ok};
use slint::{ComponentHandle, SharedString};

/// Tamanho pedido em Redimensionar, em pixels, a partir do que foi digitado.
fn alvo_novo(alvo: (i32, i32), pct: bool, w: &str, h: &str) -> Result<(i32, i32), String> {
    let v = |t: &str, base: i32| {
        let n = numero(t).filter(|n| *n > 0.).ok_or("Use números maiores que zero.")?;
        Ok::<_, String>((if pct { base as f64 * n as f64 / 100. } else { n as f64 }).round().max(1.) as i64)
    };
    let (w, h) = (v(w, alvo.0)?, v(h, alvo.1)?);
    tamanho_ok(w, h)?;
    Ok((w as i32, h as i32))
}

/// O outro lado quando a proporção está presa.
fn par(alvo: (i32, i32), pct: bool, lado_w: bool, t: &str) -> Option<String> {
    let n = numero(t).filter(|n| *n > 0.)?;
    if pct {
        return Some(t.trim().into());
    }
    let (de, para) = if lado_w { alvo } else { (alvo.1, alvo.0) };
    Some(((n as f64 * para as f64 / de as f64).round().max(1.) as i64).to_string())
}

/// Pixels → unidade (0 polegadas, 1 centímetros, 2 pixels), como texto.
fn em_unidade(px: i32, dpi: f32, un: i32) -> String {
    let v = match un {
        0 => px as f32 / dpi,
        1 => px as f32 / dpi * 2.54,
        _ => return px.to_string(),
    };
    format!("{v:.2}").replace('.', ",")
}
fn de_unidade(t: &str, dpi: f32, un: i32) -> Option<i64> {
    let v = numero(t).filter(|v| *v > 0.)?;
    Some(match un {
        0 => v * dpi,
        1 => v / 2.54 * dpi,
        _ => v,
    }
    .round()
    .max(1.) as i64)
}

/// Desenho da primeira página para a prévia.
fn previa(img: &Img, px: (i32, i32), dpi: (f32, f32), papel: (f32, f32), p: &Pagina) -> Img {
    let l = leiaute(papel, p, px, dpi);
    let k = 440. / papel.0.max(papel.1);
    let mut s = Img::nova((papel.0 * k) as i32, (papel.1 * k) as i32, [255; 4]);
    let (ux, uy, uw, uh) = l.util;
    for y in 0..s.h {
        for x in 0..s.w {
            let (mx, my) = ((x as f32 + 0.5) / k - ux, (y as f32 + 0.5) / k - uy);
            if mx < 0. || my < 0. || mx >= uw || my >= uh {
                continue;
            }
            let (ix, iy) = ((mx - l.canto.0) / l.img.0, (my - l.canto.1) / l.img.1);
            if (0. ..1.).contains(&ix) && (0. ..1.).contains(&iy) {
                let c = img.em((ix * img.w as f32) as i32, (iy * img.h as f32) as i32);
                s.poe(x, y, c);
            }
        }
    }
    s
}

impl Janela {
    pub fn liga_telas(&self, ui: &App) {
        let g = ui.global::<Est>();
        let j = self.clone();
        g.on_abrir_recente(move |i| {
            let p = j.st.borrow().aj.recentes.get(i.max(0) as usize).cloned();
            if let Some(p) = p {
                j.pede_abrir(p);
            }
        });
        let j = self.clone();
        g.on_salvar_formato(move |n| j.salva_formato(n));

        // redimensionar
        let j = self.clone();
        g.on_redim(move |lado, w, h| j.redim_editou(&lado, &w, &h));
        let j = self.clone();
        g.on_redim_modo(move |pct| {
            j.st.borrow_mut().redim_pct = pct;
            j.mostra_redim();
        });
        let j = self.clone();
        g.on_redim_prop(move |v| {
            j.st.borrow_mut().redim_prop = v;
            if let Some(ui) = j.ui() {
                let g = ui.global::<Est>();
                g.set_r_prop(v);
                if v {
                    let w = g.get_r_w();
                    j.redim_editou("w", &w, "");
                }
            }
        });
        let j = self.clone();
        g.on_redim_ok(move |w, h, ih, iv, giro, suave| {
            let r = j.faz(|s| {
                let (w, h) = alvo_novo(s.e.alvo(), s.redim_pct, &w, &h)?;
                let graus = |t: &str| if t.trim().is_empty() { Some(0.) } else { numero(t) };
                let (Some(ih), Some(iv), Some(giro)) = (graus(&ih), graus(&iv), graus(&giro)) else {
                    return Err("Os ângulos precisam ser números.".into());
                };
                if ih.abs() > 89. || iv.abs() > 89. {
                    return Err("A inclinação vai de −89° a 89°.".into());
                }
                s.e.redimensiona(w, h, (ih, iv), giro, suave)
            });
            j.termina(r);
        });

        // propriedades
        let j = self.clone();
        g.on_props_un(move |u| {
            j.st.borrow_mut().aj.unidade = u.clamp(0, 2);
            j.abre_props();
        });
        let j = self.clone();
        g.on_props_ok(move |w, h, dpi, pb| {
            let r = j.faz(|s| {
                let d = numero(&dpi).filter(|d| (1. ..=4800.).contains(d)).ok_or("A resolução vai de 1 a 4800 DPI.")?;
                let un = s.aj.unidade;
                let (atual_w, atual_h) = (em_unidade(s.e.doc.w, s.e.doc.dpi.0, un), em_unidade(s.e.doc.h, s.e.doc.dpi.1, un));
                // Campo que ninguém mexeu não vira arredondamento.
                let lado = |t: &str, atual: &str, px: i32| if t == atual { Some(px as i64) } else { de_unidade(t, d, un) };
                let (Some(w), Some(h)) = (lado(&w, &atual_w, s.e.doc.w), lado(&h, &atual_h, s.e.doc.h)) else {
                    return Err("Use números maiores que zero.".to_string());
                };
                tamanho_ok(w, h)?;
                if (w as i32, h as i32) != (s.e.doc.w, s.e.doc.h) {
                    s.e.redimensiona_tela(w as i32, h as i32)?;
                }
                if (d - s.e.doc.dpi.0).abs() > 0.01 {
                    s.e.define_dpi(d);
                }
                if pb {
                    s.e.preto_e_branco();
                }
                Ok(())
            });
            j.termina(r);
        });

        // cores
        let j = self.clone();
        g.on_cor_hsv(move |h, s, v| {
            j.st.borrow_mut().hsv = (h, s, v);
            j.mostra_cor();
        });
        let j = self.clone();
        g.on_cor_rgb(move |r, g, b| {
            let n = |t: &str| t.trim().parse::<u8>().ok();
            if let (Some(r), Some(g), Some(b)) = (n(&r), n(&g), n(&b)) {
                j.muda_cor([r, g, b, 255]);
            }
        });
        let j = self.clone();
        g.on_cor_hex(move |t| {
            if let Some(c) = cor::de_hex(&t) {
                j.muda_cor(c);
            }
        });

        // remover fundo
        let j = self.clone();
        g.on_fundo_mudou(move |tol, ligada, suave| j.previa_fundo(tol, ligada, suave));
        let j = self.clone();
        g.on_fundo_ok(move |tol, ligada, suave| {
            let n = j.faz(|s| s.e.remove_fundo(tol, ligada, suave));
            j.termina(if n == 0 { Err("Nada para tirar com essa tolerância.".into()) } else { Ok(()) });
            if n > 0 {
                j.st.borrow_mut().fundo_base = None;
            }
        });

        // imprimir
        let j = self.clone();
        g.on_impr(move |o, v| {
            {
                let mut s = j.st.borrow_mut();
                let p = &mut s.pagina;
                let liga = v == "1";
                match o.as_str() {
                    "paisagem" => p.paisagem = liga,
                    "ajusta" => p.escala = if liga { None } else { Some(100.) },
                    "ch" => p.centro_h = liga,
                    "cv" => p.centro_v = liga,
                    "escala" if p.escala.is_some() => {
                        if let Some(n) = numero(&v).filter(|n| (1. ..=1000.).contains(n)) {
                            p.escala = Some(n);
                        }
                    }
                    "mh" | "mv" => {
                        if let Some(n) = numero(&v).filter(|n| *n >= 0.) {
                            if o == "mh" { p.margem_h = n } else { p.margem_v = n }
                        }
                    }
                    _ => {}
                }
            }
            j.mostra_previa();
        });
        let j = self.clone();
        g.on_parede(move |modo| {
            let img = j.final_opaca();
            // O Windows lê o arquivo depois; por isso ele fica na pasta de dados do app.
            let p = fluent::data_dir("paint").join("papel-de-parede.png");
            let r = arquivo::salva(&Doc::de_imagem(img, (96., 96.)), &p, Formato::Png).and_then(|()| sistema::papel_de_parede(&p, modo));
            let ok = r.is_ok();
            j.termina(r);
            if ok {
                j.certo("Papel de parede trocado", "");
            }
        });
    }

    /// Fecha o diálogo se deu certo; senão mostra o erro dentro dele.
    fn termina(&self, r: Result<(), String>) {
        match r {
            Ok(()) => self.fecha_dialogo_so(),
            Err(e) => {
                if let Some(ui) = self.ui() {
                    ui.global::<Est>().set_d_erro(e.into());
                }
            }
        }
    }

    pub fn abre_redim(&self) {
        self.mostra_redim();
    }
    fn mostra_redim(&self) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        let s = self.st.borrow();
        let (w, h) = s.e.alvo();
        let pct = s.redim_pct;
        g.set_r_pct(pct);
        g.set_r_prop(s.redim_prop);
        g.set_r_w(if pct { "100".into() } else { w.to_string().into() });
        g.set_r_h(if pct { "100".into() } else { h.to_string().into() });
        g.set_r_alvo(format!("{} de {w} × {h} px.", if s.e.tem_selecao() || s.e.tem_solto() { "Seleção" } else { "Imagem" }).into());
    }
    fn redim_editou(&self, lado: &str, w: &str, h: &str) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        let s = self.st.borrow();
        let largura = lado == "w";
        let t = if largura { w } else { h };
        let outro = s.redim_prop.then(|| par(s.e.alvo(), s.redim_pct, largura, t)).flatten();
        drop(s);
        // Guarda também o que foi digitado, para uma troca seguinte sempre contar como mudança.
        let (a, b): (SharedString, Option<SharedString>) = (t.into(), outro.map(Into::into));
        if largura {
            g.set_r_w(a);
            g.set_r_h(b.unwrap_or_else(|| if h.is_empty() { g.get_r_h() } else { h.into() }));
        } else {
            g.set_r_h(a);
            g.set_r_w(b.unwrap_or_else(|| w.into()));
        }
    }

    pub fn abre_props(&self) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        let s = self.st.borrow();
        let d = &s.e.doc;
        let meta = s.arquivo.as_ref().and_then(|p| std::fs::metadata(p).ok());
        let quando = meta.as_ref().and_then(|m| m.modified().ok()).map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y %H:%M").to_string());
        g.set_p_salvo(quando.unwrap_or_else(|| "ainda não salvo".into()).into());
        g.set_p_disco(meta.map_or_else(|| "—".into(), |m| tamanho_disco(m.len())).into());
        g.set_p_un(s.aj.unidade);
        g.set_p_w(em_unidade(d.w, d.dpi.0, s.aj.unidade).into());
        g.set_p_h(em_unidade(d.h, d.dpi.1, s.aj.unidade).into());
        let dpi = (d.dpi.0 * 100.).round() / 100.;
        g.set_p_dpi(dpi.to_string().replace('.', ",").into());
    }

    fn muda_cor(&self, c: Px) {
        let mut s = self.st.borrow_mut();
        let (h, sa, v) = cor::hsv(c);
        // Cinza não tem matiz: fica o que já estava no seletor.
        s.hsv = (if sa == 0. { s.hsv.0 } else { h }, sa, v);
        drop(s);
        self.mostra_cor();
    }
    pub fn mostra_cor(&self) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        let (h, s, v) = self.st.borrow().hsv;
        let c = cor::de_hsv(h, s, v);
        g.set_h_m(h);
        g.set_h_s(s);
        g.set_h_v(v);
        g.set_h_cor(cor_slint(c));
        g.set_h_pura(cor_slint(cor::de_hsv(h, 1., 1.)));
        g.set_h_hex(cor::hex(c).into());
        g.set_h_r(c[0].to_string().into());
        g.set_h_g(c[1].to_string().into());
        g.set_h_b(c[2].to_string().into());
        debug_assert_eq!(cor_px(g.get_h_cor()), c);
    }

    pub fn abre_fundo(&self) {
        {
            let mut s = self.st.borrow_mut();
            let i = s.e.alvo_do_fundo();
            s.fundo_base = Some(Doc::miniatura(&i, 398, 220));
        }
        if let Some(ui) = self.ui() {
            let g = ui.global::<Est>();
            self.previa_fundo(g.get_f_tol(), g.get_f_ligada(), g.get_f_suave());
        }
    }
    /// A prévia usa a imagem reduzida; o resultado final é calculado na imagem inteira.
    fn previa_fundo(&self, tol: i32, ligada: bool, suave: bool) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        g.set_f_tol(tol);
        g.set_f_ligada(ligada);
        g.set_f_suave(suave);
        g.set_d_erro("".into());
        let s = self.st.borrow();
        let Some(mut i) = s.fundo_base.clone() else { return };
        paint_motor::fundo::remove(&mut i, tol, ligada, suave);
        for y in 0..i.h {
            for x in 0..i.w {
                let c = if (x / 8 + y / 8) & 1 == 0 { [255; 4] } else { [204, 204, 204, 255] };
                let p = i.em(x, y);
                i.poe(x, y, paint_motor::img::sobre(c, p, 255));
            }
        }
        g.set_f_previa(imagem(&i));
    }

    pub fn abre_impressao(&self) {
        let img = self.final_opaca();
        let mut s = self.st.borrow_mut();
        s.papel = sistema::papel_padrao();
        s.previa = Some(Doc::miniatura(&img, 440, 440));
        drop(s);
        self.mostra_previa();
    }
    fn mostra_previa(&self) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        let s = self.st.borrow();
        let Some(img) = &s.previa else { return };
        let p = s.pagina;
        let papel = if p.paisagem { (s.papel.1, s.papel.0) } else { s.papel };
        let (px, dpi) = ((s.e.doc.w, s.e.doc.h), s.e.doc.dpi);
        let l = leiaute(papel, &p, px, dpi);
        g.set_i_previa(imagem(&previa(img, px, dpi, papel, &p)));
        let n = l.colunas * l.linhas;
        let mm = |v: f32| format!("{v:.0}");
        g.set_i_info(format!("Papel {} × {} mm. Imagem {} × {} mm, {n} {}.", mm(papel.0), mm(papel.1), mm(l.img.0), mm(l.img.1), if n == 1 { "página" } else { "páginas" }).into());
        g.set_i_paisagem(p.paisagem);
        g.set_i_ajusta(p.escala.is_none());
        g.set_i_ch(p.centro_h);
        g.set_i_cv(p.centro_v);
    }
    pub fn imprime(&self) {
        let Some(ui) = self.ui() else { return };
        let img = self.final_opaca();
        let (dpi, p, nome) = {
            let s = self.st.borrow();
            (s.e.doc.dpi, s.pagina, s.arquivo.as_deref().map_or_else(|| s.nome.clone(), nome_de))
        };
        match sistema::imprime(ui.window(), &img, dpi, &p, &nome) {
            Ok(true) => {
                self.fecha_dialogo_so();
                self.certo("Enviado para a impressora", &nome);
            }
            Ok(false) => {}
            Err(e) => self.termina(Err(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contas_de_redimensionar() {
        assert_eq!(alvo_novo((400, 300), true, "50", "50"), Ok((200, 150)));
        assert_eq!(alvo_novo((400, 300), false, "10", "20"), Ok((10, 20)));
        assert!(alvo_novo((400, 300), true, "0", "50").is_err());
        assert!(alvo_novo((400, 300), false, "999999", "999999").is_err());
        assert_eq!(par((400, 300), false, true, "200").as_deref(), Some("150"));
        assert_eq!(par((400, 300), false, false, "150").as_deref(), Some("200"));
        assert_eq!(par((400, 300), true, true, "33").as_deref(), Some("33"));
        assert_eq!(par((400, 300), true, true, "x"), None);
    }

    #[test]
    fn unidades() {
        assert_eq!(em_unidade(96, 96., 0), "1,00");
        assert_eq!(em_unidade(96, 96., 1), "2,54");
        assert_eq!(em_unidade(96, 96., 2), "96");
        assert_eq!(de_unidade("2,54", 96., 1), Some(96));
        assert_eq!(de_unidade("-1", 96., 1), None);
    }

    #[test]
    fn previa_poe_a_imagem_dentro_das_margens() {
        let img = Img::nova(10, 10, [255, 0, 0, 255]);
        let s = previa(&img, (100, 100), (96., 96.), (210., 297.), &Pagina::default());
        assert_eq!(s.em(0, 0), [255; 4]);
        assert_eq!(s.em(s.w / 2, s.h / 4), [255, 0, 0, 255]);
        assert_eq!(s.em(s.w / 2, s.h - 2), [255; 4]);
    }
}
