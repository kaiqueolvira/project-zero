//! Avaliador de expressões com precedência e parênteses (shunting-yard), usado
//! pelos modos Científica e Programador.

pub trait Operator: Copy + PartialEq + std::fmt::Debug {
    type V: Copy + std::fmt::Debug;
    type Ctx;
    fn prec(self) -> u8;
    fn right_assoc(self) -> bool {
        false
    }
    fn apply(self, a: Self::V, b: Self::V, ctx: &Self::Ctx) -> Result<Self::V, &'static str>;
    fn symbol(self) -> &'static str;
}

#[derive(Debug)]
pub enum Tok<O: Operator> {
    /// Número com rótulo opcional (ex.: "sin(30)"); sem rótulo, o número é formatado.
    Num(O::V, Option<String>),
    Op(O),
    Open,
    Close,
}

impl<O: Operator> Clone for Tok<O> {
    fn clone(&self) -> Self {
        match self {
            Tok::Num(v, l) => Tok::Num(*v, l.clone()),
            Tok::Op(o) => Tok::Op(*o),
            Tok::Open => Tok::Open,
            Tok::Close => Tok::Close,
        }
    }
}

enum Stacked<O> {
    Op(O),
    Open,
}

/// Percorre os tokens e devolve a pilha de valores. Com `finish`, reduz tudo
/// (fechando parênteses abertos); sem, só o que a precedência já permite.
fn run<O: Operator>(toks: &[Tok<O>], ctx: &O::Ctx, finish: bool) -> Result<Vec<O::V>, &'static str> {
    let mut vals: Vec<O::V> = Vec::new();
    let mut ops: Vec<Stacked<O>> = Vec::new();
    fn reduce<O: Operator>(vals: &mut Vec<O::V>, op: O, ctx: &O::Ctx) -> Result<(), &'static str> {
        let b = vals.pop().ok_or("Entrada inválida")?;
        let a = vals.pop().ok_or("Entrada inválida")?;
        vals.push(op.apply(a, b, ctx)?);
        Ok(())
    }
    for t in toks {
        match t {
            Tok::Num(v, _) => vals.push(*v),
            Tok::Op(o) => {
                while let Some(Stacked::Op(p)) = ops.last() {
                    let p = *p;
                    if p.prec() > o.prec() || (p.prec() == o.prec() && !o.right_assoc()) {
                        ops.pop();
                        reduce(&mut vals, p, ctx)?;
                    } else {
                        break;
                    }
                }
                ops.push(Stacked::Op(*o));
            }
            Tok::Open => ops.push(Stacked::Open),
            Tok::Close => loop {
                match ops.pop() {
                    Some(Stacked::Op(p)) => reduce(&mut vals, p, ctx)?,
                    Some(Stacked::Open) | None => break,
                }
            },
        }
    }
    if finish {
        while let Some(s) = ops.pop() {
            if let Stacked::Op(p) = s {
                reduce(&mut vals, p, ctx)?;
            }
        }
    }
    Ok(vals)
}

/// Valor final da expressão (parênteses abertos são fechados).
pub fn evaluate<O: Operator>(toks: &[Tok<O>], ctx: &O::Ctx) -> Result<O::V, &'static str> {
    run(toks, ctx, true)?.pop().ok_or("Entrada inválida")
}

/// Valor que o visor mostra no meio da digitação (o último resultado parcial).
pub fn partial<O: Operator>(toks: &[Tok<O>], ctx: &O::Ctx) -> Result<Option<O::V>, &'static str> {
    Ok(run(toks, ctx, false)?.pop())
}

/// Quantos parênteses estão abertos.
pub fn depth<O: Operator>(toks: &[Tok<O>]) -> i32 {
    toks.iter().fold(0, |d, t| match t {
        Tok::Open => d + 1,
        Tok::Close => d - 1,
        _ => d,
    })
}

/// Índice do "(" que casa com o ")" na posição `close`.
pub fn group_start<O: Operator>(toks: &[Tok<O>], close: usize) -> Option<usize> {
    let mut d = 0;
    for i in (0..=close).rev() {
        match toks[i] {
            Tok::Close => d += 1,
            Tok::Open => {
                d -= 1;
                if d == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Texto da expressão, como aparece acima do visor.
pub fn text<O: Operator>(toks: &[Tok<O>], fmt: impl Fn(O::V) -> String) -> String {
    let mut out = String::new();
    let mut prev_open = true;
    for t in toks {
        let piece = match t {
            Tok::Num(v, l) => l.clone().unwrap_or_else(|| fmt(*v)),
            Tok::Op(o) => o.symbol().to_string(),
            Tok::Open => "(".to_string(),
            Tok::Close => ")".to_string(),
        };
        let tight = matches!(t, Tok::Close) || prev_open;
        if !out.is_empty() && !tight {
            out.push(' ');
        }
        out.push_str(&piece);
        prev_open = matches!(t, Tok::Open);
    }
    out
}
