//! Leitura das tabelas ACPI usadas na K1 (spec K01).

fn campo<const N: usize>(b: &[u8], pos: usize) -> Option<[u8; N]> {
    b.get(pos..pos.checked_add(N)?)?.try_into().ok()
}

fn soma_zero(b: &[u8]) -> bool {
    b.iter().fold(0u8, |s, x| s.wrapping_add(*x)) == 0
}

/// Lista de tabelas: endereço e se cada item tem 8 bytes (senão, 4).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Raiz {
    pub endereco: u64,
    pub itens_de_8: bool,
}

/// Lê a raiz (36 bytes; só os 20 primeiros valem na revisão 0).
pub fn raiz(b: &[u8]) -> Option<Raiz> {
    if b.get(..8)? != b"RSD PTR " || !soma_zero(b.get(..20)?) {
        return None;
    }
    let antiga = u64::from(u32::from_le_bytes(campo(b, 16)?));
    if b[15] >= 2 && soma_zero(b.get(..36)?) {
        let nova = u64::from_le_bytes(campo(b, 24)?);
        if nova != 0 {
            return Some(Raiz { endereco: nova, itens_de_8: true });
        }
    }
    (antiga != 0).then_some(Raiz { endereco: antiga, itens_de_8: false })
}

pub const CABECALHO: usize = 36;

/// Tamanho total que a tabela declara no cabeçalho.
pub fn tamanho(cabecalho: &[u8]) -> Option<usize> {
    let n = u32::from_le_bytes(campo(cabecalho, 4)?) as usize;
    (CABECALHO..=1 << 20).contains(&n).then_some(n)
}

/// Confere a soma e devolve a assinatura.
pub fn assinatura(tabela: &[u8]) -> Option<[u8; 4]> {
    if tabela.len() < CABECALHO || !soma_zero(tabela) {
        return None;
    }
    campo(tabela, 0)
}

/// Endereços das outras tabelas.
pub fn itens(tabela: &[u8], itens_de_8: bool) -> impl Iterator<Item = u64> + '_ {
    let passo = if itens_de_8 { 8 } else { 4 };
    tabela.get(CABECALHO..).unwrap_or(&[]).chunks_exact(passo).map(move |c| {
        let mut v = [0; 8];
        v[..passo].copy_from_slice(c);
        u64::from_le_bytes(v)
    })
}

pub const MAXIMO_TROCAS: usize = 16;
pub const MAXIMO_PROCESSADORES: usize = 16;

/// Um pedido ISA que chega ao controlador por outra entrada.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Troca {
    pub irq: u8,
    pub entrada: u32,
    pub ativo_baixo: bool,
    pub por_nivel: bool,
}

/// Controladores de interrupção (tabela "APIC").
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Controladores {
    pub local: u64,
    pub processadores: u32,
    /// Número do controlador local de cada um.
    pub locais: [u32; MAXIMO_PROCESSADORES],
    /// Endereço e primeira entrada do primeiro controlador de E/S.
    pub entrada_saida: Option<(u64, u32)>,
    pub trocas: [Troca; MAXIMO_TROCAS],
    pub total_trocas: usize,
}

pub fn controladores(t: &[u8]) -> Option<Controladores> {
    if assinatura(t)? != *b"APIC" {
        return None;
    }
    let mut c = Controladores {
        local: u64::from(u32::from_le_bytes(campo(t, 36)?)),
        ..Default::default()
    };
    let por = |c: &mut Controladores, local: u32| {
        // O mesmo processador pode aparecer nas duas formas.
        let ja = &c.locais[..(c.processadores as usize).min(MAXIMO_PROCESSADORES)];
        if !ja.contains(&local) {
            if let Some(l) = c.locais.get_mut(c.processadores as usize) {
                *l = local;
            }
            c.processadores += 1;
        }
    };
    let mut p = 44;
    while p + 2 <= t.len() {
        let n = t[p + 1] as usize;
        let item = t.get(p..p + n)?;
        if n < 2 {
            return None;
        }
        match item[0] {
            // Processador: bit 0 = ligado.
            0 if u32::from_le_bytes(campo(item, 4)?) & 1 != 0 => por(&mut c, item[3].into()),
            // O mesmo, com número de 32 bits, para o modo x2APIC.
            9 if u32::from_le_bytes(campo(item, 8)?) & 1 != 0 => {
                por(&mut c, u32::from_le_bytes(campo(item, 4)?));
            }
            1 if c.entrada_saida.is_none() => {
                c.entrada_saida = Some((
                    u64::from(u32::from_le_bytes(campo(item, 4)?)),
                    u32::from_le_bytes(campo(item, 8)?),
                ));
            }
            2 if c.total_trocas < MAXIMO_TROCAS => {
                let modo = u16::from_le_bytes(campo(item, 8)?);
                c.trocas[c.total_trocas] = Troca {
                    irq: *item.get(3)?,
                    entrada: u32::from_le_bytes(campo(item, 4)?),
                    ativo_baixo: modo & 3 == 3,
                    por_nivel: (modo >> 2) & 3 == 3,
                };
                c.total_trocas += 1;
            }
            // Endereço de 64 bits do controlador local.
            5 => c.local = u64::from_le_bytes(campo(item, 4)?),
            _ => {}
        }
        p += n;
    }
    Some(c)
}

