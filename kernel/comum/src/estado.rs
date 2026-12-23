//! Processos, threads, objetos e esperas (specs K02, K04 e K05).
//!
//! Só decide; quem troca registradores e tabelas de páginas é o kernel.

use crate::escala::{Escala, PRIORIDADES};
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

pub type Id = u32;

/// Pulsos que uma thread roda antes de dar a vez a outra de mesma prioridade.
pub const FATIA: u64 = 2;
pub const MAXIMO_ESPERA: usize = 64;
pub const MAXIMO_HANDLES: usize = 1024;
pub const MAXIMO_THREADS: usize = 64;
pub const MAXIMO_PROCESSOS: usize = 64;

/// Resultados de espera; os demais são o índice do objeto.
pub const ABANDONADO: u64 = 0x80;
pub const TEMPO_ESGOTADO: u64 = 0x102;

/// Códigos de erro das chamadas ao kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Erro {
    HandleInvalido = -1,
    TipoErrado = -2,
    Parametro = -3,
    Limite = -4,
    NaoEDono = -5,
    MemoriaInvalida = -6,
    SemMemoria = -7,
    NaoEncontrado = -8,
    ChamadaInvalida = -9,
    NaoTerminou = -10,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tipo {
    /// Manual fica sinalizado até alguém limpar; o outro libera uma espera por sinal.
    Evento { sinal: bool, manual: bool },
    Mutex { dono: Option<Id>, vezes: u32, abandonado: bool },
    Semaforo { atual: u32, maximo: u32 },
    Processo { id: Id, codigo: Option<i64> },
    Thread { id: Id, codigo: Option<i64> },
}

impl Tipo {
    fn mesmo(&self, o: &Tipo) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(o)
    }
}

struct Objeto {
    tipo: Tipo,
    referencias: u32,
    nome: Option<String>,
    /// Ordem de chegada.
    fila: VecDeque<Id>,
}

struct Espera {
    objetos: Vec<Id>,
    todos: bool,
    ate: Option<u64>,
}

struct Thread {
    processo: Id,
    objeto: Id,
    prioridade: u8,
    espera: Option<Espera>,
    resultado: u64,
}

struct Processo {
    objeto: Id,
    handles: Vec<Option<Id>>,
    threads: u32,
    codigo: Option<i64>,
}

#[derive(Default)]
pub struct Estado {
    agora: u64,
    proximo_id: Id,
    objetos: BTreeMap<Id, Objeto>,
    nomes: BTreeMap<String, Id>,
    processos: BTreeMap<Id, Processo>,
    threads: BTreeMap<Id, Thread>,
    escala: Escala,
    atual: Option<Id>,
    inicio_da_fatia: u64,
    threads_mortas: Vec<Id>,
    processos_mortos: Vec<(Id, i64)>,
}

impl Estado {
    fn novo_id(&mut self) -> Id {
        self.proximo_id += 1;
        self.proximo_id
    }

    // --- objetos e handles ---

    /// Objeto que já nasce com uma referência, de quem chamou.
    pub fn criar_solto(&mut self, tipo: Tipo) -> Id {
        let id = self.novo_id();
        self.objetos
            .insert(id, Objeto { tipo, referencias: 1, nome: None, fila: VecDeque::new() });
        id
    }

    fn soltar(&mut self, id: Id) {
        let Some(o) = self.objetos.get_mut(&id) else { return };
        o.referencias -= 1;
        if o.referencias == 0 {
            if let Some(n) = self.objetos.remove(&id).and_then(|o| o.nome) {
                self.nomes.remove(&n);
            }
        }
    }

