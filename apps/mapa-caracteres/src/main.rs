#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Mapa de Caracteres no visual Maktub: todas as fontes, busca por nome e por código, favoritos.

mod blocos;
mod dados;
mod fontes;
mod nomes;

use dados::Dados;
use nomes::Pedido;
use slint::{ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

slint::include_modules!();

static NOMES_PRONTOS: AtomicBool = AtomicBool::new(false);

struct Estado {
    d: Dados,
    fontes: Vec<String>,
    /// O que a fonte atual desenha, em ordem.
    cob: Vec<u32>,
    /// O que está na grade agora.
    lista: Vec<u32>,
    sel: Option<u32>,
    bloco: Option<usize>,
    celulas: Rc<VecModel<Celula>>,
    linhas: Rc<VecModel<Linha>>,
    /// Posições (em `fontes` ou `BLOCOS`) que passam no filtro da lista ao lado.
    lado: Vec<usize>,
    aviso: Timer,
}

type E = Rc<RefCell<Estado>>;

fn letra(c: u32) -> String {
    char::from_u32(c).map(String::from).unwrap_or_default()
}

fn avisar(ui: &App, e: &E, titulo: &str, texto: &str, erro: bool) {
    if erro {
        fluent::tema::evento(fluent::tema::Evento::Erro);
    }
    ui.set_aviso(titulo.into());
    ui.set_aviso_detalhe(texto.into());
    ui.set_aviso_erro(erro);
    ui.set_aviso_visivel(true);
    let w = ui.as_weak();
    e.borrow().aviso.start(TimerMode::SingleShot, Duration::from_secs(if erro { 6 } else { 2 }), move || {
        if let Some(ui) = w.upgrade() {
            ui.set_aviso_visivel(false);
        }
    });
}

fn gravar(ui: &App, e: &E) {
    let r = e.borrow().d.gravar();
    if let Err(m) = r {
        avisar(ui, e, "Não gravado", &m, true);
    }
}

/// Quais códigos mostrar, na ordem.
fn escolher(cob: &[u32], base: Option<Vec<u32>>, bloco: Option<usize>, p: &Pedido) -> Vec<u32> {
    let tem = |c: u32| cob.binary_search(&c).is_ok();
    let base: Vec<u32> = base.unwrap_or_else(|| cob.to_vec());
    let no_bloco = |c: u32| bloco.is_none_or(|b| blocos::BLOCOS[b].ini <= c && c <= blocos::BLOCOS[b].fim);
    match p {
        Pedido::Tudo => base.into_iter().filter(|c| no_bloco(*c)).collect(),
        // Código ou letra pedidos: mostra mesmo fora do bloco escolhido, se a fonte tiver.
        Pedido::Codigo(c) | Pedido::Letra(c) => [*c].into_iter().filter(|c| tem(*c)).collect(),
        Pedido::Palavras(ps, codigo) => {
            let i = nomes::indice();
            let pelo_codigo = codigo.filter(|c| tem(*c));
            pelo_codigo
                .into_iter()
                .chain(base.into_iter().filter(|c| Some(*c) != pelo_codigo && no_bloco(*c) && i.get(c).is_some_and(|n| nomes::combina(n, ps))))
                .collect()
        }
    }
}

fn filtrar(ui: &App, e: &E) {
    let q = nomes::entender(&ui.get_busca());
    let espera = matches!(q, Pedido::Palavras(..)) && !NOMES_PRONTOS.load(Ordering::Acquire);
    {
        let mut s = e.borrow_mut();
        let s = &mut *s;
        let pagina = fontes::CONJUNTOS[(ui.get_conjunto().max(0) as usize).min(fontes::CONJUNTOS.len() - 1)].1;
        if s.d.conjunto != pagina {
            s.d.conjunto = pagina;
            let _ = s.d.gravar();
        }
        let (base, bloco) = match ui.get_vista() {
            1 => (Some(s.d.favoritos.clone()), None),
            2 => (Some(s.d.recentes.clone()), None),
            _ if pagina != 0 => (Some(fontes::do_conjunto(pagina).into_iter().filter(|c| s.cob.binary_search(c).is_ok()).collect()), s.bloco),
            _ => (None, s.bloco),
        };
        s.lista = if espera { Vec::new() } else { escolher(&s.cob, base, bloco, &q) };
        if !s.sel.is_some_and(|c| s.lista.contains(&c)) {
            s.sel = s.lista.first().copied().or(s.sel);
        }
        ui.set_total(s.lista.len() as i32);
        ui.set_vazio(
            match (espera, s.lista.is_empty(), ui.get_vista()) {
                (true, ..) => "Preparando os nomes…",
                (_, false, _) => "",
                (_, _, 1) if s.d.favoritos.is_empty() => "Nenhum favorito ainda. Use a estrela ou Ctrl+D.",
                (_, _, 2) if s.d.recentes.is_empty() => "O que você copiar aparece aqui.",
                _ => "Esta fonte não tem nenhum caractere assim.",
            }
            .into(),
        );
    }
    grade(ui, e);
    detalhe(ui, e);
}

/// Refaz só o que aparece na grade.
fn grade(ui: &App, e: &E) {
    let s = e.borrow();
    let (col, lin) = (ui.get_colunas().max(1) as usize, ui.get_linhas_grade().max(1) as usize);
    let total = s.lista.len().div_ceil(col);
    let topo = (ui.get_topo().max(0) as usize).min(total.saturating_sub(lin));
    ui.set_topo(topo as i32);
    ui.set_total_linhas(total as i32);
    let ini = topo * col;
    let ver = &s.lista[ini.min(s.lista.len())..(ini + (lin + 1) * col).min(s.lista.len())];
    s.celulas.set_vec(ver.iter().map(|c| Celula { c: letra(*c).into(), nome: nomes::nome(*c).into() }).collect::<Vec<_>>());
    ui.set_escolhida(s.sel.and_then(|c| ver.iter().position(|x| *x == c)).map_or(-1, |p| p as i32));
}

fn detalhe(ui: &App, e: &E) {
    let s = e.borrow();
    let Some(c) = s.sel.and_then(char::from_u32) else {
        ui.set_letra("".into());
        ui.set_nome("Escolha um caractere".into());
        ui.set_dados(ModelRc::default());
        return;
    };
    let n = c as u32;
    let nome = nomes::nome(n);
    let f = dados::formas(c);
    ui.set_letra(c.to_string().into());
    ui.set_nome(if nome.is_empty() { f.codigo.as_str().into() } else { nome.as_str().into() });
    ui.set_favorito(s.d.favoritos.contains(&n));
    let v: Vec<Dado> = [("Unicode", f.codigo), ("Teclado", f.alt), ("HTML", f.html), ("UTF-8", f.utf8), ("UTF-16", f.utf16), ("Bloco", blocos::nome(n).to_string())]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(n, v)| Dado { nome: n.into(), valor: v.into() })
        .collect();
    ui.set_dados(ModelRc::new(VecModel::from(v)));
}

