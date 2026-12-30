//! Ajustes que o próprio aparelho oferece (brilho, exposição, foco, zoom...), pelas interfaces
//! padrão do Windows: `IAMVideoProcAmp`, `IAMCameraControl` e, para a rede elétrica, `IKsControl`.
//! Só aparece na tela o que o aparelho informar.

use serde::{Deserialize, Serialize};
use windows::Win32::Media::DirectShow::*;
use windows::Win32::Media::KernelStreaming::*;
use windows::Win32::Media::MediaFoundation::IMFMediaSource;
use windows::core::Interface;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Familia {
    Imagem,
    Lente,
    Energia,
}

/// Identificador guardado nos ajustes, nome na tela, família e número da propriedade.
const LISTA: [(&str, &str, Familia, i32); 14] = [
    ("exposicao", "Exposição", Familia::Lente, CameraControl_Exposure.0),
    ("ganho", "Sensibilidade (ganho/ISO)", Familia::Imagem, VideoProcAmp_Gain.0),
    ("branco", "Balanço de branco", Familia::Imagem, VideoProcAmp_WhiteBalance.0),
    ("foco", "Foco", Familia::Lente, CameraControl_Focus.0),
    ("brilho", "Brilho", Familia::Imagem, VideoProcAmp_Brightness.0),
    ("contraste", "Contraste", Familia::Imagem, VideoProcAmp_Contrast.0),
    ("saturacao", "Saturação", Familia::Imagem, VideoProcAmp_Saturation.0),
    ("nitidez", "Nitidez", Familia::Imagem, VideoProcAmp_Sharpness.0),
    ("gama", "Gama", Familia::Imagem, VideoProcAmp_Gamma.0),
    ("matiz", "Matiz", Familia::Imagem, VideoProcAmp_Hue.0),
    ("contraluz", "Compensar contraluz", Familia::Imagem, VideoProcAmp_BacklightCompensation.0),
    ("iris", "Íris", Familia::Lente, CameraControl_Iris.0),
    (ZOOM, "Zoom", Familia::Lente, CameraControl_Zoom.0),
    (CINTILACAO, "Redução de cintilação", Familia::Energia, KSPROPERTY_VIDEOPROCAMP_POWERLINE_FREQUENCY.0),
];

pub const ZOOM: &str = "zoom";
pub const CINTILACAO: &str = "cintilacao";
pub const EXPOSICAO: &str = "exposicao";

/// Valor escolhido, como fica nos ajustes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guardado {
    pub valor: i32,
    #[serde(default)]
    pub auto: bool,
}

/// Um ajuste que o aparelho tem, com a faixa que ele informou.
#[derive(Clone, Debug, PartialEq)]
pub struct Controle {
    pub id: &'static str,
    pub min: i32,
    pub max: i32,
    pub passo: i32,
    pub padrao: i32,
    pub valor: i32,
    pub auto: bool,
    pub tem_auto: bool,
    pub tem_manual: bool,
}

impl Controle {
    pub fn nome(&self) -> &'static str {
        LISTA.iter().find(|l| l.0 == self.id).map_or("", |l| l.1)
    }

    /// Valor dentro da faixa e múltiplo do passo.
    pub fn ajustado(&self, v: i32) -> i32 {
        let p = self.passo.max(1) as i64;
        let v = v.clamp(self.min, self.max) as i64 - self.min as i64;
        (self.min as i64 + (v + p / 2) / p * p).min(self.max as i64) as i32
    }

    pub fn texto(&self) -> String {
        if self.auto {
            return "auto".into();
        }
        match self.id {
            // O Windows conta a exposição em potências de 2 de segundo.
            EXPOSICAO if (-20..=6).contains(&self.valor) => {
                if self.valor < 0 {
                    format!("1/{} s", 1u32 << -self.valor)
                } else {
                    format!("{} s", 1u32 << self.valor)
                }
            }
            "branco" if self.valor >= 1000 => format!("{} K", self.valor),
            _ => self.valor.to_string(),
        }
    }

    pub fn guardado(&self) -> Guardado {
        Guardado { valor: self.valor, auto: self.auto }
    }

    pub fn de_fabrica(&self) -> Guardado {
        Guardado { valor: self.padrao, auto: self.tem_auto }
    }
}

/// Opções da redução de cintilação, na ordem da propriedade do Windows.
pub fn opcoes_cintilacao(c: &Controle) -> Vec<(i32, &'static str)> {
    [(0, "Desligada"), (1, "50 Hz"), (2, "60 Hz"), (3, "Automática")]
        .into_iter()
        .filter(|(v, _)| (c.min..=c.max).contains(v))
        .collect()
}

/// As interfaces de ajuste de uma câmera aberta.
pub struct Aparelho {
    imagem: Option<IAMVideoProcAmp>,
    lente: Option<IAMCameraControl>,
    ks: Option<IKsControl>,
}

const AUTO: i32 = 1;
const MANUAL: i32 = 2;

impl Aparelho {
    pub fn novo(fonte: &IMFMediaSource) -> Self {
        Aparelho { imagem: fonte.cast().ok(), lente: fonte.cast().ok(), ks: fonte.cast().ok() }
    }