    fn abrir(&mut self, processo: Id, objeto: Id) -> Result<u32, Erro> {
        let p = self.processos.get_mut(&processo).ok_or(Erro::NaoEncontrado)?;
        let o = self.objetos.get_mut(&objeto).ok_or(Erro::NaoEncontrado)?;
        let i = match p.handles.iter().position(Option::is_none) {
            Some(i) => i,
            None if p.handles.len() < MAXIMO_HANDLES => {
                p.handles.push(None);
                p.handles.len() - 1
            }
            None => return Err(Erro::Limite),
        };
        p.handles[i] = Some(objeto);
        o.referencias += 1;
        Ok((i as u32 + 1) * 4)
    }

    /// Cria um objeto ou, se o nome já existe com o mesmo tipo, abre o existente.
    /// O segundo valor diz se já existia.
    pub fn criar(
        &mut self,
        processo: Id,
        nome: Option<String>,
        tipo: Tipo,
    ) -> Result<(u32, bool), Erro> {
        if matches!(tipo, Tipo::Semaforo { atual, maximo } if maximo == 0 || atual > maximo) {
            return Err(Erro::Parametro);
        }
        if let Some(&id) = nome.as_ref().and_then(|n| self.nomes.get(n)) {
            if !self.objetos[&id].tipo.mesmo(&tipo) {
                return Err(Erro::TipoErrado);
            }
            return Ok((self.abrir(processo, id)?, true));
        }
        let id = self.criar_solto(tipo);
        let h = self.abrir(processo, id);
        if let (Ok(_), Some(n)) = (&h, nome) {
            self.nomes.insert(n.clone(), id);
            self.objetos.get_mut(&id).expect("recém-criado").nome = Some(n);
        }
        self.soltar(id);
        Ok((h?, false))
    }

    pub fn objeto(&self, processo: Id, handle: u32) -> Result<Id, Erro> {
        let i = (handle as usize / 4).checked_sub(1).filter(|_| handle.is_multiple_of(4));
        let p = self.processos.get(&processo).ok_or(Erro::NaoEncontrado)?;
        i.and_then(|i| *p.handles.get(i)?).ok_or(Erro::HandleInvalido)
    }

    pub fn fechar(&mut self, processo: Id, handle: u32) -> Result<(), Erro> {
        let o = self.objeto(processo, handle)?;
        let p = self.processos.get_mut(&processo).ok_or(Erro::NaoEncontrado)?;
        p.handles[handle as usize / 4 - 1] = None;
        self.soltar(o);
        Ok(())
    }

    pub fn tipo(&self, objeto: Id) -> Option<&Tipo> {
        self.objetos.get(&objeto).map(|o| &o.tipo)
    }

