//! Decide se o que foi ouvido basta para agir.

use crate::comandos::{Acao, Risco, limiar};
use voz::Frase;

/// Parte mínima da fala que o comando tem de cobrir. Medido com o reconhecedor de verdade: a
/// confiança sozinha não separa conversa de comando ("que calor está fazendo aqui" virou
/// "clicar aqui" com 95%).
pub const COBERTURA: f32 = 0.75;

/// Devolve o motivo quando não basta.
pub fn confianca_basta(f: &Frase, a: &Acao, ajuste: f32) -> Result<(), String> {
    let r = a.risco();
    if f.cobertura < COBERTURA {
        return Err(format!("\"{}\" veio no meio de outra fala. Diga só o comando.", f.texto));
    }
    let precisa = limiar(r, ajuste);
    // Uma palavra mal ouvida puxa a frase para baixo.
    let tem = 0.75 * f.confianca + 0.25 * f.pior_palavra.min(f.confianca);
    if tem >= precisa && !(r == Risco::Alto && f.faixa < 0) {
        Ok(())
    } else {
        Err(format!("Ouvi \"{}\" com {}% de certeza e preciso de {}%. Repita.", f.texto, (tem * 100.0) as i32, (precisa * 100.0) as i32))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::comandos::JanelaAcao;

    #[test]
    fn fechar_pede_mais_certeza_que_abrir() {
        let diz = |c: f32| Frase { texto: "x".into(), confianca: c, pior_palavra: c, cobertura: 1.0, ..Default::default() };
        let abrir = Acao::AbrirApp("paint".into());
        let fechar = Acao::Janela(JanelaAcao::Fechar, Some("paint".into()));
        let f = diz(0.62);
        assert!(confianca_basta(&f, &abrir, 0.0).is_ok());
        assert!(confianca_basta(&f, &fechar, 0.0).is_err());
        assert!(confianca_basta(&f, &fechar, -1.0).is_err());
        assert!(confianca_basta(&diz(0.95), &fechar, 0.0).is_ok());
        // Uma palavra ruim derruba a frase.
        assert!(confianca_basta(&Frase { pior_palavra: 0.0, ..diz(0.9) }, &fechar, 0.0).is_err());
        // No meio de conversa não vale, com qualquer certeza.
        assert!(confianca_basta(&Frase { cobertura: 0.5, ..diz(0.99) }, &abrir, -0.2).is_err());
    }
}
