//! `find`: as linhas que têm (ou não) um texto. Requisitos em `specs/U06/SPEC.md`, R11 a R24.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use utilitarios::argumentos::{abrevia, branco, resto_da_linha};
use utilitarios::texto::{codificar, decodificar, maiusculas};
use utilitarios::*;

/// Uma linha escrita não passa disto, contando o número dela; se passa, perde o resto e a quebra.
const CABE: usize = 4095;

const AJUDA_PT: &str = "Mostra as linhas que contêm um texto.\n\n\
FIND [/V] [/C] [/N] [/I] [/OFFLINE] \"texto\" [arquivo ...]\n\n  \
/V         As linhas sem o texto.\n  \
/C         Só a quantidade de linhas.\n  \
/N         O número antes de cada linha.\n  \
/I         Maiúsculas e minúsculas são iguais.\n  \
/OFFLINE   Lê também arquivos fora do ar.\n\n\
Sem arquivo, lê a entrada padrão. O código de saída é 0 se achou, 1 se não achou e 2 se há erro.\n";
const AJUDA_EN: &str = "Shows the lines that contain a text.\n\n\
FIND [/V] [/C] [/N] [/I] [/OFFLINE] \"text\" [file ...]\n\n  \
/V         Lines without the text.\n  \
/C         Only how many lines.\n  \
/N         The number before each line.\n  \
/I         Upper and lower case are the same.\n  \
/OFFLINE   Also reads offline files.\n\n\
Without a file, reads standard input. The exit code is 0 if found, 1 if not and 2 on error.\n";

#[derive(Default)]
struct Pedido {
    sem: bool,
    contar: bool,
    numerar: bool,
    iguala: bool,
    fora_do_ar: bool,
    texto: Vec<u16>,
}

struct Busca {
    pedido: Pedido,
    pagina: u32,
    saida: Saida,
    /// Linhas lidas e escolhidas no arquivo atual.
    lidas: u32,
    escolhidas: u32,
    achou: bool,
}

impl Busca {
    fn linha(&mut self, l: &[u16]) {
        self.lidas += 1;
        let t = &self.pedido.texto[..];
        let tem = !t.is_empty()
            && if self.pedido.iguala {
                maiusculas(l).windows(t.len()).any(|j| j == t)
            } else {
                l.windows(t.len()).any(|j| j == t)
            };
        if tem == self.pedido.sem {
            return;
        }
        self.escolhidas += 1;
        self.achou = true;
        if self.pedido.contar {
            return;
        }
        let mut s = Vec::with_capacity(l.len() + 16);
        if self.pedido.numerar {
            s.extend(alloc::format!("[{}]", self.lidas).encode_utf16())
        }
        s.extend_from_slice(l);
        s.extend([13, 10]);
        // A quebra só entra inteira.
        if s.len() > CABE + 1 {
            s.truncate(CABE)
        }
        self.saida.por(&codificar(self.pagina, &s))
    }

    /// Procura nas linhas completas de `b` e devolve quanto consumiu. No fim, a última vai sem quebra.
    fn trecho(&mut self, b: &[u8], utf16: bool, fim: bool, arquivo: bool) -> usize {
        let passo = 1 + utf16 as usize;
        let quebra =
            |c: &[u8]| c.iter().all(|&x| x == 0) || (c[0] == 10 && c[1..] == [0][..passo - 1]);
        let mut a = 0;
        while a < b.len() {
            let achada = b[a..].chunks_exact(passo).position(quebra);
            let (ate, segue) = match achada {
                Some(i) => (a + i * passo, a + (i + 1) * passo),
                None if fim => (b.len(), b.len()),
                None => break,
            };
            let mut l = if utf16 {
                let c = b[a..ate].chunks(2);
                c.map(|c| c[0] as u16 | (c[1] as u16) << 8).collect()
            } else {
                decodificar(self.pagina, &b[a..ate])
            };
            if l.last() == Some(&13) {
                l.pop();
            }
            // Linha vazia no fim de tudo não conta: num arquivo, mesmo com a quebra dela.
            let ultima = fim && segue == b.len();
            if !(ultima && l.is_empty() && (arquivo || achada.is_none())) {
                self.linha(&l)
            }
            a = segue
        }
        a
    }

    /// O fim do texto. Um byte que sobra em UTF-16 vale por uma letra.
    fn resto(&mut self, mut b: Vec<u8>, utf16: bool, arquivo: bool) {
        if utf16 && b.len() % 2 != 0 {
            b.push(0)
        }
        self.trecho(&b, utf16, true, arquivo);
    }

