//! O que o app espera de um scanner, sem saber se ele é de verdade (`wia.rs`) ou inventado
//! (`simulado.rs`): o que ele oferece, o que a pessoa escolheu e os erros em português.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, PartialEq, Debug)]
pub struct Achado {
    pub id: String,
    pub nome: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Origem {
    #[default]
    Mesa,
    Alimentador,
    Automatica,
}
impl Origem {
    pub fn nome(self) -> &'static str {
        ["Mesa (vidro)", "Alimentador de folhas", "Automática"][self as usize]
    }
}

/// Modo de cor; o número é o valor do WIA (`WIA_IPA_DATATYPE`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ModoCor {
    Cores,
    Cinza,
    PretoEBranco,
    Automatico,
}
impl ModoCor {
    pub const TODOS: [ModoCor; 4] = [ModoCor::Cores, ModoCor::Cinza, ModoCor::PretoEBranco, ModoCor::Automatico];
    pub fn nome(self) -> &'static str {
        ["Cores", "Tons de cinza", "Preto e branco", "O aparelho decide"][self as usize]
    }
    pub fn wia(self) -> i32 {
        [3, 2, 0, 100][self as usize]
    }
}

/// Valores que uma propriedade do aparelho aceita (`WIA_PROP_VALID_VALUES`).
#[derive(Clone, PartialEq, Debug)]
pub enum Valores {
    Nenhum,
    Lista(Vec<i32>),
    Faixa { min: i32, max: i32, passo: i32, padrao: i32 },
    Sinais(i32),
}
impl Valores {
    /// Lê o que o driver declarou: lista = [quantos, padrão, valores...]; faixa = [mínimo, padrão,
    /// máximo, passo]; sinais = [padrão, aceitos]. Vem do driver: nada aqui confia nos números.
    pub fn novo(tipo: u32, v: &[i32]) -> Valores {
        const FAIXA: u32 = 0x10;
        const LISTA: u32 = 0x20;
        const SINAIS: u32 = 0x40;
        if tipo & LISTA != 0 && v.len() > 2 {
            Valores::Lista(v[2..].to_vec())
        } else if tipo & FAIXA != 0 && v.len() >= 4 && v[0] <= v[2] {
            Valores::Faixa { min: v[0], max: v[2], passo: v[3].max(1), padrao: v[1].clamp(v[0], v[2]) }
        } else if tipo & SINAIS != 0 && v.len() >= 2 {
            Valores::Sinais(v[1])
        } else {
            Valores::Nenhum
        }
    }
    pub fn aceita(&self, x: i32) -> bool {
        match self {
            Valores::Nenhum => false,
            Valores::Lista(l) => l.contains(&x),
            Valores::Faixa { min, max, passo, .. } => (*min..=*max).contains(&x) && (x as i64 - *min as i64) % *passo as i64 == 0,
            Valores::Sinais(s) => x & !s == 0,
        }
    }
    /// O valor aceito mais perto do pedido.
    pub fn perto(&self, x: i32) -> Option<i32> {
        match self {
            Valores::Lista(l) => l.iter().copied().min_by_key(|v| (*v as i64 - x as i64).abs()),
            Valores::Faixa { min, max, passo, .. } => {
                let (min, passo) = (*min as i64, *passo as i64);
                let n = ((x as i64).clamp(min, *max as i64) - min + passo / 2) / passo;
                let v = min + n * passo;
                Some(if v > *max as i64 { v - passo } else { v } as i32)
            }
            _ => None,
        }
    }
}

