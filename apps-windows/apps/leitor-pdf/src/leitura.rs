//! Quem lê o documento por dentro (texto, links, sumário), numa thread só dele: a janela abre sem
//! esperar por isto, e a busca anda página por página, com progresso e podendo parar.

use crate::desenho::{Falha, Tipo};
use crate::folha::{ItemSumario, Link, Procura, Texto};
use crate::pdf::doc::{Doc, Erro};
use crate::pdf::{extras, texto};
use crate::xps::Xps;
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

/// Tamanho máximo de um trecho copiado, em letras.
const MAX_COPIA: usize = 20_000_000;

/// Uma página lida.
#[derive(Debug, Default)]
pub struct FolhaLida {
    pub texto: Texto,
    pub links: Vec<Link>,
}

#[derive(Debug, Default)]
pub struct Info {
    pub paginas: usize,
    pub sumario: Vec<ItemSumario>,
    pub propriedades: Vec<(&'static str, String)>,
    pub copiar: bool,
    pub imprimir: bool,
}

pub enum Livro {
    Pdf(Box<Doc>),
    Xps(Box<Xps>),
}

impl Livro {
    pub fn abre(b: Arc<Vec<u8>>, tipo: Tipo, senha: &str) -> Result<(Livro, Info), Falha> {
        match tipo {
            Tipo::Pdf => {
                let d = Doc::abre(b, senha).map_err(|e| match e {
                    Erro::Senha => Falha::Senha,
                    Erro::Ruim(s) => Falha::Ruim(s),
                })?;
                let p = d.cripto.as_ref().map(|c| c.permissoes).unwrap_or_default();
                let i = Info { paginas: d.pags.len(), sumario: extras::sumario(&d), propriedades: extras::propriedades(&d), copiar: p.copiar, imprimir: p.imprimir };
                Ok((Livro::Pdf(Box::new(d)), i))
            }
            Tipo::Xps => {
                let b = Arc::try_unwrap(b).unwrap_or_else(|b| (*b).clone());
                let x = Xps::abre(b).map_err(Falha::Ruim)?;
                let i = Info { paginas: x.paginas(), sumario: x.sumario(), propriedades: x.propriedades(), copiar: true, imprimir: true };
                Ok((Livro::Xps(Box::new(x)), i))
            }
        }
    }
    pub fn folha(&self, i: usize) -> FolhaLida {
        match self {
            Livro::Pdf(d) => d.pags.get(i).map(|p| FolhaLida { texto: texto::le(d, p), links: extras::links(d, p) }).unwrap_or_default(),
            Livro::Xps(x) => x.pagina(i).map(|(texto, links)| FolhaLida { texto, links }).unwrap_or_default(),
        }
    }
    fn total(&self) -> usize {
        match self {
            Livro::Pdf(d) => d.pags.len(),
            Livro::Xps(x) => x.paginas(),
        }
    }
}

pub struct Busca {
    pub id: u64,
    pub o_que: Procura,
    /// Começa na página que a pessoa está vendo e dá a volta.
    pub de: usize,
}

enum Ordem {
    Abre { ger: u64, b: Arc<Vec<u8>>, tipo: Tipo, senha: String },
    Fecha,
    Busca(Busca),
    ParaBusca,
    Copia { de: (usize, usize), ate: (usize, usize) },
}

pub enum Aviso {
    Aberto { ger: u64, r: Result<Info, Falha> },
    Pagina { ger: u64, pag: usize, f: Arc<FolhaLida> },
    Achados { id: u64, pag: usize, v: Vec<(usize, usize)> },
    /// `com_texto`: alguma página tinha letras; `sem_mapa`: havia letras que o arquivo não diz quais são.
    Andou { id: u64, feitas: usize, total: usize, com_texto: bool, sem_mapa: bool },
    Copiado(String),
}

#[derive(Default)]
struct Fila {
    ordens: VecDeque<Ordem>,
    quer: Vec<usize>,
}

#[derive(Clone)]
pub struct Leitor(Arc<(Mutex<Fila>, Condvar)>);

impl Leitor {
    pub fn novo(avisa: impl Fn(Aviso) + Send + 'static) -> Leitor {
        let l = Leitor(Default::default());
        let eu = l.clone();
        let _ = std::thread::Builder::new().name("leitura".into()).stack_size(16 << 20).spawn(move || eu.trabalha(avisa));
        l
    }
    fn fila(&self) -> MutexGuard<'_, Fila> {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn poe(&self, o: Ordem) {
        let mut f = self.fila();
        if matches!(o, Ordem::Abre { .. } | Ordem::Fecha) {
            f.quer.clear();
            f.ordens.clear();
        }
        if matches!(o, Ordem::Busca(_) | Ordem::ParaBusca) {
            f.ordens.retain(|o| !matches!(o, Ordem::Busca(_)));
        }
        f.ordens.push_back(o);
        self.0.1.notify_one();
    }
    pub fn abre(&self, ger: u64, b: Arc<Vec<u8>>, tipo: Tipo, senha: String) {
        self.poe(Ordem::Abre { ger, b, tipo, senha });
    }
    pub fn fecha(&self) {
        self.poe(Ordem::Fecha);
    }
    pub fn busca(&self, b: Busca) {
        self.poe(Ordem::Busca(b));
    }
    pub fn para_busca(&self) {
        self.poe(Ordem::ParaBusca);
    }
    pub fn copia(&self, de: (usize, usize), ate: (usize, usize)) {
        self.poe(Ordem::Copia { de, ate });
    }
    pub fn quer(&self, v: Vec<usize>) {
        self.fila().quer = v;
        self.0.1.notify_one();
    }