    fn total(&mut self) {
        if self.pedido.contar {
            let t = alloc::format!("{}\r\n", self.escolhidas);
            self.saida.por(t.as_bytes())
        }
        self.saida.gravar()
    }

    fn entrada(&mut self) {
        const COMECO: usize = 4094;
        let h = entrada_padrao();
        let mut b = alloc::vec![0; 0x10000];
        let mut n = ler(h, &mut b);
        let visto = &b[..n.min(COMECO)];
        let marcas = palpite::testar(visto);
        let marca = marcas & palpite::MARCA != 0;
        let utf16 = marca
            || !visto[..visto.len().min(512)].contains(&0)
                && palpite::e_utf16(marcas, palpite::ESTATISTICA);
        let mut feito = if marca { 2 } else { 0 };
        while n > 0 {
            // As linhas saem assim que chegam.
            feito += self.trecho(&b[feito..n], utf16, false, false);
            self.saida.gravar();
            b.copy_within(feito..n, 0);
            n -= feito;
            feito = 0;
            if b.len() - n < 0x8000 {
                b.resize(b.len() * 2, 0)
            }
            let mais = ler(h, &mut b[n..]);
            if mais == 0 {
                break;
            }
            n += mais
        }
        b.truncate(n);
        self.resto(b, utf16, false);
        if marca && n == 0 {
            // Com a marca, a linha vazia do fim conta.
            self.linha(&[])
        }
        self.total()
    }

    fn arquivo(&mut self, nome: &[u16]) {
        let grande = maiusculas(nome);
        let h = match abrir(nome) {
            Ok(h) => h,
            Err(e) => {
                let m = motivo(if e == 5 { 5 } else { 2 });
                return self.reclamar(m, &grande);
            }
        };
        // Aparelhos, como o terminal, contam como não achados.
        // SAFETY: aberto por nós.
        let em_disco = unsafe { GetFileType(h) } == 1;
        let b = if em_disco { ler_tudo(h) } else { Vec::new() };
        // SAFETY: aberto por nós.
        unsafe { CloseHandle(h) };
        if !em_disco {
            return self.reclamar(motivo(2), &grande);
        }
        self.saida.por(b"\r\n---------- ");
        self.saida.por(&codificar(self.pagina, &grande));
        self.saida
            .por(if self.pedido.contar { b": " } else { b"\r\n" });
        (self.lidas, self.escolhidas) = (0, 0);
        let marcas = palpite::testar(&b);
        let utf16 = palpite::e_utf16(marcas, palpite::ESTATISTICA | palpite::CONTROLES);
        let b = b[if marcas & palpite::MARCA != 0 { 2 } else { 0 }..].to_vec();
        self.resto(b, utf16, true);
        self.total()
    }

    fn reclamar(&mut self, m: &str, nome: &[u16]) {
        self.saida.gravar();
        reclamar(m, Some(nome))
    }
}

/// Os nomes que combinam com `nome`, ou ele mesmo se não tem curinga. O erro é o da busca.
fn expandir(nome: Vec<u16>) -> Result<Vec<Nome>, u32> {
    let pasta = nome.iter().rposition(|&c| matches!(c, 92 | 47 | 58));
    let (pasta, resto) = nome.split_at(pasta.map_or(0, |i| i + 1));
    if !resto.iter().any(|&c| c == 42 || c == 63) {
        return Ok([(nome, 0)].into());
    }
    let mut a = Achado::novo();
    // SAFETY: o nome termina em zero, e `a` recebe o achado.
    let h = unsafe { FindFirstFileW(com_zero(&nome).as_ptr(), &mut a) };
    if h == INVALIDO {
        return Err(ultimo_erro());
    }
    let mut todos = Vec::new();
    loop {
        if !matches!(a.nome(), [46] | [46, 46]) {
            todos.push(([pasta, a.nome()].concat(), a.atributos))
        }
        // SAFETY: busca aberta por nós.
        if unsafe { FindNextFileW(h, &mut a) } == 0 {
            break;
        }
    }
    // SAFETY: busca aberta por nós.
    unsafe { FindClose(h) };
    Ok(todos)
}

enum Erro {
    Forma,
    Opcao,
    Ajuda,
    /// Curinga que não combina com nada.
    Falta(Vec<u16>),
}

/// Onde acaba o trecho entre aspas que começa em `t[0]`, com elas.
fn fim_das_aspas(t: &[u16]) -> Option<usize> {
    let mut i = 1;
    loop {
        if *t.get(i)? == 34 {
            if t.get(i + 1) != Some(&34) {
                return Some(i + 1);
            }
            i += 1
        }
        i += 1
    }
}

