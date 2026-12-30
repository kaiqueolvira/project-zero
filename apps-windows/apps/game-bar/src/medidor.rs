//! CPU, GPU, memória e programas, uma vez por segundo, numa linha própria que só existe enquanto
//! alguém está olhando. Tudo por contadores do Windows (PDH, DXGI, GlobalMemoryStatusEx e a lista
//! de processos do sistema): nenhum processo é aberto para medir.

use crate::tela::Contador;
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1};
use windows::Win32::System::SystemInformation::{GetSystemInfo, GlobalMemoryStatusEx, MEMORYSTATUSEX, SYSTEM_INFO};
use windows::Win32::System::Threading::GetSystemTimes;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Programa {
    pub nome: String,
    /// Número e hora de criação de cada processo.
    pub pids: Vec<(u32, i64)>,
    /// % do computador inteiro.
    pub cpu: f32,
    pub memoria: u64,
    /// % do motor mais ocupado.
    pub gpu: f32,
    /// Bytes por segundo.
    pub disco: f64,
    pub pode: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Amostra {
    pub cpu: f32,
    /// `None` = o Windows não informou.
    pub gpu: Option<f32>,
    /// Usada e total.
    pub vram: Option<(u64, u64)>,
    /// A placa usa a memória do computador.
    pub vram_dividida: bool,
    pub memoria: (u64, u64),
    pub quadros: Option<Result<f32, String>>,
    pub programas: Option<Vec<Programa>>,
}

pub enum Pedido {
    /// Também a lista de programas?
    Programas(bool),
    /// Contar os quadros desta janela.
    Quadros(Option<isize>),
}

pub struct Medidor(Sender<Pedido>);

impl Medidor {
    pub fn ligar(avisar: impl Fn(Amostra) + Send + 'static) -> Medidor {
        let (tx, rx) = channel();
        std::thread::spawn(move || medir(rx, avisar));
        Medidor(tx)
    }

    pub fn pedir(&self, p: Pedido) {
        let _ = self.0.send(p);
    }
}

/// Termina sozinha quando o `Medidor` é solto.
fn medir(rx: Receiver<Pedido>, avisar: impl Fn(Amostra)) {
    let _com = crate::sistema::Com::novo();
    let teste = crate::sistema::em_teste();
    let mut leitor = if teste { None } else { Some(Leitor::novo()) };
    let mut programas = false;
    let mut quadros: Option<(isize, Result<Contador, String>)> = None;
    let mut prox = Instant::now() + Duration::from_millis(if teste { 100 } else { 500 });
    let mut n = 0;
    loop {
        match rx.recv_timeout(prox.saturating_duration_since(Instant::now())) {
            Ok(Pedido::Programas(v)) => programas = v,
            Ok(Pedido::Quadros(j)) => {
                if j != quadros.as_ref().map(|q| q.0) {
                    quadros = j.map(|h| (h, Contador::novo(h)));
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {
                // Em teste a curva corre mais depressa, para encher o gráfico.
                prox = Instant::now() + Duration::from_millis(if teste { 60 } else { 1000 });
                n += 1;
                let mut a = match &mut leitor {
                    Some(l) => l.ler(programas),
                    None => inventada(n, programas),
                };
                if let Some((_, c)) = &mut quadros {
                    a.quadros = Some(match c {
                        Ok(c) => Ok(c.taxa()),
                        Err(_) if teste => Ok(58.0 + (n as f32 / 5.0).sin() * 4.0),
                        Err(e) => Err(e.clone()),
                    });
                }
                avisar(a);
            }
        }
    }
}

// ------------------------------------------------------------ PDH

#[link(name = "pdh", kind = "raw-dylib")]
unsafe extern "system" {
    fn PdhOpenQueryW(origem: *const u16, usuario: usize, consulta: *mut isize) -> u32;
    fn PdhAddEnglishCounterW(consulta: isize, caminho: *const u16, usuario: usize, contador: *mut isize) -> u32;
    fn PdhCollectQueryData(consulta: isize) -> u32;
    fn PdhGetFormattedCounterArrayW(contador: isize, formato: u32, tamanho: *mut u32, itens: *mut u32, saida: *mut ItemPdh) -> u32;
    fn PdhCloseQuery(consulta: isize) -> u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ItemPdh {
    nome: *const u16,
    estado: u32,
    valor: f64,
}

/// PDH_FMT_DOUBLE | PDH_FMT_NOCAP100
const FORMATO: u32 = 0x200 | 0x8000;
const MAIS_DADOS: u32 = 0x8000_07D2;

struct Pdh {
    consulta: isize,
    contadores: Vec<Option<isize>>,
}

impl Pdh {
    fn novo(caminhos: &[&str]) -> Option<Pdh> {
        let mut consulta = 0;
        if unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut consulta) } != 0 {
            return None;
        }
        let contadores = caminhos
            .iter()
            .map(|c| {
                let c: Vec<u16> = c.encode_utf16().chain([0]).collect();
                let mut h = 0;
                (unsafe { PdhAddEnglishCounterW(consulta, c.as_ptr(), 0, &mut h) } == 0).then_some(h)
            })
            .collect();
        unsafe { PdhCollectQueryData(consulta) };
        Some(Pdh { consulta, contadores })
    }

    fn colher(&self) {
        unsafe { PdhCollectQueryData(self.consulta) };
    }

    /// Todas as instâncias do contador e seus valores.
    fn ler(&self, i: usize) -> Vec<(String, f64)> {
        let Some(Some(h)) = self.contadores.get(i) else { return Vec::new() };
        let tam_item = size_of::<ItemPdh>();
        let (mut tam, mut n) = (0u32, 0u32);
        // As instâncias mudam entre a pergunta do tamanho e a leitura: tenta de novo.
        for _ in 0..4 {
            let vazio = ItemPdh { nome: std::ptr::null(), estado: 0, valor: 0.0 };
            let mut b = vec![vazio; (tam as usize).div_ceil(tam_item)];
            tam = (b.len() * tam_item) as u32;
            let p = if b.is_empty() { std::ptr::null_mut() } else { b.as_mut_ptr() };
            match unsafe { PdhGetFormattedCounterArrayW(*h, FORMATO, &mut tam, &mut n, p) } {
                0 => {
                    return b
                        .iter()
                        .take(n as usize)
                        .filter(|i| i.estado <= 1 && !i.nome.is_null())
                        // SAFETY: o nome aponta para dentro de `b`, terminado em zero pelo Windows.
                        .filter_map(|i| Some((unsafe { windows::core::PCWSTR(i.nome).to_string() }.ok()?, i.valor)))
                        .collect();
                }
                MAIS_DADOS => tam += 4096,
                _ => return Vec::new(),
            }
        }
        Vec::new()
    }
}

impl Drop for Pdh {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.consulta) };
    }
}

