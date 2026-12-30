//! Quem pode fazer o quê: identidades, descritores de segurança e a decisão de acesso (spec K09).
//!
//! Formatos binários da especificação pública [MS-DTYP]: SID (2.4.2.2), ACE (2.4.4), ACL (2.4.5) e
//! descritor (2.4.6). A decisão foi medida no Windows com `AccessCheck`.

use alloc::vec::Vec;

/// Pede tudo o que for possível.
pub const O_MAXIMO: u32 = 0x0200_0000;
pub const LISTA_DE_AUDITORIA: u32 = 0x0100_0000;
pub const MUDAR_DONO: u32 = 0x8_0000;
pub const MUDAR_PERMISSOES: u32 = 0x4_0000;
pub const LER_CONTROLE: u32 = 0x2_0000;
pub const ESPERAR: u32 = 0x10_0000;
pub const EXCLUIR: u32 = 0x1_0000;
const GENERICOS: u32 = 0xf000_0000;

// Privilégios, pelo número público de cada um.
pub const PRIVILEGIO_CRIAR_FICHA: u32 = 2;
pub const PRIVILEGIO_AUDITORIA: u32 = 8;
pub const PRIVILEGIO_TOMAR_POSSE: u32 = 9;
/// Aumentar a prioridade base de um processo.
pub const PRIVILEGIO_PRIORIDADE: u32 = 14;
pub const PRIVILEGIO_RESTAURAR: u32 = 18;
pub const PRIVILEGIO_DEPURAR: u32 = 20;
pub const PRIVILEGIO_ATRAVESSAR: u32 = 23;
pub const PRIVILEGIO_MUDAR_ROTULO: u32 = 32;
/// Os números de 2 a 36.
const TODOS_OS_PRIVILEGIOS: u64 = (1 << 37) - 4;
pub const PRIVILEGIO_DAR_FICHA: u32 = 3;
pub const PRIVILEGIO_SISTEMA: u32 = 7;
pub const PRIVILEGIO_REPRESENTAR: u32 = 29;
pub const PRIVILEGIO_CRIAR_GLOBAL: u32 = 30;
/// Os que ficam ligados quando a integridade cai abaixo da comum: atravessar pastas, desencaixar e
/// aumentar o conjunto de trabalho.
const PRIVILEGIOS_INOFENSIVOS: u64 = 1 << 23 | 1 << 25 | 1 << 33;

// Atributos de grupo.
const OBRIGATORIO: u32 = 1;
const LIGADO_POR_PADRAO: u32 = 2;
pub const LIGADO: u32 = 4;
pub const PODE_SER_DONO: u32 = 8;
pub const SO_PARA_NEGAR: u32 = 0x10;
/// O grupo é o rótulo de integridade.
pub const ROTULO_DE_GRUPO: u32 = 0x20;

pub const MEDIO: u32 = 0x2000;

/// Lê uma identidade em `b` e anda com a posição.
pub fn proximo(b: &[u8], i: &mut usize) -> Option<Sid> {
    let s = Sid::ler(b.get(*i..)?)?;
    *i += s.0.len();
    Some(s)
}

/// Uma identidade, na forma binária.
#[derive(Clone, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct Sid(Vec<u8>);

impl Sid {
    pub fn novo(autoridade: u8, partes: &[u32]) -> Self {
        assert!(partes.len() <= 15);
        let mut b = alloc::vec![1, partes.len() as u8, 0, 0, 0, 0, 0, autoridade];
        partes.iter().for_each(|p| b.extend(p.to_le_bytes()));
        Sid(b)
    }

