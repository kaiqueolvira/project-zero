//! Da regra para a tela e da tela para a regra, os filtros e os passos do assistente.

use crate::acoes::{ACOES_CONSEC, AUTENTICACOES, MudaConsec, NovaConsec};
use crate::contas;
use crate::politica::{Associacao, Consec, Log, Perfil, legivel};
use crate::regra::{self, *};
use crate::{EdConsec, EdPerfil, EdRegra, ItemAssoc, ItemConsec, ItemRegra};

/// Regra lida, com os textos já traduzidos e o que a busca procura.
pub struct Lida {
    pub r: Regra,
    pub nome: String,
    pub grupo: String,
    busca: String,
}

impl Lida {
    pub fn nova(r: Regra) -> Lida {
        let (nome, grupo) = (legivel(&r.nome), legivel(&r.grupo));
        let busca = format!("{nome}\n{grupo}\n{}\n{}\n{}\n{}\n{}", r.programa, r.servico, regra::protocolo(r.protocolo), r.portas_locais, r.portas_remotas).to_lowercase();
        Lida { r, nome, grupo, busca }
    }

    pub fn item(&self, marcada: bool) -> ItemRegra {
        ItemRegra {
            nome: self.nome.as_str().into(),
            detalhe: detalhe(&self.r).into(),
            perfil: perfis(self.r.perfis).into(),
            ligada: self.r.ligada,
            permitir: self.r.permitir,
            segura: self.r.seguranca > 0,
            marcada,
        }
    }
}

fn detalhe(r: &Regra) -> String {
    let mut v = vec![regra::protocolo(r.protocolo)];
    if v[0] == "Qualquer" {
        v[0] = "Qualquer protocolo".into();
    }
    let portas = if r.entrada { &r.portas_locais } else { &r.portas_remotas };
    if r.tem_portas() && ou_qualquer(portas) != "Qualquer" {
        v[0] += &format!(" {portas}");
    }
    if !r.programa.is_empty() {
        v.push(r.programa.rsplit('\\').next().unwrap_or_default().to_string());
    } else if !r.servico.is_empty() && r.servico != "*" {
        v.push(format!("serviço {}", r.servico));
    }
    if ou_qualquer(&r.remotos) != "Qualquer" {
        v.push(format!("só {}", r.remotos));
    }
    v.join(", ")
}

#[derive(Default)]
pub struct Filtro {
    pub entrada: bool,
    pub busca: String,
    pub perfil: i32,
    pub estado: i32,
    pub acao: i32,
    pub grupo: Option<String>,
}

pub fn filtrar(v: &[Lida], f: &Filtro) -> Vec<usize> {
    let termos: Vec<String> = f.busca.to_lowercase().split_whitespace().map(String::from).collect();
    let perfil = [0, DOMINIO, PARTICULAR, PUBLICO][f.perfil.clamp(0, 3) as usize];
    (0..v.len())
        .filter(|i| {
            let l = &v[*i];
            l.r.entrada == f.entrada
                && (perfil == 0 || l.r.perfis & perfil != 0)
                && (f.estado == 0 || l.r.ligada == (f.estado == 1))
                && (f.acao == 0 || l.r.permitir == (f.acao == 1))
                && f.grupo.as_ref().is_none_or(|g| *g == l.grupo)
                && termos.iter().all(|t| l.busca.contains(t))
        })
        .collect()
}

pub fn grupos(v: &[Lida], entrada: bool) -> Vec<String> {
    let mut g: Vec<String> = v.iter().filter(|l| l.r.entrada == entrada && !l.grupo.is_empty()).map(|l| l.grupo.clone()).collect();
    g.sort_by_key(|g| g.to_lowercase());
    g.dedup();
    g
}

fn sem_todos(t: &str) -> slint::SharedString {
    if ou_qualquer(t) == "Qualquer" { "".into() } else { t.replace(',', ", ").into() }
}

fn contas_na_tela(sddl: &str) -> slint::SharedString {
    // Lista com bloqueios ou formato incomum aparece crua, para nada se perder.
    if sddl.is_empty() { "".into() } else { contas::para_nomes(sddl).unwrap_or_else(|| sddl.to_string()).into() }
}

