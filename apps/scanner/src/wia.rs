//! Scanner de verdade, pelo WIA 2.0 do Windows. Nunca é usado em teste (`sistema::protegido`).
//! Tudo que vem do driver é conferido: quantidades, tipos e tamanhos.

use crate::aparelho::*;
use crate::sistema::{ComLivre, protegido};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Devices::ImageAcquisition::*;
use windows::Win32::Foundation::{E_ABORT, S_FALSE};
use windows::Win32::System::Com::StructuredStorage::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
use windows::core::{BSTR, HRESULT, HSTRING, Interface, implement};

pub struct Wia;

type R<T> = Result<T, Falha>;

fn falha(e: windows::core::Error) -> Falha {
    Falha::do_codigo(e.code().0 as u32, &e.message())
}

fn gerente() -> R<IWiaDevMgr2> {
    if protegido() {
        return Err(Falha::nova("Modo de teste", "Nenhum aparelho de verdade é usado em teste."));
    }
    unsafe { CoCreateInstance(&WiaDevMgr2, None, CLSCTX_LOCAL_SERVER) }
        .map_err(|e| Falha::nova("O serviço de scanner do Windows não respondeu", &format!("Confira se o serviço “Aquisição de Imagens do Windows (WIA)” está ligado. {} ({:#010x})", e.message(), e.code().0)))
}

// ------------------------------------------------------------ propriedades

fn qual(id: u32) -> PROPSPEC {
    PROPSPEC { ulKind: PRSPEC_PROPID, Anonymous: PROPSPEC_0 { propid: id } }
}
fn le(p: &IWiaPropertyStorage, id: u32) -> Option<PROPVARIANT> {
    let mut v = PROPVARIANT::default();
    // Propriedade que não existe volta como S_FALSE e um valor vazio.
    unsafe { p.ReadMultiple(1, &qual(id), &mut v) }.ok()?;
    (!v.is_empty()).then_some(v)
}
fn le_num(p: &IWiaPropertyStorage, id: u32) -> Option<i32> {
    le(p, id).and_then(|v| i32::try_from(&v).ok())
}
fn le_texto(p: &IWiaPropertyStorage, id: u32) -> Option<String> {
    le(p, id).and_then(|v| BSTR::try_from(&v).ok()).map(|b| b.to_string()).filter(|s| !s.trim().is_empty())
}
/// Os valores aceitos, só se dá para escrever na propriedade.
fn aceitos(p: &IWiaPropertyStorage, id: u32) -> Valores {
    let (mut sinais, mut v) = (0u32, PROPVARIANT::default());
    if unsafe { p.GetPropertyAttributes(1, &qual(id), &mut sinais, &mut v) }.is_err() || sinais & WIA_PROP_WRITE == 0 || v.is_empty() {
        return Valores::Nenhum;
    }
    let n = unsafe { PropVariantGetElementCount(&v) }.min(4096);
    let nums: Vec<i32> = (0..n).map_while(|i| unsafe { PropVariantGetInt32Elem(&v, i) }.ok()).collect();
    Valores::novo(sinais, &nums)
}
fn escreve(p: &IWiaPropertyStorage, v: &[(u32, i32)]) -> windows::core::Result<()> {
    let ids: Vec<PROPSPEC> = v.iter().map(|(id, _)| qual(*id)).collect();
    let vals: Vec<PROPVARIANT> = v.iter().map(|(_, n)| PROPVARIANT::from(*n)).collect();
    unsafe { p.WriteMultiple(v.len() as u32, ids.as_ptr(), vals.as_ptr(), WIA_IPA_FIRST) }
}

// ------------------------------------------------------------ itens