/// As resoluções a mostrar: a lista do aparelho ou, se ele aceita uma faixa, as de costume.
pub fn resolucoes(x: &Valores, y: &Valores) -> Vec<i32> {
    const COSTUME: [i32; 11] = [75, 100, 150, 200, 240, 300, 400, 600, 1200, 2400, 4800];
    let mut v: Vec<i32> = match x {
        Valores::Lista(l) => l.clone(),
        Valores::Faixa { min, max, .. } => {
            let mut v: Vec<i32> = COSTUME.into_iter().filter(|r| x.aceita(*r)).collect();
            if v.is_empty() {
                v = [*min, *max].into_iter().filter_map(|r| x.perto(r)).collect();
            }
            v
        }
        _ => vec![],
    };
    // As duas direções iguais: sem isso a página sai esticada.
    if !matches!(y, Valores::Nenhum) && v.iter().any(|r| y.aceita(*r)) {
        v.retain(|r| y.aceita(*r));
    }
    v.retain(|r| (10..=20_000).contains(r));
    v.sort_unstable();
    v.dedup();
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Faixa {
    pub min: i32,
    pub max: i32,
    pub passo: i32,
    pub padrao: i32,
}
impl Faixa {
    pub fn de(v: &Valores) -> Option<Faixa> {
        match v {
            Valores::Faixa { min, max, passo, padrao } if min < max => Some(Faixa { min: *min, max: *max, passo: *passo, padrao: *padrao }),
            _ => None,
        }
    }
    pub fn arruma(self, v: i32) -> i32 {
        Valores::Faixa { min: self.min, max: self.max, passo: self.passo, padrao: self.padrao }.perto(v).unwrap_or(self.padrao)
    }
}

/// Tamanho de papel no alimentador. Medidas em mm (0 = o aparelho decide).
#[derive(Clone, PartialEq, Debug)]
pub struct Papel {
    /// O número do WIA (`WIA_IPS_PAGE_SIZE`); `None` = pela área da digitalização.
    pub codigo: Option<i32>,
    pub nome: &'static str,
    pub w: f32,
    pub h: f32,
}

/// (código do WIA, nome, largura, altura), na ordem em que aparecem.
const PAPEIS: [(i32, &str, f32, f32); 17] = [
    (100, "Detectar o tamanho", 0., 0.),
    (0, "A4", 210., 297.),
    (1, "Carta", 215.9, 279.4),
    (3, "Ofício (Legal)", 215.9, 355.6),
    (11, "A5", 148., 210.),
    (12, "A6", 105., 148.),
    (10, "A3", 297., 420.),
    (4, "Tabloide", 279.4, 431.8),
    (5, "Statement (meia carta)", 139.7, 215.9),
    (21, "B4 (ISO)", 250., 353.),
    (22, "B5 (ISO)", 176., 250.),
    (43, "B4 (JIS)", 257., 364.),
    (44, "B5 (JIS)", 182., 257.),
    (45, "B6 (JIS)", 128., 182.),
    (13, "A7", 74., 105.),
    (14, "A8", 52., 74.),
    (6, "Cartão de visita", 90., 55.),
];
pub const TUDO: &str = "Tamanho máximo";

/// Os papéis que o aparelho diz aceitar. Sem lista dele, os comuns que cabem na largura dele.
pub fn papeis(v: &Valores, maximo: Option<(f32, f32)>) -> Vec<Papel> {
    let mut r: Vec<Papel> = match v {
        Valores::Lista(l) => {
            PAPEIS.iter().filter(|p| l.contains(&p.0)).map(|p| Papel { codigo: Some(p.0), nome: p.1, w: p.2, h: p.3 }).collect()
        }
        _ => vec![],
    };
    if let (true, Some((w, h))) = (r.is_empty(), maximo) {
        let cabe = |p: &&(i32, &str, f32, f32)| p.2 > 0. && p.2 <= w * 25.4 + 1. && p.3 <= h * 25.4 + 1.;
        r = PAPEIS.iter().filter(|p| [0, 1, 3, 11].contains(&p.0)).filter(cabe).map(|p| Papel { codigo: None, nome: p.1, w: p.2, h: p.3 }).collect();
    }
    if let (false, Some((w, h))) = (r.is_empty(), maximo) {
        r.push(Papel { codigo: None, nome: TUDO, w: w * 25.4, h: h * 25.4 });
    }
    r
}

/// O que uma origem oferece. Lista vazia ou `None` = o aparelho não deixa escolher, e a tela não mostra.
#[derive(Clone, PartialEq, Debug)]
pub struct Fonte {
    pub origem: Origem,
    pub modos: Vec<ModoCor>,
    pub dpis: Vec<i32>,
    pub brilho: Option<Faixa>,
    pub contraste: Option<Faixa>,
    pub papeis: Vec<Papel>,
    pub duplex: bool,
    /// Maior área, em polegadas.
    pub maximo: Option<(f32, f32)>,
}

/// O que a pessoa escolheu para um aparelho; fica guardado.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Escolhas {
    pub origem: Origem,
    pub modo: Option<ModoCor>,
    pub dpi: Option<i32>,
    pub brilho: Option<i32>,
    pub contraste: Option<i32>,
    pub papel: Option<String>,
    pub duplex: bool,
}
impl Escolhas {
    /// Ajusta ao que a origem aceita. Devolve o índice dela; `None` se não há nenhuma.
    pub fn arruma(&mut self, fontes: &[Fonte]) -> Option<usize> {
        let i = fontes.iter().position(|f| f.origem == self.origem).unwrap_or(0);
        let f = fontes.get(i)?;
        self.origem = f.origem;
        self.modo = self.modo.filter(|m| f.modos.contains(m)).or(f.modos.first().copied());
        let quer = self.dpi.unwrap_or(300) as i64;
        self.dpi = f.dpis.iter().copied().min_by_key(|d| (*d as i64 - quer).abs());
        self.brilho = f.brilho.map(|b| b.arruma(self.brilho.unwrap_or(b.padrao)));
        self.contraste = f.contraste.map(|b| b.arruma(self.contraste.unwrap_or(b.padrao)));
        self.papel = self.papel.take().filter(|n| f.papeis.iter().any(|p| p.nome == n)).or(f.papeis.first().map(|p| p.nome.into()));
        self.duplex &= f.duplex;
        Some(i)
    }
    pub fn papel<'a>(&self, f: &'a Fonte) -> Option<&'a Papel> {
        f.papeis.iter().find(|p| Some(p.nome) == self.papel.as_deref())
    }
}