/// Lista ao lado: fontes ou blocos que passam no filtro.
fn lado(ui: &App, e: &E, refiltrar: bool) {
    let mut s = e.borrow_mut();
    let fontes = ui.get_aba_lado() == 0;
    if refiltrar {
        let q = nomes::chao(&ui.get_filtro());
        let tem = |ini: u32, fim: u32| {
            let a = s.cob.partition_point(|c| *c < ini);
            s.cob.get(a).is_some_and(|c| *c <= fim)
        };
        s.lado = if fontes {
            (0..s.fontes.len()).filter(|i| nomes::chao(&s.fontes[*i]).contains(&q)).collect()
        } else {
            // O primeiro é "Todos os blocos"; só entram os que a fonte tem.
            let todos = "todos os blocos".contains(&q).then_some(usize::MAX);
            let b = blocos::BLOCOS.iter().enumerate().filter(|(_, b)| tem(b.ini, b.fim) && nomes::chao(b.nome).contains(&q)).map(|(i, _)| i);
            todos.into_iter().chain(b).collect()
        };
    }
    let cabem = ui.get_cabem_lado().max(1) as usize;
    if refiltrar && ui.get_filtro().is_empty() {
        // Lista inteira: começa mostrando o que está escolhido.
        let p = s.lado.iter().position(|&i| if fontes { s.fontes[i] == s.d.fonte } else { s.bloco == Some(i) }).unwrap_or(0);
        ui.set_topo_lado(p.saturating_sub(cabem / 3) as i32);
    }
    let topo = (ui.get_topo_lado().max(0) as usize).min(s.lado.len().saturating_sub(cabem));
    ui.set_topo_lado(topo as i32);
    ui.set_total_lado(s.lado.len() as i32);
    let v: Vec<Linha> = s.lado.iter().enumerate().skip(topo).take(cabem + 1).map(|(p, &i)| {
        let (texto, detalhe, marcada) = if fontes {
            (s.fontes[i].clone(), String::new(), s.fontes[i] == s.d.fonte)
        } else if i == usize::MAX {
            ("Todos os blocos".into(), String::new(), s.bloco.is_none())
        } else {
            (blocos::BLOCOS[i].nome.into(), format!("{:04X}", blocos::BLOCOS[i].ini), s.bloco == Some(i))
        };
        Linha { texto: texto.into(), detalhe: detalhe.into(), marcada, posicao: p as i32 }
    }).collect();
    s.linhas.set_vec(v);
}