    /// O SID no começo de `b`.
    pub fn ler(b: &[u8]) -> Option<Self> {
        let n = 8 + usize::from(*b.get(1).filter(|n| **n <= 15)?) * 4;
        (b[0] == 1).then_some(Sid(b.get(..n)?.to_vec()))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// Último número; em um rótulo de integridade, é o nível.
    pub fn ultimo(&self) -> Option<u32> {
        (self.0.len() >= 12).then(|| u32_em(&self.0, self.0.len() - 4)).flatten()
    }

    pub fn todos() -> Self {
        Self::novo(1, &[0])
    }
    /// Ao receber permissões, muda o que o dono pode sem precisar pedir.
    pub fn direitos_do_dono() -> Self {
        Self::novo(3, &[4])
    }
    pub fn integridade(nivel: u32) -> Self {
        Self::novo(16, &[nivel])
    }
}

fn u16_em(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}
fn u32_em(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regra {
    pub tipo: u8,
    pub sinais: u8,
    pub acesso: u32,
    pub quem: Sid,
}

pub const PERMITE: u8 = 0;
pub const NEGA: u8 = 1;
pub const AUDITA: u8 = 2;
const PERMITE_OBJETO: u8 = 5;
const NEGA_OBJETO: u8 = 6;
pub const ROTULO: u8 = 0x11;
/// Quando uma regra de auditoria anota.
pub const AO_PERMITIR: u8 = 0x40;
pub const AO_NEGAR: u8 = 0x80;
/// Passa para os objetos criados dentro, para as pastas, e só um nível.
const PARA_OBJETOS: u8 = 1;
pub const PARA_PASTAS: u8 = 2;
const UM_NIVEL: u8 = 4;
/// Veio da pasta de cima.
const HERDADA: u8 = 0x10;
/// A regra vale só para o que for criado dentro.
pub const SO_HERANCA: u8 = 8;

// Política do rótulo de integridade.
pub const NAO_GRAVAR_ACIMA: u32 = 1;
pub const NAO_LER_ACIMA: u32 = 2;
pub const NAO_EXECUTAR_ACIMA: u32 = 4;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Descritor {
    pub dono: Option<Sid>,
    pub grupo: Option<Sid>,
    /// `None` libera tudo; uma lista vazia não libera nada.
    pub permissoes: Option<Vec<Regra>>,
    pub sistema: Option<Vec<Regra>>,
}

/// Partes de um descritor, com os números públicos.
pub const DONO: u32 = 1;
pub const GRUPO: u32 = 2;
pub const PERMISSOES: u32 = 4;
pub const AUDITORIA: u32 = 8;
pub const ROTULO_DO_OBJETO: u32 = 0x10;

const TEM_PERMISSOES: u16 = 4;
const TEM_SISTEMA: u16 = 0x10;
const RELATIVO: u16 = 0x8000;

impl Regra {
    /// Bytes que ela ocupa em uma lista.
    pub fn tamanho(&self) -> usize {
        8 + self.quem.0.len()
    }
}

impl Descritor {
    /// O que uma raiz de registro ganha quando ninguém escolheu: o sistema e os administradores
    /// podem tudo, e os outros leem.
    pub fn da_raiz() -> Self {
        let administradores = Sid::novo(5, &[32, 544]);
        let regra = |sinais, acesso, quem| Regra { tipo: PERMITE, sinais: PARA_PASTAS | sinais, acesso, quem };
        Descritor {
            dono: Some(administradores.clone()), grupo: Some(Sid::novo(5, &[18])),
            permissoes: Some(alloc::vec![
                regra(0, DE_CHAVE.ler, Sid::todos()), regra(0, DE_CHAVE.tudo, administradores), regra(0, DE_CHAVE.tudo, Sid::novo(5, &[18])),
                regra(SO_HERANCA, DE_CHAVE.tudo, Sid::novo(3, &[0])),
            ]),
            sistema: None,
        }
    }

    /// Só as partes pedidas (bits `DONO`, `GRUPO`...).
    pub fn partes(&self, quais: u32) -> Self {
        let quer = |r: &&Regra| quais & if r.tipo == ROTULO { ROTULO_DO_OBJETO } else { AUDITORIA } != 0;
        let sistema = self.sistema.as_ref().filter(|_| quais & (AUDITORIA | ROTULO_DO_OBJETO) != 0);
        Descritor {
            dono: self.dono.clone().filter(|_| quais & DONO != 0),
            grupo: self.grupo.clone().filter(|_| quais & GRUPO != 0),
            permissoes: self.permissoes.clone().filter(|_| quais & PERMISSOES != 0),
            sistema: sistema.map(|v| v.iter().filter(quer).cloned().collect()),
        }
    }

    /// Lê a forma binária em que os endereços são distâncias do começo. `None` se está errada.
    pub fn ler(b: &[u8]) -> Option<Self> {
        let controle = u16_em(b, 2)?;
        if b[0] != 1 || controle & RELATIVO == 0 {
            return None;
        }
        let parte = |i: usize| -> Option<Option<&[u8]>> {
            match u32_em(b, i)? as usize {
                0 => Some(None),
                de => b.get(de..).filter(|_| de >= 20).map(Some),
            }
        };
        let sid = |i| match parte(i)? {
            None => Some(None),
            Some(p) => Sid::ler(p).map(Some),
        };
        let lista = |i, sinal| match parte(i)? {
            Some(p) if controle & sinal != 0 => ler_lista(p).map(Some),
            _ => Some(None),
        };
        Some(Descritor {
            dono: sid(4)?, grupo: sid(8)?, sistema: lista(12, TEM_SISTEMA)?, permissoes: lista(16, TEM_PERMISSOES)?,
        })
    }

    pub fn gravar(&self) -> Vec<u8> {
        let mut b = alloc::vec![0; 20];
        b[0] = 1;
        let mut controle = RELATIVO;
        let mut por = |i: usize, dados: Option<Vec<u8>>| {
            if let Some(d) = dados {
                let onde = b.len() as u32;
                b[i..i + 4].copy_from_slice(&onde.to_le_bytes());
                b.extend(d);
            }
        };
        por(4, self.dono.as_ref().map(|s| s.0.clone()));
        por(8, self.grupo.as_ref().map(|s| s.0.clone()));
        por(12, self.sistema.as_deref().map(gravar_lista));
        por(16, self.permissoes.as_deref().map(gravar_lista));
        // Presente e sem endereço também quer dizer "libera tudo".
        controle |= TEM_PERMISSOES;
        if self.sistema.is_some() {
            controle |= TEM_SISTEMA;
        }
        b[2..4].copy_from_slice(&controle.to_le_bytes());
        b
    }
}

fn ler_lista(b: &[u8]) -> Option<Vec<Regra>> {
    let (tamanho, quantas) = (usize::from(u16_em(b, 2)?), u16_em(b, 4)?);
    let b = b.get(..tamanho).filter(|b| b.len() >= 8 && matches!(b[0], 2 | 4))?;
    let mut v = Vec::new();
    let mut i = 8;
    for _ in 0..quantas {
        let n = usize::from(u16_em(b, i + 2)?);
        let r = b.get(i..i + n).filter(|_| n >= 8 && n.is_multiple_of(4))?;
        i += n;
        let onde = match r[0] {
            PERMITE_OBJETO | NEGA_OBJETO => {
                let tem = u32_em(r, 8)?;
                12 + 16 * (tem & 3).count_ones() as usize
            }
            PERMITE | NEGA | AUDITA | ROTULO => 8,
            // Tipos que não decidem acesso aqui.
            _ => continue,
        };
        v.push(Regra { tipo: r[0], sinais: r[1], acesso: u32_em(r, 4)?, quem: Sid::ler(r.get(onde..)?)? });
    }
    Some(v)
}

fn gravar_lista(v: &[Regra]) -> Vec<u8> {
    let mut b = alloc::vec![2, 0, 0, 0, 0, 0, 0, 0];
    for r in v {
        b.extend([r.tipo, r.sinais]);
        b.extend((8 + r.quem.0.len() as u16).to_le_bytes());
        b.extend(r.acesso.to_le_bytes());
        b.extend(&r.quem.0);
    }
    let n = b.len() as u16;
    b[2..4].copy_from_slice(&n.to_le_bytes());
    b[4..6].copy_from_slice(&(v.len() as u16).to_le_bytes());
    b
}

/// O que uma pasta nova recebe das regras da pasta em que é criada.
pub fn herdar(regras: &[Regra], mapa: &Mapa, dono: &Sid, grupo: &Sid) -> Vec<Regra> {
    herdar_como(regras, mapa, dono, grupo, false, HERDADA)
}

/// `arquivo`: não é uma pasta, e nada segue adiante. `marca`: o que dizer das regras que vieram.
fn herdar_como(regras: &[Regra], mapa: &Mapa, dono: &Sid, grupo: &Sid, arquivo: bool, marca: u8) -> Vec<Regra> {
    let mut v = Vec::new();
    for r in regras {
        let segue = r.sinais & UM_NIVEL == 0;
        let resto = r.sinais & !(PARA_OBJETOS | PARA_PASTAS | UM_NIVEL | SO_HERANCA | HERDADA) | marca;
        if arquivo {
            if r.sinais & PARA_OBJETOS != 0 {
                separar(&mut v, &Regra { sinais: resto, ..r.clone() }, mapa, dono, grupo);
            }
            continue;
        }
        if r.sinais & PARA_PASTAS != 0 {
            let passa = if segue { r.sinais & (PARA_OBJETOS | PARA_PASTAS) } else { 0 };
            separar(&mut v, &Regra { sinais: resto | passa, ..r.clone() }, mapa, dono, grupo);
        } else if r.sinais & PARA_OBJETOS != 0 && segue && (r.acesso != 0 || r.tipo == ROTULO) {
            // Não vale aqui, mas segue até os objetos que houver mais abaixo.
            juntar(&mut v, Regra { sinais: resto | PARA_OBJETOS | SO_HERANCA, ..r.clone() });
        }
    }
    v
}

/// Guarda uma regra de pasta. Se ela muda ao ser traduzida, vira duas: a que vale aqui, traduzida,
/// e a que segue adiante, como era.
fn separar(v: &mut Vec<Regra>, r: &Regra, mapa: &Mapa, dono: &Sid, grupo: &Sid) {
    let passa = r.sinais & (PARA_OBJETOS | PARA_PASTAS);
    if r.tipo == ROTULO {
        if r.sinais & SO_HERANCA == 0 && passa == 0 {
            v.push(Regra { sinais: r.sinais & !UM_NIVEL, ..r.clone() });
        } else if r.sinais & (passa | UM_NIVEL) != 0 {
            v.push(r.clone());
        }
        return;
    }
    let (quem, trocou) = match () {
        _ if r.quem == Sid::novo(3, &[0]) => (dono.clone(), true),
        _ if r.quem == Sid::novo(3, &[1]) => (grupo.clone(), true),
        _ => (r.quem.clone(), false),
    };
    // Medido: sem direito nenhum, só segue a que alguém disse agora sobre "quem criar".
    let passa = if r.acesso == 0 && !(trocou && r.sinais & HERDADA == 0) { 0 } else { passa };
    if r.sinais & SO_HERANCA != 0 {
        if passa != 0 {
            juntar(v, r.clone());
        }
        return;
    }
    let vale = Regra { acesso: mapa.traduzir(r.acesso) & mapa.tudo, quem, ..r.clone() };
    if passa != 0 && !trocou && vale == *r {
        return juntar(v, vale);
    }
    // Medido: trocada a identidade, a regra fica mesmo sem direito nenhum.
    if vale.acesso != 0 || trocou {
        juntar(v, Regra { sinais: r.sinais & !(PARA_OBJETOS | PARA_PASTAS | UM_NIVEL), ..vale });
    }
    if passa != 0 {
        juntar(v, Regra { sinais: r.sinais | SO_HERANCA, ..r.clone() });
    }
}

/// Acrescenta uma regra. Uma herdada não repete o que outra anterior já diz da mesma identidade.
fn juntar(v: &mut Vec<Regra>, mut r: Regra) {
    // Onde ela vale: aqui, nos objetos e nas pastas de dentro.
    let onde = |r: &Regra| r.sinais & (PARA_OBJETOS | PARA_PASTAS) | if r.sinais & SO_HERANCA == 0 { SO_HERANCA } else { 0 };
    let iguais = || v.iter().filter(|o| r.sinais & HERDADA != 0 && o.tipo == r.tipo && o.quem == r.quem);
    let ja = [PARA_OBJETOS, PARA_PASTAS, SO_HERANCA].into_iter().filter(|lugar| {
        iguais().next().is_some() && r.acesso & !iguais().filter(|o| onde(o) & lugar != 0).fold(0, |a, o| a | o.acesso) == 0
    }).fold(0, |a, lugar| a | lugar);
    if onde(&r) & !ja != 0 {
        // O que já vale aqui só precisa seguir adiante.
        r.sinais |= ja & SO_HERANCA;
        v.push(r);
    }
}

/// O que cada pedido genérico quer dizer para um tipo de objeto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mapa {
    pub ler: u32,
    pub gravar: u32,
    pub executar: u32,
    pub tudo: u32,
}

impl Mapa {
    /// Regras como ficam no objeto: traduzidas e só com direitos que o tipo tem.
    fn guardar(&self, v: &[Regra]) -> Vec<Regra> {
        let acesso = |r: &Regra| if r.sinais & SO_HERANCA == 0 { self.traduzir(r.acesso) & self.tudo } else { r.acesso };
        v.iter().map(|r| Regra { acesso: acesso(r), ..r.clone() }).collect()
    }

