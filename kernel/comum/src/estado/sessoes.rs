//! Sessões: cada usuário que entra tem os próprios nomes de objetos (spec S05).

use super::*;
use crate::seguranca::*;

impl Estado {
    /// Sessão de um processo. Vale a ficha dele, não a que uma thread tenha emprestada.
    pub fn sessao(&self, processo: Id) -> u16 {
        self.ficha_do_processo(processo).and_then(|f| self.ficha(f).ok()).map_or(0, |f| f.sessao)
    }

    /// Onde um nome mora: `Global\\` leva aos nomes de todos, e `Local\\` ou nada, aos da sessão.
    pub(super) fn lugar_do_nome(&self, processo: Id, nome: &str) -> (u16, String) {
        if let Some(n) = nome.strip_prefix("Global\\") {
            return (0, n.into());
        }
        (self.sessao(processo), nome.strip_prefix("Local\\").unwrap_or(nome).into())
    }

    /// Fora da sessão zero, memória com nome de todos exige privilégio para nascer.
    pub(super) fn pode_nomear(&self, processo: Id, tipo: &Tipo, nome: Option<&(u16, String)>) -> Result<(), Erro> {
        let de_todos = matches!(tipo, Tipo::Secao(_)) && nome.is_some_and(|n| n.0 == 0);
        if de_todos && self.sessao(processo) != 0 && self.tem_privilegio(processo, PRIVILEGIO_CRIAR_GLOBAL).is_err() {
            return Err(Erro::AcessoNegado);
        }
        Ok(())
    }

    /// Número para uma sessão nova. Não volta a ser usado.
    pub fn nova_sessao(&mut self, processo: Id) -> Result<u16, Erro> {
        self.tem_privilegio(processo, PRIVILEGIO_SISTEMA)?;
        self.ultima_sessao = self.ultima_sessao.checked_add(1).ok_or(Erro::Limite)?;
        Ok(self.ultima_sessao)
    }

    /// Encerra todos os programas de uma sessão, a pedido do sistema ou de alguém dela. Devolve
    /// quantos eram.
    pub fn encerrar_sessao(&mut self, processo: Id, sessao: u16, codigo: u32) -> Result<usize, Erro> {
        if sessao == 0 {
            return Err(Erro::Parametro);
        }
        if self.sessao(processo) != sessao {
            self.tem_privilegio(processo, PRIVILEGIO_SISTEMA)?;
        }
        let dela: Vec<Id> = self.processos.keys().copied().filter(|p| self.sessao(*p) == sessao).collect();
        dela.iter().for_each(|p| self.encerrar_processo(*p, codigo));
        Ok(dela.len())
    }
}