/// "pid_1234_luid_0x..._phys_0_eng_3_engtype_3D" → (1234, "luid_0x..._phys_0_eng_3_engtype_3D").
fn motor(instancia: &str) -> Option<(u32, &str)> {
    let (pid, resto) = instancia.strip_prefix("pid_")?.split_once('_')?;
    Some((pid.parse().ok()?, resto))
}

/// Uso da GPU como no Gerenciador de Tarefas: o motor mais ocupado. No total e por processo.
fn uso_da_gpu(v: &[(String, f64)]) -> (f32, HashMap<u32, f32>) {
    let mut motores: HashMap<&str, f64> = HashMap::new();
    let mut por: HashMap<u32, f32> = HashMap::new();
    for (nome, uso) in v {
        let Some((pid, m)) = motor(nome) else { continue };
        let uso = uso.max(0.0);
        *motores.entry(m).or_default() += uso;
        let p = por.entry(pid).or_default();
        *p = p.max((uso as f32).min(100.0));
    }
    (motores.values().fold(0.0, |a: f64, b| a.max(*b)).min(100.0) as f32, por)
}

// ------------------------------------------------------------ processos

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    /// A mesma lista que o Gerenciador de Tarefas lê: vem inteira do Windows, sem abrir nenhum
    /// programa.
    fn NtQuerySystemInformation(classe: i32, saida: *mut core::ffi::c_void, tamanho: u32, usado: *mut u32) -> i32;
}