fn raiz(id: &str) -> R<IWiaItem2> {
    unsafe { gerente()?.CreateDevice(0, &BSTR::from(id)) }.map_err(falha)
}
fn origem_do_item(i: &IWiaItem2) -> Option<Origem> {
    match unsafe { i.GetItemCategory() }.ok()? {
        WIA_CATEGORY_FLATBED => Some(Origem::Mesa),
        WIA_CATEGORY_FEEDER => Some(Origem::Alimentador),
        WIA_CATEGORY_AUTO => Some(Origem::Automatica),
        _ => None,
    }
}
fn itens(raiz: &IWiaItem2) -> R<Vec<(Origem, IWiaItem2)>> {
    let e = unsafe { raiz.EnumChildItems(None) }.map_err(falha)?;
    let mut v: Vec<(Origem, IWiaItem2)> = vec![];
    for _ in 0..64 {
        let (mut i, mut n) = (None, 0);
        unsafe { e.Next(1, &mut i, &mut n) }.map_err(falha)?;
        let Some(i) = i else { break };
        if let Some(o) = origem_do_item(&i)
            && !v.iter().any(|(x, _)| *x == o)
        {
            v.push((o, i));
        }
    }
    v.sort_by_key(|(o, _)| *o as u8);
    Ok(v)
}

/// Largura e altura máximas em polegadas.
fn maximo(p: &IWiaPropertyStorage) -> Option<(f32, f32)> {
    let mil = |id| le_num(p, id).filter(|v| (100..=200_000).contains(v)).map(|v| v as f32 / 1000.);
    if let (Some(w), Some(h)) = (mil(WIA_IPS_MAX_HORIZONTAL_SIZE), mil(WIA_IPS_MAX_VERTICAL_SIZE)) {
        return Some((w, h));
    }
    // Drivers que não informam: a maior extensão aceita na resolução de agora.
    let lado = |ext, res| match (aceitos(p, ext), le_num(p, res)) {
        (Valores::Faixa { max, .. }, Some(r)) if max > 0 && r > 0 => Some(max as f32 / r as f32),
        _ => None,
    };
    Some((lado(WIA_IPS_XEXTENT, WIA_IPS_XRES)?, lado(WIA_IPS_YEXTENT, WIA_IPS_YRES)?)).filter(|(w, h)| (0.1..200.).contains(w) && (0.1..200.).contains(h))
}

fn fonte(origem: Origem, i: &IWiaItem2) -> R<Fonte> {
    let p: IWiaPropertyStorage = i.cast().map_err(falha)?;
    let maximo = maximo(&p);
    let modos = aceitos(&p, WIA_IPA_DATATYPE);
    let alimentador = origem == Origem::Alimentador;
    Ok(Fonte {
        origem,
        modos: ModoCor::TODOS.into_iter().filter(|m| modos.aceita(m.wia())).collect(),
        dpis: resolucoes(&aceitos(&p, WIA_IPS_XRES), &aceitos(&p, WIA_IPS_YRES)),
        brilho: Faixa::de(&aceitos(&p, WIA_IPS_BRIGHTNESS)),
        contraste: Faixa::de(&aceitos(&p, WIA_IPS_CONTRAST)),
        papeis: if alimentador { papeis(&aceitos(&p, WIA_IPS_PAGE_SIZE), maximo) } else { vec![] },
        duplex: alimentador && matches!(aceitos(&p, WIA_IPS_DOCUMENT_HANDLING_SELECT), Valores::Sinais(s) if s & DUPLEX as i32 != 0),
        maximo,
    })
}