    pub fn mudar_evento(&mut self, objeto: Id, ligado: bool) -> Result<(), Erro> {
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Evento { sinal, .. }) => *sinal = ligado,
            _ => return Err(Erro::TipoErrado),
        }
        self.despertar(objeto);
        Ok(())
    }

    /// Devolve o valor anterior. Passar do máximo é erro e não muda nada.
    pub fn soltar_semaforo(&mut self, objeto: Id, n: u32) -> Result<u32, Erro> {
        let antes = match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Semaforo { atual, maximo }) => {
                let novo = atual.checked_add(n).filter(|v| n > 0 && v <= maximo);
                core::mem::replace(atual, novo.ok_or(Erro::Limite)?)
            }
            _ => return Err(Erro::TipoErrado),
        };
        self.despertar(objeto);
        Ok(antes)
    }

    pub fn soltar_mutex(&mut self, thread: Id, objeto: Id) -> Result<(), Erro> {
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Mutex { dono, vezes, .. }) => {
                if *dono != Some(thread) {
                    return Err(Erro::NaoEDono);
                }
                *vezes -= 1;
                if *vezes == 0 {
                    *dono = None;
                }
            }
            _ => return Err(Erro::TipoErrado),
        }
        self.despertar(objeto);
        Ok(())
    }

    // --- esperas ---

    fn pronto(&self, objeto: Id, thread: Id) -> bool {
        match &self.objetos[&objeto].tipo {
            Tipo::Evento { sinal, .. } => *sinal,
            Tipo::Mutex { dono, .. } => dono.is_none_or(|d| d == thread),
            Tipo::Semaforo { atual, .. } => *atual > 0,
            Tipo::Processo { codigo, .. } | Tipo::Thread { codigo, .. } => codigo.is_some(),
        }
    }

    /// Fica com o objeto. Diz se era um mutex abandonado.
    fn tomar(&mut self, objeto: Id, thread: Id) -> bool {
        match &mut self.objetos.get_mut(&objeto).expect("em espera").tipo {
            Tipo::Evento { sinal, manual } => *sinal &= *manual,
            Tipo::Semaforo { atual, .. } => *atual -= 1,
            Tipo::Mutex { dono, vezes, abandonado } => {
                *dono = Some(thread);
                *vezes += 1;
                return core::mem::take(abandonado);
            }
            Tipo::Processo { .. } | Tipo::Thread { .. } => {}
        }
        false
    }

    /// Tenta satisfazer a espera inteira de uma vez.
    fn tentar(&mut self, thread: Id, objetos: &[Id], todos: bool) -> Option<u64> {
        if objetos.is_empty() {
            return None;
        }
        if todos {
            if !objetos.iter().all(|&o| self.pronto(o, thread)) {
                return None;
            }
            let mut abandonado = false;
            for &o in objetos {
                abandonado |= self.tomar(o, thread);
            }
            return Some(if abandonado { ABANDONADO } else { 0 });
        }
        let i = objetos.iter().position(|&o| self.pronto(o, thread))?;
        Some(i as u64 | if self.tomar(objetos[i], thread) { ABANDONADO } else { 0 })
    }

    /// Resultado imediato, ou `None` se a thread atual foi bloqueada. Nesse caso o kernel troca
    /// de thread e, na volta, lê `resultado`. `limite` é em pulsos; `None` espera sem fim.
    /// Lista vazia só espera o tempo passar.
    pub fn esperar(
        &mut self,
        objetos: Vec<Id>,
        todos: bool,
        limite: Option<u64>,
    ) -> Result<Option<u64>, Erro> {
        let thread = self.atual.ok_or(Erro::Parametro)?;
        let repetido = (1..objetos.len()).any(|i| objetos[..i].contains(&objetos[i]));
        if objetos.len() > MAXIMO_ESPERA || repetido || (objetos.is_empty() && limite.is_none()) {
            return Err(Erro::Parametro);
        }
        if objetos.iter().any(|o| !self.objetos.contains_key(o)) {
            return Err(Erro::HandleInvalido);
        }
        if let Some(r) = self.tentar(thread, &objetos, todos) {
            return Ok(Some(r));
        }
        if limite == Some(0) {
            return Ok(Some(TEMPO_ESGOTADO));
        }
        for o in &objetos {
            let o = self.objetos.get_mut(o).expect("conferido acima");
            // Fechar o handle durante a espera não pode destruir o objeto.
            o.referencias += 1;
            o.fila.push_back(thread);
        }
        let ate = limite.map(|l| self.agora.saturating_add(l));
        self.threads.get_mut(&thread).expect("atual").espera = Some(Espera { objetos, todos, ate });
        Ok(None)
    }

    pub fn resultado(&self, thread: Id) -> u64 {
        self.threads.get(&thread).map_or(0, |t| t.resultado)
    }

    /// Tira a thread de todas as filas de espera.
    fn largar_espera(&mut self, thread: Id) -> bool {
        let Some(e) = self.threads.get_mut(&thread).and_then(|t| t.espera.take()) else {
            return false;
        };
        for o in e.objetos {
            if let Some(x) = self.objetos.get_mut(&o) {
                x.fila.retain(|&t| t != thread);
            }
            self.soltar(o);
        }
        true
    }

    fn acordar(&mut self, thread: Id, resultado: u64) {
        if self.largar_espera(thread) {
            let t = self.threads.get_mut(&thread).expect("tinha espera");
            t.resultado = resultado;
            self.escala.por(thread, t.prioridade, self.agora);
        }
    }

    /// Entrega um objeto que mudou a quem o espera, por ordem de chegada.
    fn despertar(&mut self, objeto: Id) {
        let mut i = 0;
        while let Some(&t) = self.objetos.get(&objeto).and_then(|o| o.fila.get(i)) {
            let e = self.threads[&t].espera.as_ref().expect("está na fila");
            let (objetos, todos) = (e.objetos.clone(), e.todos);
            match self.tentar(t, &objetos, todos) {
                // Sai da fila, então a próxima ocupa a mesma posição.
                Some(r) => self.acordar(t, r),
                None => i += 1,
            }
        }
    }

    // --- processos e threads ---

    /// Processo sem threads; o handle dele vai para `dono`, se houver.
    pub fn criar_processo(&mut self, dono: Option<Id>) -> Result<(Id, u32), Erro> {
        if self.processos.len() >= MAXIMO_PROCESSOS {
            return Err(Erro::Limite);
        }
        let id = self.novo_id();
        let objeto = self.criar_solto(Tipo::Processo { id, codigo: None });
        let h = match dono.map(|d| self.abrir(d, objeto)).transpose() {
            Ok(h) => h.unwrap_or(0),
            Err(e) => {
                self.soltar(objeto);
                return Err(e);
            }
        };
        self.processos
            .insert(id, Processo { objeto, handles: Vec::new(), threads: 0, codigo: None });
        Ok((id, h))
    }

    /// Thread pronta para rodar; o handle vai para o próprio processo se `com_handle`.
    pub fn criar_thread(
        &mut self,
        processo: Id,
        prioridade: u8,
        com_handle: bool,
    ) -> Result<(Id, u32), Erro> {
        if usize::from(prioridade) >= PRIORIDADES {
            return Err(Erro::Parametro);
        }
        let p = self.processos.get(&processo).ok_or(Erro::NaoEncontrado)?;
        if p.threads as usize >= MAXIMO_THREADS || p.codigo.is_some() {
            return Err(Erro::Limite);
        }
        let id = self.novo_id();
        let objeto = self.criar_solto(Tipo::Thread { id, codigo: None });
        let h = if com_handle {
            match self.abrir(processo, objeto) {
                Ok(h) => h,
                Err(e) => {
                    self.soltar(objeto);
                    return Err(e);
                }
            }
        } else {
            0
        };
        self.processos.get_mut(&processo).expect("conferido").threads += 1;
        self.threads
            .insert(id, Thread { processo, objeto, prioridade, espera: None, resultado: 0 });
        self.escala.por(id, prioridade, self.agora);
        Ok((id, h))
    }

    /// Encerra a thread. Se era a última, o processo acaba com o mesmo código.
    pub fn encerrar_thread(&mut self, thread: Id, codigo: i64) {
        if !self.threads.contains_key(&thread) {
            return;
        }
        self.largar_espera(thread);
        self.escala.tirar(thread);
        let t = self.threads.remove(&thread).expect("conferida");
        if self.atual == Some(thread) {
            self.atual = None;
        }
        self.threads_mortas.push(thread);
        let abandonados: Vec<Id> = self
            .objetos
            .iter_mut()
            .filter_map(|(id, o)| match &mut o.tipo {
                Tipo::Mutex { dono, vezes, abandonado } if *dono == Some(thread) => {
                    (*dono, *vezes, *abandonado) = (None, 0, true);
                    Some(*id)
                }
                _ => None,
            })
            .collect();
        abandonados.into_iter().for_each(|o| self.despertar(o));
        self.terminar_objeto(t.objeto, codigo);
        let p = self.processos.get_mut(&t.processo).expect("a thread tinha processo");
        p.threads -= 1;
        if p.threads == 0 {
            let codigo = p.codigo.unwrap_or(codigo);
            let p = self.processos.remove(&t.processo).expect("conferido");
            p.handles.into_iter().flatten().for_each(|o| self.soltar(o));
            self.terminar_objeto(p.objeto, codigo);
            self.processos_mortos.push((t.processo, codigo));
        }
    }

    fn terminar_objeto(&mut self, objeto: Id, c: i64) {
        if let Some(Tipo::Processo { codigo, .. } | Tipo::Thread { codigo, .. }) =
            self.objetos.get_mut(&objeto).map(|o| &mut o.tipo)
        {
            *codigo = Some(c);
        }
        self.despertar(objeto);
        self.soltar(objeto);
    }

    /// Encerra todas as threads. O primeiro código dado é o que vale.
    pub fn encerrar_processo(&mut self, processo: Id, codigo: i64) {
        let Some(p) = self.processos.get_mut(&processo) else { return };
        p.codigo.get_or_insert(codigo);
        if p.threads == 0 {
            // Ainda em construção: não há thread cuja saída o encerre.
            let p = self.processos.remove(&processo).expect("conferido");
            p.handles.into_iter().flatten().for_each(|o| self.soltar(o));
            self.terminar_objeto(p.objeto, codigo);
            self.processos_mortos.push((processo, codigo));
            return;
        }
        let threads: Vec<Id> =
            self.threads.iter().filter(|(_, t)| t.processo == processo).map(|(i, _)| *i).collect();
        threads.into_iter().for_each(|t| self.encerrar_thread(t, codigo));
    }

    pub fn processo_da(&self, thread: Id) -> Option<Id> {
        self.threads.get(&thread).map(|t| t.processo)
    }

    /// Muda a prioridade da thread atual.
    pub fn mudar_prioridade(&mut self, prioridade: u8) -> Result<(), Erro> {
        if usize::from(prioridade) >= PRIORIDADES {
            return Err(Erro::Parametro);
        }
        let t = self.atual.and_then(|t| self.threads.get_mut(&t)).ok_or(Erro::NaoEncontrado)?;
        t.prioridade = prioridade;
        Ok(())
    }

    /// Threads e processos (com o código) encerrados desde a última chamada, para o kernel liberar a memória.
    pub fn recolher(&mut self) -> (Vec<Id>, Vec<(Id, i64)>) {
        (core::mem::take(&mut self.threads_mortas), core::mem::take(&mut self.processos_mortos))
    }

    // --- tempo e troca ---

    pub fn agora(&self) -> u64 {
        self.agora
    }

    pub fn atual(&self) -> Option<Id> {
        self.atual
    }

    /// Avança o relógio. Verdadeiro se convém trocar de thread.
    pub fn pulso(&mut self) -> bool {
        self.agora += 1;
        let vencidas: Vec<Id> = self
            .threads
            .iter()
            .filter(|(_, t)| {
                t.espera.as_ref().and_then(|e| e.ate).is_some_and(|a| a <= self.agora)
            })
            .map(|(i, _)| *i)
            .collect();
        vencidas.into_iter().for_each(|t| self.acordar(t, TEMPO_ESGOTADO));
        self.convem_trocar()
    }

    pub fn convem_trocar(&self) -> bool {
        let Some(maior) = self.escala.maior() else { return false };
        let Some(t) = self.atual.and_then(|t| self.threads.get(&t)) else { return true };
        maior > t.prioridade || self.agora - self.inicio_da_fatia >= FATIA
    }

    /// Escolhe quem roda agora. `None` quer dizer que não há nada a fazer.
    pub fn trocar(&mut self) -> Option<Id> {
        if let Some(a) = self.atual.take() {
            if let Some(t) = self.threads.get(&a).filter(|t| t.espera.is_none()) {
                self.escala.por(a, t.prioridade, self.agora);
            }
        }
        self.atual = self.escala.proxima(self.agora);
        self.inicio_da_fatia = self.agora;
        self.atual
    }
}
