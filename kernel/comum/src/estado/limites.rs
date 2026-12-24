//! Limites de job por memória e tempo, e os avisos que o job manda a uma porta (spec K05).
//! As respostas foram medidas no Windows com o comparador `limites`.

use super::*;

/// Avisos de job, com os números públicos do Windows.
pub mod aviso {
    pub const FIM_DO_TEMPO_DO_JOB: u32 = 1;
    pub const FIM_DO_TEMPO_DO_PROCESSO: u32 = 2;
    pub const ATIVOS_DEMAIS: u32 = 3;
    pub const NENHUM_ATIVO: u32 = 4;
    pub const ENTROU: u32 = 6;
    pub const SAIU: u32 = 7;
    pub const SAIU_COM_FALHA: u32 = 8;
    pub const MEMORIA_DO_PROCESSO: u32 = 9;
    pub const MEMORIA_DO_JOB: u32 = 10;
}

/// Código de saída de quem passou do tempo: a cota acabou.
pub const COTA_ACABOU: u32 = 0xc000_0044;

/// Códigos que a Microsoft documenta como fim anormal.
fn com_falha(codigo: u32) -> bool {
    matches!(
        codigo,
        0x8000_0001..=0x8000_0004
            | 0xc000_0005 | 0xc000_0006 | 0xc000_001d | 0xc000_0025 | 0xc000_0026
            | 0xc000_008c..=0xc000_0096
            | 0xc000_00fd | 0xc000_013a
    )
}

impl Estado {
    /// Manda um aviso à porta do job. Sem handles para ele, o job se cala.
    pub(super) fn avisar_do_job(&mut self, job: Id, mensagem: u32, processo: Id) {
        let Some(o) = self.objetos.get(&job).filter(|o| o.handles > 0) else { return };
        let Tipo::Job(Job { porta: Some((porta, chave)), .. }) = o.tipo else { return };
        let vazio = mensagem == aviso::NENHUM_ATIVO;
        // O aviso de vazio é um só: se ainda está na porta, volta a ela depois de lido.
        if vazio && self.job(job).is_ok_and(|j| j.vazio.0) {
            self.job_mut(job).vazio.1 = true;
            return;
        }
        // Uma porta cheia ou fechada perde o aviso.
        let c = Conclusao { chave, bytes: mensagem, erro: 0, onde: processo.into() };
        if vazio {
            // Antes de pôr, porque alguém pode estar à espera e já o levar.
            self.job_mut(job).vazio.0 = true;
        }
        if self.por_conclusao(porta, c, vazio.then_some(job)).is_err() && vazio {
            self.job_mut(job).vazio.0 = false;
        }
    }

    /// Liga o job a uma porta, uma vez só. Ela recebe já um aviso por processo que está nele.
    pub fn ligar_porta(&mut self, job: Id, porta: Id, chave: u64) -> Result<(), Erro> {
        if !matches!(self.tipo(porta), Some(Tipo::Conclusao(_))) {
            return Err(Erro::TipoErrado);
        }
        if self.job(job)?.porta.is_some() {
            return Err(Erro::Parametro);
        }
        self.job_mut(job).porta = Some((porta, chave));
        self.segurar(porta);
        for p in self.processos_do_job(job) {
            self.avisar_do_job(job, aviso::ENTROU, p);
        }
        self.concluir();
        Ok(())
    }

    pub fn mudar_limites(&mut self, objeto: Id, l: Limites) -> Result<(), Erro> {
        self.job(objeto)?;
        let zero = |v: Option<u64>| v == Some(0);
        if zero(l.memoria_do_processo) || zero(l.memoria_do_job) || zero(l.tempo_do_processo) || zero(l.tempo_do_job) {
            return Err(Erro::Parametro);
        }
        let j = self.job_mut(objeto);
        j.limites = l;
        // O tempo do job conta a partir de agora.
        j.acaba_em = l.tempo_do_job.map(|t| j.tempo.saturating_add(t));
        Ok(())
    }

    // --- memória ---

    fn paginas_do_job(&self, job: Id) -> u64 {
        self.processos_do_job(job).iter().map(|p| self.processos[p].paginas).sum()
    }

    /// Se o processo pode efetivar mais `n` páginas. A primeira recusa de cada processo é avisada.
    pub fn pode_efetivar(&mut self, processo: Id, n: u64) -> Result<(), Erro> {
        let p = self.processos.get(&processo).ok_or(Erro::Terminou)?;
        if n == 0 || p.job.is_none() {
            return Ok(());
        }
        let usa = p.paginas.saturating_add(n);
        let cadeia = self.cadeia(p.job);
        let limites = |j: &Id| self.job(*j).map(|j| j.limites).unwrap_or_default();
        // Dos jobs um dentro do outro, vale o limite mais apertado.
        let menor = cadeia.iter().filter_map(|j| Some((limites(j).memoria_do_processo?, *j))).min();
        let recusa = match menor {
            Some((m, j)) if usa > m => Some((j, aviso::MEMORIA_DO_PROCESSO)),
            _ => cadeia
                .iter()
                .find(|j| limites(j).memoria_do_job.is_some_and(|m| self.paginas_do_job(**j).saturating_add(n) > m))
                .map(|j| (*j, aviso::MEMORIA_DO_JOB)),
        };
        let Some((job, mensagem)) = recusa else { return Ok(()) };
        if !core::mem::replace(&mut self.processos.get_mut(&processo).expect("conferido").avisou, true) {
            self.avisar_do_job(job, mensagem, processo);
            self.concluir();
        }
        Err(Erro::SemMemoria)
    }

