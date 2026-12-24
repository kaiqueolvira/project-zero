//! Módulos: o programa e as DLLs em arquivo. Busca, ligação, avisos e retirada.
//! Requisitos em `specs/N02/SPEC.md`.

use crate::caminhos::{chave, completar, ler_nome, localizar_completo, Alvo, Local, SISTEMA};
use crate::desenrolar::Funcao;
use crate::imagem::{Imagem, Papel};
use crate::objetos::ler_nome_curto;
use crate::recursos::Bytes;
use crate::*;
use basculante_formatos::pe::{Destino, Importacao, Simbolo};
use basculante_plataforma::arquivos::{ler_tudo, Caminho, Tipo};
use basculante_plataforma::{id_da_thread, Memoria};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// Por que um programa ou DLL não pôde ser carregado.
#[derive(Debug, Clone)]
pub struct Erro {
    /// Número que `GetLastError` devolve.
    pub codigo: u32,
    /// Código de saída do programa que não pôde começar.
    pub saida: u32,
    pub texto: String,
    /// Falta algo que nós ainda não fizemos.
    pub nosso: bool,
}

/// Defeito no arquivo.
impl From<String> for Erro {
    fn from(texto: String) -> Self {
        Self::formato(texto)
    }
}

impl From<&str> for Erro {
    fn from(texto: &str) -> Self {
        Self::formato(texto)
    }
}

impl Erro {
    pub fn formato(texto: impl Into<String>) -> Self {
        Self::novo(ERRO_NAO_E_PROGRAMA, 0xc000_007b, texto)
    }
    fn novo(codigo: u32, saida: u32, texto: impl Into<String>) -> Self {
        let texto = texto.into();
        Self {
            codigo,
            saida,
            texto,
            nosso: false,
        }
    }
    pub fn memoria() -> Self {
        Self::novo(ERRO_SEM_MEMORIA, 0xc000_0017, "sem memória para a imagem")
    }
    fn dll_ausente(nome: &str) -> Self {
        let texto = format!("DLL não achada: {nome}");
        Self::novo(ERRO_MODULO_NAO_ACHADO, 0xc000_0135, texto)
    }
}

/// Programa ou DLL na memória.
pub struct Modulo {
    imagem: Imagem,
    /// No formato do Windows, com a caixa em que foi pedido.
    caminho: String,
    nomes: HashMap<Vec<u8>, usize>,
    ordinais: HashMap<u32, usize>,
    papel: Papel,
    /// Quantas vezes o programa pediu este módulo e ainda não soltou.
    contagem: AtomicU32,
    /// Fica até o fim do processo.
    fixo: AtomicBool,
    /// A função de entrada já foi avisada da chegada e ainda não da saída.
    iniciado: AtomicBool,
    saindo: AtomicBool,
    /// Pediu para não receber avisos de threads.
    calado: AtomicBool,
    ordem: AtomicU32,
    /// Bases dos módulos que este usa.
    usa: Mutex<Vec<usize>>,
}

impl Modulo {
    fn novo(imagem: Imagem, caminho: String, papel: Papel) -> Arc<Self> {
        let mut nomes = HashMap::new();
        let mut ordinais = HashMap::new();
        for (i, e) in imagem.exportacoes.iter().enumerate() {
            if let Some(n) = &e.nome {
                nomes.entry(n.clone()).or_insert(i);
            }
            ordinais.entry(e.ordinal).or_insert(i);
        }
        Arc::new(Self {
            imagem,
            caminho,
            nomes,
            ordinais,
            papel,
            contagem: AtomicU32::new(0),
            fixo: AtomicBool::new(false),
            iniciado: AtomicBool::new(false),
            saindo: AtomicBool::new(false),
            calado: AtomicBool::new(false),
            ordem: AtomicU32::new(0),
            usa: Mutex::new(Vec::new()),
        })
    }

    pub fn base(&self) -> usize {
        self.imagem.base()
    }

    pub fn tls(&self) -> Option<&(u32, Tls)> {
        self.imagem.tls.as_ref()
    }

    fn arquivo(&self) -> &str {
        self.caminho.rsplit('\\').next().unwrap_or("")
    }

    fn usar(&self, outro: &Modulo) {
        let mut usa = travar(&self.usa);
        if !usa.contains(&outro.base()) {
            usa.push(outro.base());
        }
    }

    /// Avisa as funções do diretório TLS e depois a de entrada: 1 chegada, 0 saída, 2 e 3 threads.
    fn avisar(&self, motivo: u32, fixo: bool) -> bool {
        for aviso in self.tls().iter().flat_map(|(_, t)| &t.avisos) {
            // SAFETY: endereço de código do módulo, lido do diretório TLS e conferido.
            unsafe { excecoes::chamar(*aviso, [self.base(), motivo as usize, 0]) };
        }
        if self.papel != Papel::Dll || self.imagem.entrada == 0 {
            return true;
        }
        let args = [self.base(), motivo as usize, fixo.into()];
        // SAFETY: a entrada foi conferida, e a imagem está ligada e protegida.
        unsafe { excecoes::chamar(self.imagem.entrada, args) as u32 != 0 }
    }
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Só uma thread por vez carrega, solta ou avisa. A mesma thread pode entrar de novo.
struct Tranca {
    /// Thread dona e quantas vezes ela entrou.
    dono: Mutex<(u32, u32)>,
    livre: Condvar,
}
static TRANCA: Tranca = Tranca {
    dono: Mutex::new((0, 0)),
    livre: Condvar::new(),
};
struct Guarda;

fn trancar() -> Guarda {
    let eu = id_da_thread();
    let mut dono = travar(&TRANCA.dono);
    while dono.1 > 0 && dono.0 != eu {
        dono = TRANCA.livre.wait(dono).unwrap_or_else(|e| e.into_inner());
    }
    *dono = (eu, dono.1 + 1);
    Guarda
}

impl Drop for Guarda {
    fn drop(&mut self) {
        let mut dono = travar(&TRANCA.dono);
        dono.1 = dono.1.saturating_sub(1);
        if dono.1 == 0 {
            TRANCA.livre.notify_one();
        }
    }
}

/// Uma thread que saiu no meio de um aviso não pode deixar a tranca fechada.
pub fn soltar_tranca() {
    let mut dono = travar(&TRANCA.dono);
    if dono.0 == id_da_thread() && dono.1 > 0 {
        dono.1 = 0;
        TRANCA.livre.notify_one();
    }
}

/// Em ordem de carga; o programa é o primeiro.
static MODULOS: Mutex<Vec<Arc<Modulo>>> = Mutex::new(Vec::new());
static ORDEM: AtomicU32 = AtomicU32::new(1);

/// Biblioteca que vem dentro do carregador. O endereço desta estrutura a representa como módulo.
#[repr(align(8))]
struct Nativa {
    nome: &'static str,
    caminho: &'static str,
    funcao: fn(&[u8]) -> Option<usize>,
    pendente: fn(&[u8]) -> Option<usize>,
    /// Alguém já a pediu.
    em_uso: AtomicBool,
}

static KERNEL32: Nativa = Nativa {
    nome: "kernel32.dll",
    caminho: "C:\\Windows\\System32\\KERNEL32.DLL",
    funcao: procurar,
    pendente: procurar_pendente,
    em_uso: AtomicBool::new(true),
};
static ADVAPI32: Nativa = Nativa {
    nome: "advapi32.dll",
    caminho: "C:\\Windows\\System32\\advapi32.dll",
    funcao: advapi32::procurar,
    pendente: advapi32::procurar_pendente,
    em_uso: AtomicBool::new(false),
};
static NATIVAS: [&Nativa; 2] = [&KERNEL32, &ADVAPI32];

impl Nativa {
    fn base(&self) -> usize {
        std::ptr::from_ref(self) as usize
    }