#[derive(Clone, Debug, PartialEq, Default)]
struct Processo {
    pid: u32,
    nome: String,
    criado: i64,
    cpu: i64,
    memoria: u64,
    disco: u64,
    sessao: u32,
}

/// Lê a lista devolvida pelo Windows. `base` = endereço em que ela foi escrita (os nomes são
/// ponteiros para dentro dela). Tudo conferido contra o tamanho.
fn ler_processos(b: &[u8], base: usize) -> Vec<Processo> {
    let mut v = Vec::new();
    let mut ini = 0usize;
    loop {
        let Some(r) = b.get(ini..).filter(|r| r.len() >= 256) else { return v };
        let u32_ = |o: usize| u32::from_le_bytes([r[o], r[o + 1], r[o + 2], r[o + 3]]);
        let u64_ = |o: usize| u32_(o) as u64 | (u32_(o + 4) as u64) << 32;
        let tam = (u32_(56) & 0xFFFF) as usize;
        let nome = (u64_(64) as usize)
            .checked_sub(base)
            .and_then(|o| b.get(o..o.checked_add(tam)?))
            .map(|n| String::from_utf16_lossy(&n.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()))
            .unwrap_or_default();
        v.push(Processo {
            pid: u64_(80) as u32,
            nome,
            criado: u64_(32) as i64,
            cpu: (u64_(40) as i64).saturating_add(u64_(48) as i64),
            memoria: u64_(8),
            disco: u64_(232).saturating_add(u64_(240)),
            sessao: u32_(100),
        });
        let salto = u32_(0) as usize;
        if salto == 0 {
            return v;
        }
        ini += salto;
    }
}

fn processos() -> Vec<Processo> {
    let mut b: Vec<u64> = vec![0; 64 * 1024];
    for _ in 0..5 {
        let mut n = 0u32;
        let r = unsafe { NtQuerySystemInformation(5, b.as_mut_ptr() as *mut _, (b.len() * 8) as u32, &mut n) };
        if r >= 0 {
            let base = b.as_ptr() as usize;
            // SAFETY: `b` tem essa quantidade de bytes já iniciados.
            let bytes = unsafe { std::slice::from_raw_parts(b.as_ptr() as *const u8, (n as usize).min(b.len() * 8)) };
            return ler_processos(bytes, base);
        }
        // STATUS_INFO_LENGTH_MISMATCH: a lista cresceu.
        if r as u32 != 0xC000_0004 {
            break;
        }
        b.resize((n as usize / 8 + 16 * 1024).max(b.len() * 2), 0);
    }
    Vec::new()
}

/// Peças do Windows: encerrar derruba a sessão ou o PC. O botão nem aparece.
const VITAIS: [&str; 24] = [
    "", "system", "registry", "secure system", "memory compression", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe",
    "lsaiso.exe", "svchost.exe", "dwm.exe", "fontdrvhost.exe", "sihost.exe", "ctfmon.exe", "explorer.exe", "taskhostw.exe", "audiodg.exe", "msmpeng.exe",
    "runtimebroker.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe",
];

fn pode_encerrar(p: &Processo, minha_sessao: u32) -> bool {
    p.pid > 4 && p.sessao == minha_sessao && p.pid != std::process::id() && !VITAIS.contains(&p.nome.to_lowercase().as_str())
}

