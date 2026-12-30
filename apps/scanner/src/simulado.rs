//! Scanner inventado, só para teste: gera folhas desenhadas e nunca toca em aparelho nenhum.
//!
//! `SCANNER_TESTE`: `mesa` | `alimentador` (os dois) | `simples` (só a mesa, sem ajustes) |
//! `vazio` (nenhum aparelho) | `erro`, `erro:papel`, `erro:tampa`, `erro:ocupado`, `erro:desligado`.
//! `SCANNER_TESTE_FOLHAS`: quantas folhas há no alimentador (padrão 3).

use crate::aparelho::*;
use crate::folha::{Cor, Folha, faz_bmp};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

pub struct Simulado {
    tipo: String,
    folhas: u32,
    n: AtomicU32,
}

impl Simulado {
    pub fn novo(tipo: &str, folhas: u32) -> Simulado {
        Simulado { tipo: tipo.into(), folhas, n: AtomicU32::new(0) }
    }
    pub fn do_ambiente() -> Simulado {
        let v = |n: &str| std::env::var(n).ok();
        Simulado::novo(&v("SCANNER_TESTE").unwrap_or_else(|| "vazio".into()), v("SCANNER_TESTE_FOLHAS").and_then(|n| n.parse().ok()).unwrap_or(3))
    }
    fn pausa() -> Duration {
        Duration::from_millis(if cfg!(test) { 0 } else { 90 })
    }
}

const MESA: (f32, f32) = (8.5, 11.7);

impl Aparelho for Simulado {
    fn lista(&self) -> Result<Vec<Achado>, Falha> {
        std::thread::sleep(Simulado::pausa() * 3);
        if self.tipo == "vazio" {
            return Ok(vec![]);
        }
        let mut v = vec![Achado { id: "teste-1".into(), nome: "Scanner de teste".into() }];
        if self.tipo == "alimentador" {
            v.push(Achado { id: "teste-2".into(), nome: "Multifuncional de teste do segundo andar".into() });
        }
        Ok(v)
    }

    fn fontes(&self, _: &str) -> Result<Vec<Fonte>, Falha> {
        std::thread::sleep(Simulado::pausa() * 2);
        if self.tipo == "erro:desligado" {
            return Err(Falha::do_codigo(0x8021_0005, ""));
        }
        let ajuste = Some(Faixa { min: -1000, max: 1000, passo: 50, padrao: 0 });
        let mesa = Fonte {
            origem: Origem::Mesa,
            modos: vec![ModoCor::Cores, ModoCor::Cinza, ModoCor::PretoEBranco],
            dpis: vec![50, 75, 100, 150, 300, 600],
            brilho: ajuste,
            contraste: ajuste,
            papeis: vec![],
            duplex: false,
            maximo: Some(MESA),
        };
        Ok(match self.tipo.as_str() {
            "simples" => vec![Fonte { modos: vec![], dpis: vec![100], brilho: None, contraste: None, ..mesa }],
            "alimentador" => vec![
                mesa.clone(),
                Fonte { origem: Origem::Alimentador, papeis: papeis(&Valores::Lista(vec![0, 1, 3, 11, 100]), Some((8.5, 14.))), duplex: true, maximo: Some((8.5, 14.)), ..mesa.clone() },
                Fonte { origem: Origem::Automatica, modos: vec![], dpis: vec![], brilho: None, contraste: None, maximo: None, ..mesa },
            ],
            _ => vec![mesa],
        })
    }

    fn digitaliza(&self, p: &Pedido, pasta: &Path, parada: &Parada, sinal: &Sinal) -> Result<(), Falha> {
        let erro = match self.tipo.as_str() {
            "erro" => Some(0x8021_0002),
            "erro:papel" => Some(SEM_PAPEL),
            "erro:tampa" => Some(0x8021_0010),
            "erro:ocupado" => Some(0x8021_0006),
            _ => None,
        };
        sinal(Evento::Estado("Aquecendo o scanner"));
        std::thread::sleep(Simulado::pausa() * 3);
        let folhas = match p.origem {
            Origem::Alimentador if !p.uma => self.folhas * if p.duplex { 2 } else { 1 },
            _ => 1,
        };
        for n in 1..=folhas {
            for i in 0..=10 {
                if parada.parou() {
                    return Err(Falha::cancelada());
                }
                if let (Some(c), 6) = (erro, i) {
                    return Err(Falha::do_codigo(c, ""));
                }
                sinal(Evento::Anda(n, i as f32 / 10.));
                std::thread::sleep(Simulado::pausa());
            }
            let k = if p.previa { self.n.load(Ordering::Relaxed) } else { self.n.fetch_add(1, Ordering::Relaxed) };
            let f = desenha(p, k + 1);
            let arq = pasta.join(format!("folha-{}-{n}-{k}.bmp", std::process::id()));
            std::fs::write(&arq, faz_bmp(&f, p.dpi.unwrap_or(100) as u32, n % 2 == 0)).map_err(|e| Falha::nova("Falha no disco", &crate::arq::erro_disco(&e)))?;
            sinal(Evento::Folha(arq));
        }
        Ok(())
    }
}