    fn usar(&self) -> usize {
        self.em_uso.store(true, SeqCst);
        self.base()
    }
}

fn nativa_em(base: usize) -> Option<&'static Nativa> {
    NATIVAS.into_iter().find(|n| n.base() == base)
}

pub fn lista() -> Vec<Arc<Modulo>> {
    travar(&MODULOS).clone()
}

fn achar(f: impl Fn(&Modulo) -> bool) -> Option<Arc<Modulo>> {
    let l = travar(&MODULOS);
    l.iter().find(|m| !m.saindo.load(SeqCst) && f(m)).cloned()
}

fn por_base(base: usize) -> Option<Arc<Modulo>> {
    travar(&MODULOS).iter().find(|m| m.base() == base).cloned()
}

fn por_endereco(endereco: usize) -> Option<Arc<Modulo>> {
    let l = travar(&MODULOS);
    l.iter()
        .find(|m| (m.base()..m.base() + m.imagem.tamanho()).contains(&endereco))
        .cloned()
}

fn por_caminho(caminho: &str) -> Option<Arc<Modulo>> {
    let procurado = chave(caminho);
    achar(|m| chave(&m.caminho) == procurado)
}

fn por_arquivo(nome: &str) -> Option<Arc<Modulo>> {
    let procurado = chave(nome);
    achar(|m| chave(m.arquivo()) == procurado)
}

/// Base da imagem que contém o endereço.
pub fn imagem_em(endereco: usize) -> Option<usize> {
    por_endereco(endereco).map(|m| m.base())
}

/// Base da imagem e função que contém o endereço.
pub fn funcao_em(rip: u64) -> Option<(u64, *const Funcao)> {
    let m = por_endereco(rip as usize)?;
    let (inicio, quantos) = m.imagem.funcoes;
    if quantos == 0 {
        return None;
    }
    // SAFETY: a carga conferiu que a tabela cabe na imagem, que `m` mantém viva.
    let tabela = unsafe { std::slice::from_raw_parts(inicio as *const Funcao, quantos) };
    let base = m.base() as u64;
    let f = excecoes::na_tabela(tabela, base, (rip - base) as u32)?;
    Some((base, f))
}

// Busca

struct Pastas {
    /// Definida por `SetDllDirectory`; vazia só tira a pasta atual da busca.
    extra: Option<String>,
    /// De `AddDllDirectory`, com o identificador.
    somadas: Vec<(usize, String)>,
    /// De `SetDefaultDllDirectories`.
    padrao: u32,
}
static PASTAS: Mutex<Pastas> = Mutex::new(Pastas {
    extra: None,
    somadas: Vec::new(),
    padrao: 0,
});

const SEM_LIGAR: u32 = 1;
const COMO_DADOS: u32 = 2;
const PASTA_DA_DLL: u32 = 8;
const COMO_IMAGEM: u32 = 0x20;
const COMO_DADOS_SO_NOSSOS: u32 = 0x40;
const BUSCA_NA_DLL: u32 = 0x100;
const BUSCA_NO_PROGRAMA: u32 = 0x200;
const BUSCA_NAS_SOMADAS: u32 = 0x400;
const BUSCA_NO_SISTEMA: u32 = 0x800;
const BUSCA_PADRAO: u32 = 0x1000;
const BUSCAS: u32 = 0x1f00;
const SEM_PASTA_ATUAL: u32 = 0x2000;

fn pasta_de(caminho: &str) -> String {
    caminho.rsplit_once('\\').map_or("", |(p, _)| p).into()
}

/// Pastas a percorrer, em ordem. `da_dll` é a pasta da DLL pedida, se a opção a usa.
fn pastas(opcoes: u32, da_dll: Option<String>) -> Vec<String> {
    let p = travar(&PASTAS);
    let do_programa = pasta_de(&processo::dados().caminho);
    let extra = p.extra.clone().filter(|e| !e.is_empty());
    let busca = match opcoes & BUSCAS {
        0 if opcoes & PASTA_DA_DLL == 0 => p.padrao,
        b => b,
    };
    let mut v = Vec::new();
    if busca != 0 {
        v.extend(da_dll.filter(|_| busca & BUSCA_NA_DLL != 0));
        if busca & (BUSCA_NO_PROGRAMA | BUSCA_PADRAO) != 0 {
            v.push(do_programa);
        }
        if busca & (BUSCA_NAS_SOMADAS | BUSCA_PADRAO) != 0 {
            v.extend(p.somadas.iter().map(|(_, s)| s.clone()));
            v.extend(extra);
        }
        if busca & (BUSCA_NO_SISTEMA | BUSCA_PADRAO) != 0 {
            v.push(SISTEMA.into());
        }
        return v;
    }
    v.push(da_dll.unwrap_or(do_programa));
    v.extend(extra);
    v.push(SISTEMA.into());
    if p.extra.is_none() && opcoes & SEM_PASTA_ATUAL == 0 {
        v.push(caminhos::atual());
    }
    let caminho = ambiente::valor("PATH").unwrap_or_default();
    let limpas = caminho.split(';').map(|p| p.trim_matches('"'));
    v.extend(limpas.filter(|p| !p.is_empty()).map(String::from));
    v
}

/// Sem extensão, vale `.DLL`; ponto no fim quer dizer que não há extensão.
fn normalizar(nome: &str) -> String {
    let nome = nome.trim_end_matches(' ').replace('/', "\\");
    if let Some(n) = nome.strip_suffix('.') {
        return n.into();
    }
    let ultimo = nome.rsplit('\\').next().unwrap_or("");
    if ultimo.contains('.') {
        nome
    } else {
        nome + ".DLL"
    }
}