/// Uma digitalização pronta para mandar ao aparelho.
#[derive(Clone, PartialEq, Debug)]
pub struct Pedido {
    pub aparelho: String,
    pub origem: Origem,
    pub modo: Option<ModoCor>,
    pub dpi: Option<i32>,
    pub brilho: Option<i32>,
    pub contraste: Option<i32>,
    pub papel: Option<Papel>,
    pub duplex: bool,
    /// Em polegadas: x, y, largura, altura.
    pub area: Option<[f32; 4]>,
    pub previa: bool,
    /// Só uma folha (digitalizar de novo no alimentador).
    pub uma: bool,
}
impl Pedido {
    pub fn novo(aparelho: &str, f: &Fonte, e: &Escolhas, area: Option<[f32; 4]>) -> Pedido {
        // A mesa inteira também é pedida: o driver pode ter ficado com outra área.
        let toda = f.maximo.map(|(w, h)| [0., 0., w, h]);
        Pedido {
            aparelho: aparelho.into(),
            origem: f.origem,
            modo: e.modo,
            dpi: e.dpi,
            brilho: e.brilho,
            contraste: e.contraste,
            papel: e.papel(f).cloned(),
            duplex: e.duplex && f.duplex,
            area: if f.origem == Origem::Mesa { area.or(toda) } else { None },
            previa: false,
            uma: false,
        }
    }
    /// Prévia: a mesa inteira na menor resolução que ainda dá para enxergar.
    pub fn previa(aparelho: &str, f: &Fonte, e: &Escolhas) -> Pedido {
        let dpi = f.dpis.iter().copied().find(|d| *d >= 75).or(f.dpis.last().copied());
        Pedido { dpi, previa: true, ..Pedido::novo(aparelho, f, e, None) }
    }
    /// Pontos que a página deve ter, quando dá para saber.
    pub fn pontos(&self) -> Option<(u32, u32)> {
        let d = self.dpi? as f32;
        let (w, h) = match (&self.papel, self.area) {
            (_, Some([_, _, w, h])) => (w, h),
            (Some(p), _) if p.w > 0. => (p.w / 25.4, p.h / 25.4),
            _ => return None,
        };
        Some(((w * d).round().max(1.) as u32, (h * d).round().max(1.) as u32))
    }
    /// Recusa antes de o aparelho trabalhar à toa.
    pub fn confere(&self) -> Result<(), Falha> {
        let Some((w, h)) = self.pontos() else { return Ok(()) };
        let canais = if matches!(self.modo, Some(ModoCor::Cinza | ModoCor::PretoEBranco)) { 1 } else { 3 };
        crate::folha::cabe(w, h, canais).map(|_| ()).map_err(|e| Falha::nova("Resolução alta demais para esta área", &e))
    }
}