pub fn para_edicao(r: &Regra) -> EdRegra {
    let p = PROTOCOLOS.iter().position(|p| p.1 == r.protocolo);
    let tipos = r.tipos_interface.to_lowercase();
    let todas = tipos.is_empty() || tipos == "all";
    EdRegra {
        entrada: r.entrada,
        nome: legivel(&r.nome).into(),
        descricao: legivel(&r.descricao).into(),
        grupo: legivel(&r.grupo).into(),
        ligada: r.ligada,
        acao: if !r.permitir { 2 } else { (r.seguranca > 0) as i32 },
        seguranca: (r.seguranca - 1).clamp(0, 3),
        um_programa: !r.programa.is_empty(),
        programa: r.programa.as_str().into(),
        servicos: match r.servico.as_str() {
            "" => 0,
            "*" => 1,
            _ => 2,
        },
        servico: if r.servico == "*" { "".into() } else { r.servico.as_str().into() },
        pacote: r.pacote.as_str().into(),
        protocolo: p.unwrap_or(PROTOCOLOS.len()) as i32,
        numero: if p.is_none() { r.protocolo.to_string().into() } else { "".into() },
        portas_locais: sem_todos(&r.portas_locais),
        portas_remotas: sem_todos(&r.portas_remotas),
        icmp: sem_todos(&r.icmp),
        locais: sem_todos(&r.locais),
        remotos: sem_todos(&r.remotos),
        dominio: r.perfis & DOMINIO != 0,
        particular: r.perfis & PARTICULAR != 0,
        publico: r.perfis & PUBLICO != 0,
        placas_todas: todas,
        lan: !todas && tipos.contains("lan"),
        sem_fio: !todas && tipos.contains("wireless"),
        remoto: !todas && tipos.contains("remoteaccess"),
        interfaces: r.interfaces.join("; ").into(),
        borda: r.borda,
        usuarios_locais: contas_na_tela(&r.usuarios_locais),
        usuarios_remotos: contas_na_tela(&r.usuarios_remotos),
        computadores: contas_na_tela(&r.computadores),
        dono: if r.dono.is_empty() { "".into() } else { contas::nome_do_sid(&r.dono).unwrap_or_else(|| r.dono.clone()).into() },
    }
}

/// Junta o que a pessoa editou à regra original. Só muda o que ela mexeu.
pub fn de_edicao(e: &EdRegra, velha: &Regra) -> Result<Regra, String> {
    let antes = para_edicao(velha);
    let mut r = velha.clone();
    // Textos de recurso ("@dll,-1") continuam como estão se ninguém mexeu.
    if e.nome != antes.nome {
        r.nome = e.nome.to_string();
    }
    if e.descricao != antes.descricao {
        r.descricao = e.descricao.to_string();
    }
    r.ligada = e.ligada;
    r.permitir = e.acao != 2;
    r.seguranca = if e.acao == 1 { e.seguranca + 1 } else { 0 };
    if e.um_programa && e.programa.trim().is_empty() {
        return Err("Escolha o programa".into());
    }
    r.programa = if e.um_programa { e.programa.to_string() } else { String::new() };
    r.servico = match e.servicos {
        0 => String::new(),
        1 => "*".into(),
        _ if e.servico.trim().is_empty() => return Err("Escreva o nome curto do serviço".into()),
        _ => e.servico.trim().to_string(),
    };
    r.pacote = e.pacote.trim().to_string();
    if !(r.pacote.is_empty() || r.pacote == "*" || r.pacote.starts_with("S-1-15-")) {
        return Err("O pacote de aplicativo começa com S-1-15-".into());
    }
    r.protocolo = match PROTOCOLOS.get(e.protocolo as usize) {
        Some(p) => p.1,
        None => e.numero.trim().parse::<u8>().map_err(|_| "O número do protocolo vai de 0 a 255")? as i32,
    };
    let ou = |novo: &slint::SharedString, antes: &slint::SharedString, velho: &str| if novo == antes { velho.to_string() } else { novo.to_string() };
    r.portas_locais = ou(&e.portas_locais, &antes.portas_locais, &velha.portas_locais);
    r.portas_remotas = ou(&e.portas_remotas, &antes.portas_remotas, &velha.portas_remotas);
    r.icmp = ou(&e.icmp, &antes.icmp, &velha.icmp);
    r.locais = ou(&e.locais, &antes.locais, &velha.locais);
    r.remotos = ou(&e.remotos, &antes.remotos, &velha.remotos);
    r.perfis = de_perfis(e.dominio, e.particular, e.publico)?;
    r.tipos_interface = if e.placas_todas {
        "All".into()
    } else {
        let v: Vec<&str> = [(e.lan, "Lan"), (e.sem_fio, "Wireless"), (e.remoto, "RemoteAccess")].iter().filter(|x| x.0).map(|x| x.1).collect();
        if v.is_empty() {
            return Err("Escolha ao menos um tipo de conexão".into());
        }
        v.join(",")
    };
    r.interfaces = e.interfaces.split(';').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect();
    r.borda = if e.entrada { e.borda } else { 0 };
    let sddl = |novo: &slint::SharedString, antes: &slint::SharedString, velho: &str, campo: &str| {
        if novo == antes {
            Ok(velho.to_string())
        } else if novo.trim().is_empty() {
            Ok(String::new())
        } else {
            contas::para_sddl(novo).map_err(|e| format!("{campo}: {e}"))
        }
    };
    r.usuarios_locais = sddl(&e.usuarios_locais, &antes.usuarios_locais, &velha.usuarios_locais, "Usuários")?;
    r.usuarios_remotos = sddl(&e.usuarios_remotos, &antes.usuarios_remotos, &velha.usuarios_remotos, "Usuários remotos")?;
    r.computadores = sddl(&e.computadores, &antes.computadores, &velha.computadores, "Computadores")?;
    if r.seguranca == 0 {
        r.usuarios_remotos.clear();
        r.computadores.clear();
    }
    r.validar()
}