/// `api-ms-win-core-*` são apelidos documentados de partes da mesma biblioteca.
fn nossa(nome: &str) -> Option<&'static Nativa> {
    if nome.to_ascii_lowercase().starts_with("api-ms-win-core-") {
        return Some(&KERNEL32);
    }
    let e_ela =
        |n: &&Nativa| nome.eq_ignore_ascii_case(n.nome) || nome.eq_ignore_ascii_case(n.caminho);
    NATIVAS.into_iter().find(e_ela)
}

/// Os apelidos `api-ms-win-crt-*` são partes documentadas da biblioteca C.
fn sem_apelido(nome: &str) -> String {
    let da_biblioteca_c = nome
        .get(..15)
        .is_some_and(|n| n.eq_ignore_ascii_case("api-ms-win-crt-"));
    if da_biblioteca_c {
        format!("{SISTEMA}\\ucrtbase.dll")
    } else {
        nome.into()
    }
}

/// Módulo que é parte do nosso sistema.
fn do_sistema(m: &Modulo) -> bool {
    chave(&pasta_de(&m.caminho)) == chave(SISTEMA)
}

fn inteiro(nome: &str) -> bool {
    nome.starts_with('\\') || nome.as_bytes().get(1) == Some(&b':')
}

enum Lugar {
    Nosso(&'static Nativa),
    Carregado(Arc<Modulo>),
    Arquivo(String, Local),
}

/// Módulo já carregado com o nome, que já passou por `normalizar`.
fn carregado(nome: &str, pastas: &[String]) -> Option<Lugar> {
    if let Some(n) = nossa(nome) {
        return n.em_uso.load(SeqCst).then_some(Lugar::Nosso(n));
    }
    let nome = &sem_apelido(nome);
    if !nome.contains(['\\', ':']) {
        return por_arquivo(nome).map(Lugar::Carregado);
    }
    let ja = |n: &str| por_caminho(&completar(n)?);
    let m = if inteiro(nome) {
        ja(nome)
    } else {
        pastas.iter().find_map(|p| ja(&format!("{p}\\{nome}")))
    };
    m.map(Lugar::Carregado)
}

fn procurar_lugar(nome: &str, pastas: &[String]) -> Option<Lugar> {
    if let Some(l) = carregado(nome, pastas) {
        return Some(l);
    }
    if let Some(n) = nossa(nome) {
        return Some(Lugar::Nosso(n));
    }
    let nome = &sem_apelido(nome);
    let tentar = |n: &str| {
        let completo = completar(n)?;
        if let Some(m) = por_caminho(&completo) {
            return Some(Lugar::Carregado(m));
        }
        match localizar_completo(&completo) {
            Ok(Alvo::Local(l)) if l.dados.is_some() => Some(Lugar::Arquivo(completo, l)),
            _ => None,
        }
    };
    if inteiro(nome) {
        tentar(nome)
    } else {
        pastas.iter().find_map(|p| tentar(&format!("{p}\\{nome}")))
    }
}

// Carga

/// Uma carga em andamento: tudo que ela trouxe sai junto se algo falhar.
struct Carga {
    pastas: Vec<String>,
    novos: Vec<Arc<Modulo>>,
    faltam: Vec<String>,
    erro: Option<Erro>,
}

enum Fonte {
    Nossa(&'static Nativa),
    Modulo(Arc<Modulo>),
}

fn ler(local: &Local) -> Result<Vec<u8>, Erro> {
    if local.dados.is_some_and(|d| d.tipo == Tipo::Pasta) {
        return Err(Erro::novo(ERRO_NEGADO, 0xc000_0022, "é uma pasta"));
    }
    ler_arquivo(&local.caminho)
}

fn ler_arquivo(caminho: &Caminho) -> Result<Vec<u8>, Erro> {
    ler_tudo(caminho).map_err(|f| {
        let texto = format!("não consegui ler o arquivo: {f:?}");
        Erro::novo(canais::traduzir(f), 0xc000_0022, texto)
    })
}

/// Menor índice de TLS sem uso.
fn indice_livre() -> Option<u32> {
    let l = travar(&MODULOS);
    let usados: Vec<u32> = l.iter().filter_map(|m| Some(m.tls()?.0)).collect();
    (0..thread::TLS_DE_MODULOS as u32).find(|i| !usados.contains(i))
}

impl Carga {
    fn nova(pastas: Vec<String>) -> Self {
        Self {
            pastas,
            novos: Vec::new(),
            faltam: Vec::new(),
            erro: None,
        }
    }

    fn mapear(
        &mut self,
        dados: &[u8],
        base: Option<usize>,
        caminho: String,
        papel: Papel,
    ) -> Result<(Arc<Modulo>, Vec<Importacao>), Erro> {
        let indice = indice_livre().ok_or_else(Erro::memoria)?;
        let mut imagem = Imagem::carregar(dados, base, papel, indice)?;
        let importacoes = std::mem::take(&mut imagem.importacoes);
        let papel = imagem.papel;
        let m = Modulo::novo(imagem, caminho, papel);
        travar(&MODULOS).push(m.clone());
        self.novos.push(m.clone());
        Ok((m, importacoes))
    }

    fn trazer(&mut self, nome: &str, papel: Papel) -> Result<Fonte, Erro> {
        match procurar_lugar(nome, &self.pastas) {
            None => Err(Erro::dll_ausente(nome)),
            Some(Lugar::Nosso(n)) => {
                n.usar();
                Ok(Fonte::Nossa(n))
            }
            Some(Lugar::Carregado(m)) => Ok(Fonte::Modulo(m)),
            Some(Lugar::Arquivo(caminho, local)) => self.abrir(caminho, &local, papel),
        }
    }

    fn abrir(&mut self, caminho: String, local: &Local, papel: Papel) -> Result<Fonte, Erro> {
        let com_nome = |mut e: Erro| {
            e.texto = format!("{caminho}: {}", e.texto);
            e
        };
        let dados = ler(local).map_err(com_nome)?;
        let (m, importacoes) = self
            .mapear(&dados, None, caminho.clone(), papel)
            .map_err(com_nome)?;
        self.ligar(&m, importacoes)?;
        Ok(Fonte::Modulo(m))
    }