/// Junta os processos de mesmo nome e calcula o uso desde a leitura anterior.
fn juntar(antes: &HashMap<(u32, i64), (i64, u64)>, agora: &[Processo], segundos: f64, nucleos: u32, gpu: &HashMap<u32, f32>) -> Vec<Programa> {
    let minha = agora.iter().find(|p| p.pid == std::process::id()).map_or(u32::MAX, |p| p.sessao);
    let mut por: HashMap<(String, bool), Programa> = HashMap::new();
    for p in agora.iter().filter(|p| p.pid != 0) {
        let pode = pode_encerrar(p, minha);
        let g = por.entry((p.nome.to_lowercase(), pode)).or_insert_with(|| Programa {
            nome: p.nome.strip_suffix(".exe").or(p.nome.strip_suffix(".EXE")).unwrap_or(&p.nome).to_string(),
            pode,
            ..Default::default()
        });
        g.pids.push((p.pid, p.criado));
        g.memoria += p.memoria;
        g.gpu = (g.gpu + gpu.get(&p.pid).copied().unwrap_or(0.0)).min(100.0);
        if let Some((cpu, disco)) = antes.get(&(p.pid, p.criado))
            && segundos > 0.0
        {
            let s = (p.cpu - cpu).max(0) as f64 / 1e7;
            g.cpu = (g.cpu + (s / segundos / nucleos.max(1) as f64 * 100.0) as f32).min(100.0);
            g.disco += p.disco.saturating_sub(*disco) as f64 / segundos;
        }
    }
    por.into_values().collect()
}

/// Ordena pela coluna (0 CPU, 1 memória, 2 GPU, 3 disco) e fica com os primeiros.
pub fn mais_usam(mut v: Vec<Programa>, ordem: usize, quantos: usize) -> Vec<Programa> {
    let k = |p: &Programa| match ordem {
        0 => p.cpu as f64,
        1 => p.memoria as f64,
        2 => p.gpu as f64,
        _ => p.disco,
    };
    // Empate (tudo parado): quem ocupa mais memória primeiro, e depois o nome, para não dançar.
    v.sort_by(|a, b| k(b).total_cmp(&k(a)).then(b.memoria.cmp(&a.memoria)).then_with(|| a.nome.cmp(&b.nome)));
    v.truncate(quantos);
    v
}

// ------------------------------------------------------------ leitura de verdade

struct Placa {
    luid: String,
    total: u64,
    dividida: bool,
}

