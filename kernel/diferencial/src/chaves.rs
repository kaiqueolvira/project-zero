//! Compara a segurança das chaves do registro com a do Windows.
//!
//! O que uma chave nova herda vem de `CreatePrivateObjectSecurityEx`, que faz a conta sem criar nada
//! (um registro particular não aceita trocar descritores). Do registro de verdade as chaves só são
//! abertas e lidas: nada é gravado, criado nem excluído.

use crate::donos::{descritor_cru, resposta, usar};
use crate::seguranca::{fichas, Sorte, H};
use basculante_comum::seguranca::*;
use std::ptr::{null, null_mut};

#[allow(clashing_extern_declarations)]
#[link(name = "advapi32")]
extern "system" {
    fn CreatePrivateObjectSecurityEx(mae: *const u8, dado: *const u8, novo: *mut *mut u8, tipo: *const u8, pasta: i32, sinais: u32, ficha: H, mapa: *const u32) -> i32;
    fn DestroyPrivateObjectSecurity(d: *mut *mut u8) -> i32;
    fn RegOpenKeyExW(h: H, n: *const u16, opcoes: u32, acesso: u32, r: *mut H) -> u32;
    fn RegEnumKeyExW(h: H, i: u32, n: *mut u16, t: *mut u32, x: *const u32, c: *mut u16, tc: *mut u32, hora: *mut u64) -> u32;
    fn RegGetKeySecurity(h: H, partes: u32, b: *mut u8, n: *mut u32) -> u32;
    fn RegCloseKey(h: H) -> u32;
    fn GetSecurityDescriptorLength(d: *const u8) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetLastError() -> u32;
}

const TUDO: u32 = 0xf_003f;
/// `HKEY_LOCAL_MACHINE` e `HKEY_USERS`.
const RAIZES: [usize; 2] = [0xffff_ffff_8000_0002, 0xffff_ffff_8000_0003];

pub fn rodar(total: u64, semente: u64) -> bool {
    let mut s = Sorte((semente * 0x9e37_79b9_7f4a_7c15) | 1);
    let fichas = fichas(&mut s);
    // Os dois lados sempre rodam, para a saída mostrar tudo.
    heranca(&mut s, &fichas, total) & de_verdade(&mut s, &fichas, total / 20)
}

fn ver(d: &Descritor, eu: &Ficha) -> String {
    let sid = |x: &Sid| format!("{}-{:x?}{}", x.bytes()[7], &x.bytes()[8..x.bytes().len().min(12)], if *x == eu.usuario { "(eu)" } else { "" });
    let regras = |v: &Option<Vec<Regra>>| v.as_ref().map(|v| v.iter().map(|r| format!("{}/{:x}/{:x} {}", r.tipo, r.sinais, r.acesso, sid(&r.quem))).collect::<Vec<_>>());
    format!("dono {:?} grupo {:?} lista {:?} sistema {:?}", d.dono.as_ref().map(sid), d.grupo.as_ref().map(sid), regras(&d.permissoes), regras(&d.sistema))
}