fn de_perfis(d: bool, p: bool, u: bool) -> Result<i32, String> {
    match d as i32 * DOMINIO + p as i32 * PARTICULAR + u as i32 * PUBLICO {
        0 => Err("Escolha ao menos um perfil".into()),
        7 => Ok(TODOS),
        n => Ok(n),
    }
}

pub fn nome_perfil(id: i32) -> &'static str {
    match id {
        DOMINIO => "Domínio",
        PARTICULAR => "Particular",
        _ => "Público",
    }
}

pub fn perfil_para(p: &Perfil, ativos: i32) -> EdPerfil {
    EdPerfil {
        id: p.id,
        nome: nome_perfil(p.id).into(),
        em_uso: ativos & p.id != 0,
        ligado: p.ligado,
        entrada: p.entrada,
        saida: !p.permitir_saida as i32,
        avisar: p.avisar,
        unicast: p.responder_unicast,
        arquivo: p.log.arquivo.as_str().into(),
        limite: p.log.limite_kb.to_string().into(),
        descartados: p.log.descartados,
        aceitos: p.log.aceitos,
    }
}

pub fn perfil_de(e: &EdPerfil, excluidas: Vec<String>) -> Result<Perfil, String> {
    Ok(Perfil {
        id: e.id,
        ligado: e.ligado,
        entrada: e.entrada,
        permitir_saida: e.saida == 0,
        avisar: e.avisar,
        responder_unicast: e.unicast,
        excluidas,
        log: Log {
            arquivo: e.arquivo.trim().to_string(),
            limite_kb: e.limite.trim().parse().map_err(|_| "O tamanho do registro é um número de KB")?,
            descartados: e.descartados,
            aceitos: e.aceitos,
        },
    })
}

/// Passos do assistente, na ordem do Windows.
pub fn passos(tipo: i32, segura: bool) -> Vec<i32> {
    let mut v = match tipo {
        0 => vec![0, 1, 4],
        1 => vec![0, 2, 4],
        2 => return vec![0, 8, 4],
        _ => vec![0, 1, 2, 3, 4],
    };
    if segura {
        v.push(5);
    }
    v.extend([6, 7]);
    v
}