/// Trecho de barramentos cuja configuração inteira fica na memória (tabela "MCFG").
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Configuracao {
    /// Endereço que teria o barramento 0, mesmo que o trecho comece depois.
    pub base: u64,
    pub segmento: u16,
    pub primeiro: u8,
    pub ultimo: u8,
}

pub const MAXIMO_CONFIGURACOES: usize = 8;

pub fn configuracoes(t: &[u8]) -> Option<[Option<Configuracao>; MAXIMO_CONFIGURACOES]> {
    if assinatura(t)? != *b"MCFG" {
        return None;
    }
    let mut v = [None; MAXIMO_CONFIGURACOES];
    let certas = t.get(44..)?.chunks_exact(16).filter_map(|i| {
        let c = Configuracao {
            base: u64::from_le_bytes(campo(i, 0)?),
            segmento: u16::from_le_bytes(campo(i, 8)?),
            primeiro: i[10],
            ultimo: i[11],
        };
        (c.base != 0 && c.base % (1 << 20) == 0 && c.primeiro <= c.ultimo).then_some(c)
    });
    v.iter_mut().zip(certas).for_each(|(v, c)| *v = Some(c));
    Some(v)
}

/// Relógio de 3,579545 MHz da ACPI.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Cronometro {
    pub porta: u16,
    pub de_32_bits: bool,
}

pub const CRONOMETRO_HZ: u64 = 3_579_545;

pub fn cronometro(t: &[u8]) -> Option<Cronometro> {
    if assinatura(t)? != *b"FACP" {
        return None;
    }
    let porta = u16::try_from(u32::from_le_bytes(campo(t, 76)?)).ok()?;
    let opcoes = u32::from_le_bytes(campo(t, 112)?);
    (porta != 0).then_some(Cronometro { porta, de_32_bits: opcoes & (1 << 8) != 0 })
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Lugar {
    Porta(u16),
    Memoria(u64),
}

/// Como desligar, reiniciar e ouvir o botão (spec K11). Porta zero não existe.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Energia {
    pub controle: [u16; 2],
    pub avisos: [u16; 2],
    /// Dos avisos até o que os liga.
    pub metade: u16,
    /// Porta e valor que tiram a energia das mãos do firmware.
    pub pedido: (u16, u8),
    /// Tipo de sono que desliga, para cada porta de controle.
    pub desligado: [u8; 2],
    pub reinicio: Option<(Lugar, u8)>,
    /// O botão avisa por estes registradores.
    pub botao: bool,
    pub linha: u8,
}

/// Lê a tabela fixa. Devolve também o endereço da tabela que diz o tipo de sono, para completar.
pub fn energia(t: &[u8]) -> Option<(Energia, u64)> {
    if assinatura(t)? != *b"FACP" {
        return None;
    }
    let n = |p: usize| campo(t, p).map(u32::from_le_bytes);
    let porta = |p: usize| u16::try_from(n(p)?).ok();
    let opcoes = n(112)?;
    let controle = [porta(64)?, porta(68)?];
    // Placas sem estes registradores se desligam de outro jeito.
    if controle[0] == 0 || opcoes & 1 << 20 != 0 {
        return None;
    }
    let nova = campo(t, 140).map_or(0, u64::from_le_bytes);
    let onde = if nova != 0 { nova } else { n(40)?.into() };
    let reinicio = (opcoes & 1 << 10 != 0)
        .then(|| {
            let e = u64::from_le_bytes(campo(t, 120)?);
            let lugar = match t[116] {
                0 => Lugar::Memoria(e),
                1 => Lugar::Porta(u16::try_from(e).ok()?),
                _ => return None,
            };
            (e != 0).then_some((lugar, *t.get(128)?))
        })
        .flatten();
    let avisos = [porta(56)?, porta(60)?];
    let e = Energia {
        controle,
        avisos,
        metade: u16::from(t[88] / 2),
        pedido: (porta(48)?, t[52]),
        desligado: [0; 2],
        reinicio,
        botao: opcoes & 1 << 4 == 0 && avisos[0] != 0 && t[88] >= 4,
        linha: t[46],
    };
    Some((e, onde))
}

/// Procura, no código da ACPI, os dois números do estado desligado.
pub fn desligado(codigo: &[u8]) -> Option<[u8; 2]> {
    let inicio = codigo.windows(5).position(|w| w[1..] == *b"_S5_" && matches!(w[0], 0x08 | b'\\'))? + 5;
    let [0x12, tamanho, resto @ ..] = codigo.get(inicio..)? else { return None };
    // O tamanho ocupa de um a quatro bytes; depois vem a contagem.
    let mut resto = resto.get(usize::from(tamanho >> 6) + 1..)?;
    let mut numero = || {
        let (v, usados) = match *resto {
            [v @ (0 | 1), ..] => (v, 1),
            [0x0a, v, ..] => (v, 2),
            _ => return None,
        };
        resto = &resto[usados..];
        (v < 8).then_some(v)
    };
    Some([numero()?, numero()?])
}
