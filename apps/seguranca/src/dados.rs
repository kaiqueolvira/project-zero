//! O estado de segurança lido do Windows, e as traduções dos códigos do Defender.

use serde::{Deserialize, Serialize};

/// Uma leitura: o valor, ou por que ele não existe. Nunca um valor chutado.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Lido<T> {
    #[default]
    Lendo,
    Valor(T),
    SemAdmin,
    Erro(String),
}

impl<T> Lido<T> {
    pub fn valor(&self) -> Option<&T> {
        if let Lido::Valor(v) = self { Some(v) } else { None }
    }
    /// O que mostrar quando não há valor.
    pub fn falta(&self) -> String {
        match self {
            Lido::Lendo => "Lendo…".into(),
            Lido::SemAdmin => "Não disponível sem administrador".into(),
            Lido::Erro(e) => format!("Não consegui ler: {e}"),
            Lido::Valor(_) => String::new(),
        }
    }
    /// Uma leitura sem administrador não apaga o que já foi lido como administrador.
    pub fn trocar(&mut self, novo: Lido<T>) {
        if !(matches!(novo, Lido::SemAdmin) && matches!(self, Lido::Valor(_))) {
            *self = novo;
        }
    }
}

/// `true` para os códigos de "acesso negado" do Win32 e do WMI.
pub fn negado(codigo: u32) -> bool {
    matches!(codigo, 5 | 0x8007_0005 | 0x8004_1003 | 0x8004_1062)
}

impl<T> From<windows::core::Result<T>> for Lido<T> {
    fn from(r: windows::core::Result<T>) -> Self {
        match r {
            Ok(v) => Lido::Valor(v),
            Err(e) if negado(e.code().0 as u32) => Lido::SemAdmin,
            Err(e) => Lido::Erro(texto_erro(&e)),
        }
    }
}