/// Erro para mostrar: o que houve e o que fazer.
#[derive(Clone, PartialEq, Debug)]
pub struct Falha {
    pub titulo: String,
    pub texto: String,
    /// A pessoa cancelou: não é erro.
    pub cancelou: bool,
}
impl Falha {
    pub fn nova(titulo: &str, texto: &str) -> Falha {
        Falha { titulo: titulo.into(), texto: texto.into(), cancelou: false }
    }
    pub fn cancelada() -> Falha {
        Falha { cancelou: true, ..Falha::nova("Digitalização cancelada", "") }
    }
    /// Os códigos `WIA_ERROR_*` e os do COM que aparecem quando o aparelho some.
    pub fn do_codigo(c: u32, detalhe: &str) -> Falha {
        let (t, x) = match c {
            0x8021_0002 => ("O papel prendeu", "Abra o alimentador, tire a folha presa com cuidado e tente de novo."),
            0x8021_0003 => ("O alimentador está sem papel", "Ponha as folhas no alimentador ou escolha a mesa como origem."),
            0x8021_0004 => ("Problema com o papel", "Confira se as folhas estão retas e bem encaixadas no alimentador."),
            0x8021_0005 => ("O scanner está desligado", "Ligue o aparelho, confira o cabo ou a rede e procure de novo."),
            0x8021_0006 => ("O scanner está ocupado", "Outro programa ou outra pessoa está usando. Espere terminar e tente de novo."),
            0x8021_0007 => ("O scanner ainda está aquecendo", "Espere um pouco e tente de novo."),
            0x8021_0008 => ("O scanner precisa de atenção", "Veja se ele está ligado, conectado e sem aviso no visor."),
            0x8021_0009 => ("O scanner foi retirado", "Conecte o aparelho e procure de novo."),
            0x8021_000A => ("O scanner parou de responder", "Confira o cabo ou a rede, desligue e ligue o aparelho e tente de novo."),
            0x8021_000C => ("Há um ajuste errado no aparelho", "Confira o que aparece no visor do scanner."),
            0x8021_000D => ("O scanner está travado", "Solte a trava de transporte do aparelho e tente de novo."),
            0x8021_000E | 0x8021_000F => ("O driver do scanner falhou", "Desligue e ligue o aparelho. Se continuar, instale o driver mais novo do fabricante."),
            0x8021_0010 => ("A tampa está aberta", "Feche a tampa do scanner e tente de novo."),
            0x8021_0011 => ("A lâmpada do scanner está apagada", "Desligue e ligue o aparelho e tente de novo."),
            0x8021_0013 => ("O scanner da rede não aceitou", "Outra pessoa pode estar usando. Tente de novo daqui a pouco."),
            0x8021_0014 => ("Entraram duas folhas juntas", "Separe as folhas, ponha de novo no alimentador e continue."),
            0x8021_0015 => ("Nenhum scanner disponível", "O Windows não encontra mais o aparelho. Ligue e procure de novo."),
            0x8007_0005 => ("O Windows não deixou usar o scanner", "Outro programa pode estar com ele, ou falta permissão."),
            0x8007_0070 => ("O disco está cheio", "Libere espaço e tente de novo."),
            0x8007_000E => ("Faltou memória", "Feche outros programas ou use uma resolução menor."),
            0x800706BA | 0x800706BE | 0x80010108 => {
                ("O serviço de scanner do Windows parou", "Feche e abra o app. Se continuar, reinicie o computador.")
            }
            _ => return Falha::nova("O scanner não conseguiu digitalizar", &format!("{} (código {c:#010x})", detalhe.trim())),
        };
        Falha::nova(t, x)
    }
}