/// O que falta neste passo para seguir adiante.
pub fn conferir_passo(passo: i32, e: &EdRegra) -> Result<(), String> {
    match passo {
        7 if e.nome.trim().is_empty() => Err("Dê um nome para a regra".into()),
        7 => Ok(()),
        // O nome vem por último: aqui um provisório deixa conferir o resto.
        1..=6 => {
            let mut e = e.clone();
            e.nome = "x".into();
            if passo < 6 {
                (e.dominio, e.particular, e.publico) = (true, true, true);
            }
            if passo < 2 {
                (e.portas_locais, e.portas_remotas) = ("".into(), "".into());
            }
            de_edicao(&e, &Regra::nova(e.entrada)).map(|_| ())
        }
        _ => Ok(()),
    }
}

pub fn consec_nova() -> EdConsec {
    EdConsec { tipo: 0, acao: 0, autenticacao: 0, dominio: true, particular: true, publico: true, ..Default::default() }
}

pub fn consec_de(e: &EdConsec) -> Result<NovaConsec, String> {
    let t = |s: &slint::SharedString| s.trim().to_string();
    let isencao = e.tipo == 1;
    if isencao && t(&e.ponto2).is_empty() {
        return Err("Escreva quais computadores ficam isentos".into());
    }
    if e.tipo == 3 && (t(&e.tunel_local).is_empty() || t(&e.tunel_remoto).is_empty()) {
        return Err("O túnel precisa dos dois endereços".into());
    }
    Ok(NovaConsec {
        nome: t(&e.nome),
        descricao: t(&e.descricao),
        ponto1: if e.tipo >= 2 { t(&e.ponto1) } else { String::new() },
        ponto2: if e.tipo >= 1 { t(&e.ponto2) } else { String::new() },
        acao: if isencao { ACOES_CONSEC.len() - 1 } else { e.acao.max(0) as usize },
        autenticacao: (e.autenticacao.max(0) as usize).min(AUTENTICACOES.len() - 1),
        perfis: de_perfis(e.dominio, e.particular, e.publico)?,
        tunel_local: if e.tipo == 3 { t(&e.tunel_local) } else { String::new() },
        tunel_remoto: if e.tipo == 3 { t(&e.tunel_remoto) } else { String::new() },
    })
}

/// Abre uma regra existente para edição. O Windows não diz qual autenticação ela usa de um jeito
/// simples: a última opção das listas é "Manter a atual".
pub fn consec_para(c: &Consec) -> EdConsec {
    let qualquer = |t: &str| t.is_empty() || t.eq_ignore_ascii_case("any") || t.eq_ignore_ascii_case("qualquer");
    let ponto = |t: &str| if qualquer(t) { String::new() } else { t.to_string() };
    let tipo = match (c.tunel, c.entrada, c.saida) {
        (true, ..) => 3,
        (_, 0, 0) => 1,
        _ if qualquer(&c.ponto1) && qualquer(&c.ponto2) => 0,
        _ => 2,
    };
    let acao = match (c.entrada, c.saida) {
        (1, 1) => 0,
        (2, 1) => 1,
        (2, 2) => 2,
        (2, 0) => 3,
        _ => MANTER_ACAO,
    };
    let todos = c.perfis == TODOS;
    EdConsec {
        tipo,
        nome: c.nome.as_str().into(),
        descricao: c.descricao.as_str().into(),
        ponto1: ponto(&c.ponto1).into(),
        ponto2: ponto(&c.ponto2).into(),
        acao,
        autenticacao: MANTER_AUTENTICACAO,
        dominio: todos || c.perfis & DOMINIO != 0,
        particular: todos || c.perfis & PARTICULAR != 0,
        publico: todos || c.perfis & PUBLICO != 0,
        tunel_local: c.tunel_local.as_str().into(),
        tunel_remoto: c.tunel_remoto.as_str().into(),
    }
}

const MANTER_ACAO: i32 = 4;
const MANTER_AUTENTICACAO: i32 = 3;