    /// Traz as DLLs que `m` usa e escreve os endereços. O que faltar fica anotado.
    fn ligar(&mut self, m: &Arc<Modulo>, importacoes: Vec<Importacao>) -> Result<(), Erro> {
        let mut fontes = Vec::new();
        for i in importacoes {
            let nome = String::from_utf8_lossy(&i.dll).into_owned();
            let fonte = self.trazer(&normalizar(&nome), Papel::Dll)?;
            if let Fonte::Modulo(outro) = &fonte {
                m.usar(outro);
            }
            fontes.push((nome, fonte, i));
        }
        for (dll, fonte, i) in fontes {
            for (n, simbolo) in i.simbolos.iter().enumerate() {
                let Some(endereco) = self.resolver(&fonte, simbolo, true, 0) else {
                    let (nome, codigo, saida) = match simbolo {
                        Simbolo::Nome(n) => (
                            n.escape_ascii().to_string(),
                            ERRO_FUNCAO_NAO_ACHADA,
                            0xc000_0139,
                        ),
                        Simbolo::Ordinal(n) => {
                            (format!("#{n}"), ERRO_ORDINAL_INVALIDO, 0xc000_0138)
                        }
                    };
                    self.faltam.push(format!("{dll}!{nome}"));
                    let e = self
                        .erro
                        .get_or_insert_with(|| Erro::novo(codigo, saida, ""));
                    e.nosso |= match &fonte {
                        Fonte::Nossa(_) => true,
                        Fonte::Modulo(m) => do_sistema(m),
                    };
                    continue;
                };
                if !m.imagem.escrever(i.enderecos as usize + n * 8, endereco) {
                    return Err(Erro::formato("importações fora da imagem"));
                }
            }
        }
        Ok(())
    }

    /// Endereço de um símbolo, seguindo encaminhamentos para outras DLLs.
    fn resolver(
        &mut self,
        fonte: &Fonte,
        simbolo: &Simbolo,
        pendentes: bool,
        nivel: u32,
    ) -> Option<usize> {
        const MAXIMO: u32 = 32;
        let m = match (fonte, simbolo) {
            (Fonte::Modulo(m), _) => m,
            (Fonte::Nossa(d), Simbolo::Nome(n)) => {
                return (d.funcao)(n).or_else(|| (d.pendente)(n).filter(|_| pendentes))
            }
            (Fonte::Nossa(_), Simbolo::Ordinal(_)) => return None,
        };
        let i = match simbolo {
            Simbolo::Nome(n) => m.nomes.get(n),
            Simbolo::Ordinal(n) => m.ordinais.get(&u32::from(*n)),
        }?;
        let texto = match &m.imagem.exportacoes[*i].destino {
            Destino::Endereco(e) => return Some(m.base() + *e as usize),
            Destino::Encaminhada(t) if nivel < MAXIMO => t,
            Destino::Encaminhada(_) => return None,
        };
        let ponto = texto.iter().rposition(|b| *b == b'.')?;
        let (dll, nome) = (&texto[..ponto], &texto[ponto + 1..]);
        let simbolo = match nome.strip_prefix(b"#") {
            Some(n) => Simbolo::Ordinal(std::str::from_utf8(n).ok()?.parse().ok()?),
            None => Simbolo::Nome(nome.to_vec()),
        };
        let dll = format!("{}.dll", String::from_utf8_lossy(dll));
        let outra = self.trazer(&dll, Papel::Dll).ok()?;
        if let Fonte::Modulo(o) = &outra {
            m.usar(o);
        }
        self.resolver(&outra, &simbolo, pendentes, nivel + 1)
    }

    fn desfazer(&mut self) {
        for m in self.novos.drain(..) {
            retirar(&m);
        }
    }