fn heranca(s: &mut Sorte, fichas: &[(H, Ficha)], total: u64) -> bool {
    let (mut diferentes, mut criadas) = (0, 0);
    for n in 0..total {
        let (ha, a) = &fichas[s.ate(fichas.len() as u64) as usize];
        let quem = |s: &mut Sorte| match s.ate(9) {
            0..=2 => a.usuario.clone(),
            3 => Sid::todos(),
            4 => Sid::novo(3, &[s.ate(2) as u32]),
            _ => a.grupos[s.ate(a.grupos.len() as u64) as usize].0.clone(),
        };
        let acesso = |s: &mut Sorte| match s.ate(8) {
            0 | 1 => TUDO,
            2 | 3 => 0x1000_0000 << s.ate(4),
            4 => 1 << s.ate(6),
            5 => 0x1_0000 << s.ate(5),
            _ => s.numero() as u32 & 0xf_003f,
        };
        let regras = |s: &mut Sorte| (0..s.ate(5)).map(|_| Regra {
            tipo: u8::from(s.ate(5) == 0), sinais: s.ate(32) as u8, acesso: acesso(s), quem: quem(s),
        }).collect::<Vec<_>>();
        let rotulo = |s: &mut Sorte| Regra {
            tipo: ROTULO, sinais: s.ate(16) as u8, acesso: s.ate(8) as u32, quem: Sid::integridade([0, 0x1000, 0x2000][s.ate(3) as usize]),
        };
        let mae = Descritor {
            dono: Some(quem(s)), grupo: Some(quem(s)),
            permissoes: (s.ate(12) != 0).then(|| regras(s)),
            sistema: (s.ate(4) == 0).then(|| vec![rotulo(s)]),
        };
        let dado = (s.ate(3) == 0).then(|| Descritor {
            dono: (s.ate(4) == 0).then(|| quem(s)),
            grupo: (s.ate(4) == 0).then(|| quem(s)),
            // Sem lista, esta função dá erro 1336; nas chaves de verdade isso quer dizer "libera tudo".
            permissoes: Some(regras(s)),
            sistema: (s.ate(4) == 0).then(|| vec![rotulo(s)]),
        });
        let (bm, bd) = (mae.gravar(), dado.as_ref().map(Descritor::gravar));
        let m = [DE_CHAVE.ler, DE_CHAVE.gravar, DE_CHAVE.executar, DE_CHAVE.tudo];
        let mut novo = null_mut();
        usar(*ha);
        // SAFETY: descritores na forma binária, vivos durante a chamada; o resultado é copiado antes
        // de ser liberado. Sinais 3: as duas listas com herança automática, como o registro faz.
        let windows = unsafe {
            if CreatePrivateObjectSecurityEx(bm.as_ptr(), bd.as_ref().map_or(null(), |b| b.as_ptr()), &mut novo, null(), 1, 3, *ha, m.as_ptr()) == 0 {
                Err(GetLastError())
            } else {
                let b = std::slice::from_raw_parts(novo, GetSecurityDescriptorLength(novo) as usize).to_vec();
                DestroyPrivateObjectSecurity(&mut novo);
                Ok(Descritor::ler(&b).expect("descritor do Windows"))
            }
        };
        usar(null_mut());
        let nosso = a.nova_chave(&mae, dado.as_ref()).map_err(Recusa::codigo);
        criadas += u32::from(windows.is_ok());
        if nosso != windows {
            diferentes += 1;
            if diferentes <= 6 {
                println!("caso {n}: integridade {:#x}, restritos {}", a.integridade, a.restritos.len());
                println!("   de cima {}\n   dado {:?}", ver(&mae, a), dado.as_ref().map(|d| ver(d, a)));
                println!("   nosso   {:?}\n   Windows {:?}", nosso.as_ref().map(|d| ver(d, a)), windows.as_ref().map(|d| ver(d, a)));
            }
        }
    }
    println!("{total} heranças, {criadas} aceitas, {diferentes} diferentes, {} fichas", fichas.len());
    diferentes == 0
}