/// Passa as escolhas para o aparelho. Opção que ele recusa por conta própria não impede a
/// digitalização, menos as que mudariam o resultado sem a pessoa saber (cor, resolução, área).
fn ajusta(i: &IWiaItem2, p: &Pedido) -> R<()> {
    let s: IWiaPropertyStorage = i.cast().map_err(falha)?;
    let recusou = |o: &str| {
        let o = o.to_string();
        move |e: windows::core::Error| Falha::nova(&format!("O scanner não aceitou {o}"), &format!("Escolha outro valor e tente de novo. {} ({:#010x})", e.message(), e.code().0))
    };
    unsafe {
        let bmp = InitPropVariantFromCLSID(&WiaImgFmt_BMP).map_err(falha)?;
        s.WriteMultiple(1, &qual(WIA_IPA_FORMAT), &bmp, WIA_IPA_FIRST).map_err(recusou("o formato da imagem"))?;
    }
    let _ = escreve(&s, &[(WIA_IPA_COMPRESSION, WIA_COMPRESSION_NONE as i32)]);
    if p.origem == Origem::Alimentador {
        let _ = escreve(&s, &[(WIA_IPS_PAGES, p.uma as i32)]); // 0 = todas as folhas
        let lados = aceitos(&s, WIA_IPS_DOCUMENT_HANDLING_SELECT);
        if p.duplex {
            escreve(&s, &[(WIA_IPS_DOCUMENT_HANDLING_SELECT, DUPLEX as i32)]).map_err(recusou("frente e verso"))?;
        } else if lados.aceita(FRONT_ONLY as i32) {
            let _ = escreve(&s, &[(WIA_IPS_DOCUMENT_HANDLING_SELECT, FRONT_ONLY as i32)]);
        }
    }
    if let Some(m) = p.modo {
        escreve(&s, &[(WIA_IPA_DATATYPE, m.wia())]).map_err(recusou("o modo de cor"))?;
    }
    if let Some(d) = p.dpi {
        escreve(&s, &[(WIA_IPS_XRES, d), (WIA_IPS_YRES, d)]).map_err(recusou("a resolução"))?;
    }
    for (id, v) in [(WIA_IPS_BRIGHTNESS, p.brilho), (WIA_IPS_CONTRAST, p.contraste)] {
        if let Some(v) = v {
            let _ = escreve(&s, &[(id, v)]);
        }
    }
    if p.origem != Origem::Automatica {
        let _ = escreve(&s, &[(WIA_IPS_PREVIEW, if p.previa { WIA_PREVIEW_SCAN } else { WIA_FINAL_SCAN } as i32)]);
    }
    let area = match (&p.papel, p.area) {
        (Some(Papel { codigo: Some(c), .. }), _) => {
            escreve(&s, &[(WIA_IPS_PAGE_SIZE, *c)]).map_err(recusou("o tamanho do papel"))?;
            None
        }
        (Some(q), _) => {
            let max = maximo(&s).unwrap_or((q.w / 25.4, q.h / 25.4));
            let (w, h) = ((q.w / 25.4).min(max.0), (q.h / 25.4).min(max.1));
            // De que lado a folha encosta no alimentador: 0 esquerda, 1 centro, 2 direita.
            let folga = max.0 - w;
            let x = match raiz_de(i).and_then(|r| le_num(&r, WIA_IPS_SHEET_FEEDER_REGISTRATION)) {
                Some(1) => folga / 2.,
                Some(2) => folga,
                _ => 0.,
            };
            Some([x, 0., w, h])
        }
        (None, a) => a,
    };
    if let (Some([x, y, w, h]), Some(d)) = (area, p.dpi) {
        let d = d as f32;
        let (x, y, w, h) = ((x * d).round() as i32, (y * d).round() as i32, (w * d).round() as i32, (h * d).round() as i32);
        let quatro = [(WIA_IPS_XPOS, x), (WIA_IPS_YPOS, y), (WIA_IPS_XEXTENT, w), (WIA_IPS_YEXTENT, h)];
        // Juntas; se o driver não aceitar, zera a posição e escreve em partes, dentro do que ele aceita.
        if escreve(&s, &quatro).is_err() {
            let _ = escreve(&s, &[(WIA_IPS_XPOS, 0), (WIA_IPS_YPOS, 0)]);
            for (ext, v, pos, onde) in [(WIA_IPS_XEXTENT, w, WIA_IPS_XPOS, x), (WIA_IPS_YEXTENT, h, WIA_IPS_YPOS, y)] {
                let v = aceitos(&s, ext).perto(v).unwrap_or(v);
                escreve(&s, &[(ext, v)]).map_err(recusou("a área escolhida"))?;
                let onde = aceitos(&s, pos).perto(onde).unwrap_or(onde);
                escreve(&s, &[(pos, onde)]).map_err(recusou("a área escolhida"))?;
            }
        }
    }
    Ok(())
}
fn raiz_de(i: &IWiaItem2) -> Option<IWiaPropertyStorage> {
    unsafe { i.GetRootItem() }.ok()?.cast().ok()
}

// ------------------------------------------------------------ transferência

