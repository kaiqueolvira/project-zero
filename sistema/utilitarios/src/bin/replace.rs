//! `replace`: troca arquivos de uma pasta pelos de mesmo nome de outra. Requisitos em
//! `specs/U06/SPEC.md`, R100 a R107.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;
use utilitarios::argumentos::{crus, resto_da_linha, sem_aspas};
use utilitarios::pares::*;
use utilitarios::perguntas::Respostas;
use utilitarios::*;

const BARRA: u16 = 47;
/// Só vale no começo de uma palavra.
const TRACO: u16 = 45;
const SO_LEITURA: u32 = 1;

const AJUDA_PT: &str = "Troca arquivos de uma pasta pelos de mesmo nome que vêm de outra.\n\n\
REPLACE origem [destino] [/A] [/P] [/R] [/W]\n\
REPLACE origem [destino] [/P] [/R] [/S] [/W] [/U]\n\n  \
origem   Os arquivos novos; aceita * e ?.\n  \
destino  A pasta onde eles entram; sem ela, a atual.\n  \
/A       Só inclui os que faltam no destino.\n  \
/P       Pergunta antes de cada arquivo.\n  \
/R       Troca também os que são só de leitura.\n  \
/S       Troca também nas pastas de dentro do destino.\n  \
/W       Espera uma tecla antes de começar.\n  \
/U       Só troca os que são mais velhos que os da origem.\n";
const AJUDA_EN: &str = "Replaces files of a folder with those of the same name from another.\n\n\
REPLACE source [target] [/A] [/P] [/R] [/W]\n\
REPLACE source [target] [/P] [/R] [/S] [/W] [/U]\n\n  \
source   The new files; * and ? are accepted.\n  \
target   The folder they go into; the current one if not given.\n  \
/A       Only adds the files missing from the target.\n  \
/P       Asks before each file.\n  \
/R       Also replaces read-only files.\n  \
/S       Also replaces in the folders inside the target.\n  \
/W       Waits for a key before starting.\n  \
/U       Only replaces files older than those of the source.\n";

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn CopyFileW(de: *const u16, para: *const u16, sem_trocar: i32) -> i32;
    fn SetFileAttributesW(nome: *const u16, atributos: u32) -> i32;
}

struct Novo {
    nome: Vec<u16>,
    caminho: Vec<u16>,
    alterado: u64,
}

struct Troca {
    opcoes: Vec<u8>,
    feitos: u32,
    tela: Escrita,
    avisos: Escrita,
    respostas: Respostas,
}

fn alterado(a: &Achado) -> u64 {
    (a.datas[5] as u64) << 32 | a.datas[4] as u64
}

impl Troca {
    fn tem(&self, o: u8) -> bool {
        self.opcoes.contains(&o)
    }

    /// Diz quantos foram, a queixa e termina.
    fn parar(&mut self, codigo: u32, queixa: &str, nome: &[u16]) -> ! {
        let t = match (self.feitos, self.tem(b'a')) {
            (0, false) => fala("Nada foi substituído", "Nothing was replaced").into(),
            (0, true) => fala("Nada foi adicionado", "Nothing was added").into(),
            (n, false) => format!("{}{n}", fala("Trocados: ", "Replaced: ")),
            (n, true) => format!("{}{n}", fala("Novos: ", "Added: ")),
        };
        self.tela.texto(&t);
        self.tela.texto("\r\n");
        self.tela.s.gravar();
        self.avisos.texto(queixa);
        self.avisos.letras(nome);
        self.avisos.texto("\r\n");
        self.avisos.s.gravar();
        sair(codigo)
    }

    fn opcao_ruim(&mut self, o: &[u16]) -> ! {
        self.parar(11, fala("Opção desconhecida - ", "Unknown option - "), o)
    }

    fn sem_pasta(&mut self, nome: &[u16]) -> ! {
        self.parar(
            3,
            fala("Pasta não encontrada - ", "Folder not found - "),
            nome,
        )
    }

    fn confirmar(&mut self, nome: &[u16]) -> bool {
        loop {
            self.tela.texto(if self.tem(b'a') {
                fala("Incluir ", "Add ")
            } else {
                fala("Trocar ", "Replace ")
            });
            self.tela.letras(nome);
            self.tela.texto(fala("? (S/N) ", "? (Y/N) "));
            self.tela.s.gravar();
            // Observado: sem mais respostas, vale o sim.
            let Some(l) = self.respostas.linha(&mut self.tela) else {
                return true;
            };
            let sim = fala("s", "y").as_bytes()[0];
            match l.first().map_or(0, |&c| (c as u8).to_ascii_lowercase()) {
                b'n' => return false,
                x if x == sim => return true,
                _ => {}
            }
        }
    }

    fn um(&mut self, pasta: &[u16], novo: &Novo) {
        let mut para = com_barra(pasta.to_vec());
        para.extend_from_slice(&novo.nome);
        let mut velho = None;
        listar(&para, |a| velho = Some((a.atributos, alterado(a))));
        let velho = velho.filter(|v| v.0 & PASTA == 0);
        if velho.is_some() == self.tem(b'a') {
            return;
        }
        if let Some((atributos, quando)) = velho {
            if self.tem(b'u') && quando >= novo.alterado {
                return;
            }
            if atributos & SO_LEITURA != 0 && !self.tem(b'r') {
                self.parar(5, fala("Sem acesso - ", "No access - "), &para)
            }
        }
        if self.tem(b'p') && !self.confirmar(&para) {
            return;
        }
        self.tela.texto(if self.tem(b'a') {
            fala("Novo ", "New ")
        } else {
            fala("Troca ", "Replacing ")
        });
        self.tela.letras(&para);
        self.tela.texto("\r\n");
        let para = com_zero(&para);
        // SAFETY: os nomes terminam em zero.
        let deu = unsafe {
            if let Some((a, _)) = velho.filter(|v| v.0 & SO_LEITURA != 0) {
                SetFileAttributesW(para.as_ptr(), a & !SO_LEITURA);
            }
            CopyFileW(com_zero(&novo.caminho).as_ptr(), para.as_ptr(), 0)
        };
        if deu == 0 {
            let e = ultimo_erro();
            self.tela.s.gravar();
            self.avisos.texto(fala("Erro ", "Error "));
            self.avisos.texto(&format!("{e}\r\n"));
            self.avisos.s.gravar();
            sair(3)
        }
        self.feitos += 1
    }

