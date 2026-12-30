//! Boot assinado (spec B03): a chave do dono no firmware, e a conferência do que o boot carrega.

use crate::uefi::*;
use crate::{conferir, Boot, Falha};
use basculante_comum::assinatura::{self, TAMANHO};
use core::ffi::c_void;
use core::fmt::Write;
use core::ptr::null_mut;

/// Módulo da chave que assina o kernel e o resto. Vazio: este boot não confere nada.
const CHAVE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/chave.bin"));
const DO_DONO: &str = "\\bascula\\dono.var";

/// Gravada, vista no boot e no sistema, e protegida por assinatura com hora.
const ATRIBUTOS: u32 = 0x27;

impl Boot {
    /// Variável de um byte do firmware; zero se não existe.
    fn marca(&self, nome: &[u16]) -> u8 {
        let (mut v, mut n) = (0u8, 1);
        // SAFETY: nome terminado em zero e lugar para o byte que dissemos ter.
        let s = unsafe {
            ((*(*self.sistema).execucao).ler_variavel)(
                nome.as_ptr(), &GLOBAL, null_mut(), &mut n, (&raw mut v).cast::<c_void>(),
            )
        };
        if s == 0 { v } else { 0 }
    }

    pub fn mostrar_seguranca(&mut self) {
        let ligado = self.marca(&SECURE_BOOT) == 1;
        let confere = if CHAVE.is_empty() { "não" } else { "sim" };
        let _ = writeln!(self, "Secure Boot: {}. Arquivos assinados: {confere}", if ligado { "ligado" } else { "desligado" });
    }

    /// Arquivo que decide o que vai rodar. Se este boot tem chave, só vale com a assinatura, que
    /// fica ao lado, com o mesmo nome e final `.sig`.
    pub fn confiavel(&self, raiz: *mut Arquivo, caminho: &str) -> Result<&'static [u8], Falha> {
        let dados = self.arquivo(raiz, caminho)?;
        if CHAVE.is_empty() {
            return Ok(dados);
        }
        let chave = CHAVE.first_chunk::<TAMANHO>().ok_or(Falha("chave do boot estragada", 0))?;
        let mut nome = [0u8; 256];
        let base = caminho.rfind('.').map_or(caminho, |p| &caminho[..p]);
        let n = base.len() + 4;
        if n > nome.len() {
            return Err(Falha("caminho longo demais", 0));
        }
        nome[..base.len()].copy_from_slice(base.as_bytes());
        nome[base.len()..n].copy_from_slice(b".sig");
        let nome = core::str::from_utf8(&nome[..n]).map_err(|_| Falha("caminho inválido", 0))?;
        let sig = self.arquivo(raiz, nome).map_err(|f| Falha("arquivo sem assinatura", f.1))?;
        let certa = sig.try_into().is_ok_and(|s: &[u8; TAMANHO]| {
            assinatura::conferir(chave, &assinatura::resumo_de_boot(caminho, dados), s)
        });
        if certa { Ok(dados) } else { Err(Falha("assinatura errada", 0)) }
    }

    /// Se o firmware espera uma chave e a do dono está no disco, oferece gravá-la. É a pessoa
    /// quem decide: isto muda o computador, não o disco.
    pub fn oferecer_chave(&mut self, raiz: *mut Arquivo) -> Result<(), Falha> {
        if self.marca(&SETUP_MODE) != 1 {
            return Ok(());
        }
        let Ok(valor) = self.arquivo(raiz, DO_DONO) else { return Ok(()) };
        let _ = writeln!(self, "O computador aceita uma chave nova. S grava a do disco; em 10 s, segue sem gravar.");
        for _ in 0..200 {
            match self.tecla() {
                Some(0x53 | 0x73) => return self.gravar_chave(valor),
                Some(_) => return Ok(()),
                None => {}
            }
            // SAFETY: só espera.
            unsafe { (self.servicos().esperar)(50_000) };
        }
        Ok(())
    }

    fn gravar_chave(&mut self, valor: &[u8]) -> Result<(), Falha> {
        // PK por último: com ela o firmware passa a exigir assinatura para mudar as outras.
        let nomes: [(&[u16], &Guid); 3] = [(&DB, &BANCO_DE_IMAGENS), (&KEK, &GLOBAL), (&PK, &GLOBAL)];
        for (nome, de) in nomes {
            // SAFETY: nome terminado em zero, e o firmware só lê o valor.
            let s = unsafe {
                ((*(*self.sistema).execucao).gravar_variavel)(
                    nome.as_ptr(), de, ATRIBUTOS, valor.len(), valor.as_ptr().cast(),
                )
            };
            conferir(s, "o firmware recusou a chave")?;
        }
        let _ = writeln!(self, "Chave gravada. O computador só vai iniciar programas assinados por ela.");
        // SAFETY: reinício comum; nada foi deixado pela metade.
        unsafe { ((*(*self.sistema).execucao).reiniciar)(0, 0, 0, null_mut()) }
    }
}

const fn largo<const N: usize>(t: &[u8; N]) -> [u16; N] {
    let mut r = [0; N];
    let mut i = 0;
    while i < N {
        r[i] = t[i] as u16;
        i += 1;
    }
    r
}

const SECURE_BOOT: [u16; 11] = largo(b"SecureBoot\0");
const SETUP_MODE: [u16; 10] = largo(b"SetupMode\0");
const DB: [u16; 3] = largo(b"db\0");
const KEK: [u16; 4] = largo(b"KEK\0");
const PK: [u16; 3] = largo(b"PK\0");