fn trocar_fonte(ui: &App, e: &E, nome: String) {
    let r = fontes::cobertura(&nome);
    let erro = r.as_ref().err().cloned();
    {
        let mut s = e.borrow_mut();
        s.cob = r.unwrap_or_default();
        if s.bloco.is_some_and(|b| !s.cob.iter().any(|c| blocos::indice(*c) == Some(b))) {
            s.bloco = None;
        }
        ui.set_fonte(nome.as_str().into());
        ui.set_fonte_nome(nome.as_str().into());
        s.d.fonte = nome;
        ui.set_bloco_nome(s.bloco.map_or("Todos os blocos", |b| blocos::BLOCOS[b].nome).into());
    }
    ui.set_topo(0);
    filtrar(ui, e);
    if let Some(m) = erro {
        avisar(ui, e, "Fonte não lida", &m, true);
    }
}

fn escolher_lado(ui: &App, e: &E, pos: usize) {
    let Some(i) = e.borrow().lado.get(pos).copied() else { return };
    if ui.get_aba_lado() == 0 {
        let nome = e.borrow().fontes[i].clone();
        trocar_fonte(ui, e, nome);
        gravar(ui, e);
    } else {
        let b = (i != usize::MAX).then_some(i);
        e.borrow_mut().bloco = b;
        ui.set_bloco_nome(b.map_or("Todos os blocos", |b| blocos::BLOCOS[b].nome).into());
        ui.set_vista(0);
        ui.set_topo(0);
        filtrar(ui, e);
    }
    lado(ui, e, false);
}

fn andar_lado(ui: &App, e: &E, d: i32) {
    let (n, atual) = {
        let s = e.borrow();
        let fontes = ui.get_aba_lado() == 0;
        (s.lado.len(), s.lado.iter().position(|&i| if fontes { s.fontes[i] == s.d.fonte } else if i == usize::MAX { s.bloco.is_none() } else { s.bloco == Some(i) }))
    };
    if n == 0 {
        return;
    }
    let p = (atual.map_or(0, |a| a as i64 + d as i64)).clamp(0, n as i64 - 1) as usize;
    let (topo, cabem) = (ui.get_topo_lado().max(0) as usize, ui.get_cabem_lado().max(1) as usize);
    ui.set_topo_lado(if p < topo { p } else if p >= topo + cabem { p + 1 - cabem } else { topo } as i32);
    escolher_lado(ui, e, p);
}

/// Posição nova na grade, sem sair da lista.
fn passo(atual: usize, total: usize, col: usize, dx: i32, dy: i32) -> usize {
    let p = atual as i64 + dx as i64 + dy as i64 * col as i64;
    p.clamp(0, total as i64 - 1) as usize
}

