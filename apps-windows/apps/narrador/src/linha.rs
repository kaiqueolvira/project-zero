//! Linha braille ligada ao computador, pelo protocolo HID padrão (página de uso 0x41), sem driver
//! próprio. Mostra a última fala e transforma as teclas do aparelho em comandos.
//! Em teste nenhum aparelho é procurado nem aberto.

use crate::comandos::{Cmd, Unidade};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::thread::JoinHandle;
use std::time::Duration;
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::CancelIoEx;
use windows::core::{GUID, HSTRING};

const PAGINA: u16 = 0x41;
const FILEIRA: u16 = 0x02;
const ROTEADORES: u16 = 0xFA;

/// Um botão ou faixa de botões, como o aparelho descreve.
#[derive(Clone, Copy, Debug)]
pub struct Botao {
    colecao: u16,
    grupo: u16,
    usos: (u16, u16),
    dados: (u16, u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tecla {
    /// Botão em cima de uma célula.
    Celula(usize),
    Uso(u16),
}

/// Que tecla é cada índice de dado. O Windows entrega os botões de trás para a frente.
fn teclas(b: &[Botao]) -> HashMap<u16, Tecla> {
    let mut m = HashMap::new();
    let (mut colecao, mut n) = (None, 0);
    for x in b.iter().rev() {
        if colecao.replace(x.colecao) != Some(x.colecao) {
            n = 0;
        }
        for (i, d) in (x.dados.0..=x.dados.1).enumerate() {
            m.insert(d, if x.grupo == ROTEADORES { Tecla::Celula(n) } else { Tecla::Uso(x.usos.0.saturating_add(i as u16)) });
            n += 1;
        }
    }
    m
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faz {
    /// Rola a linha; na ponta, muda de item.
    Rolar(i32),
    Cmd(Cmd),
    /// Botão em cima da célula: ação do item.
    Agir,
}

fn faz(t: Tecla) -> Option<Faz> {
    Some(match t {
        Tecla::Celula(_) | Tecla::Uso(0x210 | 0x215 | 0x21E) => Faz::Agir,
        Tecla::Uso(0x21A) => Faz::Rolar(-1),
        Tecla::Uso(0x21B) => Faz::Rolar(1),
        Tecla::Uso(0x211 | 0x216 | 0x21C) => Faz::Cmd(Cmd::Anterior),
        Tecla::Uso(0x212 | 0x217 | 0x21D) => Faz::Cmd(Cmd::Proximo),
        Tecla::Uso(0x213 | 0x218) => Faz::Cmd(Cmd::Texto(Unidade::Letra, -1)),
        Tecla::Uso(0x214 | 0x219) => Faz::Cmd(Cmd::Texto(Unidade::Letra, 1)),
        _ => return None,
    })
}

/// O texto na linha: uma parte de cada vez, cortada entre palavras quando dá.
#[derive(Default)]
pub struct Quadro {
    celulas: Vec<u8>,
    em: usize,
}

impl Quadro {
    pub fn novo(braille: &str) -> Quadro {
        // No Unicode, os oito bits do sinal são os pontos 1 a 8, na mesma ordem do aparelho.
        Quadro { celulas: braille.chars().map(|c| u8::try_from((c as u32).wrapping_sub(0x2800)).unwrap_or(0xFF)).collect(), em: 0 }
    }

    fn fim(&self, em: usize, n: usize) -> usize {
        let cheio = em + n;
        if cheio >= self.celulas.len() || self.celulas[cheio] == 0 {
            return cheio.min(self.celulas.len());
        }
        self.celulas[em..cheio].iter().rposition(|c| *c == 0).filter(|i| *i > 0).map_or(cheio, |i| em + i + 1)
    }

    pub fn parte(&self, n: usize) -> Vec<u8> {
        let mut v = self.celulas[self.em..self.fim(self.em, n)].to_vec();
        v.resize(n, 0);
        v
    }

    /// `false` se já estava na ponta.
    pub fn rolar(&mut self, d: i32, n: usize) -> bool {
        if n == 0 {
            return false;
        }
        if d > 0 {
            let mut f = self.fim(self.em, n);
            while self.celulas.get(f) == Some(&0) {
                f += 1;
            }
            if f >= self.celulas.len() {
                return false;
            }
            self.em = f;
            return true;
        }
        if self.em == 0 {
            return false;
        }
        // Refaz os cortes do começo para voltar exatamente uma parte.
        let (alvo, mut q) = (self.em, Quadro { celulas: std::mem::take(&mut self.celulas), em: 0 });
        let mut antes = 0;
        while q.em < alvo {
            antes = q.em;
            if !q.rolar(1, n) {
                break;
            }
        }
        (self.celulas, self.em) = (q.celulas, antes);
        true
    }
}

#[link(name = "cfgmgr32", kind = "raw-dylib")]
unsafe extern "system" {
    fn CM_Get_Device_Interface_List_SizeW(n: *mut u32, classe: *const GUID, id: *const u16, f: u32) -> u32;
    fn CM_Get_Device_Interface_ListW(classe: *const GUID, id: *const u16, b: *mut u16, n: u32, f: u32) -> u32;
}

fn caminhos() -> Vec<String> {
    unsafe {
        let g = HidD_GetHidGuid();
        let mut n = 0;
        if CM_Get_Device_Interface_List_SizeW(&mut n, &g, std::ptr::null(), 0) != 0 {
            return vec![];
        }
        let mut b = vec![0u16; n as usize];
        if b.is_empty() || CM_Get_Device_Interface_ListW(&g, std::ptr::null(), b.as_mut_ptr(), n, 0) != 0 {
            return vec![];
        }
        b.split(|c| *c == 0).filter(|x| !x.is_empty()).map(String::from_utf16_lossy).collect()
    }
}

struct Aparelho {
    h: HANDLE,
    p: PHIDP_PREPARSED_DATA,
    caps: HIDP_CAPS,
}

// O identificador e a descrição do aparelho podem ser usados por qualquer thread.
unsafe impl Send for Aparelho {}
unsafe impl Sync for Aparelho {}

impl Drop for Aparelho {
    fn drop(&mut self) {
        unsafe {
            HidD_FreePreparsedData(self.p);
            let _ = CloseHandle(self.h);
        }
    }
}

impl Aparelho {
    /// Primeiro sem pedir acesso: teclado e mouse da pessoa nem são abertos para leitura.
    fn abrir(caminho: &str) -> Option<Aparelho> {
        Self::com(caminho, 0).filter(|a| a.caps.UsagePage == PAGINA)?;
        Self::com(caminho, GENERIC_READ.0 | GENERIC_WRITE.0)
    }

    fn com(caminho: &str, acesso: u32) -> Option<Aparelho> {
        unsafe {
            let h = CreateFileW(&HSTRING::from(caminho), acesso, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
            let mut a = Aparelho { h, p: PHIDP_PREPARSED_DATA::default(), caps: Default::default() };
            (HidD_GetPreparsedData(h, &mut a.p) && HidP_GetCaps(a.p, &mut a.caps) == HIDP_STATUS_SUCCESS).then_some(a)
        }
    }

    fn nome(&self) -> String {
        let mut b = [0u16; 128];
        let ok = unsafe { HidD_GetProductString(self.h, b.as_mut_ptr() as *mut _, 254) };
        let t = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(127)]);
        if ok && !t.trim().is_empty() { t.trim().into() } else { "Linha braille".into() }
    }

    fn fileira(&self) -> Option<HIDP_VALUE_CAPS> {
        let mut n = self.caps.NumberOutputValueCaps;
        let mut v = vec![HIDP_VALUE_CAPS::default(); n as usize];
        if v.is_empty() || unsafe { HidP_GetValueCaps(HidP_Output, v.as_mut_ptr(), &mut n, self.p) } != HIDP_STATUS_SUCCESS {
            return None;
        }
        v.into_iter().take(n as usize).find(|c| c.LinkUsagePage == PAGINA && c.LinkUsage == FILEIRA && !c.IsRange && c.ReportCount > 0 && matches!(unsafe { c.Anonymous.NotRange.Usage }, 3 | 4))
    }

    fn botoes(&self) -> Vec<Botao> {
        let mut n = self.caps.NumberInputButtonCaps;
        let mut v = vec![HIDP_BUTTON_CAPS::default(); n as usize];
        if v.is_empty() || unsafe { HidP_GetButtonCaps(HidP_Input, v.as_mut_ptr(), &mut n, self.p) } != HIDP_STATUS_SUCCESS {
            return vec![];
        }
        v.iter()
            .take(n as usize)
            .filter(|c| c.UsagePage == PAGINA)
            .map(|c| {
                let r = unsafe { c.Anonymous.Range };
                // Sem faixa, o segundo campo de cada par é reservado.
                let par = |a: u16, b: u16| (a, if c.IsRange { b } else { a });
                Botao { colecao: c.LinkCollection, grupo: c.LinkUsage, usos: par(r.UsageMin, r.UsageMax), dados: par(r.DataIndexMin, r.DataIndexMax) }
            })
            .collect()
    }

    fn escrever(&self, f: &HIDP_VALUE_CAPS, celulas: &[u8]) -> Result<(), String> {
        let mut b = vec![0u8; self.caps.OutputReportByteLength as usize];
        *b.first_mut().ok_or("a linha não aceita texto")? = f.ReportID;
        unsafe {
            let uso = f.Anonymous.NotRange.Usage;
            if HidP_SetUsageValueArray(HidP_Output, PAGINA, Some(f.LinkCollection), uso, celulas, self.p, &mut b) != HIDP_STATUS_SUCCESS {
                return Err("a linha recusou o texto".into());
            }
            WriteFile(self.h, Some(&b), None, None).map_err(|e| e.message())
        }
    }
}

pub struct Linha {
    saida: Aparelho,
    fileira: HIDP_VALUE_CAPS,
    pub nome: String,
    pub celulas: usize,
    entrada: Arc<Aparelho>,
    fim: Arc<AtomicBool>,
    fio: Option<JoinHandle<()>>,
    quadro: Mutex<Quadro>,
}

impl Linha {
    /// Procura a primeira linha braille ligada. `tecla` é chamada fora da thread da voz.
    pub fn achar(tecla: impl Fn(Faz) + Send + 'static) -> Option<Linha> {
        if crate::travado() {
            return None;
        }
        caminhos().iter().find_map(|c| {
            let a = Aparelho::abrir(c)?;
            let f = a.fileira()?;
            Some((c.clone(), a, f))
        }).and_then(|(c, saida, fileira)| {
            // Leitura e escrita em aberturas separadas: uma leitura parada não segura a escrita.
            let entrada = Arc::new(Aparelho::abrir(&c)?);
            let fim = Arc::new(AtomicBool::new(false));
            let (e, f) = (entrada.clone(), fim.clone());
            let fio = std::thread::spawn(move || ouvir(&e, &f, tecla));
            Some(Linha { nome: saida.nome(), celulas: fileira.ReportCount as usize, saida, fileira, entrada, fim, fio: Some(fio), quadro: Mutex::default() })
        })
    }

    pub fn mostrar(&self, braille: &str) -> Result<(), String> {
        let mut q = self.quadro.lock().unwrap_or_else(|e| e.into_inner());
        *q = Quadro::novo(braille);
        self.saida.escrever(&self.fileira, &q.parte(self.celulas))
    }

    /// `Ok(false)`: já estava na ponta.
    pub fn rolar(&self, d: i32) -> Result<bool, String> {
        let mut q = self.quadro.lock().unwrap_or_else(|e| e.into_inner());
        if !q.rolar(d, self.celulas) {
            return Ok(false);
        }
        self.saida.escrever(&self.fileira, &q.parte(self.celulas)).map(|_| true)
    }

    pub fn viva(&self) -> bool {
        self.fio.as_ref().is_some_and(|f| !f.is_finished())
    }
}

impl Drop for Linha {
    fn drop(&mut self) {
        let _ = self.mostrar("");
        self.fim.store(true, SeqCst);
        if let Some(f) = self.fio.take() {
            // A leitura pode começar logo depois do cancelamento: insiste até a thread sair.
            for _ in 0..100 {
                if f.is_finished() {
                    let _ = f.join();
                    return;
                }
                let _ = unsafe { CancelIoEx(self.entrada.h, None) };
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn ouvir(a: &Aparelho, fim: &AtomicBool, tecla: impl Fn(Faz)) {
    let mapa = teclas(&a.botoes());
    let max = unsafe { HidP_MaxDataListLength(HidP_Input, a.p) } as usize;
    let mut b = vec![0u8; a.caps.InputReportByteLength as usize];
    let mut antes: Vec<u16> = vec![];
    while !fim.load(SeqCst) && !b.is_empty() && max > 0 {
        let mut lidos = 0;
        // Erro aqui é cabo solto, aparelho desligado ou o cancelamento.
        if unsafe { ReadFile(a.h, Some(&mut b), Some(&mut lidos), None) }.is_err() || lidos == 0 {
            return;
        }
        let mut n = max as u32;
        let mut v = vec![HIDP_DATA::default(); max];
        if unsafe { HidP_GetData(HidP_Input, v.as_mut_ptr(), &mut n, a.p, &mut b[..lidos as usize]) } != HIDP_STATUS_SUCCESS {
            continue;
        }
        let agora: Vec<u16> = v.iter().take(n as usize).map(|d| d.DataIndex).filter(|i| mapa.contains_key(i)).collect();
        for x in apertadas(&antes, &agora).filter_map(|i| mapa.get(&i)).filter_map(|t| faz(*t)) {
            tecla(x);
        }
        antes = agora;
    }
}

/// Só o que acabou de descer: segurar a tecla não repete.
fn apertadas<'a>(antes: &'a [u16], agora: &'a [u16]) -> impl Iterator<Item = u16> + 'a {
    agora.iter().copied().filter(|i| !antes.contains(i))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corta_entre_palavras_e_volta_igual() {
        let mut q = Quadro::novo(&crate::braille::traduzir("bom dia para todos"));
        let mut partes = vec![q.parte(8)];
        while q.rolar(1, 8) {
            partes.push(q.parte(8));
        }
        assert!(partes.iter().all(|p| p.len() == 8));
        // "bom dia" + espaço, "para", "todos"
        assert_eq!(partes.len(), 3);
        assert_eq!(partes[0][..4], [0x03, 0x15, 0x0D, 0]);
        for i in (0..partes.len() - 1).rev() {
            assert!(q.rolar(-1, 8));
            assert_eq!(q.parte(8), partes[i]);
        }
        assert!(!q.rolar(-1, 8));
    }

    #[test]
    fn palavra_maior_que_a_linha_e_vazio() {
        let mut q = Quadro::novo("⠁⠁⠁⠁⠁⠁⠁⠁⠁⠁");
        assert_eq!(q.parte(4), [1; 4]);
        assert!(q.rolar(1, 4) && q.rolar(1, 4) && !q.rolar(1, 4));
        assert_eq!(q.parte(4), [1, 1, 0, 0]);
        let mut v = Quadro::novo("");
        assert!(!v.rolar(1, 4) && !v.rolar(-1, 4) && !v.rolar(1, 0));
        assert_eq!(v.parte(3), [0; 3]);
    }

    #[test]
    fn botoes_do_aparelho_inventado() {
        // Quatro roteadores em ordem inversa, como o Windows entrega, e uma faixa de setas.
        let r = |d| Botao { colecao: 2, grupo: ROTEADORES, usos: (0x100, 0x100), dados: (d, d) };
        let m = teclas(&[Botao { colecao: 3, grupo: 0x20C, usos: (0x21A, 0x21B), dados: (10, 11) }, r(3), r(2), r(1), r(0)]);
        assert_eq!((m[&0], m[&3]), (Tecla::Celula(0), Tecla::Celula(3)));
        assert_eq!((faz(m[&10]), faz(m[&11])), (Some(Faz::Rolar(-1)), Some(Faz::Rolar(1))));
        assert_eq!(faz(Tecla::Uso(0x201)), None);
        assert_eq!(apertadas(&[1, 2], &[2, 5]).collect::<Vec<_>>(), [5]);
    }

    #[test]
    fn em_teste_nao_procura_aparelho() {
        assert!(Linha::achar(|_| {}).is_none());
    }
}