/// Recebe as folhas. O serviço do WIA chama isto de outras threads.
#[implement(IWiaTransferCallback)]
struct Recebe {
    pasta: PathBuf,
    parada: Parada,
    sinal: Sinal,
    estado: Mutex<Estado>,
}
#[derive(Default)]
struct Estado {
    /// O arquivo que o driver está escrevendo.
    atual: Option<(IStream, PathBuf)>,
    folhas: u32,
    entregues: u32,
    erro: Option<HRESULT>,
}
impl Drop for Estado {
    fn drop(&mut self) {
        // Folha que parou no meio: o arquivo é do app e não serve.
        if let Some((s, p)) = self.atual.take() {
            drop(s);
            let _ = std::fs::remove_file(p);
        }
    }
}
fn trava(m: &Mutex<Estado>) -> std::sync::MutexGuard<'_, Estado> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
/// A folha atual acabou: descarrega no disco e passa adiante.
fn entrega(estado: &Mutex<Estado>, sinal: &Sinal) {
    let pronta = {
        let mut e = trava(estado);
        let Some((s, p)) = e.atual.take() else { return };
        let _ = unsafe { s.Commit(STGC_DEFAULT) };
        drop(s);
        // Alguns drivers abrem uma folha a mais antes de avisar que o papel acabou.
        if std::fs::metadata(&p).map_or(0, |m| m.len()) <= 54 {
            let _ = std::fs::remove_file(&p);
            return;
        }
        e.entregues += 1;
        p
    };
    sinal(Evento::Folha(pronta));
}

