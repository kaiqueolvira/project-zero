//! Dados inventados para as fotos de teste. `main` só os usa com `fluent::em_teste()`.

use crate::acoes::Reservado;
use crate::politica::{Associacao, Consec, Log, Perfil};
use crate::regra::*;

pub fn perfis() -> (Vec<Perfil>, i32) {
    let log = Log { arquivo: r"%systemroot%\system32\LogFiles\Firewall\pfirewall.log".into(), limite_kb: 4096, descartados: true, aceitos: false };
    let p = |id| Perfil { id, ligado: true, entrada: 0, permitir_saida: true, avisar: true, responder_unicast: true, excluidas: vec![], log: log.clone() };
    (vec![Perfil { ligado: false, ..p(DOMINIO) }, p(PARTICULAR), Perfil { entrada: 1, ..p(PUBLICO) }], PARTICULAR)
}

pub fn placas() -> Vec<String> {
    vec!["Ethernet".into(), "Wi-Fi".into()]
}

pub fn regras() -> Vec<Regra> {
    let r = |nome: &str, entrada, protocolo, portas: &str, perfis, programa: &str, grupo: &str| Regra {
        nome: nome.into(),
        protocolo,
        portas_locais: if entrada { portas.into() } else { "*".into() },
        portas_remotas: if entrada { "*".into() } else { portas.into() },
        perfis,
        programa: programa.into(),
        grupo: grupo.into(),
        ..Regra::nova(entrada)
    };
    let mut v = vec![
        r("Área de Trabalho Remota (TCP)", true, TCP, "3389", TODOS, r"%SystemRoot%\system32\svchost.exe", "Área de Trabalho Remota"),
        Regra { ligada: false, ..r("Área de Trabalho Remota (UDP)", true, UDP, "3389", TODOS, r"%SystemRoot%\system32\svchost.exe", "Área de Trabalho Remota") },
        Regra { remotos: "LocalSubnet".into(), ..r("Compartilhar arquivos (SMB)", true, TCP, "445", PARTICULAR, "System", "Compartilhamento de Arquivo e Impressora") },
        Regra { icmp: "8:0".into(), ..r("Eco (ping)", true, ICMP4, "*", DOMINIO | PARTICULAR, "System", "Compartilhamento de Arquivo e Impressora") },
        Regra { permitir: false, ..r("Jogo antigo bloqueado", true, QUALQUER, "*", PUBLICO, r"C:\Jogos\antigo\antigo.exe", "") },
        Regra { seguranca: 2, ..r("Painel interno, só com IPsec", true, TCP, "8443", DOMINIO, r"C:\Painel\painel.exe", "") },
        r("DNS", false, UDP, "53", TODOS, r"%SystemRoot%\system32\svchost.exe", "Rede Principal"),
        r("Navegador", false, TCP, "80,443", TODOS, r"C:\Programas\Navegador\navegador.exe", ""),
        Regra { permitir: false, ..r("Telemetria do exemplo", false, TCP, "443", TODOS, r"C:\Exemplo\envio.exe", "") },
    ];
    for i in 1..=240 {
        v.push(Regra { ligada: i % 3 != 0, ..r(&format!("Regra de exemplo {i:03}"), i % 4 != 0, if i % 2 == 0 { TCP } else { UDP }, &(1000 + i).to_string(), [TODOS, PARTICULAR, DOMINIO][i % 3], "", "Exemplos") });
    }
    v.sort_by_cached_key(|r| r.nome.to_lowercase());
    v
}

pub fn reservado() -> Reservado {
    Reservado {
        consec: vec![
            Consec { nome: "Isolar servidores".into(), ligada: true, perfis: DOMINIO, ponto1: "Qualquer".into(), ponto2: "10.0.0.0/24".into(), entrada: 2, saida: 1, ..Default::default() },
            Consec { nome: "Impressora isenta".into(), perfis: TODOS, ponto1: "Qualquer".into(), ponto2: "10.0.0.40".into(), ..Default::default() },
        ],
        associacoes: vec![Associacao { rapida: false, local: "10.0.0.5".into(), remoto: "10.0.0.9".into(), detalhe: r"EXEMPLO\pc1 com EXEMPLO\srv".into() }],
    }
}
