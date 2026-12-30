//! Aplicativo de boot UEFI: menu, carga do kernel e passagem de controle (specs B01 e B02).
#![no_std]
#![no_main]

mod seguro;
mod uefi;

use basculante_comum::config::{escolher_modo, Config, Entrada, Linha, Tamanho};
use basculante_comum::elf::Elf;
use basculante_comum::entrega::*;
use basculante_comum::paginas::{
    mapear, Memoria, GRANDE, GRAVAVEL, NAO_EXECUTAVEL, PAGINA_GRANDE, PRESENTE,
};
use basculante_comum::PAGINA;
use core::ffi::c_void;
use core::fmt::{self, Write};
use core::ptr::{null, null_mut};
use uefi::*;

const ARQUIVO_CONFIG: &str = "\\bascula\\boot.cfg";
/// Guarda a última escolha, quando a configuração pede.
const ARQUIVO_ULTIMA: &str = "\\bascula\\ultima.txt";
const PAGINAS_PILHA: usize = 16;
const PAGINAS_MAPA: usize = 16;
/// Espera entre duas olhadas no teclado, em microssegundos.
const PAUSA_US: usize = 50_000;
const ESC: u16 = 27;
/// Um kernel maior que isto é recusado, para um arquivo ruim não esgotar a memória.
const MAXIMO_ARQUIVO: u64 = 64 << 20;

#[derive(Clone, Copy)]
struct Boot {
    imagem: Handle,
    sistema: *mut TabelaSistema,
}