    pub fn traduzir(&self, acesso: u32) -> u32 {
        let partes = [(0x8000_0000, self.ler), (0x4000_0000, self.gravar), (0x2000_0000, self.executar), (0x1000_0000, self.tudo)];
        partes.iter().filter(|p| acesso & p.0 != 0).fold(acesso & !GENERICOS, |a, p| a | p.1)
    }
}

/// O que os pedidos genéricos querem dizer em cada tipo, medido no Windows.
const fn mapa(ler: u32, gravar: u32, executar: u32, tudo: u32) -> Mapa {
    Mapa { ler, gravar, executar, tudo }
}
pub const DE_EVENTO: Mapa = mapa(0x2_0001, 0x2_0002, 0x12_0000, 0x1f_0003);
pub const DE_MUTEX: Mapa = mapa(0x2_0001, 0x2_0000, 0x12_0000, 0x1f_0001);
pub const DE_SEMAFORO: Mapa = DE_EVENTO;
pub const DE_TEMPORIZADOR: Mapa = DE_EVENTO;
pub const DE_JOB: Mapa = mapa(0x2_0004, 0x2_000b, 0x12_0000, 0x1f_003f);
pub const DE_SECAO: Mapa = mapa(0x2_0005, 0x2_0002, 0x2_0008, 0xf_001f);
pub const DE_PROCESSO: Mapa = mapa(0x2_0410, 0x2_0bea, 0x12_1001, 0x1f_ffff);
pub const DE_THREAD: Mapa = mapa(0x2_0048, 0x2_0437, 0x12_1800, 0x1f_ffff);
/// Tipo nosso: ligar-se conta como gravar, então quem tem integridade menor não se liga.
pub const DE_PORTA: Mapa = mapa(0x2_0000, 0x2_0001, 0x12_0000, 0x1f_0003);
pub const DE_FICHA: Mapa = mapa(0x2_001a, 0x2_01e0, 0x2_0005, 0xf_01ff);

pub const DE_TRANSACAO: Mapa = mapa(0x12_0001, 0x12_003e, 0x12_0018, 0x1f_003f);
pub const DE_ARQUIVO: Mapa = mapa(0x12_0089, 0x12_0116, 0x12_00a0, 0x1f_01ff);
pub const DE_CHAVE: Mapa = mapa(0x2_0019, 0x2_0006, 0x2_0039, 0xf_003f);

/// Direitos completos de processo e de thread que trazem junto a versão limitada. Medido: mexer na
/// memória e gravar nela, juntos, também deixam consultar o processo.
pub const BRINDES_PROCESSO: &[(u32, u32)] = &[(0x400, 0x1000), (0x200, 0x2000), (0x28, 0x1000)];
pub const BRINDES_THREAD: &[(u32, u32)] = &[(2, 0x1000), (0x20, 0x400), (0x40, 0x800)];

pub fn com_brindes(acesso: u32, brindes: &[(u32, u32)]) -> u32 {
    brindes.iter().filter(|b| acesso & b.0 == b.0).fold(acesso, |a, b| a | b.1)
}

/// Quem é o programa: vale para tudo o que ele pede.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ficha {
    pub usuario: Sid,
    /// O usuário só conta nas regras que negam.
    pub usuario_so_nega: bool,
    /// Grupos e atributos.
    pub grupos: Vec<(Sid, u32)>,
    /// Se não está vazia, estes também precisam ter o acesso.
    pub restritos: Vec<Sid>,
    /// Os restritos só contam para gravar.
    pub restringe_so_gravar: bool,
    /// Privilégios ligados, um bit para cada número.
    pub privilegios: u64,
    pub privilegios_que_tem: u64,
    pub integridade: u32,
    /// Obedece à regra de não gravar em quem tem integridade maior.
    pub obedece_integridade: bool,
    /// Só serve para saber quem é: quem age com ela não abre nada.
    pub so_identifica: bool,
    /// Cada sessão tem seus nomes de objetos; a zero é a dos serviços (spec S05).
    pub sessao: u16,
    /// O que ganha um objeto criado sem dizer dono, grupo ou permissões.
    pub dono: Sid,
    pub grupo: Sid,
    pub permissoes: Option<Vec<Regra>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recusa {
    /// 5
    Negado,
    /// 1338
    DescritorInvalido,
    /// 1360
    GenericoSemMapa,
    /// 1314
    FaltaPrivilegio,
    /// 1307
    DonoInvalido,
    /// 1299
    RotuloInvalido,
    /// 1346
    SoIdentifica,
}

impl Recusa {
    pub fn codigo(self) -> u32 {
        match self {
            Recusa::Negado => 5,
            Recusa::DescritorInvalido => 1338,
            Recusa::GenericoSemMapa => 1360,
            Recusa::FaltaPrivilegio => 1314,
            Recusa::DonoInvalido => 1307,
            Recusa::RotuloInvalido => 1299,
            Recusa::SoIdentifica => 1346,
        }
    }
}

fn conceder(r: u32) -> Result<u32, Recusa> {
    if r == 0 { Err(Recusa::Negado) } else { Ok(r) }
}

impl Ficha {
    /// A do primeiro programa: a conta do sistema, com todos os privilégios.
    pub fn sistema() -> Self {
        let eu = Sid::novo(5, &[18]);
        let administradores = Sid::novo(5, &[32, 544]);
        let regra = |acesso, quem: &Sid| Regra { tipo: PERMITE, sinais: 0, acesso, quem: quem.clone() };
        Ficha {
            usuario: eu.clone(), usuario_so_nega: false,
            grupos: alloc::vec![
                (administradores.clone(), LIGADO | LIGADO_POR_PADRAO | PODE_SER_DONO),
                (Sid::todos(), LIGADO | LIGADO_POR_PADRAO | OBRIGATORIO),
                (Sid::novo(5, &[11]), LIGADO | LIGADO_POR_PADRAO | OBRIGATORIO),
                (Sid::integridade(0x4000), ROTULO_DE_GRUPO | 0x40),
            ],
            restritos: Vec::new(), restringe_so_gravar: false,
            privilegios: TODOS_OS_PRIVILEGIOS, privilegios_que_tem: TODOS_OS_PRIVILEGIOS,
            integridade: 0x4000, obedece_integridade: true, so_identifica: false, sessao: 0,
            permissoes: Some(alloc::vec![regra(0x1000_0000, &eu), regra(0xa002_0000, &administradores)]),
            dono: administradores, grupo: eu,
        }
    }