    fn energia(&self, pedido: u32, valor: i32) -> Option<KSPROPERTY_VIDEOPROCAMP_S> {
        let ks = self.ks.as_ref()?;
        let mut p = KSPROPERTY_VIDEOPROCAMP_S::default();
        p.Property.Anonymous.Anonymous = KSIDENTIFIER_0_0 {
            Set: PROPSETID_VIDCAP_VIDEOPROCAMP,
            Id: KSPROPERTY_VIDEOPROCAMP_POWERLINE_FREQUENCY.0 as u32,
            Flags: pedido,
        };
        p.Value = valor;
        p.Flags = MANUAL as u32;
        let tam = size_of::<KSPROPERTY_VIDEOPROCAMP_S>() as u32;
        let mut veio = 0;
        // A estrutura é lida e escrita no lugar, como manda a documentação da propriedade.
        unsafe {
            let dados = (&raw mut p).cast::<core::ffi::c_void>();
            ks.KsProperty(dados.cast::<KSIDENTIFIER>(), tam, dados, tam, &mut veio).ok()?;
        }
        Some(p)
    }

    /// Lê todos os ajustes que respondem com uma faixa que faz sentido.
    pub fn listar(&self) -> Vec<Controle> {
        LISTA
            .iter()
            .filter_map(|&(id, _, familia, prop)| {
                let (mut min, mut max, mut passo, mut padrao, mut caps) = (0, 0, 0, 0, 0);
                let (mut valor, mut como) = (0, 0);
                unsafe {
                    match familia {
                        Familia::Imagem => {
                            let i = self.imagem.as_ref()?;
                            i.GetRange(prop, &mut min, &mut max, &mut passo, &mut padrao, &mut caps).ok()?;
                            i.Get(prop, &mut valor, &mut como).ok()?;
                        }
                        Familia::Lente => {
                            let i = self.lente.as_ref()?;
                            i.GetRange(prop, &mut min, &mut max, &mut passo, &mut padrao, &mut caps).ok()?;
                            i.Get(prop, &mut valor, &mut como).ok()?;
                        }
                        Familia::Energia => {
                            valor = self.energia(KSPROPERTY_TYPE_GET, 0)?.Value;
                            // Nem todo aparelho aceita "automática" (3): só oferece se já estiver nela.
                            (min, max, passo, padrao, caps, como) = (0, valor.max(2), 1, valor, MANUAL, MANUAL);
                        }
                    }
                }
                (max > min).then_some(Controle {
                    id,
                    min,
                    max,
                    passo: passo.max(1),
                    padrao: padrao.clamp(min, max),
                    valor: valor.clamp(min, max),
                    auto: como & AUTO != 0,
                    tem_auto: caps & AUTO != 0,
                    tem_manual: caps & MANUAL != 0,
                })
            })
            .collect()
    }

    pub fn definir(&self, id: &str, g: Guardado) -> Result<(), String> {
        let (.., familia, prop) = *LISTA.iter().find(|l| l.0 == id).ok_or("ajuste desconhecido")?;
        let como = if g.auto { AUTO } else { MANUAL };
        let r = unsafe {
            match familia {
                Familia::Imagem => self.imagem.as_ref().map(|i| i.Set(prop, g.valor, como)),
                Familia::Lente => self.lente.as_ref().map(|i| i.Set(prop, g.valor, como)),
                Familia::Energia => return self.energia(KSPROPERTY_TYPE_SET, g.valor).map(|_| ()).ok_or("recusado".into()),
            }
        };
        match r {
            Some(Ok(())) => Ok(()),
            _ => Err("a câmera recusou".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: &'static str, min: i32, max: i32, passo: i32, valor: i32) -> Controle {
        Controle { id, min, max, passo, padrao: min, valor, auto: false, tem_auto: true, tem_manual: true }
    }

    #[test]
    fn arredonda_ao_passo_e_mostra_a_unidade() {
        let b = c("branco", 2800, 6500, 100, 4650);
        assert_eq!(b.ajustado(4649), 4600);
        assert_eq!(b.ajustado(4650), 4700);
        assert_eq!((b.ajustado(-5), b.ajustado(99999)), (2800, 6500));
        assert_eq!(b.texto(), "4650 K");
        assert_eq!(c(EXPOSICAO, -11, 1, 1, -5).texto(), "1/32 s");
        assert_eq!(c(EXPOSICAO, -11, 1, 1, 1).texto(), "2 s");
        assert_eq!(c(EXPOSICAO, i32::MIN, i32::MAX, 1, i32::MIN).texto(), i32::MIN.to_string());
        assert_eq!(c("brilho", i32::MIN, i32::MAX, 1, 0).ajustado(7), 7);
        assert_eq!(Controle { auto: true, ..b }.texto(), "auto");
    }

    #[test]
    fn opcoes_de_cintilacao_respeitam_a_faixa() {
        assert_eq!(opcoes_cintilacao(&c(CINTILACAO, 0, 2, 1, 2)).len(), 3);
        assert_eq!(opcoes_cintilacao(&c(CINTILACAO, 0, 3, 1, 3)).last().unwrap().1, "Automática");
    }

    #[test]
    fn guardado_antigo_sem_auto_abre() {
        assert_eq!(serde_json::from_str::<Guardado>(r#"{"valor":3}"#).unwrap(), Guardado { valor: 3, auto: false });
    }
}