    fn trabalha(self, avisa: impl Fn(Aviso)) {
        let mut livro: Option<(u64, Livro)> = None;
        // As últimas páginas lidas: rolar para trás ou repetir a busca não lê tudo de novo.
        let mut lidas: VecDeque<(usize, Arc<FolhaLida>)> = VecDeque::new();
        struct Andando {
            b: Busca,
            feitas: usize,
            com_texto: bool,
            sem_mapa: bool,
        }
        let mut busca: Option<Andando> = None;
        loop {
            let (ordem, pag) = {
                let mut f = self.fila();
                loop {
                    if let Some(o) = f.ordens.pop_front() {
                        break (Some(o), None);
                    }
                    if livro.is_some() && !f.quer.is_empty() {
                        break (None, Some(f.quer.remove(0)));
                    }
                    if busca.is_some() {
                        break (None, None);
                    }
                    f = self.0.1.wait(f).unwrap_or_else(|e| e.into_inner());
                }
            };
            let mut folha = |l: &Livro, p: usize| -> Arc<FolhaLida> {
                if let Some(i) = lidas.iter().position(|x| x.0 == p) {
                    return lidas[i].1.clone();
                }
                let f = Arc::new(l.folha(p));
                lidas.push_back((p, f.clone()));
                while lidas.len() > 48 || (lidas.len() > 1 && lidas.iter().map(|x| x.1.texto.letras.len()).sum::<usize>() > 1_500_000) {
                    lidas.pop_front();
                }
                f
            };
            match ordem {
                Some(Ordem::Abre { ger, b, tipo, senha }) => {
                    livro = None;
                    busca = None;
                    lidas.clear();
                    let r = Livro::abre(b, tipo, &senha).map(|(l, i)| {
                        livro = Some((ger, l));
                        i
                    });
                    avisa(Aviso::Aberto { ger, r });
                }
                Some(Ordem::Fecha) => {
                    livro = None;
                    busca = None;
                    lidas.clear();
                }
                Some(Ordem::ParaBusca) => busca = None,
                Some(Ordem::Busca(b)) => busca = Some(Andando { b, feitas: 0, com_texto: false, sem_mapa: false }),
                Some(Ordem::Copia { de, ate }) => {
                    let Some((_, l)) = &livro else { continue };
                    let mut s = String::new();
                    for p in de.0..=ate.0.min(l.total().saturating_sub(1)) {
                        let f = folha(l, p);
                        let a = if p == de.0 { de.1 } else { 0 };
                        let b = if p == ate.0 { ate.1 } else { usize::MAX };
                        if p > de.0 {
                            s.push('\n');
                        }
                        s.push_str(&f.texto.trecho(a, b));
                        if s.len() > MAX_COPIA {
                            break;
                        }
                    }
                    avisa(Aviso::Copiado(s.replace('\n', "\r\n")));
                }
                None => {
                    let Some((ger, l)) = &livro else {
                        busca = None;
                        continue;
                    };
                    if let Some(p) = pag {
                        let f = folha(l, p);
                        avisa(Aviso::Pagina { ger: *ger, pag: p, f });
                    } else if let Some(a) = &mut busca {
                        let total = l.total();
                        let p = (a.b.de + a.feitas) % total.max(1);
                        let f = folha(l, p);
                        a.com_texto |= f.texto.tem_letras();
                        a.sem_mapa |= f.texto.sem_mapa > 0;
                        let v = a.b.o_que.acha(&f.texto);
                        if !v.is_empty() {
                            avisa(Aviso::Achados { id: a.b.id, pag: p, v });
                        }
                        a.feitas += 1;
                        if a.feitas >= total || a.feitas % 16 == 0 {
                            avisa(Aviso::Andou { id: a.b.id, feitas: a.feitas, total, com_texto: a.com_texto, sem_mapa: a.sem_mapa });
                        }
                        if a.feitas >= total {
                            busca = None;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folha::Opcoes;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn abre_busca_e_copia() {
        let (tx, rx) = channel();
        let l = Leitor::novo(move |a| {
            let _ = tx.send(a);
        });
        let mut d = pacote::pdf::Pdf::novo(vec![]).unwrap();
        for i in 0..40 {
            let mut p = pacote::pdf::Pagina::nova(pacote::pdf::A4);
            p.texto(50., 80., 12., pacote::pdf::Letra::Normal, [0; 3], &format!("Página número {i}, coração"));
            d.pagina(p).unwrap();
        }
        let prox = || rx.recv_timeout(Duration::from_secs(60)).unwrap();
        l.abre(7, Arc::new(d.fim("Teste").unwrap()), Tipo::Pdf, String::new());
        let Aviso::Aberto { ger: 7, r: Ok(i) } = prox() else { panic!() };
        assert_eq!((i.paginas, i.copiar), (40, true));
        l.quer(vec![3]);
        let Aviso::Pagina { pag: 3, f, .. } = prox() else { panic!() };
        assert_eq!(f.texto.trecho(0, 100), "Página número 3, coração");
        l.busca(Busca { id: 1, o_que: Procura::nova("CORACAO", Opcoes::default()).unwrap(), de: 38 });
        let (mut pags, mut fim) = (vec![], false);
        while !fim {
            match prox() {
                Aviso::Achados { id: 1, pag, v } => {
                    assert_eq!(v.len(), 1);
                    pags.push(pag);
                }
                Aviso::Andou { feitas, total, com_texto, sem_mapa, .. } => {
                    fim = feitas == total;
                    assert!(com_texto && !sem_mapa);
                }
                _ => panic!(),
            }
        }
        assert_eq!((pags.len(), pags[0], pags[2]), (40, 38, 0));
        l.copia((0, 7), (1, 6));
        let Aviso::Copiado(s) = prox() else { panic!() };
        assert_eq!(s, "número 0, coração\r\nPágina");
        l.abre(8, Arc::new(b"nada".to_vec()), Tipo::Pdf, String::new());
        assert!(matches!(prox(), Aviso::Aberto { ger: 8, r: Err(Falha::Ruim(_)) }));
    }
}