    /// Forma em bytes, nossa: oito números, as listas de identidades e o descritor padrão.
    pub fn gravar(&self) -> Vec<u8> {
        let sinais = u32::from(self.usuario_so_nega) | u32::from(self.restringe_so_gravar) << 1 | u32::from(self.obedece_integridade) << 2 | u32::from(self.so_identifica) << 3 | u32::from(self.sessao) << 16;
        let mut b = Vec::new();
        for v in [
            sinais, self.integridade, self.privilegios as u32, (self.privilegios >> 32) as u32,
            self.privilegios_que_tem as u32, (self.privilegios_que_tem >> 32) as u32,
            self.grupos.len() as u32, self.restritos.len() as u32,
        ] {
            b.extend(v.to_le_bytes());
        }
        b.extend(self.usuario.bytes());
        for (g, a) in &self.grupos {
            b.extend(a.to_le_bytes());
            b.extend(g.bytes());
        }
        self.restritos.iter().for_each(|r| b.extend(r.bytes()));
        let d = Descritor { dono: Some(self.dono.clone()), grupo: Some(self.grupo.clone()), permissoes: self.permissoes.clone(), sistema: None };
        b.extend(d.gravar());
        b
    }

    pub fn ler(b: &[u8]) -> Option<Self> {
        let n = |i: usize| u32_em(b, i * 4);
        let duplo = |i| Some(u64::from(n(i)?) | u64::from(n(i + 1)?) << 32);
        let mut i = 32;
        let usuario = proximo(b, &mut i)?;
        let mut grupos = Vec::new();
        for _ in 0..n(6)? {
            let a = u32_em(b, i)?;
            i += 4;
            grupos.push((proximo(b, &mut i)?, a));
        }
        let mut restritos = Vec::new();
        for _ in 0..n(7)? {
            restritos.push(proximo(b, &mut i)?);
        }
        let d = Descritor::ler(b.get(i..)?)?;
        let sinais = n(0)?;
        Some(Ficha {
            usuario, usuario_so_nega: sinais & 1 != 0, restringe_so_gravar: sinais & 2 != 0, obedece_integridade: sinais & 4 != 0, so_identifica: sinais & 8 != 0, sessao: (sinais >> 16) as u16,
            grupos, restritos, integridade: n(1)?, privilegios: duplo(2)?, privilegios_que_tem: duplo(4)?,
            dono: d.dono?, grupo: d.grupo?, permissoes: d.permissoes,
        })
    }