/// O que mudou entre a regra aberta e a edição.
pub fn consec_mudou(c: &Consec, e: &EdConsec) -> Result<MudaConsec, String> {
    let antes = consec_para(c);
    let dif = |a: &slint::SharedString, b: &slint::SharedString| (a.trim() != b.trim()).then(|| b.trim().to_string());
    let descricao = dif(&antes.descricao, &e.descricao);
    if descricao.as_deref() == Some("") {
        return Err("O app não consegue deixar a descrição vazia. Escreva outra ou mantenha a atual".into());
    }
    if e.tipo == 1 && e.ponto2.trim().is_empty() && !antes.ponto2.is_empty() {
        return Err("Escreva quais computadores ficam isentos".into());
    }
    let marcas = |e: &EdConsec| (e.dominio, e.particular, e.publico);
    Ok(MudaConsec {
        nome: c.nome.clone(),
        novo_nome: dif(&antes.nome, &e.nome),
        descricao,
        ponto1: dif(&antes.ponto1, &e.ponto1),
        ponto2: dif(&antes.ponto2, &e.ponto2),
        acao: (e.acao != antes.acao && e.acao != MANTER_ACAO).then_some(e.acao.max(0) as usize),
        autenticacao: (e.autenticacao != MANTER_AUTENTICACAO).then_some(e.autenticacao.max(0) as usize),
        perfis: if marcas(e) == marcas(&antes) { None } else { Some(de_perfis(e.dominio, e.particular, e.publico)?) },
        tunel_local: dif(&antes.tunel_local, &e.tunel_local),
        tunel_remoto: dif(&antes.tunel_remoto, &e.tunel_remoto),
    })
}

fn exigencia(n: i64) -> &'static str {
    match n {
        0 => "livre",
        1 => "pede",
        2 => "exige",
        _ => "outra",
    }
}

pub fn item_consec(c: &Consec) -> ItemConsec {
    let modo = if c.tunel { ". Túnel" } else { "" };
    ItemConsec {
        nome: c.nome.as_str().into(),
        detalhe: format!("{} com {}. Entrada: {}. Saída: {}. Perfis: {}{modo}", c.ponto1, c.ponto2, exigencia(c.entrada), exigencia(c.saida), perfis(c.perfis)).into(),
        ligada: c.ligada,
    }
}