    /// Quem acabou de entrar em jobs que assim passaram do limite de memória fica, mas o mais
    /// interno deles avisa.
    pub(super) fn avisar_se_nao_cabe(&mut self, novos: &[Id], processo: Id) {
        let passou = |j: &&Id| self.job(**j).is_ok_and(|x| x.limites.memoria_do_job.is_some_and(|m| self.paginas_do_job(**j) > m));
        let passou = novos.iter().find(passou).copied();
        // Entrar em outro job deixa o processo ser avisado mais uma vez.
        self.processos.get_mut(&processo).expect("acabou de entrar").avisou = passou.is_some();
        if let Some(j) = passou {
            self.avisar_do_job(j, aviso::MEMORIA_DO_JOB, processo);
        }
    }

    /// O processo tem agora este total de páginas efetivadas.
    pub fn efetivou(&mut self, processo: Id, paginas: u64) {
        let Some(p) = self.processos.get_mut(&processo) else { return };
        p.paginas = paginas;
        let job = p.job;
        self.anotar_picos(job, paginas);
    }

    pub(super) fn anotar_picos(&mut self, job: Option<Id>, do_processo: u64) {
        for j in self.cadeia(job) {
            let total = self.paginas_do_job(j);
            let j = self.job_mut(j);
            j.picos = [j.picos[0].max(do_processo), j.picos[1].max(total)];
        }
    }

    // --- tempo ---

    /// A thread atual passou `pulsos` no código do programa. Quem esgota o tempo é encerrado.
    pub fn gastar(&mut self, pulsos: u64) {
        let Some(processo) = self.atual().and_then(|t| self.processo_da(t)) else { return };
        let p = self.processos.get_mut(&processo).expect("tem thread");
        p.tempo += pulsos;
        let (tempo, job) = (p.tempo, p.job);
        let cadeia = self.cadeia(job);
        for j in &cadeia {
            self.job_mut(*j).tempo += pulsos;
        }
        let menor = cadeia.iter().filter_map(|j| Some((self.job(*j).ok()?.limites.tempo_do_processo?, *j))).min();
        if let Some((_, j)) = menor.filter(|(m, _)| tempo >= *m) {
            self.avisar_do_job(j, aviso::FIM_DO_TEMPO_DO_PROCESSO, processo);
            self.acabar_com([processo].into());
        }
        for j in cadeia {
            // O processo pode ter sido o último a segurar o job.
            let Ok(x) = self.job(j) else { continue };
            if x.acaba_em.is_none_or(|a| x.tempo < a) {
                continue;
            }
            let so_avisa = x.limites.avisar_no_fim;
            self.avisar_do_job(j, aviso::FIM_DO_TEMPO_DO_JOB, 0);
            if so_avisa {
                // O limite deixa de valer.
                self.job_mut(j).acaba_em = None;
            } else {
                // Ele continua esgotado, e não aceita mais ninguém até ganhar outro limite.
                self.acabar_com(self.processos_do_job(j));
            }
        }
        self.concluir();
    }

    /// Encerra processos que passaram de um limite, e conta isso nos jobs deles. A saída deles não
    /// é avisada, porque o limite já foi.
    fn acabar_com(&mut self, processos: Vec<Id>) {
        for p in processos {
            // O fim de um pode ter levado outro junto.
            let Some(x) = self.processos.get_mut(&p) else { continue };
            x.calado = true;
            let job = x.job;
            for j in self.cadeia(job) {
                self.job_mut(j).terminados += 1;
            }
            self.encerrar_processo(p, COTA_ACABOU);
        }
    }

    // --- fim ---

    /// Tira das contas um processo que acabou, e avisa: primeiro que ele saiu, depois os jobs que
    /// ficaram vazios, sempre do mais interno para o de fora.
    pub(super) fn sair_do_job(&mut self, job: Option<Id>, processo: Id, codigo: u32, calado: bool) {
        let cadeia = self.cadeia(job);
        for &j in &cadeia {
            self.job_mut(j).ativos -= 1;
            if !calado {
                self.avisar_do_job(j, if com_falha(codigo) { aviso::SAIU_COM_FALHA } else { aviso::SAIU }, processo);
            }
        }
        for j in cadeia {
            if self.job(j).is_ok_and(|j| j.ativos == 0) {
                self.avisar_do_job(j, aviso::NENHUM_ATIVO, 0);
            }
        }
        if let Some(j) = job {
            self.soltar(j);
        }
    }
}