    /// Se um processo com a ficha `minha` pode usar esta por inteiro sem ter um privilégio: é da
    /// mesma pessoa, na mesma sessão, com integridade que não passa da dele e, se ele é restrito,
    /// restrita ao menos do mesmo modo (medido).
    pub fn serve_a(&self, minha: &Ficha) -> bool {
        self.usuario == minha.usuario
            && self.sessao == minha.sessao
            && self.integridade <= minha.integridade
            && (minha.restritos.is_empty()
                || !self.restritos.is_empty() && (minha.restringe_so_gravar || !self.restringe_so_gravar))
    }

    /// Se um processo com a ficha `minha` pode dar esta a um filho sem ter um privilégio. Aqui as
    /// restrições dele não contam (medido).
    pub fn serve_a_filho_de(&self, minha: &Ficha) -> bool {
        self.usuario == minha.usuario && self.sessao == minha.sessao && self.integridade <= minha.integridade
    }

    /// Se não pode nada que `outra` não possa: vale como cópia enfraquecida dela.
    pub fn cabe_em(&self, outra: &Ficha) -> bool {
        let grupo = |(g, a): &(Sid, u32)| match outra.grupos.iter().find(|o| o.0 == *g) {
            Some((_, o)) => (a & LIGADO == 0 || o & LIGADO != 0) && (a & PODE_SER_DONO == 0 || o & PODE_SER_DONO != 0),
            None => a & ROTULO_DE_GRUPO != 0,
        };
        // Perder um grupo que só nega também daria mais poder.
        let nega = |(g, a): &(Sid, u32)| a & SO_PARA_NEGAR == 0 || self.grupos.iter().any(|m| m.0 == *g && m.1 & (LIGADO | SO_PARA_NEGAR) != 0);
        let restritos = outra.restritos.is_empty()
            || !self.restritos.is_empty()
                && self.restritos.iter().all(|r| outra.restritos.contains(r))
                && (!self.restringe_so_gravar || outra.restringe_so_gravar);
        self.usuario == outra.usuario
            && self.sessao == outra.sessao
            && (self.usuario_so_nega || !outra.usuario_so_nega)
            && self.grupos.iter().all(grupo)
            && outra.grupos.iter().all(nega)
            && restritos
            && self.privilegios_que_tem & !outra.privilegios_que_tem == 0
            && self.integridade <= outra.integridade
            && (self.obedece_integridade || !outra.obedece_integridade)
    }

    pub fn tem(&self, privilegio: u32) -> bool {
        !self.so_identifica && self.privilegios & 1 << privilegio != 0
    }

    /// Cópia mais fraca: `nega` só contam contra, `restritos` passam a ser exigidos.
    /// Sinais: 1 perde os privilégios, 8 os restritos só valem para gravar.
    pub fn restringir(&self, sinais: u32, nega: &[Sid], restritos: &[Sid]) -> Ficha {
        let mut f = self.clone();
        f.usuario_so_nega |= nega.contains(&f.usuario);
        for (g, a) in &mut f.grupos {
            if nega.contains(g) && *a & ROTULO_DE_GRUPO == 0 {
                *a = *a & !(LIGADO | LIGADO_POR_PADRAO | OBRIGATORIO | PODE_SER_DONO) | SO_PARA_NEGAR;
            }
        }
        if sinais & 1 != 0 {
            f.privilegios &= 1 << PRIVILEGIO_ATRAVESSAR;
            f.privilegios_que_tem &= 1 << PRIVILEGIO_ATRAVESSAR;
        }
        // Sem medida no Windows: um grupo que perdeu a força não serve de dono do que for criado.
        if f.pode_dar_dono(&f.dono).is_err() {
            f.dono = f.usuario.clone();
        }
        if !restritos.is_empty() {
            let ja = core::mem::take(&mut f.restritos);
            f.restritos = restritos.iter().filter(|r| ja.is_empty() || ja.contains(r)).cloned().collect();
            f.restringe_so_gravar = sinais & 8 != 0;
        }
        f
    }