pub fn item_assoc(a: &Associacao) -> ItemAssoc {
    ItemAssoc {
        titulo: format!("{} com {}", a.local, a.remoto).into(),
        detalhe: format!("{}: {}", if a.rapida { "Modo rápido" } else { "Modo principal" }, a.detalhe).into(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exemplo() -> Regra {
        Regra {
            nome: "Servidor web".into(),
            programa: r"C:\Web\srv.exe".into(),
            protocolo: TCP,
            portas_locais: "80,443".into(),
            remotos: "LocalSubnet".into(),
            perfis: PARTICULAR,
            tipos_interface: "Lan,Wireless".into(),
            borda: 1,
            ..Regra::nova(true)
        }
    }

    #[test]
    fn abrir_e_salvar_sem_mexer_nao_muda_nada() {
        let r = exemplo().validar().unwrap();
        assert_eq!(de_edicao(&para_edicao(&r), &r).unwrap(), r);
        let q = Regra { nome: "q".into(), protocolo: 99, ..Regra::nova(false) }.validar().unwrap();
        assert_eq!(de_edicao(&para_edicao(&q), &q).unwrap(), q);
    }

    #[test]
    fn edicao_com_erro_explica() {
        let r = exemplo();
        let base = para_edicao(&r);
        let erro = |f: &dyn Fn(&mut EdRegra)| {
            let mut e = base.clone();
            f(&mut e);
            de_edicao(&e, &r).unwrap_err()
        };
        assert!(erro(&|e| e.portas_locais = "99999".into()).starts_with("Porta local"));
        assert!(erro(&|e| e.programa = "".into()).contains("programa"));
        assert!(erro(&|e| e.particular = false).contains("perfil"));
        assert!(erro(&|e| (e.lan, e.sem_fio) = (false, false)).contains("conexão"));
        assert!(erro(&|e| (e.protocolo, e.numero) = (16, "300".into())).contains("255"));
        assert!(erro(&|e| e.servicos = 2).contains("serviço"));
        assert!(erro(&|e| e.pacote = "x".into()).contains("S-1-15"));
    }

    #[test]
    fn filtros_e_busca() {
        let v = vec![
            Lida::nova(exemplo()),
            Lida::nova(Regra { nome: "Bloqueio".into(), permitir: false, ligada: false, grupo: "Jogos".into(), ..Regra::nova(true) }),
            Lida::nova(Regra { nome: "Saída".into(), ..Regra::nova(false) }),
        ];
        let f = |f: Filtro| filtrar(&v, &f);
        assert_eq!(f(Filtro { entrada: true, ..Default::default() }), [0, 1]);
        assert_eq!(f(Filtro { entrada: true, busca: "SRV 443".into(), ..Default::default() }), [0]);
        assert_eq!(f(Filtro { entrada: true, estado: 2, ..Default::default() }), [1]);
        assert_eq!(f(Filtro { entrada: true, acao: 1, ..Default::default() }), [0]);
        assert_eq!(f(Filtro { entrada: true, perfil: 3, ..Default::default() }), [1]);
        assert_eq!(f(Filtro { entrada: true, grupo: Some("Jogos".into()), ..Default::default() }), [1]);
        assert_eq!(f(Filtro::default()), [2]);
        assert_eq!(grupos(&v, true), ["Jogos"]);
        assert_eq!(v[0].item(false).detalhe, "TCP 80,443, srv.exe, só LocalSubnet");
    }

    #[test]
    fn assistente() {
        assert_eq!(passos(0, false), [0, 1, 4, 6, 7]);
        assert_eq!(passos(1, true), [0, 2, 4, 5, 6, 7]);
        assert_eq!(passos(2, false), [0, 8, 4]);
        assert_eq!(passos(3, false), [0, 1, 2, 3, 4, 6, 7]);
        let mut e = para_edicao(&Regra::nova(true));
        assert!(conferir_passo(1, &e).is_ok() && conferir_passo(7, &e).is_err());
        e.um_programa = true;
        assert!(conferir_passo(1, &e).is_err());
    }

    #[test]
    fn conexao_por_tipo() {
        let mut e = consec_nova();
        e.nome = "a".into();
        assert_eq!(consec_de(&e).unwrap().perfis, TODOS);
        e.tipo = 1;
        assert!(consec_de(&e).is_err());
        e.ponto2 = "10.0.0.1".into();
        assert_eq!(ACOES_CONSEC[consec_de(&e).unwrap().acao].1, "noauthentication");
        e.tipo = 3;
        assert!(consec_de(&e).is_err());
    }

    #[test]
    fn editar_conexao_manda_so_a_diferenca() {
        let c = Consec { nome: "S".into(), perfis: DOMINIO, ponto1: "Any".into(), ponto2: "10.0.0.0/24".into(), entrada: 2, saida: 1, ..Default::default() };
        let e = consec_para(&c);
        assert_eq!((e.tipo, e.acao, e.ponto1.as_str(), e.ponto2.as_str()), (2, 1, "", "10.0.0.0/24"));
        let nada = MudaConsec { nome: "S".into(), ..Default::default() };
        assert_eq!(consec_mudou(&c, &e).unwrap(), nada);
        let m = consec_mudou(&c, &EdConsec { acao: 2, publico: true, ponto2: "".into(), ..e.clone() }).unwrap();
        assert_eq!(m, MudaConsec { acao: Some(2), perfis: Some(DOMINIO | PUBLICO), ponto2: Some(String::new()), ..nada });
        assert!(consec_mudou(&c, &EdConsec { dominio: false, ..e }).is_err());
        assert_eq!(consec_para(&Consec { perfis: TODOS, ..Default::default() }).tipo, 1);
        assert_eq!(consec_para(&Consec { tunel: true, ..Default::default() }).tipo, 3);
        // Exigência que não está na lista: mantém a atual.
        let x = Consec { entrada: 1, saida: 2, ..c };
        assert!(consec_mudou(&x, &consec_para(&x)).unwrap().acao.is_none());
    }

    #[test]
    fn perfil_vai_e_volta() {
        let p = Perfil { id: 2, ligado: true, entrada: 1, permitir_saida: true, avisar: true, log: Log { limite_kb: 4096, ..Default::default() }, ..Default::default() };
        let e = perfil_para(&p, 2);
        assert!(e.em_uso);
        assert_eq!(perfil_de(&e, vec![]).unwrap(), p);
        assert!(perfil_de(&EdPerfil { limite: "x".into(), ..e }, vec![]).is_err());
    }
}