/// Mensagem para a pessoa e, quando houver, o código do firmware.
struct Falha(&'static str, Status);

fn conferir(s: Status, texto: &'static str) -> Result<(), Falha> {
    if s & ERRO == 0 { Ok(()) } else { Err(Falha(texto, s)) }
}

impl Boot {
    fn servicos(&self) -> &Servicos {
        // SAFETY: o firmware mantém a tabela válida até `sair`, e nada aqui roda depois disso.
        unsafe { &*(*self.sistema).boot }
    }

    /// Páginas zeradas que continuam reservadas depois do boot.
    fn paginas(&self, n: usize) -> Result<u64, Falha> {
        let mut e = 0;
        // SAFETY: a função só escreve em `e`.
        let s = unsafe { (self.servicos().alocar_paginas)(0, TIPO_BOOT_DADOS, n, &mut e) };
        conferir(s, "falta memória")?;
        // SAFETY: as `n` páginas acabaram de ser dadas a nós, e a UEFI mapeia a memória 1 para 1.
        unsafe { core::ptr::write_bytes(e as *mut u8, 0, n * PAGINA as usize) };
        Ok(e)
    }

    fn protocolo<T>(&self, h: Handle, g: &Guid, texto: &'static str) -> Result<*mut T, Falha> {
        let mut p = null_mut();
        // SAFETY: ponteiros válidos; o firmware confere o handle.
        conferir(unsafe { (self.servicos().protocolo_de)(h, g, &mut p) }, texto)?;
        Ok(p.cast())
    }

    fn raiz(&self) -> Result<*mut Arquivo, Falha> {
        let img: *mut ImagemCarregada =
            self.protocolo(self.imagem, &IMAGEM_CARREGADA, "sem dados da imagem")?;
        // SAFETY: protocolo devolvido pelo firmware para a nossa própria imagem.
        let disco = unsafe { (*img).dispositivo };
        let fs: *mut SistemaDeArquivos =
            self.protocolo(disco, &SISTEMA_DE_ARQUIVOS, "partição de boot sem arquivos")?;
        let mut raiz = null_mut();
        // SAFETY: `fs` é o protocolo devolvido acima.
        let s = unsafe { ((*fs).abrir_volume)(fs, &mut raiz) };
        conferir(s, "não abriu a partição de boot")?;
        Ok(raiz)
    }

    /// Modos de abrir: 1 lê, 3 lê e grava, e o bit mais alto cria (seção 13.5).
    fn abrir(&self, raiz: *mut Arquivo, caminho: &str, modo: u64) -> Result<*mut Arquivo, Falha> {
        let mut nome = [0u16; 256];
        if caminho.encode_utf16().count() >= nome.len() {
            return Err(Falha("caminho longo demais", 0));
        }
        nome.iter_mut().zip(caminho.encode_utf16()).for_each(|(d, c)| *d = c);
        let mut arq = null_mut();
        // SAFETY: `raiz` está aberta e o nome termina em zero.
        let s = unsafe { ((*raiz).abrir)(raiz, &mut arq, nome.as_ptr(), modo, 0) };
        conferir(s, "arquivo não encontrado")?;
        Ok(arq)
    }

    /// Lê um arquivo inteiro, só leitura.
    fn arquivo(&self, raiz: *mut Arquivo, caminho: &str) -> Result<&'static [u8], Falha> {
        let arq = self.abrir(raiz, caminho, 1)?;
        let r = self.conteudo(arq);
        // SAFETY: `arq` foi aberto acima e não é mais usado.
        unsafe { ((*arq).fechar)(arq) };
        r
    }

    fn conteudo(&self, arq: *mut Arquivo) -> Result<&'static [u8], Falha> {
        let mut tamanho = 0u64;
        // SAFETY: arquivo aberto; a posição máxima quer dizer "fim do arquivo" (seção 13.5).
        unsafe {
            conferir(((*arq).ir_para)(arq, u64::MAX), "não mediu o arquivo")?;
            conferir(((*arq).posicao)(arq, &mut tamanho), "não mediu o arquivo")?;
            conferir(((*arq).ir_para)(arq, 0), "não mediu o arquivo")?;
        }
        if tamanho == 0 || tamanho > MAXIMO_ARQUIVO {
            return Err(Falha("arquivo vazio ou grande demais", 0));
        }
        let tamanho = tamanho as usize;
        let destino = self.paginas(tamanho.div_ceil(PAGINA as usize))? as *mut u8;
        let mut feito = 0;
        while feito < tamanho {
            let mut n = tamanho - feito;
            // SAFETY: há `n` bytes nossos a partir de `destino + feito`.
            let s = unsafe { ((*arq).ler)(arq, &mut n, destino.add(feito).cast()) };
            conferir(s, "erro ao ler o arquivo")?;
            if n == 0 {
                return Err(Falha("arquivo terminou antes da hora", 0));
            }
            feito += n;
        }
        // SAFETY: páginas nossas, já preenchidas, e nunca devolvidas ao firmware.
        Ok(unsafe { core::slice::from_raw_parts(destino, tamanho) })
    }

    /// Troca o conteúdo de um arquivo pequeno. Se a energia cair no meio, ele pode sumir ou ficar
    /// incompleto, e quem lê precisa aceitar isso.
    fn guardar(&self, raiz: *mut Arquivo, caminho: &str, texto: &str) -> Result<(), Falha> {
        const FALHOU: &str = "não gravou na partição de boot";
        const CRIAR: u64 = 1 << 63 | 3;
        let velho = self.abrir(raiz, caminho, CRIAR)?;
        // SAFETY: arquivo aberto acima; apagar também o fecha.
        conferir(unsafe { ((*velho).apagar)(velho) }, FALHOU)?;
        let novo = self.abrir(raiz, caminho, CRIAR)?;
        let mut n = texto.len();
        // SAFETY: arquivo aberto acima, com `n` bytes legíveis em `texto`; depois não é mais usado.
        let (gravou, fechou) = unsafe {
            (((*novo).gravar)(novo, &mut n, texto.as_ptr().cast()), ((*novo).fechar)(novo))
        };
        conferir(gravou, FALHOU)?;
        conferir(fechou, FALHOU)
    }

    /// Cópia que vale até o kernel começar.
    fn copiar(&self, texto: &str) -> Result<&'static str, Falha> {
        if texto.is_empty() {
            return Ok("");
        }
        let p = self.paginas(texto.len().div_ceil(PAGINA as usize))? as *mut u8;
        // SAFETY: páginas novas, nossas e nunca devolvidas; o texto copiado continua sendo UTF-8.
        unsafe {
            core::ptr::copy_nonoverlapping(texto.as_ptr(), p, texto.len());
            Ok(core::str::from_utf8_unchecked(core::slice::from_raw_parts(p, texto.len())))
        }
    }

    fn pausa(&self) {
        // SAFETY: só espera.
        unsafe { (self.servicos().esperar)(PAUSA_US) };
    }

    fn tecla(&self) -> Option<u16> {
        let mut t = Tecla::default();
        // SAFETY: o teclado da tabela do sistema vale até `sair`.
        let s = unsafe {
            let e = (*self.sistema).entrada;
            if e.is_null() {
                return None;
            }
            ((*e).ler)(e, &mut t)
        };
        // Esc não tem letra; vira a que o representa nos outros lugares.
        (s == 0).then_some(if t.codigo == 0x17 { ESC } else { t.letra })
    }

    fn esperar_tecla(&self) -> u16 {
        loop {
            match self.tecla() {
                Some(t) => return t,
                None => self.pausa(),
            }
        }
    }

    /// Uma linha digitada pela pessoa, que já começa com um texto. `None` se ela desistiu.
    fn editar_linha(&mut self, nome: &str, antes: &str) -> Option<Linha> {
        let mut l = Linha::nova(antes);
        let _ = write!(self, "{nome} = {}", l.texto());
        loop {
            match self.esperar_tecla() {
                ESC => {
                    let _ = writeln!(self);
                    return None;
                }
                13 => {
                    let _ = writeln!(self);
                    return Some(l);
                }
                8 => {
                    if l.apagar() {
                        let _ = write!(self, "\u{8} \u{8}");
                    }
                }
                t => {
                    if let Some(c) = char::from_u32(t.into()).filter(|c| *c != '\0' && l.por(*c)) {
                        let _ = write!(self, "{c}");
                    }
                }
            }
        }
    }

    /// Deixa a pessoa mudar uma entrada só para esta partida. `None` se ela desistiu.
    fn editar(&mut self, mut e: Entrada<'static>) -> Result<Option<Entrada<'static>>, Falha> {
        let _ = writeln!(self, "Editando {}, só desta vez. Enter aceita a linha, Esc desiste.", e.nome);
        for chave in Entrada::CHAVES {
            loop {
                let Some(l) = self.editar_linha(chave, e.valor(chave)) else { return Ok(None) };
                match e.mudar(chave, self.copiar(l.texto().trim())?) {
                    Ok(()) => break,
                    Err(m) => _ = writeln!(self, "Não serve: {m:?}"),
                }
            }
        }
        Ok(Some(e))
    }

    fn escolher(&mut self, c: &Config<'static>) -> Result<Entrada<'static>, Falha> {
        let e = c.entradas();
        if c.espera == 0 {
            return Ok(e[c.padrao]);
        }
        // Depois de desistir de uma edição, a pessoa está presente: o tempo não corre mais.
        let mut com_pressa = true;
        loop {
            let (qual, editar) = self.menu(c, com_pressa);
            if !editar {
                return Ok(e[qual]);
            }
            if let Some(x) = self.editar(e[qual])? {
                return Ok(x);
            }
            com_pressa = false;
        }
    }

    /// Mostra o menu. Devolve a entrada e se é para editá-la.
    fn menu(&mut self, c: &Config, com_pressa: bool) -> (usize, bool) {
        let e = c.entradas();
        let _ = writeln!(self, "Escolha o sistema:");
        for (i, x) in e.iter().enumerate() {
            let marca = if i == c.padrao { " (padrão)" } else { "" };
            let _ = writeln!(self, "  {}) {}{}", i + 1, x.nome, marca);
        }
        let _ = writeln!(self, "Número escolhe, Enter usa o padrão, E edita.");
        if com_pressa {
            let _ = writeln!(self, "Início em {} s.", c.espera);
        }
        let (mut resta, mut editar) = (com_pressa.then_some(c.espera * (1_000_000 / PAUSA_US as u32)), false);
        while resta != Some(0) {
            match self.tecla() {
                Some(13) => break,
                Some(l @ 0x31..=0x39) if usize::from(l - 0x31) < e.len() => {
                    return (usize::from(l - 0x31), editar);
                }
                // `E` ou `e`.
                Some(0x45 | 0x65) if !editar => {
                    (editar, resta) = (true, None);
                    let _ = writeln!(self, "Editar qual? Número, ou Enter para o padrão.");
                }
                _ => {}
            }
            self.pausa();
            resta = resta.map(|r| r - 1);
        }
        (c.padrao, editar)
    }

    /// Troca o tamanho da tela pelo mais próximo que não passe do pedido.
    fn mudar_tela(&mut self, pedido: Tamanho) {
        let mut p = null_mut();
        // SAFETY: a função só escreve em `p`.
        let s =
            unsafe { (self.servicos().localizar_protocolo)(&SAIDA_GRAFICA, null_mut(), &mut p) };
        if s != 0 {
            return;
        }
        let g: *mut SaidaGrafica = p.cast();
        // SAFETY: protocolo devolvido pelo firmware.
        let (total, atual) = unsafe { ((*(*g).modo).total, (*(*g).modo).atual) };
        let modos = (0..total).filter_map(|n| {
            let (mut tamanho, mut info) = (0, null());
            // SAFETY: a função só escreve nos dois; a descrição é lida logo, e a memória dela é
            // dos serviços de boot, que o kernel recebe como livre.
            unsafe {
                if ((*g).descrever)(g, n, &mut tamanho, &mut info) != 0 {
                    return None;
                }
                let i = &*info;
                (i.formato <= 1).then_some((n, Tamanho { largura: i.largura, altura: i.altura }))
            }
        });
        let modo = escolher_modo(pedido, modos);
        // SAFETY: o número veio da lista do firmware. Se a troca falhar, a tela continua como está.
        if modo.is_none_or(|n| n != atual && unsafe { ((*g).usar)(g, n) } != 0) {
            let _ = writeln!(self, "A tela não aceita {} x {}.", pedido.largura, pedido.altura);
        }
    }

    fn tela(&self) -> Tela {
        let mut p = null_mut();
        // SAFETY: a função só escreve em `p`.
        let s =
            unsafe { (self.servicos().localizar_protocolo)(&SAIDA_GRAFICA, null_mut(), &mut p) };
        if s != 0 {
            return Tela::default();
        }
        // SAFETY: protocolo devolvido pelo firmware; modo e info valem enquanto ele existir.
        let (m, i) = unsafe {
            let m = &*(*p.cast::<SaidaGrafica>()).modo;
            (m, &*m.info)
        };
        let bytes = u64::from(i.passo) * u64::from(i.altura) * 4;
        // Só os dois formatos de 32 bits com memória direta.
        if i.formato > 1 || i.passo < i.largura || bytes > m.tamanho as u64 {
            return Tela::default();
        }
        Tela {
            endereco: m.endereco,
            largura: i.largura,
            altura: i.altura,
            passo: i.passo,
            vermelho_primeiro: u32::from(i.formato == 0),
        }
    }

    fn rsdp(&self) -> u64 {
        // SAFETY: o firmware garante `total_tabelas` itens em `tabelas`.
        let t = unsafe {
            let s = &*self.sistema;
            core::slice::from_raw_parts(s.tabelas, s.total_tabelas)
        };
        t.iter().find(|x| x.guid == ACPI_2).map_or(0, |x| x.endereco)
    }

    /// Mapa atual em `destino`. Devolve (bytes, tamanho de cada item, chave).
    fn mapa(&self, destino: u64) -> Result<(usize, usize, usize), Falha> {
        let (mut n, mut chave, mut item, mut versao) =
            (PAGINAS_MAPA * PAGINA as usize, 0, 0, 0);
        // SAFETY: há `n` bytes nossos em `destino`.
        let s = unsafe {
            (self.servicos().mapa_memoria)(
                &mut n,
                destino as *mut c_void,
                &mut chave,
                &mut item,
                &mut versao,
            )
        };
        conferir(s, "não leu o mapa de memória")?;
        if item < size_of::<Descritor>() {
            return Err(Falha("mapa de memória em formato desconhecido", 0));
        }
        Ok((n, item, chave))
    }
}

/// Itens do mapa guardado em `mapa`.
fn descritores(mapa: u64, bytes: usize, item: usize) -> impl Iterator<Item = Descritor> {
    // SAFETY: só é chamada com o resultado de `Boot::mapa`, que preencheu esses bytes.
    (0..bytes / item)
        .map(move |i| unsafe { ((mapa as usize + i * item) as *const Descritor).read_unaligned() })
}

impl Write for Boot {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut b = [0u16; 65];
        let mut n = 0;
        for c in s.chars() {
            for u in ['\r'].into_iter().filter(|_| c == '\n').chain([c]) {
                n += u.encode_utf16(&mut b[n..]).len();
            }
            if n > 60 {
                self.enviar(&mut b, n);
                n = 0;
            }
        }
        self.enviar(&mut b, n);
        Ok(())
    }
}