pub fn texto_erro(e: &windows::core::Error) -> String {
    let m = e.message();
    if m.is_empty() { format!("0x{:08X}", e.code().0) } else { format!("{} (0x{:08X})", m.trim().trim_end_matches('.'), e.code().0) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Antivirus {
    pub ligado: bool,
    pub modo: String,
    pub tempo_real: bool,
    pub adulteracao: Option<bool>,
    pub versao_defs: String,
    pub defs_em: Option<String>,
    pub defs_velhas: bool,
    pub versao_motor: String,
    pub versao_app: String,
    pub rapida_fim: Option<String>,
    pub completa_fim: Option<String>,
    pub controle_inteligente: String,
    pub reiniciar: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preferencias {
    pub nuvem: u8,
    pub amostras: u8,
    pub pua: u8,
    pub pastas_controladas: u8,
    pub dev_drive: Option<u8>,
    pub pastas_padrao: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ameaca {
    pub id: i64,
    pub nome: String,
    pub gravidade: i64,
    pub categoria: i64,
    pub ativa: bool,
    pub executou: bool,
    pub itens: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deteccao {
    pub id: String,
    pub ameaca: i64,
    pub nome: String,
    pub gravidade: i64,
    pub estado: i64,
    pub quando: String,
    pub epoca: i64,
    pub itens: Vec<String>,
    pub programa: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum TipoExclusao {
    Pasta,
    Extensao,
    Processo,
}

/// O que só o administrador lê (ou lê inteiro).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reservado {
    pub ameacas: Lido<Vec<Ameaca>>,
    pub deteccoes: Lido<Vec<Deteccao>>,
    pub exclusoes: Lido<Vec<(TipoExclusao, String)>>,
    pub pastas: Lido<Vec<String>>,
    pub apps_permitidos: Lido<Vec<String>>,
    /// Ameaças permitidas pela pessoa: (ID, nome se conhecido).
    pub permitidas: Lido<Vec<(i64, String)>>,
    pub tpm: Lido<Vec<(String, String)>>,
}

impl Reservado {
    pub fn trocar(&mut self, n: Reservado) {
        self.ameacas.trocar(n.ameacas);
        self.deteccoes.trocar(n.deteccoes);
        self.exclusoes.trocar(n.exclusoes);
        self.pastas.trocar(n.pastas);
        self.apps_permitidos.trocar(n.apps_permitidos);
        self.permitidas.trocar(n.permitidas);
        self.tpm.trocar(n.tpm);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TipoEvento {
    Ameaca,
    Bloqueio,
    Verificacao,
    #[default]
    Sistema,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Evento {
    pub numero: u32,
    pub tipo: TipoEvento,
    pub titulo: String,
    pub detalhe: String,
    pub quando: String,
    pub epoca: i64,
    pub id: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Perfil {
    /// Número do Windows: 1 domínio, 2 privada, 4 pública.
    pub id: i32,
    pub ligado: bool,
    pub bloquear_tudo: bool,
    pub entrada_bloqueada: bool,
    pub avisar: bool,
    pub ativo: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppFw {
    pub nome: String,
    /// `g:<grupo>` ou `r:<nome da regra>`.
    pub chave: String,
    pub privada: bool,
    pub publica: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reputacao {
    /// `None`: valor ausente, vale o padrão do Windows (avisar).
    pub apps: Lido<Option<String>>,
    pub apps_politica: Option<u32>,
    pub edge: Lido<Option<u32>>,
    pub edge_pua: Lido<Option<u32>>,
    pub loja: Lido<Option<u32>>,
    pub controle: Lido<Option<u32>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dispositivo {
    pub hvci_rodando: Lido<bool>,
    pub hvci_ligado: Lido<Option<u32>>,
    pub vbs: Lido<i64>,
    pub credenciais: Lido<bool>,
    /// O computador oferece isto (não diz se está em uso): proteção de DMA e do firmware (SMM).
    pub tem_dma: Lido<bool>,
    pub tem_smm: Lido<bool>,
    pub lsa: Lido<Option<u32>>,
    pub lista_drivers: Lido<Option<u32>>,
    pub boot_seguro: Lido<Option<u32>>,
    pub tpm: Lido<Option<String>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disco {
    pub letra: String,
    pub livre: u64,
    pub total: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bateria {
    pub existe: bool,
    pub porcento: Option<u8>,
    pub na_tomada: bool,
    pub economia: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saude {
    pub discos: Lido<Vec<Disco>>,
    pub bateria: Lido<Bateria>,
    /// (rodando, desativado)
    pub hora: Lido<(bool, bool)>,
    pub falhas: Lido<usize>,
    pub drivers: Lido<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conta {
    pub pin: Lido<bool>,
    pub rosto: Lido<bool>,
    pub digital: Lido<bool>,
    pub bloqueio_dinamico: Lido<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Provedor {
    pub nome: String,
    pub tipo: &'static str,
    /// Do `productState`: ligado / desligado / adiado / vencido.
    pub estado: i64,
    pub atualizado: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Estado {
    pub lido_em: String,
    pub av: Lido<Antivirus>,
    pub pref: Lido<Preferencias>,
    pub reservado: Reservado,
    pub eventos: Lido<Vec<Evento>>,
    pub perfis: Lido<Vec<Perfil>>,
    pub redes: Lido<Vec<(String, i64)>>,
    pub apps_fw: Lido<Vec<AppFw>>,
    pub reputacao: Reputacao,
    pub mit_sistema: Lido<Vec<u8>>,
    pub mit_programas: Lido<Vec<(String, Vec<u8>)>>,
    /// Lidas só quando a página de um programa abre.
    pub mit_extras: Lido<crate::mitiga::Programas>,
    pub disp: Dispositivo,
    pub saude: Saude,
    pub conta: Conta,
    pub provedores: Lido<Vec<Provedor>>,
    /// Saúde dada pela Central de Segurança: (item, 0 bom | 1 sem monitorar | 2 ruim | 3 adiado).
    pub central: Lido<Vec<(&'static str, i32)>>,
    /// Avisos desligados, na ordem de `NOTIFICACOES`.
    pub avisos: Lido<Vec<bool>>,
}

/// (chave da ação, na máquina?, subchave, valor que desliga, título, texto)
pub const NOTIFICACOES: [(&str, bool, &str, &str, &str, &str); 7] = [
    ("resumos", true, "Notifications", "DisableEnhancedNotifications", "Notificações informativas", "Resumos e avisos que não são críticos. Os críticos continuam aparecendo."),
    ("verificacoes", true, "Virus and threat protection", "SummaryNotificationDisabled", "Resultados de verificação", "Atividade recente e resultados das verificações."),
    ("sem-acao", true, "Virus and threat protection", "NoActionNotificationDisabled", "Ameaças que não pedem ação", "Avisa quando algo foi encontrado e já resolvido sozinho."),
    ("bloqueados", true, "Virus and threat protection", "FilesBlockedNotificationDisabled", "Arquivos ou atividades bloqueados", "Avisa quando o Defender bloqueia algo."),
    ("conta", false, "Account protection", "DisableNotifications", "Proteção de conta", "Avisos sobre problemas de entrada na conta."),
    ("hello", false, "Account protection", "DisableWindowsHelloNotifications", "Windows Hello", "Problemas com o Windows Hello."),
    ("dinamico", false, "Account protection", "DisableDynamiclockNotifications", "Bloqueio dinâmico", "Problemas com o bloqueio dinâmico."),
];
pub const CHAVE_CENTRAL: &str = r"SOFTWARE\Microsoft\Windows Defender Security Center";

pub fn gravidade(n: i64) -> (&'static str, &'static str) {
    match n {
        1 => ("Baixa", ""),
        2 => ("Média", "warn"),
        4 => ("Alta", "err"),
        5 => ("Grave", "err"),
        _ => ("Desconhecida", "warn"),
    }
}

pub fn categoria(n: i64) -> &'static str {
    match n {
        1 => "Adware",
        2 => "Spyware",
        3 => "Ladrão de senhas",
        4 => "Baixador de trojan",
        5 => "Worm",
        6 => "Backdoor",
        8 => "Trojan",
        9 => "Enviador de e-mail",
        12 => "Discador",
        19 => "Programa de brincadeira",
        21 => "Pacote com outros programas",
        27 => "Programa potencialmente indesejado",
        30 => "Exploração",
        34 => "Ferramenta",
        36 => "Trojan que nega serviço",
        37 => "Instalador de trojan",
        38 => "Trojan que grava teclas",
        39 => "Trojan",
        42 => "Vírus",
        46 => "Comportamento suspeito",
        50 => "Ransomware",
        _ => "Outra",
    }
}

/// Estado de uma detecção (ThreatStatusID): texto e tom.
pub fn estado_ameaca(n: i64) -> (&'static str, &'static str) {
    match n {
        1 => ("Ativa", "err"),
        2 => ("Limpa", "ok"),
        3 => ("Em quarentena", "ok"),
        4 => ("Removida", "ok"),
        5 => ("Permitida", "warn"),
        6 => ("Bloqueada", "ok"),
        102 => ("Quarentena falhou", "err"),
        103 => ("Remoção falhou", "err"),
        104 => ("Permissão falhou", "err"),
        105 => ("Abandonada", "warn"),
        107 => ("Bloqueio falhou", "err"),
        _ => ("Desconhecido", "warn"),
    }
}

/// Os recursos do Defender vêm como `file:_C:\x`, `containerfile:_C:\x.zip`: devolve só arquivos.
pub fn arquivo_do_recurso(r: &str) -> Option<&str> {
    let (tipo, resto) = r.split_once(":_")?;
    let c = resto.split("->").next()?;
    let b = c.as_bytes();
    (matches!(tipo, "file" | "containerfile") && b.len() > 3 && b[0].is_ascii_alphabetic() && &b[1..3] == b":\\").then_some(c)
}

/// Data do WMI (`20251222105030.123000-180`) → ("22/12/2025 10:50", época).
pub fn data_wmi(t: &str) -> Option<(String, i64)> {
    use chrono::{Local, NaiveDateTime, TimeZone, Utc};
    let base = NaiveDateTime::parse_from_str(t.get(..14)?, "%Y%m%d%H%M%S").ok()?;
    if t.starts_with("1601") {
        return None;
    }
    let min: i64 = t.get(21..)?.parse().ok()?;
    let utc = Utc.from_utc_datetime(&(base - chrono::Duration::minutes(min)));
    let l = utc.with_timezone(&Local);
    Some((l.format("%d/%m/%Y %H:%M").to_string(), l.timestamp()))
}

/// `productState` da Central de Segurança → (0 desligado, 1 ligado, 2 adiado, 3 vencido; atualizado?).
pub fn estado_provedor(s: u32) -> (i64, bool) {
    (((s >> 12) & 0xF) as i64, (s >> 4) & 0xF == 0)
}

pub fn tamanho(b: u64) -> String {
    let gb = b as f64 / 1073741824.0;
    if gb >= 1024.0 { format!("{:.1} TB", gb / 1024.0) } else { format!("{gb:.1} GB") }.replace('.', ",")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recursos() {
        assert_eq!(arquivo_do_recurso(r"file:_C:\a b\x.exe"), Some(r"C:\a b\x.exe"));
        assert_eq!(arquivo_do_recurso(r"file:_C:\a.zip->dentro.exe"), Some(r"C:\a.zip"));
        assert_eq!(arquivo_do_recurso("regkey:_HKLM\\x"), None);
        assert_eq!(arquivo_do_recurso("file:_-All"), None);
    }

    #[test]
    fn datas() {
        let (_, e) = data_wmi("20251222105030.123000-180").unwrap();
        assert_eq!(e, 1766411430); // 13:50:30 UTC
        assert!(data_wmi("16010101000000.000000+000").is_none());
        assert!(data_wmi("").is_none());
    }

    #[test]
    fn leitura_sem_admin_nao_apaga() {
        let mut a = Lido::Valor(3);
        a.trocar(Lido::SemAdmin);
        assert_eq!(a, Lido::Valor(3));
        a.trocar(Lido::Valor(4));
        assert_eq!(a, Lido::Valor(4));
        assert_eq!(estado_provedor(397568), (1, true));
        assert_eq!(estado_provedor(393472), (0, true));
        assert_eq!(tamanho(1649267441664), "1,5 TB");
    }
}