fn andar(ui: &App, e: &E, dx: i32, dy: i32) {
    {
        let mut s = e.borrow_mut();
        if s.lista.is_empty() {
            return;
        }
        let (col, lin) = (ui.get_colunas().max(1) as usize, ui.get_linhas_grade().max(1) as usize);
        let atual = s.sel.and_then(|c| s.lista.iter().position(|x| *x == c)).unwrap_or(0);
        let p = passo(atual, s.lista.len(), col, dx, dy);
        s.sel = Some(s.lista[p]);
        let (l, topo) = (p / col, ui.get_topo().max(0) as usize);
        ui.set_topo(if l < topo { l } else if l >= topo + lin { l + 1 - lin } else { topo } as i32);
    }
    grade(ui, e);
    detalhe(ui, e);
}

fn escolher_na_grade(ui: &App, e: &E, i: i32) {
    let p = ui.get_topo().max(0) as usize * ui.get_colunas().max(1) as usize + i.max(0) as usize;
    let Some(c) = e.borrow().lista.get(p).copied() else { return };
    e.borrow_mut().sel = Some(c);
    ui.set_escolhida(i);
    detalhe(ui, e);
}

/// Junta o caractere ao campo de cópia e aos recentes.
fn usar(ui: &App, e: &E) {
    let Some(c) = e.borrow().sel else { return };
    ui.set_texto(format!("{}{}", ui.get_texto(), letra(c)).into());
    e.borrow_mut().d.usar(c);
    gravar(ui, e);
}

fn copiar(ui: &App, e: &E, t: &str) {
    if t.is_empty() {
        return;
    }
    // Em teste a área de transferência do dono não é tocada.
    let r = if fluent::em_teste() { Ok(()) } else { arboard::Clipboard::new().and_then(|mut c| c.set_text(t)) };
    if let Err(m) = r {
        return avisar(ui, e, "Não copiado", &format!("Outro programa está usando a área de transferência ({m})."), true);
    }
    // Só o próprio caractere entra nos recentes, não o código dele.
    let c = e.borrow().sel;
    if let Some(c) = c.filter(|c| letra(*c) == t) {
        e.borrow_mut().d.usar(c);
        gravar(ui, e);
        if ui.get_vista() == 2 {
            filtrar(ui, e);
        }
    }
    let curto: String = t.chars().take(24).collect();
    avisar(ui, e, "Copiado", &if curto.len() < t.len() { format!("{curto}…") } else { curto }, false);
}