    /// Subir a integridade exige privilégio.
    pub fn mudar_integridade(&mut self, nivel: u32) -> Result<(), Recusa> {
        if nivel > self.integridade && !self.tem(PRIVILEGIO_MUDAR_ROTULO) {
            return Err(Recusa::FaltaPrivilegio);
        }
        self.por_integridade(nivel);
        Ok(())
    }

    /// O mesmo, já conferido.
    pub fn por_integridade(&mut self, nivel: u32) {
        self.integridade = nivel;
        if nivel < MEDIO {
            self.privilegios &= PRIVILEGIOS_INOFENSIVOS;
        }
        if let Some(g) = self.grupos.iter_mut().find(|g| g.1 & ROTULO_DE_GRUPO != 0) {
            g.0 = Sid::integridade(nivel);
        }
    }

    /// Liga ou desliga privilégios que a ficha tem. Diz se tinha todos.
    pub fn mudar_privilegios(&mut self, quais: u64, ligar: bool) -> bool {
        let tem = quais & self.privilegios_que_tem;
        let podem = if self.integridade < MEDIO { 0 } else { u64::MAX };
        self.privilegios = if ligar { self.privilegios | tem & podem } else { self.privilegios & !tem };
        tem == quais
    }

    fn e(&self, quem: &Sid, nega: bool) -> bool {
        (self.usuario == *quem && (nega || !self.usuario_so_nega))
            || self.grupos.iter().any(|(g, a)| g == quem && (a & LIGADO != 0 || nega && a & SO_PARA_NEGAR != 0))
    }

    /// Descritor de um objeto novo, com o que faltou em `dado` preenchido pela ficha.
    ///
    /// `herdadas` são as regras que a pasta de nomes passa ao que é criado nela, e valem no lugar
    /// das da ficha. `rotulo` é o que o tipo sempre proíbe a quem tem integridade menor.
    pub fn novo_descritor(
        &self, dado: Option<&Descritor>, herdadas: Option<&[Regra]>, mapa: &Mapa, rotulo: Option<u32>,
    ) -> Result<Descritor, Recusa> {
        let vazio = Descritor::default();
        let falta_lista = dado.is_none();
        let dado = dado.unwrap_or(&vazio);
        let dono = dado.dono.clone().unwrap_or_else(|| self.dono.clone());
        let mut sistema = dado.sistema.clone();
        let rotula = rotulo.is_some() || self.integridade < MEDIO;
        if rotula && !sistema.iter().flatten().any(|r| r.tipo == ROTULO) {
            let r = Regra { tipo: ROTULO, sinais: 0, acesso: rotulo.unwrap_or(NAO_GRAVAR_ACIMA), quem: Sid::integridade(self.integridade) };
            sistema.get_or_insert_default().push(r);
        }
        for r in sistema.iter_mut().flatten().filter(|r| r.tipo == ROTULO) {
            if r.quem.ultimo().is_none_or(|n| n > self.integridade) && !self.tem(PRIVILEGIO_MUDAR_ROTULO) {
                return Err(Recusa::FaltaPrivilegio);
            }
            // Rótulo sem nenhuma proibição não vale para quem tem integridade baixa.
            if let Some(proibe) = rotulo {
                r.acesso |= proibe;
            } else if rotula && r.acesso == 0 {
                r.acesso = NAO_GRAVAR_ACIMA;
            }
        }
        self.pode_dar_dono(&dono)?;
        Ok(Descritor {
            dono: Some(dono),
            grupo: Some(dado.grupo.clone().unwrap_or_else(|| self.grupo.clone())),
            permissoes: if falta_lista { herdadas.or(self.permissoes.as_deref()) } else { dado.permissoes.as_deref() }.map(|v| mapa.guardar(v)),
            sistema,
        })
    }

    /// Descritor de uma chave criada dentro de outra: o que foi dito, seguido do que se herda.
    pub fn nova_chave(&self, mae: &Descritor, dado: Option<&Descritor>) -> Result<Descritor, Recusa> {
        let dono = dado.and_then(|d| d.dono.as_ref()).unwrap_or(&self.dono);
        let grupo = dado.and_then(|d| d.grupo.as_ref()).unwrap_or(&self.grupo);
        let vem = |v: &Option<Vec<Regra>>| herdar(v.as_deref().unwrap_or(&[]), &DE_CHAVE, dono, grupo);
        let (lista, mut sistema) = (vem(&mae.permissoes), vem(&mae.sistema));
        // De quem pede, o que diz ser herdado não conta.
        let ditas = |v: &[Regra]| {
            let mut n = Vec::new();
            v.iter().filter(|r| r.sinais & HERDADA == 0).for_each(|r| separar(&mut n, r, &DE_CHAVE, dono, grupo));
            n
        };
        let mut d = dado.cloned().unwrap_or_default();
        d.permissoes = match (&d.permissoes, dado) {
            (Some(v), _) => Some([ditas(v), lista].concat()),
            (None, Some(_)) => None,
            _ if lista.is_empty() => self.permissoes.clone(),
            _ => Some(lista),
        };
        if let Some(v) = &d.sistema {
            let v = ditas(v);
            let v: Vec<_> = if v.iter().any(|r| r.tipo == ROTULO && r.sinais & (PARA_OBJETOS | PARA_PASTAS | SO_HERANCA) != SO_HERANCA) {
                sistema.retain(|r| r.tipo != ROTULO);
                v
            } else {
                // Um rótulo que não chega a lugar nenhum perde para o herdado.
                let herda = sistema.iter().any(|r| r.tipo == ROTULO);
                v.into_iter().filter(|r| !herda || r.tipo != ROTULO).collect()
            };
            sistema = [v, sistema].concat();
            d.sistema = (!sistema.is_empty()).then_some(sistema);
        } else {
            d.sistema = (!sistema.is_empty()).then_some(sistema);
        }
        let rotulo = |v: Option<&Descritor>| v.iter().flat_map(|d| d.sistema.iter().flatten()).find(|r| r.tipo == ROTULO).cloned();
        let dito = rotulo(dado).filter(|r| r.sinais != SO_HERANCA);
        // Quem tem integridade baixa precisa de um rótulo que valha para a própria chave.
        if self.integridade < MEDIO && dito.as_ref().is_some_and(|r| r.sinais & SO_HERANCA != 0) {
            return Err(Recusa::RotuloInvalido);
        }
        // O rótulo que viria da chave de cima é conferido mesmo quando outro toma o lugar dele.
        let alto = |r: &Regra| r.tipo == ROTULO && r.quem.ultimo().is_none_or(|n| n > self.integridade);
        if vem(&mae.sistema).iter().any(alto) && !self.tem(PRIVILEGIO_MUDAR_ROTULO) {
            return Err(Recusa::FaltaPrivilegio);
        }
        let mut novo = self.novo_descritor(Some(&d), None, &DE_CHAVE, None)?;
        // Um rótulo herdado fica como veio, mesmo que não proíba nada.
        if let (None, Some(veio)) = (dito, rotulo(Some(&d))) {
            novo.sistema.iter_mut().flatten().filter(|r| r.tipo == ROTULO).for_each(|r| r.acesso = veio.acesso);
        }
        Ok(novo)
    }

