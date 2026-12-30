//! Lista recursos, textos e versão de executáveis, uma informação por linha, separada por TAB.
//! Uso: `lerrec [--telas] <arquivo>...`
//!
//! `--telas` lista também o conteúdo de ícones, cursores, diálogos, menus e teclas.

use basculante_ferramentas::{crc32, escapar};
use basculante_formatos::pe::Executavel;
use basculante_formatos::recursos::{
    self, aceleradores, dialogo, icone, menu, Identificador, TIPO_ACELERADORES, TIPO_CURSOR,
    TIPO_DIALOGO, TIPO_GRUPO_CURSORES, TIPO_GRUPO_ICONES, TIPO_ICONE, TIPO_MENU,
    TIPO_TABELA_TEXTOS, TIPO_VERSAO,
};
use basculante_formatos::Erro;
use std::fmt::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    let telas = arquivos.first().is_some_and(|a| a == "--telas");
    if telas {
        arquivos.remove(0);
    }
    if arquivos.is_empty() {
        eprintln!("uso: lerrec [--telas] <arquivo>...");
        return ExitCode::from(2);
    }
    let mut falhou = false;
    for arquivo in &arquivos {
        println!("arquivo\t{}", arquivo.to_string_lossy());
        let resultado = std::fs::read(arquivo)
            .map_err(|e| e.to_string())
            .and_then(|d| descrever(&d, telas).map_err(|e| e.to_string()));
        match resultado {
            Ok(texto) => print!("{texto}"),
            Err(e) => {
                falhou = true;
                println!("erro\t{e}");
            }
        }
    }
    if falhou {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn id(i: &Identificador) -> String {
    match i {
        Identificador::Numero(n) => format!("#{n}"),
        Identificador::Texto(t) => escapar(t),
    }
}

fn descrever(dados: &[u8], telas: bool) -> Result<String, Erro> {
    let mut o = String::new();
    for r in recursos::listar(&Executavel::ler(dados)?)? {
        let (tipo, nome) = (id(&r.tipo), id(&r.nome));
        let (idioma, tamanho, soma) = (r.idioma, r.dados.len(), crc32(r.dados));
        let _ = writeln!(
            o,
            "recurso\t{tipo}\t{nome}\t{idioma}\t{tamanho}\t{soma:08x}"
        );
        match (&r.tipo, &r.nome) {
            (Identificador::Numero(TIPO_TABELA_TEXTOS), Identificador::Numero(bloco)) => {
                match recursos::textos(*bloco, r.dados) {
                    Ok(lista) => {
                        for (n, t) in lista {
                            let _ = writeln!(o, "texto\t{idioma}\t{n}\t{}", escapar(&t));
                        }
                    }
                    Err(e) => _ = writeln!(o, "invalido\ttexto\t{nome}\t{idioma}\t{e}"),
                }
            }
            (Identificador::Numero(TIPO_VERSAO), _) => match recursos::versao(r.dados) {
                Ok(v) => {
                    let n = |x: [u16; 4]| x.map(|p| p.to_string()).join(".");
                    let _ = writeln!(o, "versao\t{idioma}\t{}\t{}", n(v.arquivo), n(v.produto));
                    for t in v.textos {
                        let (a, b, c) = (escapar(&t.tabela), escapar(&t.nome), escapar(&t.valor));
                        let _ = writeln!(o, "rotulo\t{idioma}\t{a}\t{b}\t{c}");
                    }
                }
                Err(e) => _ = writeln!(o, "invalido\tversao\t{nome}\t{idioma}\t{e}"),
            },
            (Identificador::Numero(tipo), _) if telas => {
                if let Err(e) = tela(&mut o, *tipo, &nome, idioma, r.dados) {
                    let _ = writeln!(o, "invalido\t#{tipo}\t{nome}\t{idioma}\t{e}");
                }
            }
            _ => {}
        }
    }
    Ok(o)
}

/// Conteúdo de um recurso de tela. Cada linha começa por tipo, nome e idioma.
fn tela(o: &mut String, tipo: u16, nome: &str, idioma: u16, dados: &[u8]) -> Result<(), Erro> {
    let quem = format!("{nome}\t{idioma}");
    let _ = match tipo {
        TIPO_GRUPO_ICONES | TIPO_GRUPO_CURSORES => {
            for i in icone::grupo(dados)?.opcoes {
                let _ = writeln!(
                    o,
                    "opcao\t#{tipo}\t{quem}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    i.largura, i.altura, i.cores, i.planos, i.bits, i.tamanho, i.numero
                );
            }
            Ok(())
        }
        TIPO_ICONE | TIPO_CURSOR => {
            let i = icone::imagem(dados, tipo == TIPO_CURSOR)?;
            let pontos: Vec<u8> = i.pontos.iter().flat_map(|p| p.to_le_bytes()).collect();
            let mascara: Vec<u8> = i.mascara.iter().map(|m| u8::from(*m)).collect();
            let (x, y) = i.foco.unwrap_or_default();
            writeln!(
                o,
                "imagem\t#{tipo}\t{quem}\t{}\t{}\t{}\t{x}\t{y}\t{:08x}\t{:08x}",
                i.largura,
                i.altura,
                i.bits,
                crc32(&pontos),
                crc32(&mascara)
            )
        }
        TIPO_MENU => {
            let m = menu::ler(dados)?;
            let _ = writeln!(o, "menu\t{quem}\t{}", m.ajuda);
            itens(o, &quem, "", &m);
            Ok(())
        }
        TIPO_ACELERADORES => {
            for a in aceleradores::ler(dados)? {
                let (opcoes, tecla, comando) = (a.opcoes, a.tecla, a.comando);
                let _ = writeln!(o, "tecla\t{quem}\t{opcoes}\t{tecla}\t{comando}");
            }
            Ok(())
        }
        TIPO_DIALOGO => {
            let d = dialogo::ler(dados)?;
            let opcional = |i: &Option<Identificador>| i.as_ref().map(id).unwrap_or_default();
            let area =
                |a: dialogo::Retangulo| format!("{}\t{}\t{}\t{}", a.x, a.y, a.largura, a.altura);
            let fonte = d.fonte.map_or("-\t-\t-\t-\t-".to_string(), |f| {
                let (peso, italico, conjunto) = f.detalhes.unwrap_or_default();
                let nome = escapar(&f.nome);
                format!("{}\t{peso}\t{italico}\t{conjunto}\t{nome}", f.pontos)
            });
            let _ = writeln!(
                o,
                "dialogo\t{quem}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{fonte}\t{}",
                u8::from(d.estendido),
                d.ajuda,
                d.estilo,
                d.estilo_estendido,
                area(d.area),
                opcional(&d.menu),
                opcional(&d.classe),
                escapar(&d.titulo),
                d.controles.len()
            );
            for c in d.controles {
                let dados: String = c.dados.iter().map(|b| format!("{b:02x}")).collect();
                let _ = writeln!(
                    o,
                    "controle\t{quem}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{dados}",
                    c.ajuda,
                    c.estilo,
                    c.estilo_estendido,
                    area(c.area),
                    c.numero,
                    id(&c.classe),
                    id(&c.titulo)
                );
            }
            Ok(())
        }
        _ => Ok(()),
    };
    Ok(())
}

/// O caminho diz a posição de cada item, a partir de zero, em cada nível.
fn itens(o: &mut String, quem: &str, caminho: &str, m: &menu::Menu) {
    for (n, i) in m.itens.iter().enumerate() {
        let caminho = format!("{caminho}/{n}");
        let ajuda = i
            .submenu
            .as_ref()
            .map_or("-".into(), |s| s.ajuda.to_string());
        let texto = escapar(&i.texto);
        let (tipo, estado, numero) = (i.tipo, i.estado, i.numero);
        let _ = writeln!(
            o,
            "item\t{quem}\t{caminho}\t{tipo}\t{estado}\t{numero}\t{texto}\t{ajuda}"
        );
        if let Some(s) = &i.submenu {
            itens(o, quem, &caminho, s);
        }
    }
}