fn main() -> Result<(), slint::PlatformError> {
    let d = Dados::ler();
    let ui = App::new()?;
    fluent::maktub!(ui);
    let e: E = Rc::new(RefCell::new(Estado {
        fontes: fontes::listar(),
        cob: vec![],
        lista: vec![],
        sel: Some('A' as u32),
        bloco: None,
        celulas: Rc::new(VecModel::default()),
        linhas: Rc::new(VecModel::default()),
        lado: vec![],
        aviso: Timer::default(),
        d,
    }));
    ui.set_celulas(ModelRc::from(e.borrow().celulas.clone() as Rc<dyn Model<Data = Celula>>));
    ui.set_linhas(ModelRc::from(e.borrow().linhas.clone() as Rc<dyn Model<Data = Linha>>));
    ui.set_conjuntos(ModelRc::new(VecModel::from(fontes::CONJUNTOS.iter().map(|c| c.0.into()).collect::<Vec<slint::SharedString>>())));
    ui.set_conjunto(fontes::CONJUNTOS.iter().position(|c| c.1 == e.borrow().d.conjunto).unwrap_or(0) as i32);

    macro_rules! liga {
        ($sinal:ident, |$ui:ident, $e:ident $(, $a:ident)*| $corpo:expr) => {{
            let (w, $e) = (ui.as_weak(), e.clone());
            ui.$sinal(move |$($a),*| {
                let Some($ui) = w.upgrade() else { return };
                let ($ui, $e) = (&$ui, &$e);
                $corpo
            });
        }};
    }
    liga!(on_grade_mudou, |ui, e| grade(ui, e));
    liga!(on_filtrar, |ui, e| {
        ui.set_topo(0);
        filtrar(ui, e)
    });
    liga!(on_lado_mudou, |ui, e| lado(ui, e, false));
    liga!(on_lado_trocou, |ui, e| lado(ui, e, true));
    liga!(on_lado_escolheu, |ui, e, i| escolher_lado(ui, e, i.max(0) as usize));
    liga!(on_lado_andar, |ui, e, d| andar_lado(ui, e, d));
    liga!(on_escolheu, |ui, e, i| escolher_na_grade(ui, e, i));
    liga!(on_usou, |ui, e, i| {
        escolher_na_grade(ui, e, i);
        usar(ui, e)
    });
    liga!(on_andou, |ui, e, x, y| andar(ui, e, x, y));
    liga!(on_usar, |ui, e| usar(ui, e));
    liga!(on_copiar, |ui, e, t| copiar(ui, e, &t));
    liga!(on_favoritar, |ui, e| {
        let c = e.borrow().sel;
        if let Some(c) = c {
            let ficou = e.borrow_mut().d.favoritar(c);
            gravar(ui, e);
            ui.set_favorito(ficou);
            if ui.get_vista() == 1 {
                filtrar(ui, e);
            }
        }
    });
    liga!(on_abrir_fontes, |ui, e| {
        if let Err(m) = fontes::abrir_ajustes() {
            avisar(ui, e, "Fontes", &m, true);
        }
    });

    let fonte = {
        let s = e.borrow();
        [s.d.fonte.as_str(), "Segoe UI", "Arial"].into_iter().find(|f| s.fontes.iter().any(|x| x == f)).map(String::from).or_else(|| s.fontes.first().cloned())
    };
    match fonte {
        Some(f) => trocar_fonte(&ui, &e, f),
        None => avisar(&ui, &e, "Nenhuma fonte", "O Windows não informou nenhuma fonte instalada.", true),
    }
    lado(&ui, &e, true);
    ui.invoke_focar_grade();

    // Os nomes para a busca (dezenas de milhares) são montados fora da tela.
    let w = ui.as_weak();
    std::thread::spawn(move || {
        nomes::indice();
        NOMES_PRONTOS.store(true, Ordering::Release);
        let _ = w.upgrade_in_event_loop(|ui| {
            if !ui.get_busca().is_empty() {
                ui.invoke_filtrar();
            }
        });
    });
    fluent::run(&ui, fluent::Backdrop::Mica)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escolhe_o_que_mostrar() {
        let cob: Vec<u32> = (0x20..0x180).collect();
        let latim1 = blocos::indice(0xE7);
        assert_eq!(escolher(&cob, None, None, &Pedido::Tudo).len(), cob.len());
        assert_eq!(escolher(&cob, None, latim1, &Pedido::Tudo).first(), Some(&0x80));
        assert_eq!(escolher(&cob, None, latim1, &Pedido::Codigo(65)), [65]);
        assert!(escolher(&cob, None, None, &Pedido::Letra(0x3A9)).is_empty());
        // Favoritos ficam na ordem da pessoa.
        assert_eq!(escolher(&cob, Some(vec![90, 65]), None, &Pedido::Tudo), [90, 65]);
        let nome = nomes::chao(&nomes::nome(0xE7));
        let r = escolher(&cob, None, None, &Pedido::Palavras(nome.split_whitespace().map(String::from).collect(), Some(0x41)));
        assert!(r[0] == 0x41 && r.contains(&0xE7), "{r:?}");
    }

    #[test]
    fn anda_sem_sair_da_grade() {
        assert_eq!(passo(0, 100, 10, -1, 0), 0);
        assert_eq!(passo(5, 100, 10, 0, 1), 15);
        assert_eq!(passo(95, 100, 10, 0, 3), 99);
        assert_eq!(passo(50, 100, 10, 1_000_000, 0), 99);
    }
}
