//! Busca de arquivos por padrão.

use crate::arquivos::resumo;
use crate::caminhos::{chave, completar, ler_nome, localizar_completo, Alvo};
use crate::canais::{traduzir, HANDLE_INVALIDO};
use crate::*;
use basculante_plataforma::arquivos::{dados, listar, Dados, Tipo};
use std::sync::{Mutex, MutexGuard};

type Item = (String, Dados);
type Buscas = Vec<Option<std::vec::IntoIter<Item>>>;

/// Resultados que ainda faltam entregar de cada busca aberta.
static BUSCAS: Mutex<Buscas> = Mutex::new(Vec::new());
/// Longe dos handles de arquivo, para um não ser aceito no lugar do outro.
const PRIMEIRA: usize = 0x5000_0000;

fn buscas() -> MutexGuard<'static, Buscas> {
    BUSCAS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Confere um nome com um padrão, pelas regras documentadas de `*`, `?` e do ponto antes deles.
fn combina(padrao: &str, nome: &str) -> bool {
    #[derive(Clone, Copy, PartialEq)]
    enum P {
        Letra(u16),
        /// Um caractere qualquer, ou nada diante de um ponto ou do fim.
        Um,
        Varios,
        /// Um ponto, ou nada no fim do nome.
        Ponto,
    }
    if padrao == "*.*" {
        return true;
    }
    // `*.` no fim: só nomes sem ponto, mais as entradas `.` e `..`.
    let (padrao, sem_ponto) = match padrao.strip_suffix('.') {
        Some(p) if p.ends_with('*') => (p, true),
        _ => (padrao, false),
    };
    if sem_ponto && nome.contains('.') && nome != "." && nome != ".." {
        return false;
    }
    let padrao = chave(padrao);
    let curinga = |c: Option<&u16>| c == Some(&u16::from(b'*')) || c == Some(&u16::from(b'?'));
    let padrao: Vec<P> = (0..padrao.len())
        .map(|i| match u8::try_from(padrao[i]) {
            Ok(b'*') => P::Varios,
            Ok(b'?') => P::Um,
            Ok(b'.') if curinga(padrao.get(i + 1)) => P::Ponto,
            _ => P::Letra(padrao[i]),
        })
        .collect();
    let so_pontos = matches!(nome, "." | "..");
    let nome = chave(nome);
    const PONTO: u16 = b'.' as u16;

    // Posições do padrão alcançáveis depois de cada caractere do nome.
    let avancar = |vivos: &mut Vec<bool>, proximo: Option<u16>| {
        for i in 0..padrao.len() {
            let vazio = match padrao[i] {
                P::Varios => true,
                P::Um => proximo.is_none_or(|c| c == PONTO),
                P::Ponto => proximo.is_none(),
                P::Letra(_) => false,
            };
            if vivos[i] && vazio {
                vivos[i + 1] = true;
            }
        }
    };
    let mut vivos = vec![false; padrao.len() + 1];
    vivos[0] = true;
    for (n, c) in nome.iter().enumerate() {
        avancar(&mut vivos, Some(*c));
        let mut novos = vec![false; vivos.len()];
        for i in (0..padrao.len()).filter(|i| vivos[*i]) {
            match padrao[i] {
                P::Varios => novos[i] = true,
                // Um ponto só conta como caractere nas entradas `.` e `..`.
                P::Um if *c != PONTO || so_pontos => novos[i + 1] = true,
                P::Ponto if *c == PONTO => novos[i + 1] = true,
                P::Letra(l) if l == *c => novos[i + 1] = true,
                _ => {}
            }
        }
        vivos = novos;
        avancar(&mut vivos, nome.get(n + 1).copied());
    }
    vivos[padrao.len()]
}