/// Arquivo e os atributos dele, se veio de um curinga.
type Nome = (Vec<u16>, u32);

fn entender(t: &[u16]) -> Result<(Pedido, Vec<Nome>), Erro> {
    let mut p = Pedido::default();
    let (mut texto, mut nomes) = (None, Vec::new());
    // Vale o primeiro erro. O curinga sem par e a ajuda só valem se não houver outro.
    let (mut erro, mut falta, mut ajuda) = (None, None, false);
    let mut i = 0;
    loop {
        while i < t.len() && branco(t[i]) {
            i += 1
        }
        if i == t.len() {
            break;
        }
        let a = i;
        let nome;
        if t[i] == 34 {
            let fim = fim_das_aspas(&t[i..]).ok_or(Erro::Forma)? + i;
            let solto = fim == t.len() || branco(t[fim]);
            if solto && texto.is_none() {
                // Duas aspas seguidas são uma.
                let mut dentro = t[i + 1..fim - 1].iter().copied();
                let mut um = Vec::new();
                while let Some(c) = dentro.next() {
                    um.push(c);
                    if c == 34 {
                        dentro.next();
                    }
                }
                texto = Some(um);
                i = fim;
                continue;
            }
            {
                // Um nome: as aspas somem, e o que vem colado é parte dele.
                let mut um = t[i..fim].to_vec();
                i = fim;
                while i < t.len() && !branco(t[i]) && t[i] != 34 {
                    um.push(t[i]);
                    i += 1
                }
                um.retain(|&c| c != 34);
                nome = um
            }
        } else {
            while i < t.len() && !branco(t[i]) && t[i] != 34 {
                i += 1
            }
            nome = t[a..i].to_vec()
        }
        if nome.first() != Some(&47) {
            match expandir(nome) {
                Ok(n) => nomes.extend(n),
                Err(2) => falta = falta.or(Some(t[a..i].to_vec())),
                // Pasta que não existe: o nome some, mas só se for o último.
                Err(_) if t[i..].iter().all(|&c| branco(c)) => (),
                Err(_) => erro = erro.or(Some(Erro::Forma)),
            }
            continue;
        }
        if t[a] == 34 {
            erro = erro.or(Some(Erro::Forma));
            continue;
        }
        let um = &nome[..];
        let o = &um[1..];
        if o == [63] {
            ajuda = true;
            continue;
        }
        let vale = if abrevia(o, "v", 1) {
            !core::mem::replace(&mut p.sem, true)
        } else if abrevia(o, "c", 1) {
            !core::mem::replace(&mut p.contar, true)
        } else if abrevia(o, "n", 1) {
            !core::mem::replace(&mut p.numerar, true)
        } else if abrevia(o, "i", 1) {
            !core::mem::replace(&mut p.iguala, true)
        } else if abrevia(o, "off", 3) || abrevia(o, "offline", 7) {
            !core::mem::replace(&mut p.fora_do_ar, true)
        } else {
            false
        };
        if !vale {
            erro = erro.or(Some(Erro::Opcao))
        }
    }
    if let Some(e) = erro.or(falta.map(Erro::Falta)) {
        return Err(e);
    }
    if ajuda {
        return Err(Erro::Ajuda);
    }
    p.texto = texto.ok_or(Erro::Forma)?;
    if p.iguala {
        p.texto = maiusculas(&p.texto)
    }
    Ok((p, nomes))
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    let (pedido, nomes) = match entender(resto_da_linha()) {
        Ok(x) => x,
        Err(Erro::Ajuda) => {
            ajudar(fala(AJUDA_PT, AJUDA_EN));
            sair(0)
        }
        Err(Erro::Opcao) => {
            reclamar(
                fala("FIND: opção desconhecida", "FIND: unknown option"),
                None,
            );
            sair(2)
        }
        Err(Erro::Forma) => {
            reclamar(
                fala(
                    "FIND: falta o texto entre aspas",
                    "FIND: the text must be in quotes",
                ),
                None,
            );
            sair(2)
        }
        Err(Erro::Falta(nome)) => {
            reclamar(motivo(2), Some(&nome));
            sair(2)
        }
    };
    let mut b = Busca {
        pedido,
        pagina: pagina_do_terminal(false),
        saida: Saida::padrao(),
        lidas: 0,
        escolhidas: 0,
        achou: false,
    };
    if nomes.is_empty() {
        b.entrada()
    }
    for (n, atributos) in &nomes {
        if atributos & FORA_DO_AR == 0 || b.pedido.fora_do_ar {
            b.arquivo(n)
        }
    }
    sair(!b.achou as u32)
}
