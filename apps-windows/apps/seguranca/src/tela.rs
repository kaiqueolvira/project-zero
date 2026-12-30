//! Monta cada página como uma lista de linhas simples a partir do estado lido. Lógica pura:
//! nada aqui fala com o Windows nem com o Slint.

use crate::acoes::{Acao, Trato};
use crate::dados::*;
use crate::exploracao;
use crate::mitiga;
use crate::leitura::nivel_smart;

/// Uma linha da página. `id` diz o que acontece no clique (ver `Comando`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Linha {
    pub tipo: &'static str,
    pub id: String,
    pub id2: String,
    pub icone: &'static str,
    pub titulo: String,
    pub texto: String,
    pub etiqueta: String,
    pub tom: &'static str,
    pub ligado: bool,
    pub ligado2: bool,
    pub travada: bool,
    pub opcoes: Vec<String>,
    pub atual: i32,
    pub botao: String,
    pub botao2: String,
    pub perigo: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Pagina {
    pub titulo: String,
    pub texto: String,
    pub volta: String,
    pub cartoes: Vec<Linha>,
    pub linhas: Vec<Linha>,
}

/// O que a pessoa está vendo, além do estado lido.
#[derive(Clone, Debug, Default)]
pub struct Vista {
    pub rota: String,
    pub filtro: usize,
    pub busca: String,
    pub aba: usize,
    pub fw_para: usize,
    pub verificando: Option<(String, u64)>,
    pub irmao_firewall: bool,
    pub erro_campo: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Escolha {
    PastaVerificar,
    PastaExcluida,
    PastaProtegida,
    AppPermitido,
    AppFirewall,
    PoliticaAbrir,
    PoliticaSalvar,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Comando {
    Ir(String),
    Abrir(String),
    Pedir(Acao),
    Escolher(Escolha),
    Filtro(usize),
    Aba(usize),
    FwPara(usize),
    Campo(TipoExclusao, String),
    CampoExe(String),
}

const S: char = '\u{1f}';

fn ir(r: &str) -> String {
    format!("ir{S}{r}")
}
fn abrir(d: &str) -> String {
    format!("abrir{S}{d}")
}
fn fazer(a: &Acao) -> String {
    format!("acao{S}{}", a.args().join(&S.to_string()))
}
/// Identificador de um controle com valor: o último parâmetro da ação entra no uso.
fn com_valor(a: &Acao) -> String {
    let mut v = a.args();
    v.pop();
    format!("acao{S}{}", v.join(&S.to_string()))
}

/// Traduz o clique de uma linha; `valor` é o do interruptor, da seleção ou do campo.
pub fn comando(id: &str, valor: Option<&str>) -> Option<Comando> {
    let mut p: Vec<String> = id.split(S).map(String::from).collect();
    if p.len() < 2 {
        return None;
    }
    let tipo = p.remove(0);
    let n = || valor.and_then(|v| v.parse::<usize>().ok());
    Some(match tipo.as_str() {
        "ir" => Comando::Ir(p.remove(0)),
        "abrir" => Comando::Abrir(p.remove(0)),
        "acao" => {
            p.extend(valor.map(String::from));
            Comando::Pedir(Acao::ler(&p)?)
        }
        "escolher" => Comando::Escolher(match p[0].as_str() {
            "verificar" => Escolha::PastaVerificar,
            "excluir" => Escolha::PastaExcluida,
            "proteger" => Escolha::PastaProtegida,
            "app" => Escolha::AppPermitido,
            "firewall" => Escolha::AppFirewall,
            "politica-abrir" => Escolha::PoliticaAbrir,
            "politica-salvar" => Escolha::PoliticaSalvar,
            _ => return None,
        }),
        "vista" => match p[0].as_str() {
            "filtro" => Comando::Filtro(n()?),
            "aba" => Comando::Aba(n()?),
            "fw-para" => Comando::FwPara(n()?),
            _ => return None,
        },
        "campo" => {
            let t = valor?.trim().to_string();
            match p[0].as_str() {
                "extensao" => Comando::Campo(TipoExclusao::Extensao, t),
                "processo" => Comando::Campo(TipoExclusao::Processo, t),
                "exe" => Comando::CampoExe(t),
                _ => return None,
            }
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------- blocos

fn linha(tipo: &'static str, titulo: impl Into<String>, texto: impl Into<String>) -> Linha {
    Linha { tipo, titulo: titulo.into(), texto: texto.into(), ..Default::default() }
}

impl Linha {
    fn icone(mut self, i: &'static str) -> Self {
        self.icone = i;
        self
    }
    fn tag(mut self, t: impl Into<String>, tom: &'static str) -> Self {
        self.etiqueta = t.into();
        self.tom = tom;
        self
    }
    fn id(mut self, i: impl Into<String>) -> Self {
        self.id = i.into();
        self
    }
    fn botao(mut self, t: impl Into<String>, id: impl Into<String>) -> Self {
        self.botao = t.into();
        self.id = id.into();
        self
    }
    fn botao2(mut self, t: impl Into<String>, id: impl Into<String>) -> Self {
        self.botao2 = t.into();
        self.id2 = id.into();
        self
    }
    fn perigo(mut self) -> Self {
        self.perigo = true;
        self
    }
}

fn secao(icone: &'static str, t: &str, x: &str) -> Linha {
    linha("secao", t, x).icone(icone)
}
fn info(t: impl Into<String>, x: impl Into<String>) -> Linha {
    linha("info", t, x)
}
fn nav(icone: &'static str, t: &str, x: impl Into<String>, id: String) -> Linha {
    linha("nav", t, x).icone(icone).id(id)
}
fn nota(tom: &'static str, t: &str, x: impl Into<String>) -> Linha {
    Linha { tom, ..linha("nota", t, x) }
}

/// Interruptor de uma leitura: sem valor, vira linha de informação dizendo por quê.
fn chave<T>(t: &str, x: &str, l: &Lido<T>, f: impl Fn(&T) -> bool, a: Acao) -> Linha {
    match l.valor() {
        Some(v) => Linha { ligado: f(v), id: com_valor(&a), ..linha("switch", t, x) },
        None => sem(t, x, l),
    }
}

fn sem<T>(t: &str, x: &str, l: &Lido<T>) -> Linha {
    info(t, x).tag(l.falta(), if matches!(l, Lido::Lendo) { "" } else { "warn" })
}

fn sn(b: bool, sim: &str, nao: &str, tom_nao: &'static str) -> (String, &'static str) {
    if b { (sim.into(), "ok") } else { (nao.into(), tom_nao) }
}

fn ler_admin() -> Linha {
    linha("botoes", "", "").botao("Ler como administrador", fazer(&Acao::LerAdmin))
}

pub fn nome_perfil(id: i32) -> &'static str {
    match id {
        1 => "Rede de domínio",
        2 => "Rede privada",
        _ => "Rede pública",
    }
}

fn hora(t: &Option<String>) -> String {
    t.clone().unwrap_or_else(|| "nunca, ou sem registro".into())
}

// ---------------------------------------------------------------- situação de cada área

/// (tom, frase) de uma área para o Início e a barra de status.
pub fn situacao(area: &str, e: &Estado) -> (&'static str, String) {
    let r = |t, x: &str| (t, x.to_string());
    macro_rules! ou_falta {
        ($l:expr) => {
            match $l.valor() {
                Some(v) => v,
                None => return (if matches!($l, Lido::Lendo) { "" } else { "warn" }, $l.falta()),
            }
        };
    }
    match area {
        "virus" => {
            let a = ou_falta!(e.av);
            let ativas = e.reservado.ameacas.valor().map_or(0, |v| v.iter().filter(|a| a.ativa).count());
            if ativas > 0 {
                return ("err", format!("{ativas} {} sua decisão", if ativas == 1 { "ameaça espera" } else { "ameaças esperam" }));
            }
            if !a.ligado || (!a.modo.is_empty() && a.modo != "Normal") {
                return if a.modo.contains("Passive") { r("warn", "Outro antivírus está no comando") } else { r("err", "O Defender não está em ação") };
            }
            if !a.tempo_real {
                return r("err", "Proteção em tempo real desligada");
            }
            if a.defs_velhas {
                return r("warn", "Inteligência de segurança desatualizada");
            }
            if e.pref.valor().is_some_and(|p| p.nuvem == 0) {
                return r("warn", "Proteção pela nuvem desligada");
            }
            r("ok", "Nenhuma ação necessária")
        }
        "conta" => {
            let c = &e.conta;
            let pin = ou_falta!(c.pin);
            if *pin || c.rosto == Lido::Valor(true) || c.digital == Lido::Valor(true) { r("ok", "Windows Hello configurado") } else { r("warn", "Configure o Windows Hello") }
        }
        "firewall" => {
            let p = ou_falta!(e.perfis);
            if let Some(x) = p.iter().find(|p| p.ativo && !p.ligado) {
                return ("err", format!("Firewall desligado: {}", nome_perfil(x.id).to_lowercase()));
            }
            if p.iter().any(|p| !p.ligado) { r("warn", "Um perfil fora de uso está desligado") } else { r("ok", "Ligado em todas as redes") }
        }
        "navegador" => {
            let a = ou_falta!(e.reputacao.apps);
            if e.reputacao.apps_politica == Some(0) || (e.reputacao.apps_politica.is_none() && nivel_smart(a.as_deref()) == 0) {
                return r("warn", "SmartScreen de aplicativos desligado");
            }
            if e.reputacao.edge == Lido::Valor(Some(0)) {
                return r("warn", "SmartScreen do Edge desligado");
            }
            match e.pref.valor().map(|p| p.pua) {
                Some(0) => r("warn", "Apps indesejados não são bloqueados"),
                Some(2) => r("warn", "Apps indesejados só são registrados"),
                _ => r("ok", "Nenhuma ação necessária"),
            }
        }
        "dispositivo" => {
            let d = &e.disp;
            let b = ou_falta!(d.boot_seguro);
            if *b != Some(1) {
                return r("warn", "Inicialização Segura desligada");
            }
            if d.tpm == Lido::Valor(None) {
                return r("warn", "Sem processador de segurança");
            }
            if d.hvci_rodando == Lido::Valor(false) { r("warn", "Integridade de memória desligada") } else { r("ok", "Proteções do aparelho em ação") }
        }
        "saude" => {
            let s = &e.saude;
            let d = ou_falta!(s.discos);
            if d.iter().any(pouco_espaco) {
                return r("warn", "Pouco espaço em disco");
            }
            if s.drivers.valor().is_some_and(|n| *n > 0) {
                return r("warn", "Há dispositivo com problema");
            }
            if s.hora.valor().is_some_and(|h| h.1) { r("warn", "Serviço de hora desativado") } else { r("ok", "Nenhum problema") }
        }
        _ => r("", ""),
    }
}

fn pouco_espaco(d: &Disco) -> bool {
    d.total > 0 && (d.livre as f64 / d.total as f64) < 0.08
}

/// O pior tom entre as áreas, com quantas pedem atenção.
pub fn geral(e: &Estado) -> (&'static str, String) {
    let t: Vec<_> = AREAS.iter().filter(|a| a.0 != "familia").map(|a| situacao(a.0, e).0).collect();
    let n = t.iter().filter(|t| matches!(**t, "warn" | "err")).count();
    if n > 0 {
        return (if t.contains(&"err") { "err" } else { "warn" }, format!("{n} {}", if n == 1 { "área pede atenção" } else { "áreas pedem atenção" }));
    }
    if t.contains(&"") { ("", "lendo".into()) } else { ("ok", "protegido".into()) }
}

/// (rota, ícone, nome)
pub const AREAS: [(&str, &str, &str); 7] = [
    ("virus", "shield", "Proteção contra vírus e ameaças"),
    ("conta", "user", "Proteção de conta"),
    ("firewall", "broadcast", "Firewall e proteção de rede"),
    ("navegador", "app-window", "Controle de aplicativos e do navegador"),
    ("dispositivo", "cpu", "Segurança do dispositivo"),
    ("saude", "heartbeat", "Desempenho e integridade"),
    ("familia", "users-three", "Opções da família"),
];

/// Item da barra lateral de uma rota.
pub fn indice(rota: &str) -> i32 {
    match rota.split('/').next().unwrap_or("") {
        "historico" => 8,
        "config" => 9,
        "tema" => 10,
        r => AREAS.iter().position(|a| a.0 == r).map_or(0, |i| i as i32 + 1),
    }
}

// ---------------------------------------------------------------- páginas

pub fn montar(v: &Vista, e: &Estado) -> Pagina {
    let (cabeca, resto) = v.rota.split_once('/').unwrap_or((&v.rota, ""));
    let mut p = match (cabeca, resto) {
        ("virus", "") => virus(v, e),
        ("virus", "verificar") => verificar(v, e),
        ("virus", "config") => virus_config(e),
        ("virus", "exclusoes") => exclusoes(v, e),
        ("virus", "atualizar") => atualizar(e),
        ("virus", "ransom") => ransom(e),
        ("virus", "pastas") => pastas(e),
        ("virus", "apps") => apps_permitidos(e),
        ("virus", "permitidas") => permitidas(e),
        ("conta", _) => conta(e),
        ("firewall", "") => firewall(v, e),
        ("firewall", "apps") => firewall_apps(v, e),
        ("firewall", id) => firewall_perfil(id.parse().unwrap_or(4), e),
        ("navegador", "") => navegador(e),
        ("navegador", "smart") => smart(e),
        ("navegador", "exploracao") => exploracao_pg(v, e),
        ("navegador", exe) => exploracao_programa(exe.trim_start_matches("exe/"), e),
        ("dispositivo", "") => dispositivo(e),
        ("dispositivo", "nucleo") => nucleo(e),
        ("dispositivo", _) => tpm(e),
        ("saude", _) => saude(e),
        ("familia", _) => familia(),
        ("historico", _) => historico(v, e),
        ("config", "") => config(e),
        ("config", "avisos") => avisos(e),
        ("config", _) => provedores(e),
        ("tema", _) => Pagina::default(),
        _ => inicio(e),
    };
    if !resto.is_empty() {
        p.volta = if resto.starts_with("exe/") {
            "navegador/exploracao".into()
        } else if matches!(resto, "pastas" | "apps") && cabeca == "virus" {
            "virus/ransom".into()
        } else {
            cabeca.into()
        };
    }
    p
}

fn pagina(t: &str, x: &str, linhas: Vec<Linha>) -> Pagina {
    Pagina { titulo: t.into(), texto: x.into(), linhas, ..Default::default() }
}

fn inicio(e: &Estado) -> Pagina {
    let cartoes = AREAS
        .iter()
        .map(|(r, i, n)| {
            let (tom, t) = if *r == "familia" { ("", "Controle o acesso da sua família".to_string()) } else { situacao(r, e) };
            let tag = match tom {
                "ok" => "Certo",
                "warn" => "Atenção",
                "err" => "Agir agora",
                _ => "",
            };
            linha("cartao", *n, t).icone(i).tag(tag, tom).id(ir(r))
        })
        .collect();
    let mut p = pagina(
        "Segurança em um relance",
        "Este app é o painel. Quem protege o computador é o Microsoft Defender, o antivírus do próprio Windows.",
        vec![nota("", "", "Nada aqui substitui o Defender: o painel lê o estado, dá as ordens e confere se o Windows obedeceu.")],
    );
    p.cartoes = cartoes;
    p
}

fn ameaca_linhas(e: &Estado) -> Vec<Linha> {
    let r = &e.reservado;
    let Some(v) = r.ameacas.valor() else { return vec![sem("Ameaças atuais", "", &r.ameacas), ler_admin()] };
    let mut l = Vec::new();
    for a in v.iter().filter(|a| a.ativa) {
        let (g, tom) = gravidade(a.gravidade);
        let itens = a.itens.iter().map(|i| arquivo_do_recurso(i).unwrap_or(i).to_string()).collect::<Vec<_>>().join("\n");
        let rodou = if a.executou { "Chegou a ser executada." } else { "Não foi executada." };
        l.push(info(&a.nome, format!("{} · {rodou}\n{itens}", categoria(a.categoria))).icone("bug").tag(g, tom));
        let t = |t| fazer(&Acao::Tratar(a.id, t));
        l.push(linha("botoes", "", "").botao("Colocar em quarentena", t(Trato::Quarentena)).botao2("Remover", t(Trato::Remover)));
        l.push(linha("botoes", "", "").botao("Permitir no dispositivo", t(Trato::Permitir)).perigo());
    }
    if l.is_empty() {
        l.push(info("Nenhuma ameaça atual", "O Defender não tem nenhuma ameaça ativa registrada para esta conta.").icone("shield-check").tag("Certo", "ok"));
    }
    l
}

fn andamento(v: &Vista, e: &Estado) -> Option<Linha> {
    let cancelar = |l: Linha| l.botao("Cancelar", fazer(&Acao::Cancelar));
    if let Some((nome, s)) = &v.verificando {
        return Some(cancelar(linha("andamento", nome.clone(), format!("{:02}:{:02} decorridos. O Defender não informa a porcentagem a outros programas.", s / 60, s % 60))));
    }
    let ev = e.eventos.valor()?;
    let x = crate::eventos::verificacao_aberta(ev, chrono::Local::now().timestamp())?;
    Some(cancelar(linha("andamento", "Verificação em andamento", format!("Começou em {} e ainda não tem fim registrado.", x.quando))))
}

fn virus(v: &Vista, e: &Estado) -> Pagina {
    let mut l = vec![secao("shield", "Ameaças atuais", "")];
    l.extend(andamento(v, e));
    l.extend(ameaca_linhas(e));
    match e.av.valor() {
        Some(a) => l.push(info("Última verificação", format!("Rápida: {}\nCompleta: {}", hora(&a.rapida_fim), hora(&a.completa_fim))).icone("clock")),
        None => l.push(sem("Última verificação", "", &e.av)),
    }
    let livre = v.verificando.is_none();
    l.push(Linha { travada: !livre, ..linha("botoes", "", "").botao("Verificação rápida", fazer(&Acao::VerificarRapida)).botao2("Opções de verificação", ir("virus/verificar")) });
    l.push(nav("clock-counter-clockwise", "Histórico de proteção", "Ameaças, bloqueios e verificações já registrados", ir("historico")));
    l.push(nav("prohibit", "Ameaças permitidas", "O que você deixou o Defender ignorar", ir("virus/permitidas")));
    l.push(secao("gear", "Proteção", ""));
    let (t, x) = match e.av.valor() {
        Some(a) => sn(a.tempo_real, "Ligada", "Desligada", "err"),
        None => (e.av.falta(), ""),
    };
    l.push(nav("shield-check", "Configurações", "Tempo real, nuvem, amostras, adulteração e exclusões", ir("virus/config")).tag(t, x));
    let (t, x) = match e.av.valor() {
        Some(a) => sn(!a.defs_velhas, "Em dia", "Atrasada", "warn"),
        None => (e.av.falta(), ""),
    };
    l.push(nav("download-simple", "Inteligência de segurança", "Versão instalada e atualização", ir("virus/atualizar")).tag(t, x));
    let (t, x) = match e.pref.valor() {
        Some(p) => (cfa(p.pastas_controladas).to_string(), if p.pastas_controladas == 1 { "ok" } else { "" }),
        None => (e.pref.falta(), ""),
    };
    l.push(nav("lock-key", "Proteção contra ransomware", "Acesso controlado a pastas", ir("virus/ransom")).tag(t, x));
    pagina("Vírus e ameaças", "Proteção do Microsoft Defender contra ameaças.", l)
}

fn cfa(n: u8) -> &'static str {
    match n {
        0 => "Desligado",
        1 => "Ligado",
        2 => "Só registra",
        3 => "Só setores do disco",
        4 => "Só registra setores",
        _ => "Desconhecido",
    }
}

fn verificar(v: &Vista, e: &Estado) -> Pagina {
    let mut l = Vec::new();
    l.extend(andamento(v, e));
    let livre = v.verificando.is_none();
    let a = e.av.valor();
    let mut op = |i, t: &str, x: String, b: &str, id: String| l.push(Linha { travada: !livre, ..linha("acao", t, x).icone(i).botao(b, id) });
    op("magnifying-glass", "Verificação rápida", format!("Olha as pastas em que ameaças costumam ficar. Última: {}.", a.map_or("não lida".into(), |a| hora(&a.rapida_fim))), "Verificar", fazer(&Acao::VerificarRapida));
    op("hard-drive", "Verificação completa", format!("Olha todos os arquivos e programas em execução. Pode passar de uma hora. Última: {}.", a.map_or("não lida".into(), |a| hora(&a.completa_fim))), "Verificar", fazer(&Acao::VerificarCompleta));
    op("folder-open", "Verificação personalizada", "Escolha a pasta que quer verificar.".into(), "Escolher pasta", format!("escolher{S}verificar"));
    op("laptop", "Verificação offline", "Reinicia o computador e verifica antes de o Windows abrir, para ameaças difíceis de tirar. Leva uns 15 minutos.".into(), "Reiniciar e verificar", fazer(&Acao::VerificarOffline));
    pagina("Opções de verificação", "Quem verifica é o Microsoft Defender; o painel só dá a ordem e acompanha.", l)
}

fn virus_config(e: &Estado) -> Pagina {
    let mut l = Vec::new();
    let adulteracao = e.av.valor().and_then(|a| a.adulteracao);
    if adulteracao == Some(true) {
        l.push(nota("", "", "A Proteção contra Adulteração está ligada: o Windows não deixa outros programas, nem este, desligarem o tempo real e a nuvem. Para isso, use a Segurança do Windows original."));
        l.push(linha("botoes", "", "").botao("Abrir na Segurança do Windows", abrir("ameacas-config")));
    }
    l.push(chave("Proteção em tempo real", "Localiza e impede que malware seja instalado ou executado.", &e.av, |a| a.tempo_real, Acao::TempoReal(true)));
    l.push(match e.pref.valor() {
        Some(p) => match p.dev_drive {
            Some(d) => Linha { ligado: d == 0, id: com_valor(&Acao::DevDrive(true)), ..linha("switch", "Proteção da unidade de desenvolvimento", "Verifica as Dev Drives de forma assíncrona, com menos impacto no desempenho.") },
            None => info("Proteção da unidade de desenvolvimento", "Este Windows não informa esta opção.").tag("Não informado", ""),
        },
        None => sem("Proteção da unidade de desenvolvimento", "", &e.pref),
    });
    l.push(chave("Proteção fornecida na nuvem", "O Defender consulta a Microsoft para reagir mais rápido.", &e.pref, |p| p.nuvem > 0, Acao::Nuvem(true)));
    l.push(match e.pref.valor() {
        Some(p) => Linha {
            id: com_valor(&Acao::Amostras(0)),
            opcoes: ["Perguntar sempre", "Enviar as seguras", "Nunca enviar", "Enviar todas"].map(String::from).to_vec(),
            atual: p.amostras as i32,
            ..linha("selecao", "Envio automático de amostra", "Arquivos suspeitos que o Defender manda à Microsoft.")
        },
        None => sem("Envio automático de amostra", "", &e.pref),
    });
    let (t, tom) = match (e.av.valor(), adulteracao) {
        (Some(_), Some(b)) => sn(b, "Ligada", "Desligada", "warn"),
        (Some(_), None) => ("Não informado".into(), ""),
        _ => (e.av.falta(), ""),
    };
    l.push(nav("lock", "Proteção contra adulteração", "Impede que programas mudem a segurança. Por isso mesmo, só muda na Segurança do Windows original.", abrir("ameacas-config")).tag(t, tom));
    l.push(nav("folder", "Exclusões", "Itens que o Defender não verifica", ir("virus/exclusoes")));
    l.push(nav("bell", "Notificações", "Quais avisos o Windows mostra", ir("config/avisos")));
    pagina("Configurações de vírus e ameaças", "Os interruptores mostram o estado lido do Defender.", l)
}

fn exclusoes(v: &Vista, e: &Estado) -> Pagina {
    let r = &e.reservado.exclusoes;
    let mut l = vec![nota("warn", "O que está aqui fica sem proteção", "O Defender não verifica itens excluídos. Um vírus dentro deles passa direto.")];
    match r.valor() {
        Some(x) if x.is_empty() => l.push(linha("vazio", "Nenhuma exclusão", "Tudo é verificado.").icone("shield-check")),
        Some(x) => l.extend(x.iter().map(|(t, p)| {
            let (n, i) = match t {
                TipoExclusao::Pasta => ("Pasta ou arquivo", "folder"),
                TipoExclusao::Extensao => ("Tipo de arquivo", "file"),
                TipoExclusao::Processo => ("Processo", "app-window"),
            };
            linha("acao", p.as_str(), n).icone(i).botao("Remover", fazer(&Acao::Exclusao(*t, p.clone(), false)))
        })),
        None => {
            l.push(sem("Exclusões", "O Windows só mostra a lista a administradores.", r));
            l.push(ler_admin());
        }
    }
    l.push(secao("plus", "Adicionar exclusão", ""));
    l.push(linha("acao", "Pasta", "Tudo dentro dela deixa de ser verificado.").icone("folder").botao("Escolher pasta", format!("escolher{S}excluir")));
    let erro = |c: &str| v.erro_campo.strip_prefix(c).unwrap_or("").to_string();
    l.push(Linha { etiqueta: erro("extensao:"), ..linha("campo", "Tipo de arquivo", ".log").botao("Adicionar", format!("campo{S}extensao")) });
    l.push(Linha { etiqueta: erro("processo:"), ..linha("campo", "Processo", "programa.exe").botao("Adicionar", format!("campo{S}processo")) });
    pagina("Exclusões", "Itens que o Microsoft Defender pula nas verificações.", l)
}

fn atualizar(e: &Estado) -> Pagina {
    let mut l = Vec::new();
    match e.av.valor() {
        Some(a) => {
            let (t, tom) = sn(!a.defs_velhas, "Em dia", "Atrasada", "warn");
            l.push(info("Versão da inteligência de segurança", a.versao_defs.as_str()).icone("shield-check").tag(t, tom));
            l.push(info("Última atualização", hora(&a.defs_em)).icone("clock"));
            l.push(info("Motor", a.versao_motor.as_str()).icone("gear"));
            l.push(info("Plataforma do Defender", a.versao_app.as_str()).icone("package"));
            if a.reiniciar {
                l.push(nota("warn", "Falta reiniciar", "O Defender pediu para reiniciar o computador."));
            }
        }
        None => l.push(sem("Inteligência de segurança", "", &e.av)),
    }
    l.push(linha("botoes", "", "").botao("Procurar atualizações", fazer(&Acao::Atualizar)).botao2("Windows Update", abrir("update")));
    l.push(nota("", "", "Quem baixa é o próprio Defender, do servidor da Microsoft. Este app não acessa a internet."));
    pagina("Inteligência de segurança", "As definições que o Defender usa para reconhecer ameaças.", l)
}

fn ransom(e: &Estado) -> Pagina {
    let mut l = vec![chave("Acesso controlado a pastas", "Impede que programas desconhecidos mudem arquivos nas pastas protegidas.", &e.pref, |p| p.pastas_controladas == 1, Acao::PastasControladas(true))];
    if let Some(p) = e.pref.valor().filter(|p| p.pastas_controladas > 1) {
        l.push(nota("warn", "Modo especial", format!("O Windows está em “{}”. Mudar o interruptor troca esse modo.", cfa(p.pastas_controladas))));
    }
    l.push(nav("folder", "Pastas protegidas", "Veja e adicione pastas", ir("virus/pastas")));
    l.push(nav("app-window", "Permitir um app", "Programas que podem mudar as pastas protegidas", ir("virus/apps")));
    l.push(nav("clock-counter-clockwise", "Histórico de bloqueios", "O que já foi barrado", ir("historico/bloqueios")));
    pagina("Proteção contra ransomware", "Protege seus arquivos de programas que sequestram dados.", l)
}

fn lista_admin(l: &mut Vec<Linha>, v: &Lido<Vec<String>>, nome: &str, icone: &'static str, vazio: &str, tirar: impl Fn(String) -> Acao) {
    match v.valor() {
        Some(x) if x.is_empty() => l.push(linha("vazio", vazio, "").icone(icone)),
        Some(x) => l.extend(x.iter().map(|p| linha("acao", p.as_str(), "").icone(icone).botao("Remover", fazer(&tirar(p.clone()))))),
        None => {
            l.push(sem(nome, "", v));
            l.push(ler_admin());
        }
    }
}

fn pastas(e: &Estado) -> Pagina {
    let mut l = vec![linha("botoes", "", "").botao("Adicionar pasta protegida", format!("escolher{S}proteger"))];
    lista_admin(&mut l, &e.reservado.pastas, "Pastas que você adicionou", "folder", "Nenhuma pasta adicionada por você", |p| Acao::PastaProtegida(p, false));
    if let Some(p) = e.pref.valor() {
        l.push(secao("lock", "Protegidas pelo Windows", "Estas não podem ser removidas."));
        l.extend(p.pastas_padrao.iter().map(|x| info(x.as_str(), "").icone("folder")));
    }
    pagina("Pastas protegidas", "Só valem com o acesso controlado a pastas ligado.", l)
}

fn apps_permitidos(e: &Estado) -> Pagina {
    let mut l = vec![linha("botoes", "", "").botao("Permitir um app", format!("escolher{S}app"))];
    lista_admin(&mut l, &e.reservado.apps_permitidos, "Apps permitidos", "app-window", "Nenhum app permitido por você", |p| Acao::AppPermitido(p, false));
    pagina("Apps permitidos nas pastas", "Os apps que a Microsoft reconhece já passam sem estar aqui.", l)
}

fn permitidas(e: &Estado) -> Pagina {
    let r = &e.reservado.permitidas;
    let mut l = Vec::new();
    match r.valor() {
        Some(v) if v.is_empty() => l.push(linha("vazio", "Nenhuma ameaça permitida", "O Defender age em tudo o que encontrar.").icone("shield-check")),
        Some(v) => l.extend(v.iter().map(|(id, n)| {
            linha("acao", if n.is_empty() { format!("Ameaça {id}") } else { n.clone() }, "O Defender ignora esta ameaça.").icone("bug").botao("Não permitir", fazer(&Acao::DesfazerPermissao(*id)))
        })),
        None => {
            l.push(sem("Ameaças permitidas", "", r));
            l.push(ler_admin());
        }
    }
    pagina("Ameaças permitidas", "Itens que você deixou passar.", l)
}

fn historico(v: &Vista, e: &Estado) -> Pagina {
    let filtros = ["Tudo", "Ameaças", "Bloqueios", "Verificações", "Sistema"];
    let mut l = vec![Linha { id: format!("vista{S}filtro"), opcoes: filtros.map(String::from).to_vec(), atual: v.filtro as i32, ..linha("segmento", "Filtro", "") }];
    let r = &e.reservado;
    if v.filtro <= 1 {
        for d in r.deteccoes.valor().into_iter().flatten().take(60) {
            let (t, tom) = estado_ameaca(d.estado);
            let mut x = format!("{} · gravidade {}", d.quando, gravidade(d.gravidade).0.to_lowercase());
            for i in &d.itens {
                x += &format!("\n{}", arquivo_do_recurso(i).unwrap_or(i));
            }
            if !d.programa.is_empty() && d.programa != "Unknown" {
                x += &format!("\nPrograma: {}", d.programa);
            }
            let base = linha("detalhe", d.nome.as_str(), x).icone("bug").tag(t, tom);
            l.push(match d.estado {
                3 => base.botao("Restaurar", fazer(&Acao::Restaurar(d.ameaca))).botao2("Remover no original", abrir("quarentena")),
                5 => base.botao("Não permitir", fazer(&Acao::DesfazerPermissao(d.ameaca))),
                _ => base,
            });
        }
        if r.deteccoes.valor().is_none() {
            l.push(sem("Detecções do Defender", "", &r.deteccoes));
        }
    }
    let tipo = |t: TipoEvento| match v.filtro {
        0 => true,
        1 => t == TipoEvento::Ameaca,
        2 => t == TipoEvento::Bloqueio,
        3 => t == TipoEvento::Verificacao,
        _ => t == TipoEvento::Sistema,
    };
    match e.eventos.valor() {
        Some(ev) => {
            let total = ev.iter().filter(|x| tipo(x.tipo)).count();
            l.extend(ev.iter().filter(|x| tipo(x.tipo)).take(60).map(|x| {
                let (i, t, tom) = match x.tipo {
                    TipoEvento::Ameaca => ("bug", "Ameaça", "err"),
                    TipoEvento::Bloqueio => ("prohibit", "Bloqueio", "warn"),
                    TipoEvento::Verificacao => ("magnifying-glass", "Verificação", "acc"),
                    TipoEvento::Sistema => ("info", "Sistema", ""),
                };
                let texto = if x.detalhe.is_empty() { x.quando.clone() } else { format!("{}\n{}", x.quando, x.detalhe) };
                linha("detalhe", x.titulo.as_str(), texto).icone(i).tag(t, tom)
            }));
            if total > 60 {
                l.push(nota("", "", format!("Mostrando os 60 mais novos de {total}. O restante está no Visualizador de Eventos.")));
            }
            if l.len() == 1 {
                l.push(linha("vazio", "Nada por aqui", "Nenhum registro deste tipo.").icone("shield-check"));
            }
        }
        None => l.push(sem("Registro de eventos do Defender", "", &e.eventos)),
    }
    l.push(linha("botoes", "", "").botao("Ler como administrador", fazer(&Acao::LerAdmin)).botao2("Abrir no original", abrir("historico")));
    pagina("Histórico de proteção", "Detecções e eventos registrados pelo Microsoft Defender. Sem administrador, o Windows pode esconder detecções.", l)
}

fn conta(e: &Estado) -> Pagina {
    let c = &e.conta;
    let est = |t: &str, x: &str, l: &Lido<bool>, i| {
        let (n, tom) = match l.valor() {
            Some(b) => sn(*b, "Configurado", "Não configurado", ""),
            None => (l.falta(), ""),
        };
        info(t, x).icone(i).tag(n, tom)
    };
    pagina(
        "Proteção de conta",
        "Como você entra neste computador.",
        vec![
            secao("fingerprint", "Windows Hello", "Entrada mais rápida e segura que a senha."),
            est("PIN", "", &c.pin, "key"),
            est("Reconhecimento facial", "", &c.rosto, "user"),
            est("Impressão digital", "", &c.digital, "fingerprint"),
            nav("gear", "Gerenciar opções de entrada", "Abre as Configurações do Windows", abrir("entrada")),
            secao("lock", "Bloqueio dinâmico", "Bloqueia o computador quando o celular pareado se afasta."),
            match c.bloqueio_dinamico.valor() {
                Some(b) => {
                    let (t, tom) = sn(*b, "Ligado", "Desligado", "");
                    nav("lock", "Bloqueio dinâmico", "Muda nas Configurações do Windows", abrir("dinamico")).tag(t, tom)
                }
                None => sem("Bloqueio dinâmico", "", &c.bloqueio_dinamico),
            },
            nav("user", "Sua conta", "Veja as informações da conta nas Configurações", abrir("sua-conta")),
        ],
    )
}

fn firewall(v: &Vista, e: &Estado) -> Pagina {
    let mut l = Vec::new();
    match e.perfis.valor() {
        Some(p) => {
            for p in p {
                let mut x = Vec::new();
                if p.ativo {
                    // categoria do Windows: 0 pública, 1 privada, 2 domínio
                    let cat = [0, 2, 1, 0, 0][p.id as usize];
                    let n: Vec<_> = e.redes.valor().into_iter().flatten().filter(|r| r.1 == cat).map(|r| r.0.clone()).collect();
                    x.push(if n.is_empty() { "Em uso agora".to_string() } else { format!("Em uso agora: {}", n.join(", ")) });
                }
                if p.bloquear_tudo {
                    x.push("Bloqueia todas as entradas".into());
                }
                let (t, tom) = sn(p.ligado, "Ligado", "Desligado", if p.ativo { "err" } else { "warn" });
                l.push(nav(["globe", "buildings", "house", "globe", "globe"][p.id as usize], nome_perfil(p.id), x.join(" · "), ir(&format!("firewall/{}", p.id))).tag(t, tom));
            }
        }
        None => l.push(sem("Perfis de rede", "", &e.perfis)),
    }
    l.push(secao("gear", "Mais opções", ""));
    l.push(nav("app-window", "Permitir um app pelo firewall", "Quem pode receber conexões", ir("firewall/apps")));
    l.push(nav("bell", "Notificações do firewall", "Ficam em cada perfil de rede", ir("firewall/2")));
    l.push(nav("wall", "Firewall com Segurança Avançada", if v.irmao_firewall { "Abre o app Firewall dos Apps Limpos" } else { "Abre o console do Windows (o app Firewall não está instalado)" }, abrir("firewall-avancado")));
    l.push(nav("wifi-high", "Rede e Internet", "Abre a solução de problemas e o estado da rede nas Configurações", abrir("rede")));
    l.push(linha("acao", "Restaurar padrões do firewall", "Apaga as regras criadas por você e pelos programas.").icone("arrow-clockwise").botao("Restaurar", fazer(&Acao::FwPadroes)).perigo());
    pagina("Firewall e proteção de rede", "Quem pode acessar este computador pela rede.", l)
}

fn firewall_perfil(id: i32, e: &Estado) -> Pagina {
    let x = match id {
        1 => "Redes de trabalho com controlador de domínio.",
        2 => "Redes de casa ou do trabalho, em que você confia.",
        _ => "Redes de lugares públicos, como aeroportos e cafés.",
    };
    let l = match e.perfis.valor().and_then(|p| p.iter().find(|p| p.id == id)) {
        Some(p) => {
            let c = |t: &str, x: &str, on, a: Acao, travada| Linha { ligado: on, travada, id: com_valor(&a), ..linha("switch", t, x) };
            vec![
                info("Em uso agora", if p.ativo { "Há uma rede deste tipo conectada." } else { "Nenhuma rede deste tipo conectada." }).tag(if p.ativo { "Sim" } else { "Não" }, if p.ativo { "acc" } else { "" }),
                c("Firewall do Microsoft Defender", "Ajuda a proteger o computador nesta rede.", p.ligado, Acao::FwLigado(id, true), false),
                c("Bloquear todas as conexões de entrada", "Inclusive as dos apps da lista de permitidos.", p.bloquear_tudo, Acao::FwBloquear(id, true), !p.ligado),
                c("Avisar quando bloquear um app novo", "O Windows pergunta se você quer permitir.", p.avisar, Acao::FwAvisar(id, true), !p.ligado),
                info("Entrada sem regra", "O que acontece com conexões que nenhuma regra cita.").tag(if p.entrada_bloqueada { "Bloqueada" } else { "Permitida" }, if p.entrada_bloqueada { "ok" } else { "err" }),
            ]
        }
        None => vec![sem("Perfil", "", &e.perfis)],
    };
    pagina(nome_perfil(id), x, l)
}

fn firewall_apps(v: &Vista, e: &Estado) -> Pagina {
    let mut l = vec![
        secao("plus", "Permitir outro app", "Escolha em que rede ele poderá receber conexões."),
        Linha { id: format!("vista{S}fw-para"), opcoes: ["Só privada", "Só pública", "As duas"].map(String::from).to_vec(), atual: v.fw_para as i32, ..linha("segmento", "Rede do novo app", "") },
        linha("botoes", "", "").botao("Escolher programa", format!("escolher{S}firewall")),
        secao("app-window", "Apps da lista", ""),
        linha("busca", "", "Procurar na lista"),
    ];
    match e.apps_fw.valor() {
        Some(a) => {
            let b = v.busca.trim().to_lowercase();
            let achados: Vec<_> = a.iter().filter(|a| b.is_empty() || a.nome.to_lowercase().contains(&b)).collect();
            l.extend(achados.iter().take(50).map(|a| Linha {
                id: com_valor(&Acao::FwRegra(a.chave.clone(), 2, true)),
                id2: com_valor(&Acao::FwRegra(a.chave.clone(), 4, true)),
                ligado: a.privada,
                ligado2: a.publica,
                ..linha("fwapp", a.nome.as_str(), "")
            }));
            if achados.is_empty() {
                l.push(linha("vazio", "Nada encontrado", "Nenhuma regra com esse nome.").icone("magnifying-glass"));
            }
            if achados.len() > 50 {
                l.push(nota("", "", format!("Mostrando 50 de {}. Procure pelo nome para ver os outros.", achados.len())));
            }
        }
        None => l.push(sem("Apps permitidos", "", &e.apps_fw)),
    }
    pagina("Apps permitidos no firewall", "Marcado: o app pode receber conexões naquela rede.", l)
}

fn navegador(e: &Estado) -> Pagina {
    let sac = match e.reputacao.controle.valor() {
        Some(Some(1)) => ("Ligado", "ok"),
        Some(Some(2)) => ("Avaliação", "acc"),
        Some(Some(0)) => ("Desligado", ""),
        Some(_) => ("Não informado", ""),
        None => ("Não lido", "warn"),
    };
    let (tom, t) = situacao("navegador", e);
    let l = vec![
        nav("shield-check", "Controle inteligente de aplicativos", "Bloqueia apps não confiáveis. Desligado, só volta reinstalando o Windows: por isso, só muda no original.", abrir("controle")).tag(sac.0, sac.1),
        nav("app-window", "Proteção baseada em reputação", if tom == "ok" { "SmartScreen e apps indesejados".into() } else { t }, ir("navegador/smart")).tag(if tom == "ok" { "Certo" } else { "Atenção" }, if tom.is_empty() { "" } else { tom }),
        nav("bug", "Proteção contra exploração", "Do sistema e de cada programa", ir("navegador/exploracao")),
        nav("globe", "Navegação isolada", "Recurso opcional do Windows (Application Guard), descontinuado pela Microsoft.", abrir("recursos")),
    ];
    pagina("Aplicativos e navegador", "Proteção do aparelho e segurança online.", l)
}

fn smart(e: &Estado) -> Pagina {
    let r = &e.reputacao;
    let mut l = Vec::new();
    if let Some(p) = r.apps_politica {
        l.push(nota("warn", "Definido por política", format!("Uma política do Windows deixa o SmartScreen de aplicativos {}. O valor abaixo não tem efeito.", if p == 0 { "desligado" } else { "ligado" })));
    }
    l.push(match r.apps.valor() {
        Some(v) => Linha {
            id: com_valor(&Acao::SmartApps(0)),
            opcoes: ["Desligado", "Avisar", "Bloquear"].map(String::from).to_vec(),
            atual: nivel_smart(v.as_deref()) as i32,
            ..linha("selecao", "Verificar aplicativos e arquivos", if v.is_none() { "SmartScreen para downloads. Está no padrão do Windows." } else { "SmartScreen para downloads." })
        },
        None => sem("Verificar aplicativos e arquivos", "", &r.apps),
    });
    let liga = |t: &str, x: &str, l: &Lido<Option<u32>>, a: Acao| match l.valor() {
        Some(None) => Linha { ligado: true, id: com_valor(&a), ..linha("switch", t, format!("{x} Está no padrão do Windows.")) },
        _ => chave(t, x, l, |v| *v != Some(0), a),
    };
    l.push(liga("SmartScreen do Microsoft Edge", "Avisa sobre sites e downloads perigosos.", &r.edge, Acao::SmartEdge(true)));
    l.push(match e.pref.valor() {
        Some(p) => Linha {
            id: com_valor(&Acao::Pua(0)),
            opcoes: ["Desligado", "Bloquear", "Só registrar"].map(String::from).to_vec(),
            atual: p.pua as i32,
            ..linha("selecao", "Apps potencialmente indesejados", "Programas que mostram anúncios ou instalam outros.")
        },
        None => sem("Apps potencialmente indesejados", "", &e.pref),
    });
    l.push(liga("Bloquear downloads indesejados no Edge", "Vale só para o Microsoft Edge.", &r.edge_pua, Acao::SmartEdgePua(true)));
    l.push(liga("SmartScreen da Microsoft Store", "Confere o conteúdo da Web usado por apps da Store.", &r.loja, Acao::SmartLoja(true)));
    l.push(nav("key", "Proteção contra phishing", "Avisa ao digitar a senha do Windows em lugar perigoso. Este app não lê este estado: veja no original.", abrir("reputacao")));
    pagina("Proteção baseada em reputação", "Protege contra apps, arquivos e sites maliciosos.", l)
}

fn exploracao_pg(v: &Vista, e: &Estado) -> Pagina {
    let mut l = vec![Linha { id: format!("vista{S}aba"), opcoes: ["Sistema", "Programas"].map(String::from).to_vec(), atual: v.aba as i32, ..linha("segmento", "Configurações", "") }];
    if v.aba == 0 {
        match e.mit_sistema.valor() {
            Some(b) => {
                l.push(nota("", "", "As mudanças valem depois de reiniciar o computador."));
                l.extend(exploracao::LISTA.iter().filter(|m| m.sistema.is_some()).map(|m| mitigacao(m, exploracao::campo(b, m.ix), com_valor(&Acao::MitSistema(m.ix, 0)))));
            }
            None => l.push(sem("Configurações do sistema", "", &e.mit_sistema)),
        }
    } else {
        l.push(Linha { etiqueta: v.erro_campo.strip_prefix("exe:").unwrap_or("").into(), ..linha("campo", "Personalizar um programa", "programa.exe").botao("Abrir", format!("campo{S}exe")) });
        match e.mit_programas.valor() {
            Some(p) if p.is_empty() => l.push(linha("vazio", "Nenhum programa personalizado", "").icone("app-window")),
            Some(p) => l.extend(p.iter().map(|(n, b)| {
                let k = exploracao::LISTA.iter().filter(|m| exploracao::campo(b, m.ix) != 0).count();
                nav("app-window", n, format!("{k} {} do padrão", if k == 1 { "opção fora" } else { "opções fora" }), ir(&format!("navegador/exe/{n}")))
            })),
            None => l.push(sem("Programas", "", &e.mit_programas)),
        }
    }
    l.push(
        linha("acao", "Arquivo de configuração", "Guarda ou aplica todas estas escolhas, no mesmo XML do Windows.")
            .icone("file")
            .botao("Exportar", format!("escolher{S}politica-salvar"))
            .botao2("Importar", format!("escolher{S}politica-abrir")),
    );
    pagina("Proteção contra exploração", "Barreiras do Windows contra ataques que exploram falhas de programas.", l)
}

fn mitigacao(m: &exploracao::Mitigacao, v: u8, id: String) -> Linha {
    if v > 2 {
        return info(m.nome, m.texto).tag(exploracao::texto(v, m.sistema), "acc");
    }
    Linha { id, opcoes: [0, 1, 2].map(|n| exploracao::texto(n, m.sistema).to_string()).to_vec(), atual: v as i32, ..linha("selecao", m.nome, m.texto) }
}

fn exploracao_programa(exe: &str, e: &Estado) -> Pagina {
    let l = match e.mit_programas.valor() {
        Some(p) => {
            let achado = p.iter().find(|x| x.0.eq_ignore_ascii_case(exe));
            let b = achado.map(|x| x.1.clone()).unwrap_or_default();
            let mut l = vec![nota("warn", "Pode impedir o programa de abrir", "Vale para qualquer programa com este nome, na próxima vez que ele abrir.")];
            l.extend(exploracao::LISTA.iter().map(|m| {
                let x = exploracao::Mitigacao { sistema: None, ..*m };
                mitigacao(&x, exploracao::campo(&b, m.ix), com_valor(&Acao::MitPrograma(exe.into(), m.ix, 0)))
            }));
            match e.mit_extras.valor() {
                Some(x) => {
                    let ligadas = mitiga::do_programa(x, exe);
                    let uma = |(i, m): (usize, &mitiga::Extra)| Linha { ligado: ligadas[i], id: com_valor(&Acao::MitExtra(exe.into(), i, false)), ..linha("switch", m.nome, m.texto) };
                    l.extend(mitiga::EXTRAS.iter().enumerate().take(mitiga::BARRAM).map(uma));
                    l.push(nota("", "Só registrar", "O programa segue funcionando, e o Windows anota no Visualizador de Eventos o que teria barrado. Bom para testar antes de ligar."));
                    l.extend(mitiga::EXTRAS.iter().enumerate().skip(mitiga::BARRAM).map(uma));
                }
                None => l.push(sem("Mais proteções e modo de registro", "", &e.mit_extras)),
            }
            if achado.is_some() || e.mit_extras.valor().is_some_and(|x| mitiga::do_programa(x, exe).contains(&true)) {
                l.push(linha("botoes", "", "").botao("Voltar tudo ao padrão", fazer(&Acao::MitApagar(exe.into()))).perigo());
            }
            l
        }
        None => vec![sem("Programa", "", &e.mit_programas)],
    };
    pagina(exe, "Proteções só deste programa.", l)
}

fn dispositivo(e: &Estado) -> Pagina {
    let d = &e.disp;
    let est = |l: &Lido<bool>| match l.valor() {
        Some(b) => sn(*b, "Em ação", "Desligado", "warn"),
        None => (l.falta(), "warn"),
    };
    let (n, nt) = est(&d.hvci_rodando);
    let (t, tt) = match d.tpm.valor() {
        Some(Some(v)) => (format!("TPM {v}"), if v == "2.0" { "ok" } else { "warn" }),
        Some(None) => ("Não encontrado".into(), "warn"),
        None => (d.tpm.falta(), "warn"),
    };
    let (b, bt) = match d.boot_seguro.valor() {
        Some(Some(1)) => ("Ligada".into(), "ok"),
        Some(Some(_)) => ("Desligada".into(), "warn"),
        Some(None) => ("Não disponível".into(), "warn"),
        None => (d.boot_seguro.falta(), "warn"),
    };
    pagina(
        "Segurança do dispositivo",
        "Proteções que vêm do próprio hardware.",
        vec![
            nav("cpu", "Isolamento de núcleo", "Protege as partes centrais do Windows com virtualização", ir("dispositivo/nucleo")).tag(n, nt),
            nav("shield-star", "Processador de segurança", "Guarda chaves e criptografia (TPM)", ir("dispositivo/tpm")).tag(t, tt),
            info("Inicialização Segura", "Impede que código mal-intencionado carregue ao ligar. Muda no firmware (UEFI) do computador.").icone("laptop").tag(b, bt),
            nav("hard-drive", "Criptografia de dados", "Abre as Configurações do Windows", abrir("criptografia")),
        ],
    )
}

fn nucleo(e: &Estado) -> Pagina {
    let d = &e.disp;
    let mut l = vec![chave("Integridade de memória", "Impede que ataques coloquem código em processos de alta segurança. Vale depois de reiniciar.", &d.hvci_ligado, |v| *v == Some(1), Acao::Memoria(true))];
    if let (Some(r), Some(c)) = (d.hvci_rodando.valor(), d.hvci_ligado.valor())
        && *r != (*c == Some(1))
    {
        l.push(nota("warn", "Falta reiniciar", format!("Agora ela está {}; a mudança entra na próxima vez que o Windows iniciar.", if *r { "em ação" } else { "desligada" })));
    }
    let est = |t: &str, x: &str, b: Option<bool>, falta: String| {
        let (n, tom) = b.map_or((falta, ""), |b| sn(b, "Em ação", "Desligado", ""));
        info(t, x).tag(n, tom)
    };
    l.push(est("Segurança baseada em virtualização", "A base das outras proteções.", d.vbs.valor().map(|v| *v == 2), d.vbs.falta()));
    l.push(match d.lsa.valor() {
        Some(v) => {
            let (t, tom) = sn(v.is_some_and(|v| v > 0), "Ligada", "Desligada", "warn");
            nav("key", "Proteção da Autoridade de Segurança Local", "Protege suas credenciais. Muda no original.", abrir("nucleo")).tag(t, tom)
        }
        None => sem("Proteção da Autoridade de Segurança Local", "", &d.lsa),
    });
    l.push(est("Proteção de credenciais", "Credential Guard, nas edições Enterprise.", d.credenciais.valor().copied(), d.credenciais.falta()));
    l.push(match d.lista_drivers.valor() {
        Some(v) => Linha { ligado: v.map_or(true, |x| x == 1), id: com_valor(&Acao::ListaDrivers(true)), ..linha("switch", "Lista de drivers vulneráveis bloqueados", "Impede drivers com falhas conhecidas de carregar.") },
        None => sem("Lista de drivers vulneráveis bloqueados", "", &d.lista_drivers),
    });
    let oferece = |t: &str, x: &str, b: &Lido<bool>| {
        let (n, tom) = b.valor().map_or((b.falta(), ""), |b| sn(*b, "Disponível", "Não disponível", ""));
        info(t, x).tag(n, tom)
    };
    l.push(oferece("Proteção de acesso à memória (DMA)", "Barra aparelhos ligados por cabo que tentem ler a memória. O Windows informa se o computador oferece.", &d.tem_dma));
    l.push(oferece("Proteção do firmware (SMM)", "Limita o que o firmware pode fazer com a memória. O Windows informa se o computador oferece.", &d.tem_smm));
    l.push(nav("arrow-square-out", "Ver no original", "Lá o Windows confere antes se há driver incompatível", abrir("nucleo")));
    pagina("Isolamento de núcleo", "Recursos de segurança que usam virtualização.", l)
}

fn tpm(e: &Estado) -> Pagina {
    let mut l = Vec::new();
    l.push(match e.disp.tpm.valor() {
        Some(Some(v)) => info("Versão", "Lida do serviço do TPM.").tag(format!("TPM {v}"), "ok"),
        Some(None) => info("Versão", "O Windows não encontrou um TPM ligado.").tag("Não encontrado", "warn"),
        None => sem("Versão", "", &e.disp.tpm),
    });
    match e.reservado.tpm.valor() {
        Some(v) => l.extend(v.iter().map(|(n, x)| info(n.as_str(), "").tag(x.as_str(), ""))),
        None => {
            l.push(sem("Fabricante e situação", "", &e.reservado.tpm));
            l.push(ler_admin());
        }
    }
    l.push(nav("wrench", "Solução de problemas e limpeza", "Limpar o TPM apaga chaves e pode bloquear seus dados: fica só no original.", abrir("tpm")));
    pagina("Processador de segurança", "O TPM guarda chaves fora do alcance dos programas.", l)
}

fn saude(e: &Estado) -> Pagina {
    let s = &e.saude;
    let mut l = Vec::new();
    match s.discos.valor() {
        Some(d) => l.extend(d.iter().map(|d| {
            let (t, tom) = sn(!pouco_espaco(d), "Certo", "Pouco espaço", "warn");
            info(format!("Armazenamento {}", d.letra), format!("{} livres de {}", tamanho(d.livre), tamanho(d.total))).icone("hard-drive").tag(t, tom)
        })),
        None => l.push(sem("Armazenamento", "", &s.discos)),
    }
    l.push(match s.bateria.valor() {
        Some(b) if !b.existe => info("Bateria", "Este computador não tem bateria.").icone("battery-full").tag("Não se aplica", ""),
        Some(b) => {
            let baixa = !b.na_tomada && b.porcento.is_some_and(|p| p < 20);
            let x = format!("{}{}{}", b.porcento.map_or("Carga desconhecida".into(), |p| format!("{p}%")), if b.na_tomada { ", na tomada" } else { ", na bateria" }, if b.economia { ", com economia ligada" } else { "" });
            let (t, tom) = sn(!baixa, "Certo", "Baixa", "warn");
            info("Bateria", x).icone("battery-full").tag(t, tom)
        }
        None => sem("Bateria", "", &s.bateria),
    });
    l.push(match s.falhas.valor() {
        Some(0) => info("Apps e software", "Nenhum programa parou de funcionar nos últimos 7 dias.").icone("app-window").tag("Certo", "ok"),
        Some(n) => info("Apps e software", format!("{n} {} de programas nos últimos 7 dias, pelo registro do Windows.", if *n == 1 { "falha" } else { "falhas" })).icone("app-window").tag(format!("{n}"), "acc"),
        None => sem("Apps e software", "", &s.falhas),
    });
    l.push(match s.hora.valor() {
        Some((rodando, desativado)) => {
            let (t, tom) = if *desativado { ("Desativado", "warn") } else if *rodando { ("Rodando", "ok") } else { ("Sob demanda", "ok") };
            nav("clock", "Serviço de Tempo do Windows", "Mantém o relógio certo. Muda nas Configurações.", abrir("hora")).tag(t, tom)
        }
        None => sem("Serviço de Tempo do Windows", "", &s.hora),
    });
    l.push(match s.drivers.valor() {
        Some(0) => info("Drivers de dispositivo", "Nenhum dispositivo com erro.").icone("cpu").tag("Certo", "ok"),
        Some(n) => info("Drivers de dispositivo", format!("{n} com erro no Gerenciador de Dispositivos.")).icone("cpu").tag("Atenção", "warn"),
        None => sem("Drivers de dispositivo", "", &s.drivers),
    });
    l.push(secao("arrow-clockwise", "Começar de novo", "Reinstale o Windows mantendo ou não os seus arquivos."));
    l.push(nav("arrow-clockwise", "Recuperação", "Abre as Configurações do Windows", abrir("recuperacao")));
    l.push(nav("hard-drive", "Armazenamento", "Veja o que ocupa espaço", abrir("armazenamento")));
    pagina("Desempenho e integridade", "Um retrato lido agora, direto do Windows.", l)
}

fn familia() -> Pagina {
    pagina(
        "Opções da família",
        "O controle dos pais fica na conta Microsoft, pela internet. Este app não acessa a rede: ele só leva você até lá.",
        vec![
            nav("users-three", "Família nas Configurações", "Adicione ou veja pessoas da família", abrir("familia-config")),
            nav("arrow-square-out", "Opções da família no original", "De lá sai o link para o site da família", abrir("familia")),
        ],
    )
}

fn config(e: &Estado) -> Pagina {
    let l = vec![
        nav("shield", "Provedores de segurança", "Antivírus, firewall e serviços vistos pelo Windows", ir("config/provedores")),
        nav("bell", "Notificações", "Quais avisos aparecem", ir("config/avisos")),
        nav("arrow-square-out", "Abrir a Segurança do Windows original", "O painel da Microsoft continua instalado", abrir("original")),
        secao("info", "Sobre", ""),
        nota("", "", "O antivírus é o Microsoft Defender do próprio Windows; este app é o painel. Ele não tem motor de vírus, não usa a internet e só pede administrador na hora de uma mudança."),
        info("Última leitura", if e.lido_em.is_empty() { "Lendo…" } else { &e.lido_em }).icone("clock"),
    ];
    pagina("Configurações", "", l)
}

fn avisos(e: &Estado) -> Pagina {
    let l = NOTIFICACOES
        .iter()
        .enumerate()
        .map(|(i, (_, maquina, _, _, t, x))| {
            let x = if *maquina { format!("{x} Vale para todos os usuários.") } else { x.to_string() };
            chave(t, &x, &e.avisos, |v| v.get(i).copied().unwrap_or(true), Acao::Avisos(i, true))
        })
        .chain([nav("broadcast", "Avisos do firewall", "Ficam em cada perfil de rede", ir("firewall"))])
        .collect();
    pagina("Notificações", "Avisos críticos continuam aparecendo.", l)
}

fn provedores(e: &Estado) -> Pagina {
    let mut l = Vec::new();
    match e.provedores.valor() {
        Some(v) => l.extend(v.iter().map(|p| {
            let (t, tom) = match p.estado {
                1 => ("Ligado", "ok"),
                2 => ("Adiado", "warn"),
                3 => ("Vencido", "err"),
                _ => ("Desligado", ""),
            };
            let x = match p.atualizado {
                Some(true) => format!("{}, atualizado", p.tipo),
                Some(false) => format!("{}, desatualizado", p.tipo),
                None => p.tipo.to_string(),
            };
            info(p.nome.as_str(), x).icone("shield").tag(t, tom)
        })),
        None => l.push(sem("Provedores", "", &e.provedores)),
    }
    if e.provedores.valor().is_some_and(|v| !v.iter().any(|p| p.tipo == "Firewall")) {
        l.push(info("Firewall do Windows", "Nenhum outro firewall registrado.").icone("broadcast"));
    }
    l.push(secao("heartbeat", "Central de Segurança", "O que o Windows acha de cada item."));
    match e.central.valor() {
        Some(v) => l.extend(v.iter().map(|(n, h)| {
            let (t, tom) = match h {
                0 => ("Bom", "ok"),
                1 => ("Sem monitorar", "warn"),
                2 => ("Ruim", "err"),
                _ => ("Adiado", "warn"),
            };
            info(*n, "").tag(t, tom)
        })),
        None => l.push(sem("Central de Segurança", "", &e.central)),
    }
    pagina("Provedores de segurança", "Os apps e serviços que protegem este computador.", l)
}

// ---------------------------------------------------------------- avisos antes de mudar

#[derive(Clone, Debug, PartialEq)]
pub struct Aviso {
    pub titulo: String,
    pub texto: String,
    pub confirmar: String,
    pub perigo: bool,
}

/// Diálogo obrigatório: tudo que desliga proteção, cria exclusão, solta ameaça ou reinicia.
pub fn aviso(a: &Acao) -> Option<Aviso> {
    use Acao::*;
    let d = |t: &str, x: String, c: &str| Some(Aviso { titulo: t.into(), texto: x, confirmar: c.into(), perigo: true });
    let s = |t: &str, x: &str, c: &str| d(t, x.into(), c);
    match a {
        TempoReal(false) => s("Desligar a proteção em tempo real?", "O computador fica exposto: arquivos baixados e programas abertos deixam de ser verificados até ela voltar. O Windows costuma religar sozinho depois de um tempo.", "Desligar"),
        Nuvem(false) => s("Desligar a proteção pela nuvem?", "Ameaças novas passam a ser reconhecidas só quando as definições forem atualizadas, o que pode levar horas.", "Desligar"),
        Amostras(2) => s("Nunca enviar amostras?", "Arquivos suspeitos deixam de ser analisados pela Microsoft. Ameaças novas podem demorar mais a ser reconhecidas.", "Nunca enviar"),
        DevDrive(false) => s("Desligar o modo da unidade de desenvolvimento?", "As Dev Drives voltam à verificação normal em tempo real: mais proteção e menos velocidade.", "Desligar"),
        DevDrive(true) => s("Ligar o modo da unidade de desenvolvimento?", "Nas Dev Drives, os arquivos passam a ser verificados depois de abertos. Uma ameaça pode rodar por instantes antes de ser barrada.", "Ligar"),
        Exclusao(t, p, true) => d(
            "Criar esta exclusão?",
            format!(
                "O Defender deixa de verificar {}. Um vírus ali não será encontrado.",
                match t {
                    TipoExclusao::Pasta => format!("tudo dentro de {p}"),
                    TipoExclusao::Extensao => format!("todo arquivo do tipo {p}, em qualquer pasta"),
                    TipoExclusao::Processo => format!("os arquivos abertos por {p}"),
                }
            ),
            "Excluir da verificação",
        ),
        PastasControladas(false) => s("Desligar o acesso controlado a pastas?", "Qualquer programa, inclusive um ransomware, volta a poder mudar seus documentos e fotos.", "Desligar"),
        PastaProtegida(p, false) => d("Tirar a proteção desta pasta?", format!("Programas desconhecidos voltam a poder mudar os arquivos de {p}."), "Tirar"),
        AppPermitido(p, true) => d("Permitir este app?", format!("{p} vai poder mudar arquivos nas pastas protegidas. Só permita se confiar nele."), "Permitir"),
        Tratar(_, Trato::Permitir) => s("Permitir esta ameaça?", "O Defender passa a ignorá-la neste computador, agora e nas próximas vezes. O arquivo pode roubar ou destruir seus dados.", "Permitir"),
        Tratar(_, t) => {
            let v = if *t == Trato::Quarentena { "Colocar em quarentena" } else { "Remover" };
            d(&format!("{v}?"), "O Defender só aceita de outros programas a ordem de tratar todas as ameaças ativas de uma vez. As demais recebem a ação padrão dele. Arquivos removidos não voltam.".into(), v)
        }
        Restaurar(_) => s("Restaurar da quarentena?", "O arquivo volta para a pasta de origem e pode infectar o computador. Só restaure se tiver certeza de que foi um engano.", "Restaurar"),
        FwLigado(p, false) => d("Desligar o firewall?", format!("Em {}, qualquer aparelho da mesma rede vai poder tentar entrar neste computador.", nome_perfil(*p).to_lowercase()), "Desligar"),
        FwBloquear(p, false) => d("Voltar a aceitar conexões?", format!("Em {}, os apps da lista de permitidos voltam a receber conexões.", nome_perfil(*p).to_lowercase()), "Aceitar"),
        FwAvisar(_, false) => s("Parar de avisar?", "Apps novos serão bloqueados em silêncio, e você não saberá por que algo não conecta.", "Parar de avisar"),
        FwPermitirApp(p, a, u) => d("Permitir pelo firewall?", format!("{p} vai poder receber conexões de outros aparelhos em {}.", match (a, u) { (true, true) => "redes privadas e públicas", (true, _) => "redes privadas", _ => "redes públicas" }), "Permitir"),
        FwRegra(_, p, true) => d("Permitir pelo firewall?", format!("Este app vai poder receber conexões em {}.", nome_perfil(*p).to_lowercase()), "Permitir"),
        FwPadroes => s("Restaurar o firewall?", "Todas as regras criadas por você e pelos programas são apagadas e não voltam. Alguns apps podem parar de receber conexões.", "Restaurar"),
        SmartApps(0) => s("Desligar o SmartScreen?", "O Windows deixa de avisar quando você abrir um programa baixado que ninguém conhece.", "Desligar"),
        SmartEdge(false) => s("Desligar o SmartScreen do Edge?", "O Edge deixa de avisar sobre sites falsos e downloads perigosos.", "Desligar"),
        SmartEdgePua(false) => s("Deixar de bloquear no Edge?", "O Edge volta a baixar programas que mostram anúncios ou instalam outros.", "Desligar"),
        SmartLoja(false) => s("Desligar o SmartScreen da Store?", "O conteúdo da Web dentro de apps da Store deixa de ser conferido.", "Desligar"),
        Pua(0 | 2) => s("Deixar passar apps indesejados?", "Programas que mostram anúncios ou instalam outros deixam de ser bloqueados.", "Deixar passar"),
        MitSistema(i, 2) | MitPrograma(_, i, 2) => d("Desligar esta proteção?", format!("“{}” deixa de proteger contra falhas exploradas em {}.", exploracao::mitigacao(*i).map_or("", |m| m.nome), if matches!(a, MitSistema(..)) { "todos os programas" } else { "todo programa com este nome" }), "Desligar"),
        MitExtra(e, i, false) if *i < mitiga::BARRAM => d("Desligar esta proteção?", format!("“{}” deixa de proteger todo programa chamado {e}.", mitiga::EXTRAS[*i].nome), "Desligar"),
        MitImportar(p) => d("Aplicar este arquivo?", format!("{p} troca as proteções dos programas que estão nele, e as do sistema se ele trouxer. Um arquivo de origem duvidosa pode desligar proteções. Exporte as de agora antes, para poder voltar."), "Aplicar"),
        MitApagar(e) => d("Voltar ao padrão?", format!("As proteções personalizadas de {e} são apagadas, inclusive as que vieram com o programa ou com o Windows."), "Apagar"),
        Memoria(false) => s("Desligar a integridade de memória?", "Drivers mal-intencionados passam a poder colocar código no núcleo do Windows. Vale depois de reiniciar.", "Desligar"),
        Memoria(true) => s("Ligar a integridade de memória?", "Um driver antigo e incompatível pode deixar de funcionar depois de reiniciar. O painel original confere os drivers antes; este não confere.", "Ligar"),
        ListaDrivers(false) => s("Desligar a lista de drivers vulneráveis?", "Drivers com falhas conhecidas, muito usados em ataques, voltam a poder carregar.", "Desligar"),
        Avisos(_, false) => s("Desligar este aviso?", "A proteção continua, mas você deixa de ser avisado sobre isso.", "Desligar"),
        VerificarOffline => s("Reiniciar para verificar?", "O computador reinicia agora. Salve o que estiver aberto antes de continuar.", "Reiniciar e verificar"),
        _ => None,
    }
}

/// Frase curta do que foi pedido, para o aviso de resultado.
pub fn feito(a: &Acao) -> &'static str {
    use Acao::*;
    match a {
        LerAdmin => "Leitura completa feita",
        VerificarRapida | VerificarCompleta | VerificarPasta(_) => "Verificação concluída",
        VerificarOffline => "Verificação offline agendada",
        Cancelar => "Verificação cancelada",
        Atualizar => "Inteligência de segurança atualizada",
        Tratar(_, Trato::Quarentena) => "Ameaça mandada para a quarentena",
        Tratar(_, Trato::Remover) => "Ameaça removida",
        Tratar(..) => "Ameaça permitida",
        Restaurar(_) => "Item restaurado",
        FwPadroes => "Padrões do firewall restaurados",
        _ => "Mudança feita",
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::demo;

    fn rotas(e: &Estado) -> Vec<String> {
        // Segue todos os links a partir do início: nenhuma página pode ficar órfã ou vazia.
        let mut v = vec!["inicio".to_string(), "historico".into(), "config".into()];
        let mut i = 0;
        while i < v.len() {
            for aba in 0..2 {
                let p = montar(&Vista { rota: v[i].clone(), aba, ..Default::default() }, e);
                for l in p.cartoes.iter().chain(&p.linhas) {
                    for id in [&l.id, &l.id2] {
                        if let Some(Comando::Ir(r)) = comando(id, None)
                            && !v.contains(&r)
                        {
                            v.push(r);
                        }
                    }
                }
            }
            i += 1;
        }
        v
    }

    #[test]
    fn toda_pagina_monta_e_todo_controle_responde() {
        for e in [demo::estado(), Estado::default(), demo::sem_admin()] {
            let rs = rotas(&e);
            assert!(rs.len() > 15);
            for r in rs {
                for aba in 0..2 {
                    let p = montar(&Vista { rota: r.clone(), aba, ..Default::default() }, &e);
                    assert!(!p.titulo.is_empty() && !p.linhas.is_empty(), "{r}");
                    for l in p.linhas.iter().chain(&p.cartoes) {
                        let valor = match l.tipo {
                            "switch" | "selecao" | "segmento" | "fwapp" => Some("0"),
                            "campo" => Some("a.exe"),
                            _ => None,
                        };
                        let precisa = !matches!(l.tipo, "secao" | "info" | "nota" | "vazio" | "busca") && !(l.tipo == "detalhe" && l.botao.is_empty());
                        if precisa {
                            assert!(comando(&l.id, valor).is_some(), "{r}: {l:?}");
                        }
                        if !l.id2.is_empty() {
                            assert!(comando(&l.id2, valor).is_some(), "{r}: {l:?}");
                        }
                        if let Some(Comando::Abrir(d)) = comando(&l.id, valor) {
                            assert!(crate::destino(&d).is_some(), "{d}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn desligar_sempre_avisa() {
        use Acao::*;
        for a in [
            TempoReal(false), Nuvem(false), Amostras(2), PastasControladas(false), FwLigado(4, false), SmartApps(0), SmartEdge(false),
            SmartEdgePua(false), SmartLoja(false), Pua(0), MitSistema(0, 2), MitPrograma("a.exe".into(), 0, 2), Memoria(false), ListaDrivers(false),
            Exclusao(TipoExclusao::Extensao, "log".into(), true), Tratar(1, Trato::Permitir), Restaurar(1), FwPadroes, VerificarOffline, Avisos(0, false),
        ] {
            assert!(aviso(&a).is_some_and(|x| x.perigo && x.texto.len() > 30), "{a:?}");
        }
        assert!(aviso(&TempoReal(true)).is_none() && aviso(&LerAdmin).is_none());
    }

    #[test]
    fn situacoes() {
        let mut e = Estado::default();
        assert_eq!(geral(&e).0, "");
        e = demo::estado();
        assert_eq!(situacao("virus", &e).0, "err"); // a ameaça de exemplo
        e.reservado.ameacas = Lido::Valor(vec![]);
        assert_eq!(situacao("virus", &e).0, "ok");
        if let Lido::Valor(a) = &mut e.av {
            a.tempo_real = false;
        }
        assert_eq!(situacao("virus", &e).1, "Proteção em tempo real desligada");
        e.av = Lido::SemAdmin;
        assert_eq!(situacao("virus", &e), ("warn", "Não disponível sem administrador".into()));
    }

    #[test]
    fn valor_ausente_nunca_vira_interruptor() {
        let p = montar(&Vista { rota: "virus/config".into(), ..Default::default() }, &demo::sem_admin());
        assert!(p.linhas.iter().all(|l| l.tipo != "switch"));
        assert!(p.linhas.iter().any(|l| l.etiqueta == "Não disponível sem administrador"));
    }
}