/// Documento de mentira: moldura, título, `n` marcas (para saber qual folha é) e linhas de "texto".
fn desenha(p: &Pedido, n: u32) -> Folha {
    let dpi = p.dpi.unwrap_or(100) as f32;
    let [ax, ay, aw, ah] = p.area.unwrap_or(match &p.papel {
        Some(q) if q.w > 0. => [0., 0., q.w / 25.4, q.h / 25.4],
        _ => [0., 0., 210. / 25.4, 297. / 25.4],
    });
    let cor = match p.modo {
        Some(ModoCor::Cinza) => Cor::Cinza,
        Some(ModoCor::PretoEBranco) => Cor::Pb,
        _ => Cor::Cores,
    };
    let (w, h) = (((aw * dpi).round() as u32).max(1), ((ah * dpi).round() as u32).max(1));
    let clareia = p.brilho.unwrap_or(0) / 12;
    let mut px = Vec::with_capacity(w as usize * h as usize * cor.canais());
    for y in 0..h {
        let v = ay + y as f32 / dpi;
        for x in 0..w {
            let u = ax + x as f32 / dpi;
            let dentro = |x0: f32, y0: f32, x1: f32, y1: f32| u >= x0 && u < x1 && v >= y0 && v < y1;
            let linha = (v - 3.) / 0.28;
            let mut c: [i32; 3] = if u > 8.27 {
                [120, 122, 126] // a tampa, além da folha
            } else if dentro(0.8, 0.9, 5.2, 1.3) {
                [38, 60, 120]
            } else if (0..n.min(12)).any(|i| dentro(0.8 + i as f32 * 0.5, 1.7, 1.1 + i as f32 * 0.5, 2.0)) {
                [200, 60, 50]
            } else if dentro(5.4, 2.4, 7.4, 4.6) {
                let t = (v - 2.4) / 2.2;
                [(250. - 120. * t) as i32, (190. - 40. * t) as i32, (90. + 130. * t) as i32]
            } else if v > 3. && v < 10.6 && linha.fract() < 0.36 && u > 0.8 && u < if v < 4.8 { 5.0 } else { 7.4 - (linha as i32 % 4) as f32 * 0.35 } && (u * 7. + linha.floor() * 1.7) % 3.1 > 0.35 {
                [60, 60, 66]
            } else {
                [251, 250, 246]
            };
            c = c.map(|k| (k + clareia).clamp(0, 255));
            let g = (c[0] * 3 + c[1] * 6 + c[2]) / 10;
            match cor {
                Cor::Cores => px.extend(c.map(|k| k as u8)),
                Cor::Cinza => px.push(g as u8),
                Cor::Pb => px.push(if g >= 150 { 255 } else { 0 }),
            }
        }
    }
    Folha { w, h, cor, px }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn roda(s: &Simulado, origem: Origem, parada: Parada, muda: impl Fn(&mut Pedido)) -> (Result<(), Falha>, Vec<(u32, u32, Cor)>) {
        let fontes = s.fontes("teste-1").unwrap();
        let mut e = Escolhas { origem, dpi: Some(50), ..Default::default() };
        let i = e.arruma(&fontes).unwrap();
        let mut p = Pedido::novo("teste-1", &fontes[i], &e, None);
        muda(&mut p);
        let v = Arc::new(Mutex::new(vec![]));
        let w = v.clone();
        let sinal: Sinal = Arc::new(move |e| {
            if let Evento::Folha(a) = e {
                let (f, dpi) = crate::folha::le_bmp(&a).unwrap();
                std::fs::remove_file(a).unwrap();
                assert!(dpi.is_some());
                w.lock().unwrap().push((f.w, f.h, f.cor));
            }
        });
        let r = s.digitaliza(&p, &crate::teste::pasta(&format!("simula-{origem:?}")), &parada, &sinal);
        (r, Arc::try_unwrap(v).map_or_else(|v| v.lock().unwrap().clone(), |v| v.into_inner().unwrap()))
    }

    #[test]
    fn do_pedido_ate_a_folha() {
        let s = Simulado::novo("alimentador", 2);
        let (r, v) = roda(&s, Origem::Alimentador, Parada::default(), |p| p.duplex = true);
        assert!(r.is_ok());
        assert_eq!(v, [(413, 585, Cor::Cores); 4]);
        let (_, v) = roda(&s, Origem::Alimentador, Parada::default(), |p| p.uma = true);
        assert_eq!(v.len(), 1);
        let (_, v) = roda(&s, Origem::Mesa, Parada::default(), |p| (p.area, p.modo) = (Some([1., 1., 2., 3.]), Some(ModoCor::PretoEBranco)));
        assert_eq!(v, [(100, 150, Cor::Pb)]);
        let parada = Parada::default();
        parada.para();
        assert!(roda(&s, Origem::Mesa, parada, |_| {}).0.unwrap_err().cancelou);
        let (r, v) = roda(&Simulado::novo("erro:tampa", 1), Origem::Mesa, Parada::default(), |_| {});
        assert!(r.unwrap_err().titulo.contains("tampa") && v.is_empty());
        assert!(Simulado::novo("vazio", 1).lista().unwrap().is_empty());
    }
}