fn placa() -> Option<Placa> {
    let f: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
    let d = (0..)
        .map_while(|i| unsafe { f.EnumAdapters1(i) }.ok())
        .filter_map(|a| unsafe { a.GetDesc1() }.ok())
        .filter(|d| d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
        .max_by_key(|d| d.DedicatedVideoMemory)?;
    // Placa integrada: quase nada próprio, usa a memória do computador.
    let dividida = d.DedicatedVideoMemory < 1 << 30;
    let total = d.DedicatedVideoMemory as u64 + if dividida { d.SharedSystemMemory as u64 } else { 0 };
    Some(Placa { luid: format!("luid_0x{:08x}_0x{:08x}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart), total, dividida })
}

struct Leitor {
    pdh: Option<Pdh>,
    placa: Option<Placa>,
    tempos: Option<(u64, u64)>,
    antes: HashMap<(u32, i64), (i64, u64)>,
    quando: Instant,
    nucleos: u32,
}

/// (parado, total) da CPU desde que o PC ligou.
fn tempos() -> Option<(u64, u64)> {
    let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) }.ok()?;
    let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
    // O tempo do núcleo já inclui o parado.
    Some((n(i), n(k) + n(u)))
}

fn uso(a: (u64, u64), b: (u64, u64)) -> f32 {
    let (parado, total) = (b.0.saturating_sub(a.0), b.1.saturating_sub(a.1));
    if total == 0 { 0.0 } else { (100.0 - parado as f64 * 100.0 / total as f64).clamp(0.0, 100.0) as f32 }
}

impl Leitor {
    fn novo() -> Leitor {
        let mut s = SYSTEM_INFO::default();
        unsafe { GetSystemInfo(&mut s) };
        Leitor {
            pdh: Pdh::novo(&[r"\GPU Engine(*)\Utilization Percentage", r"\GPU Adapter Memory(*)\Dedicated Usage", r"\GPU Adapter Memory(*)\Shared Usage"]),
            placa: placa(),
            tempos: tempos(),
            antes: HashMap::new(),
            quando: Instant::now(),
            nucleos: s.dwNumberOfProcessors,
        }
    }

    fn ler(&mut self, programas: bool) -> Amostra {
        let mut a = Amostra::default();
        let t = tempos();
        if let (Some(x), Some(y)) = (self.tempos, t) {
            a.cpu = uso(x, y);
        }
        self.tempos = t;
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() {
            a.memoria = (m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys);
        }
        let mut gpu = HashMap::new();
        if let Some(p) = &self.pdh {
            p.colher();
            let motores = p.ler(0);
            if !motores.is_empty() {
                let (total, por) = uso_da_gpu(&motores);
                a.gpu = Some(total);
                gpu = por;
            }
            if let Some(pl) = &self.placa {
                let soma = |i: usize| -> Option<f64> {
                    let v = p.ler(i);
                    let mut dela = v.iter().filter(|(n, _)| n.to_lowercase().starts_with(&pl.luid)).map(|x| x.1).peekable();
                    dela.peek()?;
                    Some(dela.sum())
                };
                if let Some(d) = soma(1) {
                    let usada = d + if pl.dividida { soma(2).unwrap_or(0.0) } else { 0.0 };
                    a.vram = Some((usada as u64, pl.total));
                    a.vram_dividida = pl.dividida;
                }
            }
        }
        if programas {
            let v = processos();
            let s = self.quando.elapsed().as_secs_f64();
            self.quando = Instant::now();
            a.programas = Some(juntar(&self.antes, &v, s, self.nucleos, &gpu));
            self.antes = v.into_iter().map(|p| ((p.pid, p.criado), (p.cpu, p.disco))).collect();
        } else {
            self.antes.clear();
        }
        a
    }
}

/// Dados de mentira para os testes: curvas suaves e programas que não existem.
fn inventada(n: u32, programas: bool) -> Amostra {
    let t = n as f32 / 8.0;
    let onda = |b: f32, a: f32, f: f32| b + a * (t * f).sin() + a * 0.3 * (t * f * 2.7).cos();
    const G: u64 = 1 << 30;
    Amostra {
        cpu: onda(42.0, 18.0, 0.7),
        gpu: Some(onda(76.0, 14.0, 0.5)),
        vram: Some(((onda(5.1, 0.4, 0.2) * G as f32) as u64, 8 * G)),
        vram_dividida: false,
        memoria: ((onda(11.2, 0.5, 0.15) * G as f32) as u64, 16 * G),
        quadros: None,
        programas: programas.then(|| {
            [
                ("Jogo de Teste", 31.0, 4200, 71.0, 12.5, true),
                ("Navegador Inventado", 6.2, 1830, 3.0, 0.4, true),
                ("Conversa Falsa", 1.8, 610, 1.1, 0.0, true),
                ("dwm", 1.4, 140, 6.0, 0.0, false),
                ("Tocador de Mentira", 0.6, 220, 0.0, 0.1, true),
                ("System", 0.4, 12, 0.2, 1.9, false),
            ]
            .iter()
            .enumerate()
            .map(|(i, p)| Programa { nome: p.0.into(), pids: vec![(90_000 + i as u32, 0); if i == 1 { 9 } else { 1 }], cpu: p.1, memoria: p.2 << 20, gpu: p.3, disco: p.4 * 1048576.0, pode: p.5 })
            .collect()
        }),
    }
}

// ------------------------------------------------------------ histórico e textos

pub const PONTOS: usize = 60;

/// Os últimos 60 segundos de uma medida.
#[derive(Default)]
pub struct Historico(VecDeque<f32>);

impl Historico {
    pub fn por(&mut self, v: f32) {
        self.0.push_back(if v.is_finite() { v.max(0.0) } else { 0.0 });
        while self.0.len() > PONTOS {
            self.0.pop_front();
        }
    }

    pub fn limpar(&mut self) {
        self.0.clear();
    }

    pub fn ultimo(&self) -> Option<f32> {
        self.0.back().copied()
    }

    pub fn vazio(&self) -> bool {
        self.0.is_empty()
    }

    pub fn media(&self) -> f32 {
        if self.0.is_empty() { 0.0 } else { self.0.iter().sum::<f32>() / self.0.len() as f32 }
    }

    pub fn maior(&self) -> f32 {
        self.0.iter().copied().fold(0.0, f32::max)
    }

    /// Desenho num quadro de `w`×`h`: (linha, área). O ponto de agora fica na direita.
    pub fn desenho(&self, topo: f32, w: f32, h: f32) -> (String, String) {
        use std::fmt::Write;
        if self.0.len() < 2 || topo <= 0.0 {
            return Default::default();
        }
        let passo = w / (PONTOS - 1) as f32;
        let ini = w - (self.0.len() - 1) as f32 * passo;
        let mut l = String::new();
        for (i, v) in self.0.iter().enumerate() {
            // Um ponto de folga em cima e embaixo: o traço não é cortado.
            let y = h - 1.0 - (v / topo).clamp(0.0, 1.0) * (h - 2.0);
            let _ = write!(l, "{}{:.1} {:.1} ", if i == 0 { "M " } else { "L " }, ini + i as f32 * passo, y);
        }
        let area = format!("{l}L {w:.1} {h:.1} L {ini:.1} {h:.1} Z");
        (l, area)
    }
}

fn virgula(v: f64, casas: usize) -> String {
    format!("{v:.casas$}").replace('.', ",")
}

/// "3,4 GB", "512 MB", "80 KB".
pub fn tamanho(b: u64) -> String {
    let g = b as f64 / (1u64 << 30) as f64;
    match b {
        _ if g >= 1.0 => format!("{} GB", virgula(g, 1)),
        0 | 1_048_576.. => format!("{} MB", (b as f64 / 1048576.0).round()),
        _ => format!("{} KB", b.div_ceil(1024)),
    }
}

/// "1,2 MB/s", "0".
pub fn velocidade(b: f64) -> String {
    let m = b / 1048576.0;
    if m < 0.05 { "0".into() } else { format!("{} MB/s", virgula(m, usize::from(m < 100.0))) }
}

pub fn porcento(v: f32) -> String {
    if v > 0.0 && v < 9.95 { format!("{}%", virgula(v as f64, 1)) } else { format!("{}%", v.round()) }
}

/// Topo do gráfico de quadros: a taxa redonda logo acima do maior valor.
pub fn topo_de_quadros(maior: f32) -> f32 {
    [30.0, 60.0, 120.0, 144.0, 165.0, 240.0, 360.0].into_iter().find(|t| maior <= t * 1.03).unwrap_or(maior)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historico_guarda_so_um_minuto() {
        let mut h = Historico::default();
        assert_eq!((h.media(), h.maior()), (0.0, 0.0));
        for i in 0..100 {
            h.por(i as f32);
        }
        assert_eq!(h.0.len(), 60);
        assert_eq!((h.media(), h.maior()), (69.5, 99.0));
        h.por(f32::NAN);
        assert_eq!(h.0.back(), Some(&0.0));
    }

    #[test]
    fn desenho_termina_na_direita_e_cabe() {
        let mut h = Historico::default();
        h.por(50.0);
        assert_eq!(h.desenho(100.0, 100.0, 50.0).0, "", "um ponto não faz linha");
        h.por(100.0);
        h.por(400.0);
        let (l, a) = h.desenho(100.0, 59.0, 50.0);
        assert_eq!(l, "M 57.0 25.0 L 58.0 1.0 L 59.0 1.0 ");
        assert!(a.ends_with("L 59.0 50.0 L 57.0 50.0 Z"));
    }

    #[test]
    fn uso_da_cpu() {
        assert_eq!(uso((0, 0), (50, 200)), 75.0);
        assert_eq!(uso((10, 10), (10, 10)), 0.0);
        assert_eq!(uso((100, 100), (0, 0)), 0.0, "relógio andou para trás");
    }

    #[test]
    fn gpu_e_o_motor_mais_ocupado() {
        assert_eq!(motor("pid_12_luid_0x0_0xA_phys_0_eng_0_engtype_3D"), Some((12, "luid_0x0_0xA_phys_0_eng_0_engtype_3D")));
        assert_eq!(motor("_Total"), None);
        let v: Vec<(String, f64)> = [("pid_1_a_3D", 40.0), ("pid_2_a_3D", 25.0), ("pid_1_a_Copy", 50.0), ("lixo", 99.0), ("pid_3_a_3D", -1.0)].map(|(n, u)| (n.to_string(), u)).to_vec();
        let (t, por) = uso_da_gpu(&v);
        assert_eq!(t, 65.0);
        assert_eq!((por[&1], por[&2], por[&3]), (50.0, 25.0, 0.0));
    }

    fn proc_(pid: u32, nome: &str, cpu: i64, memoria: u64, disco: u64, sessao: u32) -> Processo {
        Processo { pid, nome: nome.into(), criado: pid as i64, cpu, memoria, disco, sessao }
    }

    #[test]
    fn programas_iguais_viram_um_so() {
        let eu = std::process::id();
        let antes = HashMap::from([((70_001, 70_001), (0, 0)), ((70_002, 70_002), (0, 100))]);
        let agora = [
            proc_(eu, "game-bar.exe", 0, 1, 0, 1),
            proc_(70_001, "Jogo.exe", 10_000_000, 100, 2_000, 1),
            proc_(70_002, "jogo.EXE", 10_000_000, 50, 100, 1),
            proc_(70_003, "Jogo.exe", 90_000_000, 1, 0, 1), // acabou de abrir: sem leitura anterior
            proc_(70_004, "servico.exe", 0, 9, 0, 0),
            proc_(70_005, "csrss.exe", 0, 9, 0, 1),
        ];
        let v = juntar(&antes, &agora, 1.0, 4, &HashMap::from([(70_001, 60.0), (70_002, 70.0)]));
        let j = v.iter().find(|p| p.nome == "Jogo").unwrap();
        assert_eq!((j.pids.len(), j.memoria, j.cpu, j.gpu, j.disco), (3, 151, 50.0, 100.0, 2000.0));
        assert!(j.pode);
        let pode = |n: &str| v.iter().find(|p| p.nome == n).unwrap().pode;
        assert!(!pode("servico"), "de outra sessão");
        assert!(!pode("csrss") && !pode("game-bar"));
    }

    #[test]
    fn ordem_e_corte() {
        let v = inventada(1, true).programas.unwrap();
        let nomes = |o| mais_usam(v.clone(), o, 2).into_iter().map(|p| p.nome).collect::<Vec<_>>();
        assert_eq!(nomes(0), ["Jogo de Teste", "Navegador Inventado"]);
        assert_eq!(nomes(2), ["Jogo de Teste", "dwm"]);
        assert_eq!(nomes(3), ["Jogo de Teste", "System"]);
    }

    /// Monta uma lista como a do Windows e confere cada campo, inclusive com ponteiro ruim.
    #[test]
    fn lista_de_processos_do_windows() {
        let base = 0x10_0000usize;
        let mut b = vec![0u8; 700];
        let mut por = |o: usize, v: u64, n: usize| b[o..o + n].copy_from_slice(&v.to_le_bytes()[..n]);
        por(0, 300, 4);
        por(8, 4096, 8);
        por(32, 77, 8);
        por(40, 5, 8);
        por(48, 6, 8);
        por(56, 6, 2);
        por(64, (base + 260) as u64, 8);
        por(80, 1234, 8);
        por(100, 2, 4);
        por(232, 10, 8);
        por(240, 20, 8);
        for (i, c) in "abc".encode_utf16().enumerate() {
            por(260 + i * 2, c as u64, 2);
        }
        por(300 + 56, 40, 2);
        por(300 + 64, u64::MAX, 8);
        por(300 + 80, 9, 8);
        let v = ler_processos(&b, base);
        assert_eq!(v[0], Processo { pid: 1234, nome: "abc".into(), criado: 77, cpu: 11, memoria: 4096, disco: 30, sessao: 2 });
        assert_eq!((v.len(), v[1].pid, v[1].nome.as_str()), (2, 9, ""));
        assert!(ler_processos(&b[..100], base).is_empty());
    }

    #[test]
    fn textos() {
        assert_eq!(tamanho(3_650_722_201), "3,4 GB");
        assert_eq!(tamanho(512 << 20), "512 MB");
        assert_eq!((tamanho(81_000).as_str(), tamanho(0).as_str()), ("80 KB", "0 MB"));
        assert_eq!((velocidade(0.0).as_str(), velocidade(1_258_291.0).as_str(), velocidade(5e8).as_str()), ("0", "1,2 MB/s", "477 MB/s"));
        assert_eq!((porcento(0.0).as_str(), porcento(3.14).as_str(), porcento(75.6).as_str()), ("0%", "3,1%", "76%"));
        assert_eq!((topo_de_quadros(58.0), topo_de_quadros(61.0), topo_de_quadros(143.0), topo_de_quadros(500.0)), (60.0, 60.0, 144.0, 500.0));
    }

    #[test]
    fn para_sozinho_quando_ninguem_olha() {
        let (tx, rx) = channel();
        let m = Medidor::ligar(move |a| drop(tx.send(a)));
        m.pedir(Pedido::Programas(true));
        m.pedir(Pedido::Quadros(Some(1)));
        let a = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        assert!(a.programas.is_some() && a.quadros.is_some());
        drop(m);
        // A linha some e leva junto o outro lado do canal.
        while rx.recv_timeout(Duration::from_secs(20)).is_ok() {}
        assert_eq!(rx.recv_timeout(Duration::from_secs(20)).unwrap_err(), RecvTimeoutError::Disconnected);
    }

    #[test]
    #[ignore = "lê os contadores deste computador (só leitura)"]
    fn contadores_de_verdade() {
        let mut l = Leitor::novo();
        l.ler(true);
        std::thread::sleep(Duration::from_secs(1));
        let t = Instant::now();
        let a = l.ler(true);
        let custo = t.elapsed();
        let p = a.programas.as_ref().unwrap();
        println!("cpu {:.1} gpu {:?} vram {:?} dividida {} mem {:?} programas {} em {custo:?}", a.cpu, a.gpu, a.vram, a.vram_dividida, a.memoria, p.len());
        println!("soma da CPU dos programas {:.1}; com GPU {}", p.iter().map(|p| p.cpu).sum::<f32>(), p.iter().filter(|p| p.gpu > 0.0).count());
        assert!((0.0..=100.0).contains(&a.cpu));
        assert!(a.memoria.0 > 0 && a.memoria.0 < a.memoria.1);
        assert!(p.len() > 5);
        let eu = p.iter().find(|p| p.pids.iter().any(|x| x.0 == std::process::id())).expect("este processo aparece na lista");
        assert!(!eu.pode && eu.memoria > 0);
    }
}
