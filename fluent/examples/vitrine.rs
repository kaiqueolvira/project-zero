//! Vitrine do Maktub: todos os componentes e a tela Tema numa janela, pra conferir com a régua.
//! `cargo run -p fluent --example vitrine`
slint::slint! {
    #[edition = "1.19"]
    import { Mk, MkPaleta, MkTom, MkJanela, MkPainel, MkBotao, MkSegmento, MkAbas, MkItemLista, MkGrupo, MkCampo, MkSelecao,
        MkSwitch, MkCheck, MkSlider, MkEtiqueta, MkNota, MkProgresso, MkCarregando, MkBarraStatus, MkToast, MkTema,
        MkTitulo, MkLegenda, MkKbd, MkRolagem, Ph } from "ui/mk.slint";
    export { Mk, MkPaleta, MkTom }
    export component Vitrine inherits Window {
        title: "Vitrine Maktub";
        preferred-width: 1100px;
        preferred-height: 760px;
        default-font-family: Mk.sans;
        in-out property <int> pagina: 0;
        MkJanela {
            VerticalLayout {
                HorizontalLayout {
                    padding: 6px;
                    spacing: 6px;
                    VerticalLayout {
                        width: 220px;
                        padding: 6px;
                        spacing: 2px;
                        MkGrupo { texto: "Vitrine"; }
                        MkItemLista { icone: Ph.squares-four; texto: "Componentes"; selecionado: root.pagina == 0; clicked => { root.pagina = 0; } }
                        MkItemLista { icone: Ph.palette; texto: "Tema"; selecionado: root.pagina == 1; contador: "19"; clicked => { root.pagina = 1; } }
                        Rectangle { }
                    }
                    MkPainel {
                        if root.pagina == 1: MkTema { }
                        if root.pagina == 0: MkRolagem {
                            VerticalLayout {
                                padding: 24px;
                                spacing: 20px;
                                MkTitulo { text: "Componentes"; }
                                HorizontalLayout { spacing: 8px; alignment: start;
                                    MkBotao { tipo: "pri"; icone: Ph.floppy-disk; texto: "Salvar"; }
                                    MkBotao { tipo: "sec"; texto: "Secundário"; }
                                    MkBotao { tipo: "gh"; icone: Ph.plus; texto: "Fantasma"; }
                                    MkBotao { tipo: "dng"; icone: Ph.trash; texto: "Apagar"; }
                                    MkBotao { tipo: "glass"; texto: "Vidro"; }
                                    MkBotao { tipo: "sec"; icone: Ph.gear; dica: "Configurações"; }
                                    MkBotao { tipo: "pri"; tamanho: "p"; texto: "Pequeno"; }
                                    MkBotao { tipo: "pri"; tamanho: "g"; texto: "Grande"; carregando: true; }
                                    MkBotao { tipo: "sec"; texto: "Desativado"; enabled: false; }
                                }
                                HorizontalLayout { spacing: 16px; alignment: start;
                                    MkSegmento { width: 320px; opcoes: [{icone: Ph.list, texto: "Lista"}, {icone: Ph.grid-four, texto: "Grade"}, {icone: "", texto: "Mapa"}]; }
                                    MkAbas { width: 360px; opcoes: [{icone: Ph.house, texto: "Início"}, {icone: "", texto: "Arquivos"}, {icone: "", texto: "Ajustes"}]; }
                                }
                                HorizontalLayout { spacing: 16px;
                                    MkCampo { rotulo: "Nome"; icone: Ph.user; dica-vazio: "Seu nome"; }
                                    MkCampo { rotulo: "Comando"; terminal: true; dica-vazio: "cargo run"; }
                                    MkCampo { rotulo: "E-mail"; texto: "errado"; erro: "E-mail inválido"; }
                                    MkSelecao { rotulo: "Formato"; opcoes: ["PNG", "JPEG", "WebP"]; }
                                }
                                HorizontalLayout { spacing: 24px; alignment: start;
                                    MkSwitch { texto: "Notificações"; ligado: true; }
                                    MkSwitch { texto: "Desligado"; }
                                    MkCheck { texto: "Lembrar"; marcado: true; }
                                    MkCheck { texto: "Rádio"; radio: true; marcado: true; }
                                    MkCheck { texto: "Erro"; erro: true; }
                                }
                                MkSlider { nome: "Volume"; valor: 62; valor-texto: "62%"; }
                                HorizontalLayout { spacing: 8px; alignment: start;
                                    MkEtiqueta { tipo: "ok"; icone: Ph.check-circle; texto: "Publicado"; }
                                    MkEtiqueta { tipo: "acc"; texto: "Novo"; }
                                    MkEtiqueta { tipo: "warn"; texto: "Atenção"; }
                                    MkEtiqueta { tipo: "err"; texto: "Erro"; }
                                    MkEtiqueta { texto: "Neutra"; }
                                    MkKbd { texto: "Ctrl+S"; }
                                    MkCarregando { }
                                }
                                MkNota { texto: "Isto é uma nota em caixa Terminal."; }
                                MkNota { tipo: "warn"; titulo: "Atenção"; texto: "O arquivo foi alterado em outro lugar."; fechar: true; }
                                MkProgresso { nome: "Exportando"; valor: 0.62; }
                                MkToast { visivel: true; titulo: "Salvo"; texto: "notas.txt · há 2 s"; }
                            }
                        }
                    }
                }
                MkBarraStatus { contexto: "vitrine"; estado: "sincronizado"; extras: ["UTF-8"]; fim: "62%"; }
            }
        }
    }
}

fn main() {
    let ui = Vitrine::new().unwrap();
    if std::env::var("MK_PAGINA").as_deref() == Ok("tema") {
        ui.set_pagina(1);
    }
    fluent::maktub!(ui);
    fluent::run(&ui, fluent::Backdrop::Mica).unwrap();
}