    fn numa_pasta(&mut self, pasta: &[u16], novos: &[Novo]) {
        for n in novos {
            self.um(pasta, n)
        }
        if self.tem(b's') {
            let mut todos = com_barra(pasta.to_vec());
            let n = todos.len();
            todos.extend([42, 46, 42]);
            let mut dentro = Vec::new();
            listar(&todos, |a| {
                if a.atributos & PASTA != 0 && !a.so_pontos() {
                    dentro.push(a.nome().to_vec())
                }
            });
            todos.truncate(n);
            for d in dentro {
                let mut p = todos.clone();
                p.extend_from_slice(&d);
                self.numa_pasta(&p, novos)
            }
        }
    }
}

fn principal() {
    let mut t = Troca {
        opcoes: Vec::new(),
        feitos: 0,
        tela: Escrita {
            s: Saida::padrao(),
            pagina: pagina_da_saida(),
        },
        avisos: Escrita {
            s: Saida::erro(),
            pagina: pagina_da_saida(),
        },
        respostas: Respostas::padrao(),
    };
    let partes = crus(resto_da_linha()).unwrap_or_default();
    let mut nomes: Vec<Vec<u16>> = Vec::new();
    let mut opcoes = Vec::new();
    for cru in partes {
        // Uma opção começa em qualquer `/`, mesmo colada num nome, e pode ter várias letras.
        let mut resto = cru;
        while !resto.is_empty() {
            let n = resto[1..].iter().position(|&c| c == BARRA);
            let n = match n {
                // Observado: `//` é uma opção errada só.
                Some(0) if resto[0] == BARRA => 2,
                n => n.map_or(resto.len(), |n| n + 1),
            };
            let (um, segue) = resto.split_at(n);
            resto = segue;
            if um[0] != BARRA && !(um[0] == TRACO && um.len() == cru.len() - resto.len()) {
                if nomes.len() == 2 || um == [34, 34] && nomes.len() == 1 {
                    t.opcao_ruim(um)
                }
                nomes.push(sem_aspas(um));
                continue;
            }
            if um.len() == 1 {
                t.opcao_ruim(um)
            }
            let letra = |c: u16| (c.min(255) as u8).to_ascii_lowercase();
            if um[1..].iter().any(|&c| !b"aprswu?".contains(&letra(c))) {
                t.opcao_ruim(um)
            }
            for &c in &um[1..] {
                let o = letra(c);
                if opcoes.contains(&o) {
                    t.opcao_ruim(&[um[0], c])
                }
                opcoes.push(o)
            }
        }
    }
    t.opcoes = opcoes;
    if t.tem(b'?') {
        ajudar_na(t.tela.pagina, fala(AJUDA_PT, AJUDA_EN));
        sair(0)
    }
    let mut nomes = nomes.into_iter();
    let Some(origem) = nomes.next() else {
        t.parar(11, fala("Falta a origem", "The source is missing"), &[])
    };
    if t.tem(b'a') && (t.tem(b's') || t.tem(b'u')) {
        t.parar(
            11,
            fala(
                "Essas opções não andam juntas",
                "Those options do not go together",
            ),
            &[],
        )
    }
    let destino = completo(&nomes.next().unwrap_or(alloc::vec![46]));
    // Observado: um arquivo no lugar do destino é visto antes da origem; um destino ausente, depois.
    listar(&destino, |a| {
        if a.atributos & PASTA == 0 {
            t.sem_pasta(&destino)
        }
    });
    let corte = ultimo(&origem);
    let onde = &origem[..corte];
    // Observado: um aparelho não serve de origem.
    if aparelho(&origem) {
        t.sem_pasta(&origem)
    }
    if origem.is_empty() || !tem_coringa(&origem) && pasta(&origem) {
        t.parar(
            2,
            fala("Arquivo não encontrado - ", "File not found - "),
            &origem,
        )
    }
    if !onde.is_empty() && !pasta(onde) {
        t.sem_pasta(&origem)
    }
    if !pasta(&destino) {
        t.sem_pasta(&destino)
    }
    if t.tem(b'w') {
        t.tela.texto(fala(
            "Aperte uma tecla para começar\r\n",
            "Press a key to start\r\n",
        ));
        t.tela.s.gravar();
        if t.respostas.letra(&mut t.tela).is_none() {
            sair(3)
        }
    }
    let mut novos = Vec::new();
    listar(&origem, |a| {
        if a.atributos & PASTA == 0 {
            let mut caminho = onde.to_vec();
            caminho.extend_from_slice(a.nome());
            novos.push(Novo {
                nome: a.nome().to_vec(),
                caminho,
                alterado: alterado(a),
            })
        }
    });
    t.numa_pasta(&destino, &novos);
    t.tela.s.gravar();
    sair(0)
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    principal();
    sair(0)
}