impl IWiaTransferCallback_Impl for Recebe_Impl {
    fn TransferCallback(&self, _: i32, p: *const WiaTransferParams) -> windows::core::Result<()> {
        if self.parada.parou() {
            // S_FALSE pede ao serviço para parar.
            return Err(windows::core::Error::from_hresult(S_FALSE));
        }
        let Some(p) = (unsafe { p.as_ref() }) else { return Ok(()) };
        match p.lMessage as u32 {
            WIA_TRANSFER_MSG_STATUS => {
                let n = trava(&self.estado).folhas.max(1);
                (self.sinal)(Evento::Anda(n, p.lPercentComplete.clamp(0, 100) as f32 / 100.));
            }
            WIA_TRANSFER_MSG_END_OF_STREAM => entrega(&self.estado, &self.sinal),
            WIA_TRANSFER_MSG_DEVICE_STATUS => match p.hrErrorStatus {
                WIA_STATUS_WARMING_UP => (self.sinal)(Evento::Estado("Aquecendo o scanner")),
                WIA_STATUS_CALIBRATING => (self.sinal)(Evento::Estado("Calibrando o scanner")),
                WIA_STATUS_RESERVING_NETWORK_DEVICE => (self.sinal)(Evento::Estado("Reservando o scanner da rede")),
                e if e.is_err() => {
                    trava(&self.estado).erro = Some(e);
                    return Err(e.into());
                }
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }

    fn GetNextStream(&self, _: i32, _: &BSTR, _: &BSTR) -> windows::core::Result<IStream> {
        if self.parada.parou() {
            return Err(E_ABORT.into());
        }
        // Drivers que não avisam o fim da folha: a próxima já diz que a anterior acabou.
        entrega(&self.estado, &self.sinal);
        let mut e = trava(&self.estado);
        e.folhas += 1;
        let p = self.pasta.join(format!("folha-{}-{}.bmp", std::process::id(), e.folhas));
        let modo = STGM_CREATE | STGM_READWRITE | STGM_SHARE_DENY_WRITE;
        let s = unsafe { SHCreateStreamOnFileEx(&HSTRING::from(p.as_path()), modo.0, 0x80, true, None) }?;
        e.atual = Some((s.clone(), p));
        let n = e.folhas;
        drop(e);
        (self.sinal)(Evento::Anda(n, 0.));
        Ok(s)
    }
}

impl Aparelho for Wia {
    fn lista(&self) -> R<Vec<Achado>> {
        let _com = ComLivre::novo();
        let e = match unsafe { gerente()?.EnumDeviceInfo(WIA_DEVINFO_ENUM_LOCAL as i32) } {
            Ok(e) => e,
            Err(e) if e.code() == WIA_S_NO_DEVICE_AVAILABLE => return Ok(vec![]),
            Err(e) => return Err(falha(e)),
        };
        let mut v = vec![];
        for _ in 0..64 {
            let (mut p, mut n) = (None, 0);
            unsafe { e.Next(1, &mut p, &mut n) }.map_err(falha)?;
            let Some(p) = p else { break };
            // O tipo fica na metade de cima; 1 = scanner (2 é câmera).
            if le_num(&p, WIA_DIP_DEV_TYPE).map(|t| t >> 16 & 0xFFFF) != Some(1) {
                continue;
            }
            if let Some(id) = le_texto(&p, WIA_DIP_DEV_ID) {
                let nome = le_texto(&p, WIA_DIP_DEV_NAME).or_else(|| le_texto(&p, WIA_DIP_DEV_DESC)).unwrap_or_else(|| "Scanner".into());
                v.push(Achado { id, nome });
            }
        }
        Ok(v)
    }

    fn fontes(&self, id: &str) -> R<Vec<Fonte>> {
        let _com = ComLivre::novo();
        let v = itens(&raiz(id)?)?.iter().map(|(o, i)| fonte(*o, i)).collect::<R<Vec<_>>>()?;
        if v.is_empty() {
            return Err(Falha::nova("Este aparelho não oferece digitalização", "Ele não informou mesa nem alimentador. Confira o driver do fabricante."));
        }
        Ok(v)
    }

    fn digitaliza(&self, p: &Pedido, pasta: &Path, parada: &Parada, sinal: &Sinal) -> R<()> {
        let _com = ComLivre::novo();
        // Precisa viver até o fim: soltar a raiz solta o aparelho.
        let raiz = raiz(&p.aparelho)?;
        let item = itens(&raiz)?.into_iter().find(|(o, _)| *o == p.origem).map(|(_, i)| i);
        let item = item.ok_or_else(|| Falha::nova("O scanner não tem mais essa origem", "Procure os aparelhos de novo."))?;
        ajusta(&item, p)?;
        if parada.parou() {
            return Err(Falha::cancelada());
        }
        let t: IWiaTransfer = item.cast().map_err(falha)?;
        let recebe = windows::core::ComObject::new(Recebe { pasta: pasta.to_path_buf(), parada: parada.clone(), sinal: sinal.clone(), estado: Mutex::default() });
        let volta: IWiaTransferCallback = recebe.to_interface();
        let acabou = AtomicBool::new(false);
        let agil = windows::core::AgileReference::new(&t).map_err(falha)?;
        let r = std::thread::scope(|s| {
            // Cancelar mesmo que o driver esteja calado, sem mandar notícia.
            s.spawn(|| {
                let _com = ComLivre::novo();
                while !acabou.load(Ordering::Relaxed) {
                    if parada.parou() {
                        if let Ok(t) = agil.resolve() {
                            let _ = unsafe { t.Cancel() };
                        }
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(80));
                }
            });
            let r = unsafe { t.Download(0, &volta) };
            acabou.store(true, Ordering::Relaxed);
            r
        });
        if r.is_ok() && !parada.parou() {
            entrega(&recebe.estado, sinal);
        }
        let (entregues, erro) = {
            let mut e = trava(&recebe.estado);
            // A sobra da folha pela metade sai agora, não quando o serviço soltar o objeto.
            if let Some((s, p)) = e.atual.take() {
                drop(s);
                let _ = std::fs::remove_file(p);
            }
            (e.entregues, e.erro)
        };
        if parada.parou() {
            return Err(Falha::cancelada());
        }
        fim(r.err().map(|e| (e.code(), e.message())), erro, entregues, p.origem)
    }
}

/// Decide como terminou. No alimentador "sem papel" depois de alguma folha é o fim normal.
fn fim(erro: Option<(HRESULT, String)>, do_aparelho: Option<HRESULT>, entregues: u32, origem: Origem) -> R<()> {
    let codigo = do_aparelho.filter(|c| c.is_err()).or(erro.as_ref().map(|e| e.0)).map(|c| c.0 as u32);
    match codigo {
        Some(SEM_PAPEL) if entregues > 0 => Ok(()),
        Some(c) => Err(Falha::do_codigo(c, &erro.map(|e| e.1).unwrap_or_default())),
        None if entregues == 0 && origem == Origem::Alimentador => Err(Falha::do_codigo(SEM_PAPEL, "")),
        None if entregues == 0 => Err(Falha::nova("O scanner terminou sem mandar a imagem", "Tente de novo. Se continuar, desligue e ligue o aparelho.")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn em_teste_nenhum_aparelho_e_tocado() {
        assert!(protegido());
        for f in [Wia.lista().unwrap_err(), Wia.fontes("x").unwrap_err()] {
            assert_eq!(f.titulo, "Modo de teste");
        }
    }

    #[test]
    fn como_termina() {
        let e = |c: HRESULT| Some((c, "x".to_string()));
        assert!(fim(None, None, 1, Origem::Mesa).is_ok());
        assert!(fim(e(WIA_ERROR_PAPER_EMPTY), None, 3, Origem::Alimentador).is_ok());
        assert!(fim(e(WIA_ERROR_PAPER_EMPTY), None, 0, Origem::Alimentador).unwrap_err().titulo.contains("sem papel"));
        assert!(fim(None, None, 0, Origem::Alimentador).unwrap_err().titulo.contains("sem papel"));
        assert!(fim(None, None, 0, Origem::Mesa).is_err());
        // o motivo dado pelo aparelho vale mais que o erro geral
        assert!(fim(e(E_ABORT), Some(WIA_ERROR_PAPER_JAM), 2, Origem::Alimentador).unwrap_err().titulo.contains("prendeu"));
    }

    /// O objeto que recebe as folhas, chamado como o serviço faria (sem serviço nenhum).
    #[test]
    fn recebe_as_folhas_em_arquivos() {
        let _com = ComLivre::novo();
        let d = crate::teste::pasta("recebe");
        let vistos = Arc::new(Mutex::new(vec![]));
        let v = vistos.clone();
        let sinal: Sinal = Arc::new(move |e| {
            v.lock().unwrap().push(match e {
                Evento::Anda(n, p) => format!("{n}:{p}"),
                Evento::Estado(s) => s.into(),
                Evento::Folha(p) => format!("{} bytes", std::fs::read(p).unwrap().len()),
            })
        });
        let parada = Parada::default();
        let o = windows::core::ComObject::new(Recebe { pasta: d.clone(), parada: parada.clone(), sinal, estado: Mutex::default() });
        let c: IWiaTransferCallback = o.to_interface();
        let msg = |m: u32, pct: i32, e: HRESULT| unsafe {
            c.TransferCallback(0, &WiaTransferParams { lMessage: m as i32, lPercentComplete: pct, ulTransferredBytes: 0, hrErrorStatus: e })
        };
        let ok = HRESULT(0);
        let folha = |n: usize| unsafe {
            let s = c.GetNextStream(0, &BSTR::new(), &BSTR::new()).unwrap();
            let b = vec![7u8; n];
            assert!(s.Write(b.as_ptr() as *const _, n as u32, None).is_ok());
            s
        };
        msg(WIA_TRANSFER_MSG_DEVICE_STATUS, 0, WIA_STATUS_WARMING_UP).unwrap();
        let s = folha(1000);
        msg(WIA_TRANSFER_MSG_STATUS, 50, ok).unwrap();
        drop(s);
        msg(WIA_TRANSFER_MSG_END_OF_STREAM, 100, ok).unwrap();
        // esta não avisa o fim: a próxima entrega
        drop(folha(200));
        // e esta veio vazia: some
        drop(folha(0));
        msg(WIA_TRANSFER_MSG_END_OF_STREAM, 0, ok).unwrap();
        assert_eq!(*vistos.lock().unwrap(), ["Aquecendo o scanner", "1:0", "1:0.5", "1000 bytes", "2:0", "200 bytes", "3:0"]);
        assert_eq!(msg(WIA_TRANSFER_MSG_DEVICE_STATUS, 0, WIA_ERROR_COVER_OPEN).unwrap_err().code(), WIA_ERROR_COVER_OPEN);
        assert_eq!(trava(&o.estado).erro, Some(WIA_ERROR_COVER_OPEN));
        // cancelar
        drop(folha(300));
        parada.para();
        let cru = unsafe { (Interface::vtable(&c).TransferCallback)(Interface::as_raw(&c), 0, std::ptr::null()) };
        assert_eq!(cru, S_FALSE);
        assert!(unsafe { c.GetNextStream(0, &BSTR::new(), &BSTR::new()) }.is_err());
        // a folha pela metade é apagada quando o objeto acaba
        assert!(d.join(format!("folha-{}-4.bmp", std::process::id())).exists());
        drop(c);
        drop(o);
        assert!(!d.join(format!("folha-{}-4.bmp", std::process::id())).exists());
    }
}
