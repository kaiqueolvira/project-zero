//! Dados SINTÉTICOS do modo de teste (palco e `cargo test`). O app instalado nunca usa este módulo:
//! `main` só o chama com `fluent::em_teste()`.

use crate::acoes::{Acao, Trato};
use crate::dados::*;
use crate::exploracao;
use crate::mitiga;

fn t(s: &str) -> String {
    s.into()
}

pub fn estado() -> Estado {
    let ev = |numero, tipo, titulo: &str, detalhe: &str, quando: &str| Evento { numero, tipo, titulo: t(titulo), detalhe: t(detalhe), quando: t(quando), ..Default::default() };
    Estado {
        lido_em: t("dados de exemplo"),
        av: Lido::Valor(Antivirus {
            ligado: true,
            modo: t("Normal"),
            tempo_real: true,
            adulteracao: Some(true),
            versao_defs: t("1.400.100.0"),
            defs_em: Some(t("20/12/2025 08:12")),
            defs_velhas: false,
            versao_motor: t("1.1.25000.1"),
            versao_app: t("4.18.25000.1"),
            rapida_fim: Some(t("20/12/2025 09:30")),
            completa_fim: None,
            controle_inteligente: t("Off"),
            reiniciar: false,
        }),
        pref: Lido::Valor(Preferencias { nuvem: 2, amostras: 1, pua: 1, pastas_controladas: 0, dev_drive: Some(0), pastas_padrao: vec![t(r"C:\Users\Exemplo\Documents"), t(r"C:\Users\Exemplo\Pictures")] }),
        reservado: Reservado {
            ameacas: Lido::Valor(vec![Ameaca { id: 1001, nome: t("Exemplo:Win32/AmeacaFicticia"), gravidade: 5, categoria: 8, ativa: true, executou: false, itens: vec![t(r"file:_C:\Exemplo\baixado.exe")] }]),
            deteccoes: Lido::Valor(vec![
                Deteccao { ameaca: 1002, nome: t("Exemplo:Win32/Quarentenada"), gravidade: 4, estado: 3, quando: t("18/12/2025 21:07"), itens: vec![t(r"file:_C:\Exemplo\antigo.exe")], ..Default::default() },
                Deteccao { ameaca: 1003, nome: t("Exemplo:HTML/Permitida"), gravidade: 1, estado: 5, quando: t("02/12/2025 14:55"), itens: vec![t(r"file:_C:\Exemplo\pagina.html")], ..Default::default() },
            ]),
            exclusoes: Lido::Valor(vec![(TipoExclusao::Pasta, t(r"C:\Exemplo\Projetos")), (TipoExclusao::Extensao, t(".log")), (TipoExclusao::Processo, t("exemplo.exe"))]),
            pastas: Lido::Valor(vec![t(r"D:\Exemplo\Fotos")]),
            apps_permitidos: Lido::Valor(vec![t(r"C:\Exemplo\Editor\editor.exe")]),
            permitidas: Lido::Valor(vec![(1003, t("Exemplo:HTML/Permitida"))]),
            tpm: Lido::SemAdmin,
        },
        eventos: Lido::Valor(vec![
            ev(1001, TipoEvento::Verificacao, "Verificação concluída", "Tipo: Verificação rápida", "20/12/2025 09:30"),
            ev(2000, TipoEvento::Sistema, "Inteligência de segurança atualizada", "Versão: 1.400.100.0", "20/12/2025 08:12"),
            ev(1123, TipoEvento::Bloqueio, "Acesso a pasta protegida bloqueado", "Alvo: C:\\Exemplo\\Documentos\nPrograma: C:\\Exemplo\\desconhecido.exe", "19/12/2025 17:44"),
            ev(1117, TipoEvento::Ameaca, "Ação tomada: Exemplo:Win32/Quarentenada", "Gravidade: Alta\nAção: Quarentena", "18/12/2025 21:08"),
        ]),
        perfis: Lido::Valor(
            [1, 2, 4].map(|id| Perfil { id, ligado: true, bloquear_tudo: false, entrada_bloqueada: true, avisar: true, ativo: id == 2 }).to_vec(),
        ),
        redes: Lido::Valor(vec![(t("Rede de exemplo"), 1)]),
        apps_fw: Lido::Valor(
            [("Área de Trabalho Remota", false, false), ("Compartilhamento de Arquivo e Impressora", true, false), ("Editor de exemplo", true, true), ("Jogo de exemplo", true, false), ("Núcleo de Rede", true, true)]
                .map(|(n, a, b)| AppFw { nome: t(n), chave: format!("r:{n}"), privada: a, publica: b })
                .to_vec(),
        ),
        reputacao: Reputacao {
            apps: Lido::Valor(Some(t("Warn"))),
            apps_politica: None,
            edge: Lido::Valor(Some(1)),
            edge_pua: Lido::Valor(Some(1)),
            loja: Lido::Valor(None),
            controle: Lido::Valor(Some(0)),
        },
        mit_sistema: Lido::Valor(vec![]),
        mit_extras: Lido::Valor(vec![(t("leitor.exe"), (0..mitiga::EXTRAS.len()).map(|i| matches!(i, 2 | 5 | 9)).collect())]),
        mit_programas: Lido::Valor(vec![(t("exemplo.exe"), exploracao::com_campo(&[], 9, 1)), (t("leitor.exe"), exploracao::com_campo(&exploracao::com_campo(&[], 0, 1), 11, 1))]),
        disp: Dispositivo {
            hvci_rodando: Lido::Valor(true),
            hvci_ligado: Lido::Valor(Some(1)),
            vbs: Lido::Valor(2),
            credenciais: Lido::Valor(false),
            tem_dma: Lido::Valor(true),
            tem_smm: Lido::Valor(false),
            lsa: Lido::Valor(Some(2)),
            lista_drivers: Lido::Valor(Some(1)),
            boot_seguro: Lido::Valor(Some(1)),
            tpm: Lido::Valor(Some(t("2.0"))),
        },
        saude: Saude {
            discos: Lido::Valor(vec![Disco { letra: t("C:"), livre: 210 << 30, total: 476 << 30 }, Disco { letra: t("D:"), livre: 40 << 30, total: 931 << 30 }]),
            bateria: Lido::Valor(Bateria { existe: true, porcento: Some(83), na_tomada: true, economia: false }),
            hora: Lido::Valor((true, false)),
            falhas: Lido::Valor(2),
            drivers: Lido::Valor(0),
        },
        conta: Conta { pin: Lido::Valor(true), rosto: Lido::Valor(false), digital: Lido::Valor(true), bloqueio_dinamico: Lido::Valor(false) },
        provedores: Lido::Valor(vec![Provedor { nome: t("Windows Defender"), tipo: "Antivírus", estado: 1, atualizado: Some(true) }]),
        central: Lido::Valor(vec![("Antivírus", 0), ("Firewall", 0), ("Atualizações automáticas", 0), ("Controle de Conta de Usuário", 0)]),
        avisos: Lido::Valor(vec![true; NOTIFICACOES.len()]),
    }
}