    /// Descritor de um arquivo ou pasta que nasce em uma pasta, e se a lista dele segue a herança
    /// automática. `automatica` diz isso da pasta de cima. Medido: ao contrário das chaves, a lista
    /// que alguém dá vale sozinha, como foi dada.
    pub fn novo_arquivo(
        &self, mae: &Descritor, automatica: bool, dado: Option<&Descritor>, pasta: bool,
    ) -> Result<(Descritor, bool), Recusa> {
        let dono = dado.and_then(|d| d.dono.as_ref()).unwrap_or(&self.dono);
        let grupo = dado.and_then(|d| d.grupo.as_ref()).unwrap_or(&self.grupo);
        let herda = |v: &Option<Vec<Regra>>, marca| {
            herdar_como(v.as_deref().unwrap_or(&[]), &DE_ARQUIVO, dono, grupo, !pasta, marca)
        };
        let mut d = dado.cloned().unwrap_or_default();
        let segue = dado.is_none() && automatica;
        if dado.is_none() {
            let v = herda(&mae.permissoes, if automatica { HERDADA } else { 0 });
            d.permissoes = if v.is_empty() { self.permissoes.clone() } else { Some(v) };
        }
        let vem = herda(&mae.sistema, HERDADA);
        let rotulo = |v: &[Regra]| v.iter().find(|r| r.tipo == ROTULO).cloned();
        let mut veio = rotulo(&vem);
        let mut sistema = d.sistema.take().unwrap_or_default();
        if let Some(r) = sistema.iter_mut().find(|r| r.tipo == ROTULO) {
            if r.sinais & SO_HERANCA == 0 {
                veio = None;
                r.sinais &= if pasta { !0 } else { !(PARA_OBJETOS | PARA_PASTAS | UM_NIVEL) };
            } else if self.integridade < MEDIO {
                return Err(Recusa::RotuloInvalido);
            }
        }
        if veio.is_some() {
            // O rótulo dito que não vale aqui perde para o herdado.
            sistema.retain(|r| r.tipo != ROTULO);
        }
        sistema.extend(vem.into_iter().filter(|r| r.tipo != ROTULO || veio.is_some()));
        d.sistema = (!sistema.is_empty()).then_some(sistema);
        let mut novo = self.novo_descritor(Some(&d), None, &DE_ARQUIVO, None)?;
        if let Some(veio) = veio {
            novo.sistema.iter_mut().flatten().filter(|r| r.tipo == ROTULO).for_each(|r| r.acesso = veio.acesso);
        }
        Ok((novo, segue))
    }

    fn pode_dar_dono(&self, dono: &Sid) -> Result<(), Recusa> {
        let pode = *dono == self.usuario || self.grupos.iter().any(|(g, a)| g == dono && a & PODE_SER_DONO != 0);
        if pode || self.tem(PRIVILEGIO_RESTAURAR) { Ok(()) } else { Err(Recusa::DonoInvalido) }
    }

    /// Troca partes de um descritor (bits `DONO`, `GRUPO`...). O direito de trocar vem do handle.
    pub fn trocar_partes(&self, atual: &Descritor, novo: &Descritor, quais: u32, mapa: &Mapa) -> Result<Descritor, Recusa> {
        if quais & DONO != 0 && novo.dono.is_none() || quais & GRUPO != 0 && novo.grupo.is_none() {
            return Err(Recusa::DescritorInvalido);
        }
        let mut d = atual.clone();
        if quais & DONO != 0 {
            d.dono = novo.dono.clone();
            self.pode_dar_dono(d.dono.as_ref().expect("conferido"))?;
        }
        if quais & ROTULO_DO_OBJETO != 0 {
            let rotulo = novo.sistema.iter().flatten().find(|r| r.tipo == ROTULO).cloned();
            // Tirar o rótulo é o mesmo que pôr o comum.
            let nivel = rotulo.as_ref().map_or(MEDIO, |r| r.quem.ultimo().unwrap_or(u32::MAX));
            if nivel > self.integridade && !self.tem(PRIVILEGIO_MUDAR_ROTULO) {
                return Err(Recusa::RotuloInvalido);
            }
            let mut v = d.sistema.take().unwrap_or_default();
            v.retain(|r| r.tipo != ROTULO);
            v.extend(rotulo);
            d.sistema = (atual.sistema.is_some() || novo.sistema.is_some()).then_some(v);
        }
        if quais & AUDITORIA != 0 {
            let mut v: Vec<Regra> = novo.sistema.iter().flatten().filter(|r| r.tipo != ROTULO).cloned().collect();
            v.extend(d.sistema.iter().flatten().filter(|r| r.tipo == ROTULO).cloned());
            d.sistema = (!v.is_empty()).then_some(v);
        }
        if quais & GRUPO != 0 {
            d.grupo = novo.grupo.clone();
        }
        if quais & PERMISSOES != 0 {
            d.permissoes = novo.permissoes.as_deref().map(|v| mapa.guardar(v));
        }
        Ok(d)
    }