/// Chaves que já existem: quem consegue abrir com qual acesso, e se o que elas herdaram bate.
fn de_verdade(s: &mut Sorte, fichas: &[(H, Ficha)], total: u64) -> bool {
    let (mut diferentes, mut abertas, mut herdadas, mut fora, mut pela_raiz) = (0, 0, 0, 0, 0);
    let mut nome = [0u16; 257];
    for _ in 0..total {
        let mut caminho: Vec<(H, Vec<u16>, Descritor)> = Vec::new();
        let raiz = RAIZES[s.ate(2) as usize] as H;
        let mut h = raiz;
        let (mut b, mut n) = (vec![0u8; 4096], 4096);
        // SAFETY: vetor com o tamanho informado. Partes 7: dono, grupo e permissões.
        assert_eq!(unsafe { RegGetKeySecurity(raiz, 7, b.as_mut_ptr(), &mut n) }, 0);
        b.truncate(n as usize);
        let controle = |b: &[u8]| u16::from_le_bytes([b[2], b[3]]);
        caminho.push((h, Vec::new(), Descritor::ler(&b).expect("descritor")));
        // Desce por um caminho sorteado.
        for fundo in 0..1 + s.ate(7) {
            let mut n = 257;
            let i = s.ate(if fundo == 0 { 6 } else { 40 }) as u32;
            let mut f = null_mut();
            // SAFETY: vetor com o tamanho informado; só leitura.
            unsafe {
                let achou = [i, i % 4, 0].into_iter().any(|i| {
                    n = 257;
                    RegEnumKeyExW(h, i, nome.as_mut_ptr(), &mut n, null(), null_mut(), null_mut(), null_mut()) == 0
                });
                // Opção 8: um atalho é aberto como ele mesmo.
                if !achou || RegOpenKeyExW(h, nome.as_ptr(), 8, 0x2_0019, &mut f) != 0 {
                    break;
                }
            }
            let filha = descritor_cru(f).expect("ler a chave");
            let d = Descritor::ler(&filha).expect("descritor");
            if controle(&filha) & 0x1400 == 0x400 {
                let m = &caminho[caminho.len() - 1].2;
                let nosso = herdar(m.permissoes.as_deref().unwrap_or(&[]), &DE_CHAVE, d.dono.as_ref().expect("dono"), d.grupo.as_ref().expect("grupo"));
                let dela: Vec<_> = d.permissoes.iter().flatten().filter(|r| r.sinais & 0x10 != 0).cloned().collect();
                if nosso == dela { herdadas += 1 } else { fora += 1 }
            }
            caminho.push((f, nome[..n as usize].to_vec(), d));
            h = f;
            let (hb, b) = &fichas[s.ate(fichas.len() as u64) as usize];
            let pedido = match s.ate(5) {
                0 => O_MAXIMO,
                1 => 0x1000_0000 << s.ate(4),
                2 => 1 << s.ate(6),
                3 => 0x1_0000 << s.ate(4),
                _ => s.numero() as u32 & 0xf_003f,
            };
            // Abre a partir de qualquer uma das de cima.
            let de = s.ate(caminho.len() as u64 - 1) as usize;
            let mut texto = caminho[de + 1..].iter().map(|c| c.1.clone()).collect::<Vec<_>>().join(&0x5c);
            texto.push(0);
            let mut g = null_mut();
            usar(*hb);
            // SAFETY: abrir não muda nada na chave, seja qual for o acesso.
            let e = unsafe { RegOpenKeyExW(caminho[de].0, texto.as_ptr(), 8, pedido, &mut g) };
            usar(null_mut());
            let windows = if e == 0 { resposta(g).1.map(|r| r.0) } else { Err(e) };
            let d = &caminho[caminho.len() - 1].2;
            let nosso = b.abrir(d, pedido, &DE_CHAVE).map_err(Recusa::codigo);
            abertas += u32::from(windows.is_ok());
            // Medido: sem o privilégio de atravessar e sem acesso à raiz, o que está logo abaixo de
            // `SOFTWARE` e o `Environment` do usuário não abrem, mas chaves com a mesma segurança em
            // `SYSTEM` abrem. Não vem do descritor da chave; fica contado à parte.
            if nosso.is_ok() && windows == Err(5) && !b.tem(PRIVILEGIO_ATRAVESSAR) && b.abrir(&caminho[0].2, O_MAXIMO, &DE_CHAVE).is_err() {
                pela_raiz += 1;
                continue;
            }
            if nosso != windows {
                diferentes += 1;
                if diferentes <= 6 {
                    println!("{} de {de}", String::from_utf16_lossy(&texto));
                    println!("abrir com {pedido:#x}, integridade {:#x}, restritos {}: nosso {nosso:x?}, Windows {windows:x?}\n   {}", b.integridade, b.restritos.len(), ver(d, b));
                }
            }
            if !g.is_null() {
                // SAFETY: aberta logo acima.
                unsafe { RegCloseKey(g) };
            }
        }
        // SAFETY: todas foram abertas aqui.
        caminho[1..].iter().for_each(|c| unsafe { RegCloseKey(c.0); });
    }
    println!("chaves de verdade: {abertas} aberturas aceitas, {diferentes} diferentes, {pela_raiz} recusadas só no Windows por causa da raiz; herança igual à atual da chave de cima em {herdadas}, outra em {fora}");
    diferentes == 0
}