fn buscar(nome: &str) -> Result<Vec<Item>, u32> {
    let corte = nome.rfind(['\\', '/']).map_or(0, |i| i + 1);
    let (pasta, padrao) = nome.split_at(corte);
    if nome.is_empty() {
        return Err(ERRO_CAMINHO_NAO_ACHADO);
    }
    if padrao.is_empty() {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    if !padrao.contains(['*', '?']) {
        let completo = completar(nome).ok_or(ERRO_CAMINHO_NAO_ACHADO)?;
        return match localizar_completo(&completo)? {
            Alvo::Local(l) => {
                let d = l.dados.ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
                let n = l.caminho.file_name().ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
                Ok(vec![(n.to_string_lossy().into_owned(), d)])
            }
            Alvo::Nulo => Err(ERRO_ARQUIVO_NAO_ACHADO),
        };
    }
    let completa = completar(if pasta.is_empty() { "." } else { pasta });
    let local = match localizar_completo(&completa.ok_or(ERRO_CAMINHO_NAO_ACHADO)?)? {
        Alvo::Local(l) => l,
        Alvo::Nulo => return Err(ERRO_PASTA_INVALIDA),
    };
    let da_pasta = local.dados.ok_or(ERRO_CAMINHO_NAO_ACHADO)?;
    if da_pasta.tipo != Tipo::Pasta {
        return Err(ERRO_PASTA_INVALIDA);
    }
    let mut nomes = listar(&local.caminho).map_err(traduzir)?;
    nomes.sort_by_cached_key(|n| chave(n));
    let mut itens = Vec::new();
    if let Some(acima) = local.caminho.parent() {
        let de_cima = dados(acima).unwrap_or(da_pasta);
        itens.extend([(".".into(), da_pasta), ("..".into(), de_cima)]);
    }
    itens.retain(|(n, _): &Item| combina(padrao, n));
    for n in nomes.into_iter().filter(|n| combina(padrao, n)) {
        // Pode ter sumido entre a listagem e agora.
        if let Ok(d) = dados(&local.caminho.join(&n)) {
            itens.push((n, d));
        }
    }
    if itens.is_empty() {
        return Err(ERRO_ARQUIVO_NAO_ACHADO);
    }
    Ok(itens)
}

/// Estrutura documentada de 592 bytes: resumo, reservado, nome e nome curto (sempre vazio).
#[repr(C)]
pub struct Achado {
    resumo: [u32; 9],
    reservado: [u32; 2],
    nome: [u16; 260],
    curto: [u16; 14],
}

/// # Safety
/// `saida` precisa apontar para uma estrutura gravável.
unsafe fn entregar((nome, dados): &Item, saida: *mut Achado) {
    let mut a = Achado {
        resumo: resumo(dados),
        reservado: [0; 2],
        nome: [0; 260],
        curto: [0; 14],
    };
    for (para, de) in a.nome[..259].iter_mut().zip(nome.encode_utf16()) {
        *para = de;
    }
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(a) };
}

/// # Safety
/// `padrao` precisa ser nulo ou terminar em zero; `saida`, apontar para 592 bytes graváveis.
pub unsafe extern "win64" fn find_first_file_ex(
    padrao: *const u16,
    nivel: u32,
    saida: *mut Achado,
    modo: u32,
    _filtro: usize,
    _opcoes: u32,
) -> usize {
    if nivel > 1 || modo > 1 || saida.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, HANDLE_INVALIDO);
    }
    // SAFETY: garantido por quem chama.
    let padrao = unsafe { ler_nome(padrao) }.unwrap_or_default();
    let mut itens = match buscar(&padrao) {
        Ok(i) => i.into_iter(),
        Err(e) => return falhar(e, HANDLE_INVALIDO),
    };
    if let Some(primeiro) = itens.next() {
        // SAFETY: garantido por quem chama.
        unsafe { entregar(&primeiro, saida) };
    }
    let mut b = buscas();
    let i = b.iter().position(Option::is_none).unwrap_or(b.len());
    if i == b.len() {
        b.push(None);
    }
    b[i] = Some(itens);
    PRIMEIRA + i * 16
}

/// # Safety
/// Como em `find_first_file_ex`.
pub unsafe extern "win64" fn find_first_file(padrao: *const u16, saida: *mut Achado) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { find_first_file_ex(padrao, 0, saida, 0, 0, 0) }
}

fn posicao(handle: usize) -> Option<usize> {
    let i = handle.checked_sub(PRIMEIRA)?;
    i.is_multiple_of(16).then_some(i / 16)
}

/// # Safety
/// `saida` precisa apontar para 592 bytes graváveis.
pub unsafe extern "win64" fn find_next_file(handle: usize, saida: *mut Achado) -> i32 {
    let mut b = buscas();
    let busca = posicao(handle).and_then(|i| b.get_mut(i)?.as_mut());
    verdade(match busca.map(Iterator::next) {
        Some(Some(item)) => {
            // SAFETY: garantido por quem chama.
            unsafe { entregar(&item, saida) };
            Ok(())
        }
        Some(None) => Err(ERRO_ACABARAM_OS_ARQUIVOS),
        None => Err(ERRO_HANDLE_INVALIDO),
    })
}

pub extern "win64" fn find_close(handle: usize) -> i32 {
    let tirada = posicao(handle).and_then(|i| buscas().get_mut(i)?.take());
    verdade(tirada.map(drop).ok_or(ERRO_HANDLE_INVALIDO))
}

#[cfg(test)]
mod testes {
    use super::combina;

    /// Resultados observados no Windows.
    #[test]
    fn combina_como_o_windows() {
        for (padrao, sim, nao) in [
            ("*.txt", "a.b.txt Dois.TXT", ". .. tres.c sub"),
            ("*.", ". .. sem_ponto sub zz~1", "a.b.txt tres.c"),
            ("???", ". .. sub _x", "a.b.txt tres.c zz~1"),
            ("????.*", ". .. a.b.txt Dois.TXT sub um.txt _x", "sem_ponto"),
            ("???.txt", "um.txt", "a.b.txt Dois.TXT"),
            ("t*s*", "tres.c", "Dois.TXT"),
        ] {
            assert!(sim.split(' ').all(|n| combina(padrao, n)), "{padrao}");
            assert!(!nao.split(' ').any(|n| combina(padrao, n)), "{padrao}");
        }
    }
}
