//! Proteção contra exploração: o valor `MitigationOptions` do registro é uma sequência de campos de
//! 4 bits (PS_MITIGATION_OPTION): 0 = padrão, 1 = sempre ligado, 2 = sempre desligado.

pub const CHAVE_SISTEMA: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel";
pub const CHAVE_PROGRAMAS: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
pub const VALOR: &str = "MitigationOptions";

pub struct Mitigacao {
    pub ix: usize,
    pub nome: &'static str,
    pub texto: &'static str,
    /// Padrão do Windows, só para as que existem no nível do sistema.
    pub sistema: Option<bool>,
}

const fn m(ix: usize, nome: &'static str, texto: &'static str, sistema: Option<bool>) -> Mitigacao {
    Mitigacao { ix, nome, texto, sistema }
}

pub const LISTA: [Mitigacao; 16] = [
    m(10, "Proteção de fluxo de controle (CFG)", "Garante a integridade do fluxo nas chamadas indiretas.", Some(true)),
    m(0, "Prevenção de execução de dados (DEP)", "Impede que código rode em páginas de memória só de dados.", Some(true)),
    m(2, "Forçar aleatoriedade para imagens (ASLR obrigatório)", "Muda de lugar as imagens que não foram compiladas com /DYNAMICBASE.", Some(false)),
    m(4, "Alocações de memória aleatórias (ASLR ascendente)", "Sorteia os endereços das alocações de memória virtual.", Some(true)),
    m(5, "ASLR de alta entropia", "Aumenta a variação dos endereços sorteados em programas de 64 bits.", Some(true)),
    m(1, "Validar cadeias de exceção (SEHOP)", "Confere a cadeia de exceções antes de chamar o tratamento.", Some(true)),
    m(3, "Validar integridade do heap", "Encerra o programa quando o heap é corrompido.", Some(true)),
    m(6, "Validar uso de identificadores", "Gera uma exceção quando o programa usa um identificador inválido.", None),
    m(7, "Desabilitar chamadas do sistema Win32k", "Impede o programa de usar a tabela de chamadas do Win32k.", None),
    m(8, "Desabilitar pontos de extensão", "Bloqueia DLLs AppInit, ganchos de janela e provedores Winsock.", None),
    m(9, "Proteção de código arbitrário (ACG)", "Impede código novo não vindo de imagem e mudança de páginas de código.", None),
    m(11, "Só imagens assinadas pela Microsoft", "Bloqueia o carregamento de binários de outras assinaturas.", None),
    m(12, "Bloquear fontes não confiáveis", "Só carrega fontes instaladas na pasta de fontes do Windows.", None),
    m(13, "Bloquear imagens remotas", "Impede carregar imagens de dispositivos remotos.", None),
    m(14, "Bloquear imagens de baixa integridade", "Impede carregar imagens marcadas com baixa integridade.", None),
    m(15, "Preferir imagens do System32", "Procura as DLLs no System32 antes da pasta do programa.", None),
];

pub fn mitigacao(ix: usize) -> Option<&'static Mitigacao> {
    LISTA.iter().find(|m| m.ix == ix)
}

pub fn campo(b: &[u8], ix: usize) -> u8 {
    b.get(ix / 2).map_or(0, |x| if ix % 2 == 0 { x & 0xF } else { x >> 4 })
}

/// Devolve os bytes com o campo mudado (cresce até 8 bytes se faltar).
pub fn com_campo(b: &[u8], ix: usize, v: u8) -> Vec<u8> {
    let mut r = b.to_vec();
    if r.len() < 8 {
        r.resize(8, 0);
    }
    let x = &mut r[ix / 2];
    *x = if ix % 2 == 0 { (*x & 0xF0) | (v & 0xF) } else { (*x & 0x0F) | ((v & 0xF) << 4) };
    r
}

pub fn texto(v: u8, padrao: Option<bool>) -> &'static str {
    match (v, padrao) {
        (0, Some(true)) => "Padrão (ligado)",
        (0, Some(false)) => "Padrão (desligado)",
        (0, None) => "Padrão do sistema",
        (1, _) => "Ligado",
        (2, _) => "Desligado",
        _ => "Modo especial",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn campos_de_4_bits() {
        let b = com_campo(&[], 10, 1);
        assert_eq!(b, [0, 0, 0, 0, 0, 1, 0, 0]);
        assert_eq!(u64::from_le_bytes(b.clone().try_into().unwrap()), 1 << 40); // CFG_ALWAYS_ON do SDK
        let b = com_campo(&b, 3, 2);
        assert_eq!((campo(&b, 3), campo(&b, 2), campo(&b, 10)), (2, 0, 1));
        assert_eq!(com_campo(&com_campo(&b, 3, 0), 10, 0), [0; 8]);
        // não perde o que já existe depois do oitavo byte
        assert_eq!(com_campo(&[0xFF; 24], 0, 0).len(), 24);
        assert_eq!(com_campo(&[0xFF; 24], 0, 0)[0], 0xF0);
    }

    #[test]
    fn lista_sem_repetir() {
        let mut v: Vec<_> = LISTA.iter().map(|m| m.ix).collect();
        v.sort();
        assert_eq!(v, (0..16).collect::<Vec<_>>());
        assert_eq!(LISTA.iter().filter(|m| m.sistema.is_some()).count(), 7);
    }
}