    /// Protege, dá as variáveis por thread e avisa os módulos novos. Em caso de erro, desfaz tudo.
    fn concluir(&mut self, r: Result<(), Erro>) -> Result<(), Erro> {
        let r = r.and_then(|()| match self.erro.take() {
            None => Ok(()),
            Some(mut e) => {
                let motivo = if e.nosso {
                    "funções ainda não implementadas"
                } else {
                    "funções não achadas"
                };
                e.texto = format!("{motivo}: {}", self.faltam.join(", "));
                Err(e)
            }
        });
        let r = r.and_then(|()| {
            for m in &self.novos {
                let (protecoes, conta) = m.imagem.proteger()?;
                memoria::incluir(m.base(), &protecoes, conta);
                if m.tls().is_some_and(|(i, t)| !thread::dar_tls(*i, t)) {
                    return Err(Erro::memoria());
                }
            }
            Ok(())
        });
        match r {
            Ok(()) => self.novos.clear(),
            Err(_) => self.desfazer(),
        }
        r
    }
}

fn retirar(m: &Arc<Modulo>) {
    travar(&MODULOS).retain(|x| !Arc::ptr_eq(x, m));
    memoria::retirar(m.base());
    if let Some((i, _)) = m.tls() {
        thread::tirar_tls(*i);
    }
}

/// Avisa a chegada de `raiz` e de tudo que ela usa, primeiro os usados.
fn iniciar(raiz: &Arc<Modulo>, fixo: bool) -> Result<(), Erro> {
    fn visitar(m: Arc<Modulo>, vistos: &mut Vec<usize>, ordem: &mut Vec<Arc<Modulo>>) {
        if vistos.contains(&m.base()) {
            return;
        }
        vistos.push(m.base());
        let usa = travar(&m.usa).clone();
        for u in usa.into_iter().filter_map(por_base) {
            visitar(u, vistos, ordem);
        }
        ordem.push(m);
    }
    let mut ordem = Vec::new();
    visitar(raiz.clone(), &mut Vec::new(), &mut ordem);
    for m in ordem {
        if m.papel != Papel::Dll || m.iniciado.swap(true, SeqCst) {
            continue;
        }
        m.ordem.store(ORDEM.fetch_add(1, SeqCst), SeqCst);
        if !m.avisar(1, fixo) {
            let texto = format!("{} se recusou a começar", m.caminho);
            return Err(Erro::novo(ERRO_ENTRADA_FALHOU, 0xc000_0142, texto));
        }
    }
    Ok(())
}

/// Tira os módulos que ninguém mais usa: avisa todos, do último a chegar ao primeiro, e só depois
/// devolve a memória, porque um pode chamar o outro.
fn recolher() {
    static NIVEL: AtomicU32 = AtomicU32::new(0);
    NIVEL.fetch_add(1, SeqCst);
    loop {
        let l = lista();
        let mut usados: Vec<usize> = Vec::new();
        let mut pilha: Vec<Arc<Modulo>> = l
            .iter()
            .filter(|m| m.fixo.load(SeqCst) || m.contagem.load(SeqCst) > 0)
            .cloned()
            .collect();
        while let Some(m) = pilha.pop() {
            if !usados.contains(&m.base()) {
                usados.push(m.base());
                pilha.extend(travar(&m.usa).iter().filter_map(|b| por_base(*b)));
            }
        }
        let sobra = l
            .iter()
            .filter(|m| !usados.contains(&m.base()) && !m.saindo.load(SeqCst));
        let Some(m) = sobra.max_by_key(|m| m.ordem.load(SeqCst)) else {
            break;
        };
        m.saindo.store(true, SeqCst);
        if m.iniciado.swap(false, SeqCst) {
            m.avisar(0, false);
        }
    }
    if NIVEL.fetch_sub(1, SeqCst) == 1 {
        for m in lista().iter().filter(|m| m.saindo.load(SeqCst)) {
            retirar(m);
        }
    }
}

/// Carrega o programa e as DLLs de que ele precisa. Ainda não executa nada.
pub fn preparar(
    arquivo: &Caminho,
    base: Option<usize>,
    caminho: &str,
    com_a_base: impl FnOnce(&Imagem),
) -> Result<(), Erro> {
    let _g = trancar();
    let dados = ler_arquivo(arquivo)?;
    let mut carga = Carga::nova(Vec::new());
    let (m, importacoes) = carga.mapear(&dados, base, caminho.into(), Papel::Programa)?;
    com_a_base(&m.imagem);
    m.fixo.store(true, SeqCst);
    carga.pastas = pastas(0, None);
    let r = carga.ligar(&m, importacoes);
    carga.concluir(r)?;
    for m in lista() {
        m.fixo.store(true, SeqCst);
    }
    Ok(())
}

fn programa() -> Option<Arc<Modulo>> {
    travar(&MODULOS).first().cloned()
}

/// Na thread principal, antes da entrada do programa.
pub fn comecar() {
    let _g = trancar();
    let Some(p) = programa() else { return };
    if let Err(e) = iniciar(&p, true) {
        basculante_plataforma::encerrar(e.saida);
    }
    p.avisar(1, true);
}

/// Começo (2) ou fim (3) de uma thread. Na saída, a ordem é a inversa da iniciação.
pub fn avisar_thread(motivo: u32) {
    let _g = trancar();
    let mut l = lista();
    if motivo == 3 {
        l.sort_by_key(|m| std::cmp::Reverse(m.ordem.load(SeqCst)));
    }
    let serve = |m: &&Arc<Modulo>| m.iniciado.load(SeqCst) && !m.calado.load(SeqCst);
    for m in l.iter().filter(serve) {
        m.avisar(motivo, false);
    }
    if let Some(p) = programa() {
        p.avisar(motivo, false);
    }
}

/// Fim do processo.
pub fn encerrar() {
    // No Windows as outras threads já morreram; uma delas presa num aviso não segura o fim.
    let eu = id_da_thread();
    let dono = travar(&TRANCA.dono);
    let presa = |d: &mut (u32, u32)| d.1 > 0 && d.0 != eu;
    let espera = TRANCA
        .livre
        .wait_timeout_while(dono, Duration::from_millis(200), presa);
    let (mut dono, _) = espera.unwrap_or_else(|e| e.into_inner());
    *dono = (eu, dono.1 + 1);
    drop(dono);
    let mut l = lista();
    l.sort_by_key(|m| std::cmp::Reverse(m.ordem.load(SeqCst)));
    for m in l {
        if m.iniciado.swap(false, SeqCst) {
            m.avisar(0, true);
        }
    }
    if let Some(p) = programa() {
        p.avisar(0, true);
    }
}

// Funções do programa

/// Arquivos abertos só para consulta. O handle tem um dos dois bits baixos ligado.
static SO_DADOS: Mutex<Vec<(usize, Memoria)>> = Mutex::new(Vec::new());

/// Memória de um módulo ou de um arquivo aberto só para consulta. Zero é o programa.
pub fn bytes(modulo: usize) -> Option<Bytes> {
    if modulo & 3 != 0 {
        let l = travar(&SO_DADOS);
        let (_, m) = l.iter().find(|(h, _)| *h == modulo)?;
        return Some(Bytes {
            base: m.endereco(),
            tamanho: m.tamanho(),
            plano: modulo & 3 == 1,
        });
    }
    let base = match modulo {
        0 => processo::dados().base,
        m => m,
    };
    let m = por_base(base)?;
    Some(Bytes {
        base,
        tamanho: m.imagem.tamanho(),
        plano: false,
    })
}

fn abrir_dados(nome: &str, opcoes: u32) -> Result<usize, u32> {
    let pastas = pastas(opcoes, None);
    // Medido: o que já está carregado vale mais que o arquivo, e conta mais um uso.
    match procurar_lugar(&normalizar(nome), &pastas) {
        Some(Lugar::Nosso(n)) => return Ok(n.usar()),
        Some(Lugar::Carregado(m)) => {
            m.contagem.fetch_add(1, SeqCst);
            return Ok(m.base());
        }
        _ => {}
    }
    let tentar = |n: String| match localizar_completo(&completar(&n)?) {
        Ok(Alvo::Local(l)) if l.dados.is_some() => Some(l),
        _ => None,
    };
    let nome = normalizar(nome);
    let local = if inteiro(&nome) {
        tentar(nome)
    } else {
        pastas.iter().find_map(|p| tentar(format!("{p}\\{nome}")))
    };
    let dados = ler(&local.ok_or(ERRO_ARQUIVO_NAO_ACHADO)?).map_err(|e| e.codigo)?;
    let (memoria, marca) = if opcoes & COMO_IMAGEM != 0 {
        let i = Imagem::carregar(&dados, None, Papel::SoMapear, 0).map_err(|e| e.codigo)?;
        (i.so_leitura().map_err(|e| e.codigo)?, 2)
    } else {
        Imagem::conferir(&dados).map_err(|e| e.codigo)?;
        let mut m = Memoria::reservar(None, dados.len()).ok_or(ERRO_SEM_MEMORIA)?;
        m.bytes()[..dados.len()].copy_from_slice(&dados);
        (m, 1)
    };
    let handle = memoria.endereco() | marca;
    travar(&SO_DADOS).push((handle, memoria));
    Ok(handle)
}

fn abrir(nome: Option<String>, arquivo: usize, opcoes: u32) -> Result<usize, u32> {
    const RESERVADA: u32 = 4;
    let nome = nome
        .filter(|n| !n.is_empty() && arquivo == 0)
        .ok_or(ERRO_PARAMETRO_INVALIDO)?;
    let mistura = opcoes & PASTA_DA_DLL != 0 && opcoes & BUSCAS != 0;
    if opcoes > 0xffff || mistura {
        return Err(ERRO_PARAMETRO_INVALIDO);
    }
    if opcoes & RESERVADA != 0 {
        return Err(ERRO_PEDIDO_INVALIDO);
    }
    if opcoes & (COMO_DADOS | COMO_IMAGEM | COMO_DADOS_SO_NOSSOS) != 0 {
        return abrir_dados(&nome, opcoes);
    }
    let _g = trancar();
    let nome = normalizar(&nome);
    let mut carga = Carga::nova(pastas(opcoes, None));
    let lugar = procurar_lugar(&nome, &carga.pastas);
    let (caminho, local) = match lugar {
        Some(Lugar::Nosso(n)) => return Ok(n.usar()),
        Some(Lugar::Carregado(m)) => {
            m.contagem.fetch_add(1, SeqCst);
            return Ok(m.base());
        }
        _ if opcoes & BUSCA_NA_DLL != 0 && !inteiro(&nome) => return Err(ERRO_PARAMETRO_INVALIDO),
        None => return Err(ERRO_MODULO_NAO_ACHADO),
        Some(Lugar::Arquivo(c, l)) => (c, l),
    };
    if opcoes & BUSCA_NA_DLL != 0 || opcoes & PASTA_DA_DLL != 0 && nome.contains('\\') {
        carga.pastas = pastas(opcoes, Some(pasta_de(&caminho)));
    }
    let papel = if opcoes & SEM_LIGAR != 0 {
        Papel::SoMapear
    } else {
        Papel::Dll
    };
    let r = carga.abrir(caminho.clone(), &local, papel);
    let r = carga.concluir(r.map(|_| ()));
    let r = r.and_then(|()| {
        let m = por_caminho(&caminho).ok_or_else(Erro::memoria)?;
        segurar_e_iniciar(&m).map(|()| m.base())
    });
    r.map_err(|e| {
        if e.nosso {
            eprintln!("basculante: {nome}: {}", e.texto);
        }
        e.codigo
    })
}

/// Conta mais um uso e avisa a chegada. Se alguém recusar, desconta e recolhe.
fn segurar_e_iniciar(m: &Arc<Modulo>) -> Result<(), Erro> {
    m.contagem.fetch_add(1, SeqCst);
    iniciar(m, false).inspect_err(|_| {
        m.contagem.fetch_sub(1, SeqCst);
        recolher();
    })
}

fn soltar(handle: usize) -> Result<(), u32> {
    if handle & 3 != 0 {
        let mut l = travar(&SO_DADOS);
        let i = l.iter().position(|(h, _)| *h == handle);
        l.swap_remove(i.ok_or(ERRO_MODULO_NAO_ACHADO)?);
        return Ok(());
    }
    if nativa_em(handle).is_some() {
        return Ok(());
    }
    let _g = trancar();
    let m = por_base(handle).ok_or(ERRO_MODULO_NAO_ACHADO)?;
    let menos = |n: u32| n.checked_sub(1);
    if !m.fixo.load(SeqCst) && m.contagem.try_update(SeqCst, SeqCst, menos).is_ok() {
        drop(m);
        recolher();
    }
    Ok(())
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn load_library_ex_w(nome: *const u16, h: usize, opcoes: u32) -> usize {
    // SAFETY: garantido por quem chama.
    abrir(unsafe { ler_nome(nome) }, h, opcoes).unwrap_or_else(|e| falhar(e, 0))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn load_library_ex_a(nome: *const u8, h: usize, opcoes: u32) -> usize {
    // SAFETY: garantido por quem chama.
    abrir(unsafe { ler_nome_curto(nome) }, h, opcoes).unwrap_or_else(|e| falhar(e, 0))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn load_library_w(nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { load_library_ex_w(nome, 0, 0) }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn load_library_a(nome: *const u8) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { load_library_ex_a(nome, 0, 0) }
}

pub extern "win64" fn free_library(m: usize) -> i32 {
    verdade(soltar(m))
}

pub extern "win64" fn free_library_and_exit_thread(m: usize, codigo: u32) -> ! {
    let _ = soltar(m);
    thread::exit_thread(codigo)
}

/// Módulo já carregado. Nome nulo é o programa.
fn achar_handle(nome: Option<String>) -> Result<usize, u32> {
    let Some(nome) = nome else {
        return Ok(processo::dados().base);
    };
    match carregado(&normalizar(&nome), &pastas(0, None)) {
        Some(Lugar::Nosso(n)) => Ok(n.base()),
        Some(Lugar::Carregado(m)) => Ok(m.base()),
        _ => Err(ERRO_MODULO_NAO_ACHADO),
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn get_module_handle_w(nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    achar_handle(unsafe { ler_nome(nome) }).unwrap_or_else(|e| falhar(e, 0))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn get_module_handle_a(nome: *const u8) -> usize {
    // SAFETY: garantido por quem chama.
    achar_handle(unsafe { ler_nome_curto(nome) }).unwrap_or_else(|e| falhar(e, 0))
}

const POR_ENDERECO: u32 = 4;

/// # Safety
/// `saida` precisa ser nulo ou gravável.
unsafe fn handle_ex(opcoes: u32, endereco: usize, nome: Option<String>, saida: *mut usize) -> i32 {
    const FIXAR: u32 = 1;
    const SEM_CONTAR: u32 = 2;
    let conflito = opcoes & (FIXAR | SEM_CONTAR) == FIXAR | SEM_CONTAR;
    if saida.is_null() || conflito || opcoes > 7 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let _g = trancar();
    let achado = if opcoes & POR_ENDERECO != 0 {
        imagem_em(endereco).ok_or(ERRO_MODULO_NAO_ACHADO)
    } else {
        achar_handle(nome)
    };
    if let Some(m) = achado.ok().and_then(por_base) {
        if opcoes & FIXAR != 0 {
            m.fixo.store(true, SeqCst);
        } else if opcoes & SEM_CONTAR == 0 {
            m.contagem.fetch_add(1, SeqCst);
        }
    }
    // SAFETY: não é nulo, e quem chama garante que é gravável.
    unsafe { saida.write_unaligned(achado.unwrap_or(0)) };
    verdade(achado.map(|_| ()))
}

/// # Safety
/// `nome` como na documentação; `saida` nulo ou gravável.
pub unsafe extern "win64" fn get_module_handle_ex_w(
    opcoes: u32,
    nome: *const u16,
    saida: *mut usize,
) -> i32 {
    // SAFETY: garantido por quem chama; com a opção de endereço, `nome` não é lido.
    unsafe {
        let texto = (opcoes & POR_ENDERECO == 0).then(|| ler_nome(nome));
        handle_ex(opcoes, nome as usize, texto.flatten(), saida)
    }
}

/// # Safety
/// `nome` como na documentação; `saida` nulo ou gravável.
pub unsafe extern "win64" fn get_module_handle_ex_a(
    opcoes: u32,
    nome: *const u8,
    saida: *mut usize,
) -> i32 {
    // SAFETY: garantido por quem chama; com a opção de endereço, `nome` não é lido.
    unsafe {
        let texto = (opcoes & POR_ENDERECO == 0).then(|| ler_nome_curto(nome));
        handle_ex(opcoes, nome as usize, texto.flatten(), saida)
    }
}

fn endereco_de(modulo: usize, simbolo: Simbolo) -> Result<usize, u32> {
    let erro = match simbolo {
        Simbolo::Ordinal(0) => return Err(ERRO_PARAMETRO_INVALIDO),
        Simbolo::Ordinal(_) => ERRO_ORDINAL_INVALIDO,
        Simbolo::Nome(_) => ERRO_FUNCAO_NAO_ACHADA,
    };
    if let Some(d) = nativa_em(modulo) {
        return match simbolo {
            Simbolo::Nome(n) => (d.funcao)(&n).ok_or(erro),
            Simbolo::Ordinal(_) => Err(erro),
        };
    }
    let base = match modulo {
        0 => processo::dados().base,
        m => m,
    };
    let _g = trancar();
    let m = por_base(base).ok_or(ERRO_MODULO_NAO_ACHADO)?;
    // Um encaminhamento pode trazer outra DLL, que fica enquanto `m` ficar.
    let mut carga = Carga::nova(pastas(0, None));
    let achado = carga.resolver(&Fonte::Modulo(m.clone()), &simbolo, false, 0);
    let trouxe = !carga.novos.is_empty();
    let r = match achado {
        Some(_) => Ok(()),
        None => Err(Erro::novo(erro, 0, "")),
    };
    carga.concluir(r).map_err(|_| erro)?;
    if trouxe {
        // Segura `m` para a chegada das novas não o tirar do lugar.
        m.contagem.fetch_add(1, SeqCst);
        let r = iniciar(&m, false);
        m.contagem.fetch_sub(1, SeqCst);
        r.map_err(|_| erro)?;
    }
    achado.ok_or(erro)
}

/// # Safety
/// `nome` precisa ser um número de 16 bits ou texto terminado em zero.
pub unsafe extern "win64" fn get_proc_address(modulo: usize, nome: *const u8) -> usize {
    let simbolo = match nome as usize {
        n @ 0..=0xffff => Simbolo::Ordinal(n as u16),
        // SAFETY: garantido por quem chama.
        _ => Simbolo::Nome(unsafe {
            std::slice::from_raw_parts(nome, texto::tamanho(nome)).to_vec()
        }),
    };
    endereco_de(modulo, simbolo).unwrap_or_else(|e| falhar(e, 0))
}

/// Copia o caminho, que já tem o zero final. Se não couber, corta e avisa.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
unsafe fn copiar_caminho<T: Copy + Default>(caminho: &[T], para: *mut T, cabe: u32) -> u32 {
    let n = caminho.len().min(cabe as usize);
    if n > 0 {
        // SAFETY: garantido por quem chama; o último item é sempre zero.
        unsafe {
            para.copy_from_nonoverlapping(caminho.as_ptr(), n - 1);
            para.add(n - 1).write_unaligned(T::default());
        }
    }
    if n < caminho.len() {
        return falhar(ERRO_BUFFER_PEQUENO, cabe);
    }
    n as u32 - 1
}

fn caminho_de(modulo: usize) -> Option<String> {
    match modulo {
        0 => Some(processo::dados().caminho.clone()),
        m => match nativa_em(m) {
            Some(n) => Some(n.caminho.into()),
            None => por_base(m).map(|m| m.caminho.clone()),
        },
    }
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_module_file_name_w(m: usize, para: *mut u16, cabe: u32) -> u32 {
    let Some(c) = caminho_de(m) else {
        return falhar(ERRO_MODULO_NAO_ACHADO, 0);
    };
    let c: Vec<u16> = c.encode_utf16().chain([0]).collect();
    // SAFETY: garantido por quem chama.
    unsafe { copiar_caminho(&c, para, cabe) }
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_module_file_name_a(m: usize, para: *mut u8, cabe: u32) -> u32 {
    let Some(c) = caminho_de(m) else {
        return falhar(ERRO_MODULO_NAO_ACHADO, 0);
    };
    // SAFETY: garantido por quem chama.
    unsafe { copiar_caminho(&[c.as_bytes(), &[0]].concat(), para, cabe) }
}

/// Módulo com variáveis por thread próprias continua sendo avisado.
pub extern "win64" fn disable_thread_library_calls(m: usize) -> i32 {
    if nativa_em(m).is_some() {
        return VERDADEIRO;
    }
    verdade(por_base(m).ok_or(ERRO_MODULO_NAO_ACHADO).map(|m| {
        if m.tls().is_none() {
            m.calado.store(true, SeqCst);
        }
    }))
}

/// Nulo volta ao normal; vazio só tira a pasta atual da busca.
///
/// # Safety
/// `pasta` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn set_dll_directory(pasta: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    travar(&PASTAS).extra = unsafe { ler_nome(pasta) };
    VERDADEIRO
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_dll_directory(cabe: u32, para: *mut u16) -> u32 {
    let extra = travar(&PASTAS).extra.clone().unwrap_or_default();
    let texto: Vec<u16> = extra.encode_utf16().chain([0]).collect();
    // SAFETY: garantido por quem chama.
    unsafe { ambiente::entregar(&texto, para, cabe) }
}

/// # Safety
/// `pasta` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn add_dll_directory(pasta: *const u16) -> usize {
    static PROXIMO: AtomicU32 = AtomicU32::new(1);
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(pasta) }.filter(|n| inteiro(n));
    let Some(completo) = nome.and_then(|n| completar(&n)) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    match localizar_completo(&completo) {
        Ok(Alvo::Local(l)) if l.dados.is_some() => {}
        _ => return falhar(ERRO_ARQUIVO_NAO_ACHADO, 0),
    }
    let id = PROXIMO.fetch_add(1, SeqCst) as usize * 16;
    travar(&PASTAS).somadas.push((id, completo));
    id
}

pub extern "win64" fn remove_dll_directory(id: usize) -> i32 {
    let mut p = travar(&PASTAS);
    let i = p.somadas.iter().position(|(i, _)| *i == id);
    verdade(i.ok_or(ERRO_PARAMETRO_INVALIDO).map(|i| {
        p.somadas.remove(i);
    }))
}

pub extern "win64" fn set_default_dll_directories(opcoes: u32) -> i32 {
    if opcoes == 0 || opcoes & !(BUSCAS & !BUSCA_NA_DLL) != 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    travar(&PASTAS).padrao = opcoes;
    VERDADEIRO
}

/// O que `K32GetModuleInformation` conta.
#[repr(C)]
pub struct Dados {
    base: usize,
    tamanho: u32,
    entrada: usize,
}

const VER_MODULOS: u32 = memoria::LER | memoria::CONSULTAR;

fn listar(processo: usize, para: *mut usize, cabe: u32, usa: *mut u32, tipos: u32) -> i32 {
    const SO_32: u32 = 1;
    const SO_64: u32 = 2;
    if let Err(e) = memoria::proprio(processo, VER_MODULOS) {
        return falhar(e, FALSO);
    }
    if tipos != 0 && tipos & (SO_32 | SO_64) == 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let mut bases = Vec::new();
    if tipos == 0 || tipos & SO_64 != 0 {
        let programa = processo::dados().base;
        let outros = lista().into_iter().map(|m| m.base());
        bases = vec![programa];
        let em_uso = |n: &&Nativa| n.em_uso.load(SeqCst);
        bases.extend(NATIVAS.into_iter().filter(em_uso).map(Nativa::base));
        bases.extend(outros.filter(|b| *b != programa));
    }
    let mut entregues = bases.iter().take(cabe as usize / 8).enumerate();
    // SAFETY: `entregar` confere os endereços.
    let coube = entregues.all(|(i, b)| unsafe { memoria::entregar(para.wrapping_add(i), b) });
    // SAFETY: `entregar` confere os endereços.
    if !coube || !unsafe { memoria::entregar(usa, &(bases.len() as u32 * 8)) } {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    if tipos & SO_32 != 0 {
        // Módulos de 32 bits só existem em processos de 32 bits: a lista está incompleta.
        return falhar(ERRO_COPIA_PARCIAL, VERDADEIRO);
    }
    VERDADEIRO
}

pub extern "win64" fn enum_process_modules(p: usize, m: *mut usize, n: u32, usa: *mut u32) -> i32 {
    listar(p, m, n, usa, 0)
}

pub extern "win64" fn enum_process_modules_ex(
    processo: usize,
    para: *mut usize,
    cabe: u32,
    usa: *mut u32,
    tipos: u32,
) -> i32 {
    listar(processo, para, cabe, usa, tipos)
}

pub extern "win64" fn get_module_information(
    processo: usize,
    modulo: usize,
    para: *mut Dados,
    cabe: u32,
) -> i32 {
    if (cabe as usize) < size_of::<Dados>() {
        return falhar(ERRO_BUFFER_PEQUENO, FALSO);
    }
    let r = memoria::proprio(processo, VER_MODULOS).and_then(|()| {
        if nativa_em(modulo).is_some() {
            return Ok((basculante_plataforma::PAGINA, 0));
        }
        let base = match modulo {
            0 => processo::dados().base,
            m => m,
        };
        let m = por_base(base).ok_or(ERRO_HANDLE_INVALIDO)?;
        Ok((m.imagem.tamanho(), m.imagem.entrada))
    });
    verdade(r.and_then(|(tamanho, entrada)| {
        let dados = Dados {
            // Medido: volta como veio, mesmo que seja zero.
            base: modulo,
            tamanho: tamanho as u32,
            entrada,
        };
        // SAFETY: `entregar` confere o endereço.
        let coube = unsafe { memoria::entregar(para, &dados) };
        coube.then_some(()).ok_or(ERRO_ACESSO_A_MEMORIA)
    }))
}

/// Copia o texto e o zero final. O que não couber é cortado, sem erro.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
unsafe fn copiar_nome<T: Copy + Default>(texto: &[T], para: *mut T, cabe: u32) -> u32 {
    let cabe = cabe as usize;
    let n = texto.len().min(cabe.saturating_sub(1));
    if cabe > 0 {
        // SAFETY: garantido por quem chama.
        unsafe {
            para.copy_from_nonoverlapping(texto.as_ptr(), n);
            para.add(n).write_unaligned(T::default());
        }
    }
    texto.len().min(cabe) as u32
}

fn nome_curto(processo: usize, modulo: usize) -> Result<String, u32> {
    memoria::proprio(processo, VER_MODULOS)?;
    let c = caminho_de(modulo).ok_or(ERRO_HANDLE_INVALIDO)?;
    Ok(c.rsplit('\\').next().unwrap_or_default().into())
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_module_base_name_w(
    processo: usize,
    modulo: usize,
    para: *mut u16,
    cabe: u32,
) -> u32 {
    match nome_curto(processo, modulo) {
        // SAFETY: garantido por quem chama.
        Ok(n) => unsafe { copiar_nome(&n.encode_utf16().collect::<Vec<_>>(), para, cabe) },
        Err(e) => falhar(e, 0),
    }
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_module_base_name_a(
    processo: usize,
    modulo: usize,
    para: *mut u8,
    cabe: u32,
) -> u32 {
    if cabe == 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    match nome_curto(processo, modulo) {
        // SAFETY: garantido por quem chama.
        Ok(n) => unsafe { copiar_nome(n.as_bytes(), para, cabe) },
        Err(e) => falhar(e, 0),
    }
}

/// O caminho do programa (módulo zero) é contado e permitido de outro jeito.
///
/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
unsafe fn copiar_completo<T: Copy + Default>(
    (processo, modulo): (usize, usize),
    para: *mut T,
    cabe: u32,
    traduzir: impl Fn(&str) -> Vec<T>,
) -> u32 {
    let precisa = if modulo == 0 {
        memoria::CONSULTAR
    } else {
        VER_MODULOS
    };
    let r = memoria::proprio(processo, precisa);
    let r = r.and_then(|()| caminho_de(modulo).ok_or(ERRO_HANDLE_INVALIDO));
    let c = match r {
        Ok(_) if cabe == 0 => return falhar(ERRO_BUFFER_PEQUENO, 0),
        Ok(c) => traduzir(&c),
        Err(e) => return falhar(e, 0),
    };
    // SAFETY: garantido por quem chama.
    let n = unsafe { copiar_nome(&c, para, cabe) };
    if modulo == 0 {
        n.min(cabe - 1)
    } else {
        n
    }
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_module_file_name_ex_w(
    processo: usize,
    modulo: usize,
    para: *mut u16,
    cabe: u32,
) -> u32 {
    let traduzir = |c: &str| c.encode_utf16().collect();
    // SAFETY: garantido por quem chama.
    unsafe { copiar_completo((processo, modulo), para, cabe, traduzir) }
}

/// # Safety
/// `para` precisa ter `cabe` itens graváveis.
pub unsafe extern "win64" fn get_module_file_name_ex_a(
    processo: usize,
    modulo: usize,
    para: *mut u8,
    cabe: u32,
) -> u32 {
    if modulo == 0 && cabe == 1 && memoria::proprio(processo, memoria::CONSULTAR).is_ok() {
        // Medido: só nesta forma, nem o zero final é escrito.
        return 0;
    }
    let traduzir = |c: &str| c.as_bytes().to_vec();
    // SAFETY: garantido por quem chama.
    unsafe { copiar_completo((processo, modulo), para, cabe, traduzir) }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn normaliza_nomes() {
        for (de, para) in [
            ("a", "a.DLL"),
            ("a.", "a"),
            ("a.dll.", "a.dll"),
            ("a.b", "a.b"),
            ("a ", "a.DLL"),
            ("p.q/a", "p.q\\a.DLL"),
            ("p\\a.", "p\\a"),
            (" a", " a.DLL"),
        ] {
            assert_eq!(normalizar(de), para);
        }
    }
}
