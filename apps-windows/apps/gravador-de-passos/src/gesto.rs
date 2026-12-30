//! Do que o mouse fez (apertou, soltou, rodou) para o que a pessoa fez (clique, clique duplo,
//! arrastar, rolagem). Só conta: não toca em nada do Windows.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Botao {
    Esquerdo,
    Direito,
    Meio,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Oque {
    Desce(Botao),
    Sobe(Botao),
    /// Delta da roda (120 por dente) e se é a horizontal.
    Roda(i32, bool),
}

/// Um evento cru do mouse. `t` em milissegundos, de um relógio que só anda para a frente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cru {
    pub oque: Oque,
    pub x: i32,
    pub y: i32,
    pub t: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesto {
    Clique(Botao),
    Duplo,
    Arrastar(Botao, i32, i32),
    /// Dentes da roda com sinal (positivo: para cima ou para a direita) e se é horizontal.
    Roda(i32, bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Saida {
    /// Começou algo neste ponto: hora de fotografar.
    Abre { id: u64, x: i32, y: i32 },
    /// Já se sabe o que foi.
    Fecha { id: u64, gesto: Gesto },
}

/// Distâncias e tempos do Windows da pessoa.
#[derive(Clone, Copy, Debug)]
pub struct Medidas {
    pub duplo_ms: u64,
    pub duplo_x: i32,
    pub duplo_y: i32,
    pub arrasto: i32,
}

/// Rolagens com menos que isto entre elas contam como uma só.
const RODA_MS: u64 = 700;

#[derive(Clone, Copy, PartialEq)]
enum Fase {
    Apertado(Botao),
    /// O esquerdo já soltou: pode vir o segundo toque.
    Solto,
    Roda { delta: i32, horizontal: bool, ultima: u64 },
}

#[derive(Clone, Copy)]
struct Atual {
    id: u64,
    x: i32,
    y: i32,
    t: u64,
    fase: Fase,
}

pub struct Maquina {
    m: Medidas,
    atual: Option<Atual>,
    n: u64,
}

impl Maquina {
    pub fn nova(m: Medidas) -> Maquina {
        Maquina { m, atual: None, n: 0 }
    }

    pub fn entra(&mut self, e: Cru) -> Vec<Saida> {
        let mut s = self.passou(e.t);
        match e.oque {
            Oque::Desce(b) => {
                if let Some(a) = self.atual
                    && a.fase == Fase::Solto
                    && b == Botao::Esquerdo
                    && (e.x - a.x).abs() <= self.m.duplo_x
                    && (e.y - a.y).abs() <= self.m.duplo_y
                {
                    // A subida que vem depois não acha nada aberto e passa em branco.
                    self.atual = None;
                    s.push(Saida::Fecha { id: a.id, gesto: Gesto::Duplo });
                    return s;
                }
                s.extend(self.fim());
                s.push(self.abre(e, Fase::Apertado(b)));
            }
            Oque::Sobe(b) => {
                if let Some(a) = &mut self.atual
                    && a.fase == Fase::Apertado(b)
                {
                    let longe = (e.x - a.x).abs().max((e.y - a.y).abs()) > self.m.arrasto;
                    if longe {
                        s.push(Saida::Fecha { id: a.id, gesto: Gesto::Arrastar(b, e.x, e.y) });
                        self.atual = None;
                    } else if b == Botao::Esquerdo {
                        a.fase = Fase::Solto;
                    } else {
                        s.extend(self.fim());
                    }
                }
            }
            Oque::Roda(d, h) => {
                if d == 0 {
                    return s;
                }
                if let Some(a) = &mut self.atual
                    && let Fase::Roda { delta, horizontal, ultima } = &mut a.fase
                    && *horizontal == h
                    && delta.signum() == d.signum()
                {
                    *delta = delta.saturating_add(d);
                    *ultima = e.t;
                    return s;
                }
                s.extend(self.fim());
                s.push(self.abre(e, Fase::Roda { delta: d, horizontal: h, ultima: e.t }));
            }
        }
        s
    }

    fn abre(&mut self, e: Cru, fase: Fase) -> Saida {
        self.n += 1;
        self.atual = Some(Atual { id: self.n, x: e.x, y: e.y, t: e.t, fase });
        Saida::Abre { id: self.n, x: e.x, y: e.y }
    }

    /// O tempo andou: o que esperava um segundo toque, ou mais rolagem, já se decide.
    pub fn passou(&mut self, t: u64) -> Vec<Saida> {
        let venceu = self.atual.is_some_and(|a| match a.fase {
            Fase::Apertado(_) => false,
            Fase::Solto => t.saturating_sub(a.t) > self.m.duplo_ms,
            Fase::Roda { ultima, .. } => t.saturating_sub(ultima) > RODA_MS,
        });
        if venceu { self.fim() } else { vec![] }
    }

    /// Decide já o que estiver aberto (pausa, fim, ou outro gesto começou).
    pub fn fim(&mut self) -> Vec<Saida> {
        let Some(a) = self.atual.take() else { return vec![] };
        let gesto = match a.fase {
            Fase::Apertado(b) => Gesto::Clique(b),
            Fase::Solto => Gesto::Clique(Botao::Esquerdo),
            Fase::Roda { delta, horizontal, .. } => {
                let dentes = ((delta.unsigned_abs() + 60) / 120).max(1) as i32;
                Gesto::Roda(dentes * delta.signum(), horizontal)
            }
        };
        vec![Saida::Fecha { id: a.id, gesto }]
    }

    pub fn aberta(&self) -> bool {
        self.atual.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Botao::*;
    use Oque::*;

    fn m() -> Maquina {
        Maquina::nova(Medidas { duplo_ms: 500, duplo_x: 2, duplo_y: 2, arrasto: 8 })
    }
    fn e(oque: Oque, x: i32, y: i32, t: u64) -> Cru {
        Cru { oque, x, y, t }
    }
    fn gestos(v: Vec<Vec<Saida>>) -> Vec<Gesto> {
        v.into_iter().flatten().filter_map(|s| if let Saida::Fecha { gesto, .. } = s { Some(gesto) } else { None }).collect()
    }

    #[test]
    fn clique_so_se_decide_quando_o_duplo_nao_vem() {
        let mut q = m();
        assert_eq!(q.entra(e(Desce(Esquerdo), 10, 10, 0)), [Saida::Abre { id: 1, x: 10, y: 10 }]);
        assert!(q.entra(e(Sobe(Esquerdo), 11, 10, 80)).is_empty());
        assert!(q.passou(400).is_empty() && q.aberta());
        assert_eq!(q.passou(501), [Saida::Fecha { id: 1, gesto: Gesto::Clique(Esquerdo) }]);
        assert!(!q.aberta());
    }

    #[test]
    fn duplo_e_um_passo_so() {
        let mut q = m();
        let v = vec![
            q.entra(e(Desce(Esquerdo), 10, 10, 0)),
            q.entra(e(Sobe(Esquerdo), 10, 10, 50)),
            q.entra(e(Desce(Esquerdo), 11, 10, 200)),
            q.entra(e(Sobe(Esquerdo), 11, 10, 250)),
            q.passou(5000),
        ];
        assert_eq!(gestos(v), [Gesto::Duplo]);
        // Longe ou tarde demais são dois cliques.
        for (x, t) in [(40, 200), (10, 900)] {
            let mut q = m();
            let v = vec![
                q.entra(e(Desce(Esquerdo), 10, 10, 0)),
                q.entra(e(Sobe(Esquerdo), 10, 10, 50)),
                q.entra(e(Desce(Esquerdo), x, 10, t)),
                q.entra(e(Sobe(Esquerdo), x, 10, t + 50)),
                q.fim(),
            ];
            assert_eq!(gestos(v), [Gesto::Clique(Esquerdo); 2]);
        }
    }

    #[test]
    fn direito_meio_e_arrastar() {
        let mut q = m();
        let v = vec![
            q.entra(e(Desce(Direito), 0, 0, 0)),
            q.entra(e(Sobe(Direito), 0, 0, 10)),
            q.entra(e(Desce(Meio), 0, 0, 20)),
            q.entra(e(Sobe(Meio), 0, 0, 30)),
            q.entra(e(Desce(Esquerdo), 0, 0, 40)),
            q.entra(e(Sobe(Esquerdo), 300, 5, 900)),
        ];
        assert_eq!(gestos(v), [Gesto::Clique(Direito), Gesto::Clique(Meio), Gesto::Arrastar(Esquerdo, 300, 5)]);
        // Uma subida sem a descida (gravação começou no meio) não vira passo.
        assert!(q.entra(e(Sobe(Esquerdo), 0, 0, 1000)).is_empty());
    }

    #[test]
    fn roda_agrupa_por_sentido_e_tempo() {
        let mut q = m();
        let mut v = vec![];
        for i in 0..5 {
            v.push(q.entra(e(Roda(-120, false), 5, 5, i * 100)));
        }
        v.push(q.entra(e(Roda(120, false), 5, 5, 600)));
        v.push(q.entra(e(Roda(30, true), 5, 5, 650)));
        v.push(q.passou(1400));
        assert_eq!(gestos(v), [Gesto::Roda(-5, false), Gesto::Roda(1, false), Gesto::Roda(1, true)]);
        assert!(q.entra(e(Roda(0, false), 0, 0, 2000)).is_empty());
    }

    #[test]
    fn segurar_e_parar_ainda_conta() {
        let mut q = m();
        q.entra(e(Desce(Esquerdo), 0, 0, 0));
        assert!(q.passou(60_000).is_empty(), "segurar o botão não decide nada");
        assert_eq!(gestos(vec![q.fim()]), [Gesto::Clique(Esquerdo)]);
        assert!(q.fim().is_empty());
    }
}