/// O que se vê quando o Windows só responde a administradores (`SEG_DEMO=sem-admin`).
pub fn sem_admin() -> Estado {
    Estado {
        av: Lido::SemAdmin,
        pref: Lido::SemAdmin,
        eventos: Lido::SemAdmin,
        reservado: Reservado {
            ameacas: Lido::SemAdmin,
            deteccoes: Lido::SemAdmin,
            exclusoes: Lido::SemAdmin,
            pastas: Lido::SemAdmin,
            apps_permitidos: Lido::SemAdmin,
            permitidas: Lido::SemAdmin,
            tpm: Lido::SemAdmin,
        },
        ..estado()
    }
}

/// Faz de conta que a ação deu certo, só nos dados de exemplo.
pub fn simular(e: &mut Estado, a: &Acao) {
    use Acao::*;
    fn m<T>(l: &mut Lido<T>, f: impl FnOnce(&mut T)) {
        if let Lido::Valor(v) = l {
            f(v)
        }
    }
    fn por<T: PartialEq>(v: &mut Vec<T>, x: T, sim: bool) {
        v.retain(|y| *y != x);
        if sim {
            v.push(x);
        }
    }
    let r = &mut e.reservado;
    let perfil = |l: &mut Lido<Vec<Perfil>>, id: i32, f: &dyn Fn(&mut Perfil)| m(l, |v| v.iter_mut().filter(|p| p.id == id).for_each(f));
    match a.clone() {
        LerAdmin => r.tpm = Lido::Valor(vec![(t("Fabricante"), t("EXEMPLO")), (t("Habilitado"), t("Sim"))]),
        TempoReal(v) => m(&mut e.av, |x| x.tempo_real = v),
        Nuvem(v) => m(&mut e.pref, |x| x.nuvem = if v { 2 } else { 0 }),
        Amostras(v) => m(&mut e.pref, |x| x.amostras = v),
        DevDrive(v) => m(&mut e.pref, |x| x.dev_drive = Some(!v as u8)),
        Pua(v) => m(&mut e.pref, |x| x.pua = v),
        PastasControladas(v) => m(&mut e.pref, |x| x.pastas_controladas = v as u8),
        Exclusao(tp, p, v) => m(&mut r.exclusoes, |l| por(l, (tp, p), v)),
        PastaProtegida(p, v) => m(&mut r.pastas, |l| por(l, p, v)),
        AppPermitido(p, v) => m(&mut r.apps_permitidos, |l| por(l, p, v)),
        Tratar(id, trato) => {
            m(&mut r.ameacas, |l| l.iter_mut().filter(|x| x.id == id).for_each(|x| x.ativa = false));
            if trato == Trato::Permitir {
                m(&mut r.permitidas, |l| por(l, (id, String::new()), true));
            }
        }
        DesfazerPermissao(id) => m(&mut r.permitidas, |l| l.retain(|x| x.0 != id)),
        FwLigado(id, v) => perfil(&mut e.perfis, id, &|p| p.ligado = v),
        FwBloquear(id, v) => perfil(&mut e.perfis, id, &|p| p.bloquear_tudo = v),
        FwAvisar(id, v) => perfil(&mut e.perfis, id, &|p| p.avisar = v),
        FwRegra(c, p, v) => m(&mut e.apps_fw, |l| l.iter_mut().filter(|x| x.chave == c).for_each(|x| if p == 4 { x.publica = v } else { x.privada = v })),
        SmartApps(v) => e.reputacao.apps = Lido::Valor(Some(t(["Off", "Warn", "Block"][v as usize]))),
        SmartEdge(v) => e.reputacao.edge = Lido::Valor(Some(v as u32)),
        SmartEdgePua(v) => e.reputacao.edge_pua = Lido::Valor(Some(v as u32)),
        SmartLoja(v) => e.reputacao.loja = Lido::Valor(Some(v as u32)),
        MitSistema(i, v) => m(&mut e.mit_sistema, |b| *b = exploracao::com_campo(b, i, v)),
        MitPrograma(n, i, v) => m(&mut e.mit_programas, |l| {
            let b = l.iter().find(|x| x.0 == n).map(|x| x.1.clone()).unwrap_or_default();
            l.retain(|x| x.0 != n);
            l.push((n, exploracao::com_campo(&b, i, v)));
        }),
        MitExtra(n, i, v) => m(&mut e.mit_extras, |l| {
            let mut b = mitiga::do_programa(l, &n);
            b[i] = v;
            l.retain(|x| x.0 != n);
            l.push((n, b));
        }),
        MitApagar(n) => {
            m(&mut e.mit_extras, |l| l.retain(|x| x.0 != n));
            m(&mut e.mit_programas, |l| l.retain(|x| x.0 != n));
        }
        Memoria(v) => e.disp.hvci_ligado = Lido::Valor(Some(v as u32)),
        ListaDrivers(v) => e.disp.lista_drivers = Lido::Valor(Some(v as u32)),
        Avisos(i, v) => m(&mut e.avisos, |l| l[i] = v),
        FwPermitirApp(p, a, u) => m(&mut e.apps_fw, |l| l.push(AppFw { nome: p.clone(), chave: format!("r:{p}"), privada: a, publica: u })),
        VerificarRapida | VerificarCompleta | VerificarPasta(_) | VerificarOffline | Cancelar | Atualizar | Restaurar(_) | FwPadroes | MitImportar(_) => {}
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::acoes::confirmada;

    #[test]
    fn a_releitura_confere_a_mudanca() {
        for a in [
            TempoReal(false), Nuvem(false), Amostras(2), DevDrive(false), Pua(2), PastasControladas(true), Exclusao(TipoExclusao::Extensao, "tmp".into(), true),
            Exclusao(TipoExclusao::Extensao, ".log".into(), false), PastaProtegida(r"C:\X".into(), true), Tratar(1001, Trato::Remover), Tratar(1001, Trato::Permitir),
            DesfazerPermissao(1003), FwLigado(2, false), FwBloquear(4, true), FwRegra("r:Jogo de exemplo".into(), 4, true), SmartApps(0), SmartEdge(false), SmartLoja(true),
            MitSistema(10, 2), MitPrograma("exemplo.exe".into(), 0, 1), MitApagar("exemplo.exe".into()), Memoria(false), ListaDrivers(false), Avisos(2, false),
        ] {
            let mut e = estado();
            assert_eq!(confirmada(&a, &e), Some(false), "antes: {a:?}");
            simular(&mut e, &a);
            assert_eq!(confirmada(&a, &e), Some(true), "depois: {a:?}");
        }
    }
    use Acao::*;
}
