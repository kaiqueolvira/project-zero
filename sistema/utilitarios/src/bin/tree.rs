//! `tree`: desenha as pastas. Requisitos em `specs/U06/SPEC.md`, R65 a R70.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use utilitarios::argumentos::{crus, letra_da_opcao, resto_da_linha, sem_aspas};
use utilitarios::texto::{codificar, maiusculas};
use utilitarios::*;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetVolumeInformationW(
        raiz: *const u16,
        nome: *mut u16,
        cabe: u32,
        serie: *mut u32,
        maior: *mut u32,
        opcoes: *mut u32,
        sistema: *mut u16,
        cabe_sistema: u32,
    ) -> i32;
}

const AJUDA_PT: &str =
    "\nTREE [pasta] [/F] [/A]\n\nDesenha as pastas que há dentro de uma pasta.\n\n  \
/F  Mostra também os arquivos.\n  /A  Desenha só com letras comuns.\n";
const AJUDA_EN: &str = "\nTREE [folder] [/F] [/A]\n\nDraws the folders inside a folder.\n\n  \
/F  Also shows the files.\n  /A  Draws with plain letters only.\n";

struct Desenho {
    saida: Saida,
    pagina: u32,
    arquivos: bool,
    /// Traço de quem tem irmãos depois, do último e da linha que desce.
    riscos: [[u16; 4]; 3],
}
impl Desenho {
    fn linha(&mut self, partes: &[&[u16]]) {
        self.saida.por(&codificar(
            self.pagina,
            &[&partes.concat()[..], &[13, 10]].concat(),
        ))
    }
    fn texto(&mut self, t: &str) {
        let t: Vec<u16> = t.encode_utf16().collect();
        self.linha(&[&t])
    }
    fn acabar(&mut self) -> ! {
        self.saida.gravar();
        sair(0)
    }
    fn erro(&mut self, texto: &str, nome: &[u16]) -> ! {
        let texto: Vec<u16> = texto.encode_utf16().chain([32, 45, 32]).collect();
        self.linha(&[&texto, nome]);
        self.acabar()
    }
    /// Desenha o que há na pasta, que termina em `\`. Diz se havia pastas.
    fn pasta(&mut self, pasta: &[u16], recuo: &[u16]) -> bool {
        const BRANCOS: [u16; 4] = [32; 4];
        let (mut pastas, mut arquivos) = (Vec::new(), Vec::new());
        listar(&[pasta, &[42]].concat(), |a| {
            if a.atributos & (OCULTO | SISTEMA) != 0 || a.so_pontos() {
            } else if a.atributos & PASTA != 0 {
                pastas.push(a.nome().to_vec())
            } else if self.arquivos {
                arquivos.push(a.nome().to_vec())
            }
        });
        let desce = self.riscos[2];
        if !arquivos.is_empty() {
            let lado = if pastas.is_empty() { BRANCOS } else { desce };
            for a in &arquivos {
                self.linha(&[recuo, &lado, a])
            }
            self.linha(&[recuo, &lado])
        }
        for (i, p) in pastas.iter().enumerate() {
            let ultima = i + 1 == pastas.len();
            let risco = self.riscos[ultima as usize];
            self.linha(&[recuo, &risco, p]);
            let lado = if ultima { BRANCOS } else { desce };
            self.pasta(&[pasta, p, &[92]].concat(), &[recuo, &lado].concat());
        }
        !pastas.is_empty()
    }
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    let mut d = Desenho {
        saida: Saida::padrao(),
        pagina: pagina_da_saida(),
        arquivos: false,
        riscos: [
            [0x251c, 0x2500, 0x2500, 0x2500],
            [0x2514, 0x2500, 0x2500, 0x2500],
            [0x2502, 32, 32, 32],
        ],
    };
    // Observado: aspas sem par não dão mensagem.
    let Some(lista) = crus(resto_da_linha()) else {
        sair(0)
    };
    let forma = fala("Parâmetro errado", "Wrong parameter");
    let (mut comum, mut ajuda, mut nome) = (false, false, None);
    for a in &lista {
        if a[0] != 47 {
            if nome.is_some() || a.starts_with(&[34, 47]) {
                d.erro(fala("Parâmetros demais", "Too many parameters"), a)
            }
            nome = Some(sem_aspas(a));
            continue;
        }
        let onde = match letra_da_opcao(&a[..a.len().min(2)]) {
            Some(b'F') => &mut d.arquivos,
            Some(b'A') => &mut comum,
            Some(b'?') => &mut ajuda,
            _ => d.erro(fala("Opção inválida", "Invalid option"), a),
        };
        if a.len() > 2 || core::mem::replace(onde, true) {
            d.erro(forma, a)
        }
    }
    if ajuda {
        ajudar_na(d.pagina, fala(AJUDA_PT, AJUDA_EN));
        sair(0)
    }
    if comum {
        d.riscos = [[43, 45, 45, 45], [92, 45, 45, 45], [124, 32, 32, 32]]
    }
    if nome.as_ref().is_some_and(|n| n.is_empty()) {
        sair(0)
    }
    let raiz = completo(nome.as_deref().unwrap_or(&[46]));
    if raiz.get(1) != Some(&58) {
        d.texto(fala("Unidade inválida.", "Invalid drive."));
        d.acabar()
    }
    let mut serie = 0;
    let unidade = com_zero(&[&raiz[..2], &[92]].concat());
    let (nada, nenhum) = (core::ptr::null_mut(), core::ptr::null_mut());
    // SAFETY: o nome termina em zero, e os destinos que não importam são nulos.
    if unsafe {
        GetVolumeInformationW(
            unidade.as_ptr(),
            nada,
            0,
            &mut serie,
            nenhum,
            nenhum,
            nada,
            0,
        )
    } == 0
    {
        d.texto(fala("Unidade inválida.", "Invalid drive."));
        d.acabar()
    }
    d.texto(fala(
        "Pastas e o que há dentro delas",
        "Folders and what is inside them",
    ));
    let (a, b) = (serie >> 16, serie & 0xffff);
    let volume = fala("Volume de série", "Volume with serial");
    d.texto(&alloc::format!("{volume} {a:04X}-{b:04X}"));
    let grande = maiusculas(&raiz);
    let grande = &grande[..grande.len() - (grande.len() > 3 && grande.ends_with(&[92])) as usize];
    if nome.is_some() {
        d.linha(&[grande])
    } else {
        d.linha(&[&grande[..2], &[46]])
    }
    // SAFETY: o nome termina em zero.
    let atributos = unsafe { GetFileAttributesW(com_zero(&raiz).as_ptr()) };
    let vale = atributos != u32::MAX && atributos & PASTA != 0;
    if !vale {
        let ruim = fala("Caminho inválido - ", "Invalid path - ");
        let ruim: Vec<u16> = ruim.encode_utf16().collect();
        d.linha(&[&ruim, &grande[2..]])
    }
    if !vale || !d.pasta(&com_barra(raiz), &[]) {
        d.texto(fala("Não há pastas aqui ", "There are no folders here "));
        d.linha(&[])
    }
    d.acabar()
}
