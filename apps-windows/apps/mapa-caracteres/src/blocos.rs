//! Blocos Unicode com nome em português. O que não está aqui aparece como "Outros".

pub struct Bloco {
    pub ini: u32,
    pub fim: u32,
    pub nome: &'static str,
}

const fn b(ini: u32, fim: u32, nome: &'static str) -> Bloco {
    Bloco { ini, fim, nome }
}

pub static BLOCOS: &[Bloco] = &[
    b(0x0020, 0x007F, "Latim básico"),
    b(0x0080, 0x00FF, "Latim-1 (acentos do português)"),
    b(0x0100, 0x017F, "Latim estendido A"),
    b(0x0180, 0x024F, "Latim estendido B"),
    b(0x0250, 0x02AF, "Fonética (AFI)"),
    b(0x02B0, 0x02FF, "Letras modificadoras"),
    b(0x0300, 0x036F, "Acentos combinantes"),
    b(0x0370, 0x03FF, "Grego e copta"),
    b(0x0400, 0x04FF, "Cirílico"),
    b(0x0500, 0x052F, "Cirílico suplementar"),
    b(0x0530, 0x058F, "Armênio"),
    b(0x0590, 0x05FF, "Hebraico"),
    b(0x0600, 0x06FF, "Árabe"),
    b(0x0700, 0x074F, "Siríaco"),
    b(0x0750, 0x077F, "Árabe suplementar"),
    b(0x0780, 0x07BF, "Thaana"),
    b(0x07C0, 0x07FF, "N'Ko"),
    b(0x08A0, 0x08FF, "Árabe estendido A"),
    b(0x0900, 0x097F, "Devanágari"),
    b(0x0980, 0x09FF, "Bengali"),
    b(0x0A00, 0x0A7F, "Gurmukhi"),
    b(0x0A80, 0x0AFF, "Guzerate"),
    b(0x0B00, 0x0B7F, "Oriá"),
    b(0x0B80, 0x0BFF, "Tâmil"),
    b(0x0C00, 0x0C7F, "Télugo"),
    b(0x0C80, 0x0CFF, "Canarês"),
    b(0x0D00, 0x0D7F, "Malaiala"),
    b(0x0D80, 0x0DFF, "Cingalês"),
    b(0x0E00, 0x0E7F, "Tailandês"),
    b(0x0E80, 0x0EFF, "Laosiano"),
    b(0x0F00, 0x0FFF, "Tibetano"),
    b(0x1000, 0x109F, "Birmanês"),
    b(0x10A0, 0x10FF, "Georgiano"),
    b(0x1100, 0x11FF, "Hangul jamo"),
    b(0x1200, 0x137F, "Etíope"),
    b(0x13A0, 0x13FF, "Cherokee"),
    b(0x1400, 0x167F, "Silábico canadense"),
    b(0x1680, 0x169F, "Ogham"),
    b(0x16A0, 0x16FF, "Runas"),
    b(0x1780, 0x17FF, "Khmer"),
    b(0x1800, 0x18AF, "Mongol"),
    b(0x1C80, 0x1C8F, "Cirílico estendido C"),
    b(0x1D00, 0x1DBF, "Extensões fonéticas"),
    b(0x1E00, 0x1EFF, "Latim estendido adicional"),
    b(0x1F00, 0x1FFF, "Grego estendido"),
    b(0x2000, 0x206F, "Pontuação geral"),
    b(0x2070, 0x209F, "Sobrescritos e subscritos"),
    b(0x20A0, 0x20CF, "Símbolos de moeda"),
    b(0x20D0, 0x20FF, "Marcas combinantes para símbolos"),
    b(0x2100, 0x214F, "Símbolos parecidos com letras"),
    b(0x2150, 0x218F, "Frações e números romanos"),
    b(0x2190, 0x21FF, "Setas"),
    b(0x2200, 0x22FF, "Operadores matemáticos"),
    b(0x2300, 0x23FF, "Técnicos diversos"),
    b(0x2400, 0x243F, "Imagens de controle"),
    b(0x2440, 0x245F, "Reconhecimento óptico"),
    b(0x2460, 0x24FF, "Letras e números em círculo"),
    b(0x2500, 0x257F, "Desenho de caixas"),
    b(0x2580, 0x259F, "Blocos"),
    b(0x25A0, 0x25FF, "Formas geométricas"),
    b(0x2600, 0x26FF, "Símbolos diversos"),
    b(0x2700, 0x27BF, "Ornamentos (dingbats)"),
    b(0x27C0, 0x27EF, "Símbolos matemáticos diversos A"),
    b(0x27F0, 0x27FF, "Setas suplementares A"),
    b(0x2800, 0x28FF, "Braille"),
    b(0x2900, 0x297F, "Setas suplementares B"),
    b(0x2980, 0x29FF, "Símbolos matemáticos diversos B"),
    b(0x2A00, 0x2AFF, "Operadores matemáticos suplementares"),
    b(0x2B00, 0x2BFF, "Símbolos e setas diversos"),
    b(0x2C00, 0x2C5F, "Glagolítico"),
    b(0x2C60, 0x2C7F, "Latim estendido C"),
    b(0x2C80, 0x2CFF, "Copta"),
    b(0x2D30, 0x2D7F, "Tifinague"),
    b(0x2E00, 0x2E7F, "Pontuação suplementar"),
    b(0x2E80, 0x2FDF, "Radicais CJK"),
    b(0x3000, 0x303F, "Pontuação CJK"),
    b(0x3040, 0x309F, "Hiragana"),
    b(0x30A0, 0x30FF, "Katakana"),
    b(0x3100, 0x312F, "Bopomofo"),
    b(0x3130, 0x318F, "Hangul compatível"),
    b(0x3200, 0x32FF, "Letras CJK em círculo"),
    b(0x3300, 0x33FF, "Compatibilidade CJK"),
    b(0x3400, 0x4DBF, "Ideogramas CJK, extensão A"),
    b(0x4DC0, 0x4DFF, "Hexagramas do I Ching"),
    b(0x4E00, 0x9FFF, "Ideogramas CJK"),
    b(0xA000, 0xA4CF, "Yi"),
    b(0xA640, 0xA69F, "Cirílico estendido B"),
    b(0xA700, 0xA71F, "Letras de tom"),
    b(0xA720, 0xA7FF, "Latim estendido D"),
    b(0xAB30, 0xAB6F, "Latim estendido E"),
    b(0xAC00, 0xD7AF, "Sílabas hangul"),
    b(0xE000, 0xF8FF, "Uso privado da fonte"),
    b(0xF900, 0xFAFF, "Ideogramas de compatibilidade"),
    b(0xFB00, 0xFB4F, "Ligaduras"),
    b(0xFB50, 0xFDFF, "Formas árabes A"),
    b(0xFE00, 0xFE0F, "Seletores de variação"),
    b(0xFE20, 0xFE2F, "Meias marcas combinantes"),
    b(0xFE30, 0xFE6F, "Formas CJK pequenas e verticais"),
    b(0xFE70, 0xFEFF, "Formas árabes B"),
    b(0xFF00, 0xFFEF, "Largura cheia e meia largura"),
    b(0xFFF0, 0xFFFF, "Especiais"),
    b(0x1_0000, 0x1_00FF, "Linear B"),
    b(0x1_0100, 0x1_01CF, "Números e símbolos antigos"),
    b(0x1_0280, 0x1_03DF, "Escritas antigas do Mediterrâneo e da Pérsia"),
    b(0x1_0800, 0x1_091F, "Cipriota, aramaico e fenício"),
    b(0x1_2000, 0x1_247F, "Cuneiforme"),
    b(0x1_3000, 0x1_345F, "Hieróglifos egípcios"),
    b(0x1_D000, 0x1_D24F, "Notação musical"),
    b(0x1_D400, 0x1_D7FF, "Alfabetos matemáticos"),
    b(0x1_F000, 0x1_F02F, "Peças de mahjong"),
    b(0x1_F030, 0x1_F09F, "Peças de dominó"),
    b(0x1_F0A0, 0x1_F0FF, "Cartas de baralho"),
    b(0x1_F100, 0x1_F1FF, "Letras e números em quadrado"),
    b(0x1_F200, 0x1_F2FF, "Ideogramas em quadrado"),
    b(0x1_F300, 0x1_F5FF, "Emojis: símbolos e natureza"),
    b(0x1_F600, 0x1_F64F, "Emojis: rostos"),
    b(0x1_F650, 0x1_F67F, "Ornamentos"),
    b(0x1_F680, 0x1_F6FF, "Emojis: transporte e mapas"),
    b(0x1_F700, 0x1_F77F, "Símbolos de alquimia"),
    b(0x1_F780, 0x1_F7FF, "Formas geométricas estendidas"),
    b(0x1_F800, 0x1_F8FF, "Setas suplementares C"),
    b(0x1_F900, 0x1_F9FF, "Emojis: suplemento"),
    b(0x1_FA00, 0x1_FA6F, "Peças de xadrez"),
    b(0x1_FA70, 0x1_FAFF, "Emojis: suplemento A"),
    b(0x1_FB00, 0x1_FBFF, "Símbolos de computadores antigos"),
    b(0x2_0000, 0x2_FFFF, "Ideogramas CJK, extensões B em diante"),
    b(0x3_0000, 0x3_FFFF, "Ideogramas CJK, extensões G em diante"),
    b(0xF_0000, 0x10_FFFF, "Uso privado, planos extras"),
];

/// Posição do bloco de `c` na tabela.
pub fn indice(c: u32) -> Option<usize> {
    let i = BLOCOS.partition_point(|b| b.fim < c);
    BLOCOS.get(i).filter(|b| b.ini <= c).map(|_| i)
}

pub fn nome(c: u32) -> &'static str {
    indice(c).map_or("Outros", |i| BLOCOS[i].nome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabela_em_ordem_e_sem_sobra() {
        for p in BLOCOS.windows(2) {
            assert!(p[0].ini <= p[0].fim && p[0].fim < p[1].ini, "{} / {}", p[0].nome, p[1].nome);
        }
        assert_eq!(nome('ç' as u32), "Latim-1 (acentos do português)");
        assert_eq!(nome('€' as u32), "Símbolos de moeda");
        assert_eq!(nome('😀' as u32), "Emojis: rostos");
        assert_eq!(nome(0x0870), "Outros");
        assert_eq!(nome(0x10), "Outros");
    }
}
