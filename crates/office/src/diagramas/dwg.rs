// Leitura e gravação do .dwg, fora da compilação: usa a biblioteca acadrust (MPL-2.0), que espera a decisão do dono.
// Para ligar: pôr acadrust no Cargo.toml, `pub mod dwg;` em mod.rs e chamar dwg_em_dxf ao abrir e dxf_em_dwg ao exportar.
const GRANDE: usize = 512 << 20;
pub fn dwg_em_dxf(d: &[u8]) -> Result<Vec<u8>> {
    use acadrust::{types::DxfVersion as V, DwgReadOptions, DwgReader, DxfWriter};
    protege("o DWG", || { let op = DwgReadOptions::default().with_max_decompressed_bytes(GRANDE).with_max_section_bytes(GRANDE); let mut c = DwgReader::from_stream_with_options(Cursor::new(d.to_vec()), op).read().map_err(|e| anyhow!("não consegui ler o DWG: {e}"))?; if c.entities().count() == 0 { bail!("o DWG não tem desenho no espaço do modelo") } c.version = V::AC1027; DxfWriter::new(&c).write_to_vec().map_err(|e| anyhow!("não consegui converter o DWG: {e}")) })
}
/// `ano` é a versão do AutoCAD: 2000, 2004, 2007, 2010, 2013 ou 2018.
pub fn dxf_em_dwg(d: &[u8], ano: &str) -> Result<Vec<u8>> {
    use acadrust::{types::DxfVersion as V, DwgWriter, DxfReader};
    let v = match ano { "" | "2013" => V::AC1027, "2000" => V::AC1015, "2004" => V::AC1018, "2007" => V::AC1021, "2010" => V::AC1024, "2018" => V::AC1032, x => bail!("versão do AutoCAD desconhecida: {x}") };
    protege("o desenho", || { let mut c = DxfReader::from_reader(Cursor::new(d.to_vec())).and_then(|r| r.read()).map_err(|e| anyhow!("não consegui preparar o DWG: {e}"))?; c.version = v; DwgWriter::write_to_vec(&c).map_err(|e| anyhow!("não consegui gravar o DWG: {e}")) })
}