    /// Se alguma regra manda anotar esta tentativa.
    pub fn audita(&self, d: &Descritor, pedido: u32, dado: Option<u32>) -> bool {
        let (sinal, acesso) = dado.map_or((AO_NEGAR, pedido), |a| (AO_PERMITIR, a));
        d.sistema.iter().flatten().any(|r| {
            r.tipo == AUDITA && r.sinais & SO_HERANCA == 0 && r.sinais & sinal != 0 && r.acesso & acesso != 0 && self.e(&r.quem, true)
        })
    }

    /// O acesso que ganha quem abre um objeto; direitos que o tipo não tem somem.
    pub fn abrir(&self, d: &Descritor, pedido: u32, mapa: &Mapa) -> Result<u32, Recusa> {
        self.decidir(d, mapa.traduzir(pedido), mapa).map(|a| a & (mapa.tudo | LISTA_DE_AUDITORIA))
    }

    /// Decide um pedido. Devolve o que foi concedido.
    pub fn decidir(&self, d: &Descritor, pedido: u32, mapa: &Mapa) -> Result<u32, Recusa> {
        if self.so_identifica {
            return Err(Recusa::SoIdentifica);
        }
        if pedido & GENERICOS != 0 {
            return Err(Recusa::GenericoSemMapa);
        }
        let (Some(dono), Some(_)) = (&d.dono, &d.grupo) else { return Err(Recusa::DescritorInvalido) };
        let maximo = pedido & O_MAXIMO != 0;
        let mut falta = pedido & !O_MAXIMO;
        let mut dado = 0;

        let vetado = self.vetado_pela_integridade(d, mapa);
        if falta & vetado != 0 {
            return Err(Recusa::Negado);
        }
        if falta & LISTA_DE_AUDITORIA != 0 {
            if !self.tem(PRIVILEGIO_AUDITORIA) {
                return Err(Recusa::FaltaPrivilegio);
            }
            dado |= LISTA_DE_AUDITORIA;
            falta &= !LISTA_DE_AUDITORIA;
        }
        if self.tem(PRIVILEGIO_TOMAR_POSSE) && (falta & MUDAR_DONO != 0 || maximo) {
            dado |= MUDAR_DONO;
            falta &= !MUDAR_DONO;
        }
        let Some(regras) = &d.permissoes else {
            let tudo = if maximo { mapa.tudo & !vetado } else { 0 };
            return conceder(dado | falta | tudo);
        };
        // Quem é restrito só vale como dono se o dono também está entre os restritos.
        let sou_dono = self.e(dono, false) && (self.restritos.is_empty() || self.restritos.contains(dono));
        let mut pode = self.percorrer(regras, sou_dono, |quem, nega| self.e(quem, nega));
        if !self.restritos.is_empty() {
            let mut outro = self.percorrer(regras, sou_dono, |quem, _| self.restritos.contains(quem));
            if self.restringe_so_gravar {
                let gravar = mapa.gravar & !(mapa.ler | LER_CONTROLE | mapa.executar | ESPERAR);
                outro |= !(gravar | EXCLUIR | MUDAR_PERMISSOES | MUDAR_DONO | LISTA_DE_AUDITORIA);
            }
            // Genéricos esquecidos nas regras não passam pelo segundo exame.
            pode &= outro | GENERICOS;
        }
        pode &= !vetado;
        if falta & !pode != 0 {
            return Err(Recusa::Negado);
        }
        conceder(dado | falta | if maximo { pode } else { 0 })
    }

    /// Tudo o que as regras concedem: para cada direito, vale a primeira que fala dele.
    fn percorrer(&self, regras: &[Regra], sou_dono: bool, e: impl Fn(&Sid, bool) -> bool) -> u32 {
        let direitos_do_dono = Sid::direitos_do_dono();
        let valem = || regras.iter().filter(|r| r.sinais & SO_HERANCA == 0);
        let (mut pode, mut nao) = (0, 0);
        if sou_dono && !valem().any(|r| r.quem == direitos_do_dono) {
            pode = LER_CONTROLE | MUDAR_PERMISSOES;
        }
        for r in valem() {
            let nega = matches!(r.tipo, NEGA | NEGA_OBJETO);
            if !nega && !matches!(r.tipo, PERMITE | PERMITE_OBJETO) {
                continue;
            }
            if !(e(&r.quem, nega) || r.quem == direitos_do_dono && sou_dono) {
                continue;
            }
            // O sistema traduz os genéricos ao criar o descritor; aqui eles não querem dizer nada.
            let acesso = r.acesso;
            if nega {
                nao |= acesso & !pode;
            } else {
                pode |= acesso & !nao;
            }
        }
        pode
    }

    /// Direitos fora de alcance porque o objeto tem integridade maior.
    fn vetado_pela_integridade(&self, d: &Descritor, mapa: &Mapa) -> u32 {
        let rotulo = d.sistema.iter().flatten().find(|r| r.tipo == ROTULO).filter(|r| r.sinais & SO_HERANCA == 0);
        let (nivel, politica) = rotulo.map_or((MEDIO, NAO_GRAVAR_ACIMA), |r| (r.quem.ultimo().unwrap_or(MEDIO), r.acesso));
        if !self.obedece_integridade || self.integridade >= nivel {
            return 0;
        }
        // Medido: gravar fica fora de alcance mesmo se o rótulo não pede. Vetar a leitura tira
        // também o que é comum a ler e executar; vetar a execução, não.
        let ler = mapa.ler | LER_CONTROLE;
        let mut livre = 0;
        if politica & NAO_EXECUTAR_ACIMA == 0 {
            livre = mapa.executar;
        }
        if politica & NAO_LER_ACIMA == 0 {
            livre |= ler;
        } else {
            livre &= !ler;
        }
        if politica & NAO_EXECUTAR_ACIMA == 0 {
            livre |= ESPERAR;
        }
        !livre
    }
}
