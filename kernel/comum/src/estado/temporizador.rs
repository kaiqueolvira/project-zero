//! Temporizadores: objetos que ficam sinalizados quando chega a hora (spec K04).

use super::*;

/// Duração de um pulso, em unidades de 100 ns.
pub const PULSO: u64 = 156_250;

impl Tipo {
    /// Temporizador parado. Manual fica sinalizado até ser armado de novo; o outro libera uma espera por vez.
    pub fn temporizador(manual: bool) -> Self {
        Tipo::Temporizador { sinal: false, manual, vence: None, periodo: 0 }
    }
}

impl Estado {
    /// Faz o temporizador vencer daqui a `atraso`, em unidades de 100 ns, e depois a cada
    /// `periodo` milissegundos, se não for zero. Armar apaga o sinal e o que estava marcado.
    pub fn armar(&mut self, objeto: Id, atraso: u64, periodo: u32) -> Result<(), Erro> {
        if periodo > i32::MAX as u32 {
            return Err(Erro::Parametro);
        }
        let quando = (self.agora * PULSO).saturating_add(atraso);
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Temporizador { sinal, vence, periodo: p, .. }) => {
                (*sinal, *vence, *p) = (false, Some(quando), periodo);
            }
            _ => return Err(Erro::TipoErrado),
        }
        if !self.armados.contains(&objeto) {
            self.armados.push(objeto);
        }
        if atraso == 0 {
            self.vencer(objeto);
            self.concluir();
        }
        Ok(())
    }

    /// Para o temporizador. O sinal fica como estava.
    pub fn cancelar_temporizador(&mut self, objeto: Id) -> Result<(), Erro> {
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Temporizador { vence, .. }) => *vence = None,
            _ => return Err(Erro::TipoErrado),
        }
        self.armados.retain(|a| *a != objeto);
        Ok(())
    }

    /// Sinaliza os temporizadores cuja hora chegou.
    pub(super) fn vencer_todos(&mut self) {
        if self.armados.is_empty() {
            return;
        }
        self.armados.clone().into_iter().for_each(|o| self.vencer(o));
        self.concluir();
    }

    fn vencer(&mut self, objeto: Id) {
        let agora = self.agora * PULSO;
        let Some(Tipo::Temporizador { sinal, vence, periodo, .. }) = self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) else {
            return;
        };
        let Some(hora) = vence.filter(|v| *v <= agora) else { return };
        *sinal = true;
        // Conta a partir da hora marcada, e não do pulso, para não atrasar um pouco a cada vez.
        // Períodos que já passaram inteiros valem um sinal só.
        let passo = u64::from(*periodo) * 10_000;
        *vence = (agora - hora).checked_div(passo).map(|n| hora + (n + 1) * passo);
        if vence.is_none() {
            self.armados.retain(|a| *a != objeto);
        }
        self.despertar(objeto);
    }
}
