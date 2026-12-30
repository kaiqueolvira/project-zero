#![recursion_limit = "256"]
use so_core::App;
use std::borrow::Cow;

mod agenda;
mod agenda_extra;
mod agenda_filtro;
mod agenda_fundo;
mod agenda_ics;
mod agenda_mais;
mod agenda_msg;
mod agenda_pst; mod agenda_pst_grava; mod ortografia;
mod arquivos;
mod arquivos_cofre; mod arquivos_pdf; mod arquivos_ver;
mod assistente;
mod base; mod correio; mod por_email; mod rede; mod notas_turma; mod notas_one; mod planos_pub; mod porteiro; mod smime; mod agenda_troca; mod agenda_rede; mod equipe;
mod arquivos_equipe; mod estudio_mais; mod video_ps; mod video_mais; mod historias_pagina; mod historias_mais; mod quadro_mais; mod blocos_tab; mod blocos_mais; mod midia_mais;
mod blocos;
mod estudio;
mod historias;
mod leitor;
mod listas; mod listas_mais;
mod listas_arq;
mod listas_formulas;
mod listas_itens;
mod listas_valores;
mod midia;
mod notas; mod notas_mais; mod notas_sai; mod notas_senha;
mod planos;
mod planos_arq;
mod planos_mpp;
mod planos_mais;
mod planos_prazos;
mod acervo; mod nuvem; mod publicar; mod fluxos; mod blocos_fora;
mod quadro;
mod tarefas;
mod tarefas_mais;
mod video;

#[derive(rust_embed::RustEmbed)]
#[folder = "ui/"]
pub struct Ui;
/// Arquivo do app ou, se não houver, o de mesmo nome em ui/comum.
pub fn ui(p: &str) -> Option<Cow<'static, [u8]>> { Ui::get(p).or_else(|| Ui::get(&format!("comum/{}", p.split_once('/')?.1))).map(|f| f.data) }

/// Um módulo por app; registre cada um aqui.
pub fn apps() -> Vec<App> {
    agenda_fundo::talvez();
    porteiro::por(todos())
}
fn todos() -> Vec<App> {
    vec![notas::app(), tarefas::app(), planos::app(), agenda::app(), listas::app(), quadro::app(), blocos::app(), historias::app(), estudio::app(), video::app(), midia::app(), arquivos::app(), assistente::app()]
}
