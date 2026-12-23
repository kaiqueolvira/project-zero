//! Com que código termina o programa que faz algo proibido (spec K05).
//!
//! Os números são os públicos do Windows ("Exception codes", Microsoft Learn). Qual falha dá qual
//! número foi medido no Windows com `usuario/src/proibido.rs`; o comparador repete a medida.

pub const ACESSO: u32 = 0xc000_0005;
pub const INSTRUCAO: u32 = 0xc000_001d;
pub const DIVISAO: u32 = 0xc000_0094;
pub const ESTOURO: u32 = 0xc000_0095;
pub const PRIVILEGIADA: u32 = 0xc000_0096;
pub const PILHA: u32 = 0xc000_00fd;
pub const PARADA: u32 = 0x8000_0003;
pub const PASSO: u32 = 0x8000_0004;
pub const GUARDA: u32 = 0x8000_0001;

/// Casos de `proibido.rs`, na ordem, e o código com que o processo termina.
pub const CASOS: [(&str, u32); 24] = [
    ("ler perto do zero", ACESSO),
    ("ler o kernel", ACESSO),
    ("gravar no kernel", ACESSO),
    ("gravar no código", ACESSO),
    ("gravar em constante", ACESSO),
    ("executar a pilha", ACESSO),
    ("desligar interrupções", PRIVILEGIADA),
    ("usar porta de dispositivo", PRIVILEGIADA),
    ("estourar a pilha", PILHA),
    ("chamar interrupção de dispositivo", ACESSO),
    ("instrução inválida", INSTRUCAO),
    ("dividir por zero", DIVISAO),
    ("ler endereço impossível", ACESSO),
    ("trocar a tabela de páginas", PRIVILEGIADA),
    ("passo a passo", PASSO),
    ("ponto de parada", PARADA),
    ("divisão que não cabe", ESTOURO),
    ("SSE desalinhado", ACESSO),
    ("parar o processador", PRIVILEGIADA),
    ("prefixo inválido", INSTRUCAO),
    ("ler registrador do processador", PRIVILEGIADA),
    ("pilha em endereço impossível", ACESSO),
    ("segmento inválido", ACESSO),
    ("saltar para endereço impossível", ACESSO),
];