impl Boot {
    fn enviar(&self, b: &mut [u16; 65], n: usize) {
        b[n] = 0;
        // SAFETY: texto terminado em zero; a saída vale até `sair`.
        unsafe {
            let t = (*self.sistema).saida;
            if !t.is_null() {
                ((*t).escrever)(t, b.as_ptr());
            }
        }
    }
}

/// Tabelas de páginas durante o boot, quando endereço físico e virtual são iguais.
impl Memoria for Boot {
    fn ler(&self, tabela: u64, i: usize) -> u64 {
        // SAFETY: só recebe tabelas criadas por `nova_tabela`, e o índice é menor que 512.
        unsafe { (tabela as *const u64).add(i).read() }
    }
    fn gravar(&mut self, tabela: u64, i: usize, v: u64) {
        // SAFETY: como em `ler`.
        unsafe { (tabela as *mut u64).add(i).write(v) }
    }
    fn nova_tabela(&mut self) -> Option<u64> {
        self.paginas(1).ok()
    }
}

fn mapear_kernel(b: &mut Boot, raiz: u64, elf: &Elf) -> Result<(), Falha> {
    for t in elf.trechos() {
        let n = t.paginas();
        let fisico = b.paginas(n as usize)?;
        // SAFETY: `ler` garantiu `dados.len() <= tamanho`, e as páginas novas cobrem `tamanho`.
        unsafe {
            core::ptr::copy_nonoverlapping(t.dados.as_ptr(), fisico as *mut u8, t.dados.len());
        }
        let opcoes = if t.gravavel { GRAVAVEL } else { 0 }
            | if t.executavel { 0 } else { NAO_EXECUTAVEL };
        for i in 0..n {
            mapear(b, raiz, t.endereco + i * PAGINA, fisico + i * PAGINA, opcoes)
                .map_err(|_| Falha("não mapeou o kernel", 0))?;
        }
    }
    Ok(())
}