pub const SEM_PAPEL: u32 = 0x8021_0003;

pub enum Evento {
    /// Folha que está saindo (a partir de 1) e quanto dela já veio, de 0 a 1.
    Anda(u32, f32),
    Estado(&'static str),
    /// Um BMP inteiro na pasta de trabalho. Quem recebe apaga.
    Folha(PathBuf),
}
/// Pode ser chamado de qualquer thread.
pub type Sinal = Arc<dyn Fn(Evento) + Send + Sync>;

#[derive(Clone, Default)]
pub struct Parada(Arc<AtomicBool>);
impl Parada {
    pub fn para(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn parou(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Tudo aqui demora: chame fora da interface.
pub trait Aparelho: Send + Sync {
    fn lista(&self) -> Result<Vec<Achado>, Falha>;
    fn fontes(&self, id: &str) -> Result<Vec<Fonte>, Falha>;
    /// As folhas chegam por `sinal`. `Ok` = terminou; no alimentador, acabaram as folhas.
    fn digitaliza(&self, p: &Pedido, pasta: &Path, parada: &Parada, sinal: &Sinal) -> Result<(), Falha>;
}

/// O de verdade ou, em teste, sempre o inventado.
pub fn escolhe() -> Arc<dyn Aparelho> {
    if crate::sistema::protegido() { Arc::new(crate::simulado::Simulado::do_ambiente()) } else { Arc::new(crate::wia::Wia) }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn fonte(origem: Origem) -> Fonte {
        Fonte {
            origem,
            modos: vec![ModoCor::Cores, ModoCor::Cinza],
            dpis: vec![75, 150, 300, 600],
            brilho: Some(Faixa { min: -100, max: 100, passo: 10, padrao: 0 }),
            contraste: None,
            papeis: if origem == Origem::Alimentador { papeis(&Valores::Lista(vec![0, 1, 100]), Some((8.5, 14.))) } else { vec![] },
            duplex: origem == Origem::Alimentador,
            maximo: Some((8.5, 11.7)),
        }
    }

    #[test]
    fn valores_que_o_driver_declara() {
        let l = Valores::novo(0x20 | 3, &[3, 300, 100, 300, 600]);
        assert_eq!(l, Valores::Lista(vec![100, 300, 600]));
        assert_eq!((l.perto(290), l.aceita(200)), (Some(300), false));
        let f = Valores::novo(0x10, &[-1000, 0, 1000, 25]);
        assert_eq!((f.aceita(25), f.aceita(26), f.perto(13), f.perto(99_999), f.perto(-12)), (true, false, Some(25), Some(1000), Some(0)));
        // passo que não chega no máximo, passo 0, extremos do i32
        assert_eq!(Valores::novo(0x10, &[0, 0, 10, 4]).perto(10), Some(8));
        assert_eq!(Valores::novo(0x10, &[0, 0, 10, 0]).perto(7), Some(7));
        let e = Valores::novo(0x10, &[i32::MIN, 0, i32::MAX, i32::MAX]);
        assert!(e.perto(i32::MAX).is_some() && !e.aceita(5));
        assert!(Valores::novo(0x40, &[32, 4 | 32]).aceita(4) && !Valores::novo(0x40, &[32, 32]).aceita(4));
        for (t, v) in [(0x20, &[][..]), (0x20, &[0, 0]), (0x10, &[1, 2, 3]), (0x10, &[9, 0, 1, 1]), (0x40, &[1]), (8, &[1, 2, 3, 4])] {
            assert_eq!(Valores::novo(t, v), Valores::Nenhum);
        }
    }

    #[test]
    fn resolucoes_para_mostrar() {
        let faixa = |a, b, p| Valores::Faixa { min: a, max: b, passo: p, padrao: a };
        assert_eq!(resolucoes(&faixa(75, 600, 1), &faixa(75, 600, 1)), [75, 100, 150, 200, 240, 300, 400, 600]);
        assert_eq!(resolucoes(&faixa(75, 1200, 75), &Valores::Nenhum), [75, 150, 300, 600, 1200]);
        assert_eq!(resolucoes(&faixa(203, 210, 1), &Valores::Nenhum), [203, 210]);
        assert_eq!(resolucoes(&Valores::Lista(vec![600, 0, 300, 300, -1, 150]), &Valores::Lista(vec![300, 600])), [300, 600]);
        assert!(resolucoes(&Valores::Nenhum, &Valores::Nenhum).is_empty());
    }

    #[test]
    fn papel_do_aparelho_ou_o_que_cabe() {
        let n = |v: Vec<Papel>| v.iter().map(|p| p.nome).collect::<Vec<_>>();
        assert_eq!(n(papeis(&Valores::Lista(vec![0, 2, 11, 999, 100]), None)), ["Detectar o tamanho", "A4", "A5"]);
        let v = papeis(&Valores::Nenhum, Some((8.5, 11.7)));
        assert!(v.iter().all(|p| p.codigo.is_none()));
        assert_eq!(n(v), ["A4", "Carta", "A5", TUDO]);
        assert!(papeis(&Valores::Nenhum, None).is_empty());
    }

    #[test]
    fn escolhas_se_ajustam() {
        let fontes = [fonte(Origem::Mesa), fonte(Origem::Alimentador)];
        let mut e = Escolhas { dpi: Some(1200), brilho: Some(44), contraste: Some(5), duplex: true, modo: Some(ModoCor::PretoEBranco), ..Default::default() };
        assert_eq!(e.arruma(&fontes), Some(0));
        assert_eq!((e.dpi, e.brilho, e.contraste, e.duplex, e.modo, e.papel.clone()), (Some(600), Some(40), None, false, Some(ModoCor::Cores), None));
        e.origem = Origem::Alimentador;
        e.duplex = true;
        assert_eq!(e.arruma(&fontes), Some(1));
        assert!(e.duplex && e.papel(&fontes[1]).unwrap().codigo == Some(100));
        e.origem = Origem::Automatica;
        assert_eq!((e.arruma(&fontes), e.origem), (Some(0), Origem::Mesa));
        assert_eq!(e.arruma(&[]), None);
    }

    #[test]
    fn pedidos() {
        let f = fonte(Origem::Mesa);
        let mut e = Escolhas::default();
        e.arruma(std::slice::from_ref(&f));
        let p = Pedido::novo("x", &f, &e, Some([1., 1., 2., 3.]));
        assert_eq!(p.pontos(), Some((600, 900)));
        let v = Pedido::previa("x", &f, &e);
        assert_eq!((v.dpi, v.area, v.previa), (Some(75), Some([0., 0., 8.5, 11.7]), true));
        assert!(p.confere().is_ok());
        assert!(Pedido { dpi: Some(4800), ..v }.confere().is_err());
        let a = fonte(Origem::Alimentador);
        e.papel = Some("A4".into());
        let p = Pedido::novo("x", &a, &e, Some([1., 1., 2., 3.]));
        assert_eq!((p.area, p.pontos()), (None, Some((2480, 3508))));
    }

    #[test]
    fn todo_erro_tem_texto() {
        for c in 0x8021_0001..=0x8021_0016 {
            let f = Falha::do_codigo(c, "detalhe do Windows");
            assert!(!f.titulo.is_empty() && !f.texto.is_empty() && !f.cancelou);
        }
        assert!(Falha::do_codigo(0x8021_0002, "").titulo.contains("prendeu"));
        assert!(Falha::do_codigo(0x8000_4005, "Erro não especificado").texto.contains("0x80004005"));
    }
}
