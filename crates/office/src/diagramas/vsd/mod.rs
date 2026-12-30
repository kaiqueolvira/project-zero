// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Origem: unfair-codec-visio 0.1.1 (MPL-2.0). Mudanças: mestres, estilos, letras, alinhamento, pontas de linha e posição do texto.
#![allow(dead_code, clippy::all)]
//! Leitor do formato binário do Visio 2000 a 2010 (.vsd, .vss e .vst). Coordenadas em polegadas, origem embaixo, à esquerda.
mod emit; mod model; mod parse; mod reader;
use anyhow::{anyhow, bail, Result};
use std::io::{Cursor, Read};

pub fn le(d: &[u8]) -> Result<serde_json::Value> {
    let mut c = cfb::CompoundFile::open(Cursor::new(d)).map_err(|_| anyhow!("o arquivo do Visio está danificado"))?; let mut v = vec![]; c.open_stream("/VisioDocument").map_err(|_| anyhow!("este arquivo não é do Visio"))?.take(512 << 20).read_to_end(&mut v)?;
    if v.len() < 0x24 || !v.starts_with(b"Visio (TM) Drawing\r\n\0") { bail!("este arquivo não é do Visio") }
    match v[0x1a] { 6 | 11 => {} 1..=5 => bail!("este arquivo é do Visio 5 ou mais antigo; abra e salve no Visio 2003 ou mais novo"), n => bail!("versão {n} do Visio desconhecida") }
    let doc = parse::Parser::new(v[0x1a], &v).parse(); Ok(emit::emit(&doc))
}