fn iniciar(b: &mut Boot) -> Result<core::convert::Infallible, Falha> {
    // SAFETY: desliga o reinício automático de 5 minutos do firmware.
    unsafe { (b.servicos().vigia)(0, 0, 0, null()) };
    let _ = writeln!(b, "Basculante: boot");

    let raiz_disco = b.raiz()?;
    b.mostrar_seguranca();
    b.oferecer_chave(raiz_disco)?;
    let texto = b.confiavel(raiz_disco, ARQUIVO_CONFIG)?;
    let mut config = match Config::ler(texto) {
        Ok(c) => c,
        Err(e) => {
            let _ = writeln!(b, "boot.cfg, linha {}: {:?}", e.linha, e.motivo);
            return Err(Falha("configuração inválida", 0));
        }
    };
    if config.lembrar {
        let ultima = b.arquivo(raiz_disco, ARQUIVO_ULTIMA).ok().and_then(|t| core::str::from_utf8(t).ok());
        if let Some(i) = ultima.and_then(|u| config.entradas().iter().position(|e| e.id == u.trim())) {
            config.padrao = i;
        }
    }
    let escolhida = b.escolher(&config)?;
    if config.lembrar && escolhida.id != config.entradas()[config.padrao].id {
        // Sem poder gravar, o sistema inicia do mesmo jeito.
        if let Err(Falha(texto, _)) = b.guardar(raiz_disco, ARQUIVO_ULTIMA, escolhida.id) {
            let _ = writeln!(b, "A escolha não foi lembrada: {texto}");
        }
    }
    let _ = writeln!(b, "Iniciando {}", escolhida.nome);

    let arquivo = b.confiavel(raiz_disco, escolhida.kernel)?;
    let elf = match Elf::ler(arquivo, KERNEL, u64::MAX - PAGINA) {
        Ok(e) => e,
        Err(e) => {
            let _ = writeln!(b, "{}: {:?}", escolhida.kernel, e);
            return Err(Falha("kernel inválido", 0));
        }
    };

    let mut modulos = [Modulo::default(); MAXIMO_MODULOS];
    let mut total_modulos = 0;
    for caminho in escolhida.modulos.split_whitespace().take(MAXIMO_MODULOS) {
        let dados = b.confiavel(raiz_disco, caminho).inspect_err(|_| {
            let _ = writeln!(b, "módulo {caminho}:");
        })?;
        let m = &mut modulos[total_modulos];
        let nome = caminho.rsplit('\\').next().unwrap_or(caminho);
        let nome = nome.split('.').next().unwrap_or(nome);
        m.nome.iter_mut().zip(nome.bytes()).for_each(|(d, c)| *d = c.to_ascii_lowercase());
        (m.endereco, m.tamanho) = (dados.as_ptr() as u64, dados.len() as u64);
        total_modulos += 1;
    }

    let cr4: u64;
    // SAFETY: só leitura de um registrador, permitida ao aplicativo de boot.
    unsafe { core::arch::asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack)) };
    if cr4 & (1 << 12) != 0 {
        return Err(Falha("o firmware usa 5 níveis de páginas, ainda sem suporte", 0));
    }

    if let Some(t) = escolhida.tela {
        b.mudar_tela(t);
    }
    let tela = b.tela();
    let mapa = b.paginas(PAGINAS_MAPA)?;
    let (bytes, item, _) = b.mapa(mapa)?;
    // Só memória de verdade (1 a 7) e tabelas ACPI (9 e 10): áreas reservadas podem ficar longe,
    // sem nada atrás. O mínimo cobre a área usual dos dispositivos.
    let mut limite = descritores(mapa, bytes, item)
        .filter(|d| matches!(d.tipo, 1..=7 | 9 | 10))
        .map(|d| d.inicio + d.paginas * PAGINA)
        .fold(4 << 30, u64::max);
    limite = limite
        .max(tela.endereco + u64::from(tela.passo) * u64::from(tela.altura) * 4)
        .next_multiple_of(1 << 30);
    if limite > 512 << 30 {
        return Err(Falha("mais memória do que sabemos usar", 0));
    }

    let raiz = b.paginas(1)?;
    for e in (0..limite).step_by(PAGINA_GRANDE as usize) {
        mapear(b, raiz, e, e, GRANDE | GRAVAVEL)
            .map_err(|_| Falha("falta memória para as tabelas", 0))?;
    }
    // O espelho usa as mesmas tabelas, mas sem permissão de executar. A cópia de endereço igual
    // serve só para este código continuar depois da troca; o kernel a remove.
    let baixo = b.ler(raiz, 0);
    b.gravar(raiz, 256, baixo | NAO_EXECUTAVEL | PRESENTE);
    mapear_kernel(b, raiz, &elf)?;

    let pilha = b.paginas(PAGINAS_PILHA)? + PAGINAS_PILHA as u64 * PAGINA;
    let entrega = b.paginas(size_of::<Entrega>().div_ceil(PAGINA as usize))? as *mut Entrega;
    let rsdp = b.rsdp();
    // SAFETY: páginas novas, zeradas e do tamanho da estrutura; zero é valor válido em todos os
    // campos.
    let e = unsafe { &mut *entrega };
    e.magica = MAGICA;
    e.versao = VERSAO;
    e.opcoes = if escolhida.teste { OPCAO_TESTE } else { 0 }
        | if escolhida.falha { OPCAO_FALHA } else { 0 };
    e.tela = tela;
    e.rsdp = rsdp;
    e.limite_espelho = limite;
    e.modulos = modulos;
    e.total_modulos = total_modulos as u64;

    // O firmware pode mudar o mapa no meio; nesse caso a especificação manda ler de novo.
    let mut tentativas = 0;
    let (bytes, item) = loop {
        let (bytes, item, chave) = b.mapa(mapa)?;
        // SAFETY: daqui em diante só há saída do laço se deu certo, ou nova tentativa.
        let s = unsafe { (b.servicos().sair)(b.imagem, chave) };
        if s == 0 {
            break (bytes, item);
        }
        tentativas += 1;
        if s != PARAMETRO_INVALIDO || tentativas == 5 {
            return Err(Falha("o firmware não liberou a máquina", s));
        }
    };

    // Sem firmware: nenhuma chamada a ele daqui em diante, nem mensagem.
    for d in descritores(mapa, bytes, item) {
        let tipo = match d.tipo {
            // Memória comum e a que só servia aos serviços de boot.
            3 | 4 | 7 => REGIAO_LIVRE,
            1 | 2 => REGIAO_BOOT,
            _ => REGIAO_RESERVADA,
        };
        let n = e.total_regioes as usize;
        // Junta vizinhas iguais; o que não couber fica de fora, ou seja, não é usado.
        if n > 0 && e.regioes[n - 1].tipo == tipo {
            let a = &mut e.regioes[n - 1];
            if a.inicio + a.paginas * PAGINA == d.inicio {
                a.paginas += d.paginas;
                continue;
            }
        }
        if n < MAXIMO_REGIOES {
            e.regioes[n] = Regiao { inicio: d.inicio, paginas: d.paginas, tipo, reservado: 0 };
            e.total_regioes += 1;
        }
    }

    // SAFETY: as tabelas novas mapeiam este código no mesmo endereço, o kernel, a pilha e a
    // entrega (no espelho). O bit 11 do registrador EFER liga a proteção contra execução, usada
    // nas tabelas. A entrada foi conferida por `Elf::ler`. Nada volta daqui.
    unsafe {
        core::arch::asm!(
            "cli",
            "mov ecx, 0xc0000080",
            "rdmsr",
            "or eax, 0x800",
            "wrmsr",
            "mov cr3, r8",
            "mov rsp, r9",
            "xor ebp, ebp",
            "push 0",
            "jmp r10",
            in("r8") raiz,
            in("r9") pilha + ESPELHO,
            in("r10") elf.entrada,
            in("rdi") entrega as u64 + ESPELHO,
            options(noreturn)
        )
    }
}

#[no_mangle]
extern "efiapi" fn efi_main(imagem: Handle, sistema: *mut TabelaSistema) -> Status {
    let mut b = Boot { imagem, sistema };
    let Err(Falha(texto, codigo)) = iniciar(&mut b);
    let _ = writeln!(b, "ERRO no boot: {texto} (código {:#x})", codigo & !ERRO);
    // SAFETY: só espera, para a pessoa conseguir ler.
    unsafe { (b.servicos().esperar)(5_000_000) };
    if codigo == 0 { NAO_ENCONTRADO } else { codigo }
}

#[panic_handler]
fn panico(_: &core::panic::PanicInfo) -> ! {
    loop {
        // SAFETY: só para o processador.
        unsafe { core::arch::asm!("cli", "hlt") }
    }
}
