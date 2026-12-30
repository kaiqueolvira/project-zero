//! Arquivos geográficos (GeoJSON, TopoJSON, KML, WKT, SHP e CSV), projeções e a lista de lugares conhecidos.
use super::{m::dados::{xml, No}, tabela};
use crate::dados::banco::norm;
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap}, io::Read, sync::OnceLock};

pub type Pt = (f64, f64);
#[derive(Debug, Clone, PartialEq)]
pub enum Geo { Area(Vec<Vec<Pt>>), Linha(Vec<Pt>), Ponto(Pt) }
#[derive(Debug, Clone, Default)]
pub struct Forma { pub props: BTreeMap<String, String>, pub geo: Vec<Geo> }
impl Geo { pub fn pontos(&self) -> Box<dyn Iterator<Item = &Pt> + '_> { match self { Geo::Area(r) => Box::new(r.iter().flatten()), Geo::Linha(l) => Box::new(l.iter()), Geo::Ponto(p) => Box::new(std::iter::once(p)) } } }
fn area(r: &[Pt]) -> f64 { r.iter().zip(r.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>() / 2.0 }
impl Forma {
    /// Centro da maior parte da forma: é onde vão o rótulo e a bolha.
    pub fn centro(&self) -> Option<Pt> {
        let maior = self.geo.iter().filter_map(|g| if let Geo::Area(r) = g { r.first().filter(|r| r.len() > 2) } else { None }).max_by(|a, b| area(a).abs().total_cmp(&area(b).abs()));
        if let Some(r) = maior { let a = area(r); if a.abs() > 1e-12 { let (mut x, mut y) = (0.0, 0.0); for (p, q) in r.iter().zip(r.iter().cycle().skip(1)) { let c = p.0 * q.1 - q.0 * p.1; x += (p.0 + q.0) * c; y += (p.1 + q.1) * c } return Some((x / (6.0 * a), y / (6.0 * a))) } }
        let g = self.geo.first()?; if let Geo::Linha(l) = g { return l.get(l.len() / 2).copied() } let v: Vec<Pt> = g.pontos().copied().collect(); if v.is_empty() { return None } let n = v.len() as f64; Some((v.iter().map(|p| p.0).sum::<f64>() / n, v.iter().map(|p| p.1).sum::<f64>() / n))
    }
}
fn ok(p: Pt) -> Result<Pt> { if !p.0.is_finite() || !p.1.is_finite() { bail!("coordenada inválida") } if p.0.abs() > 360.0 || p.1.abs() > 90.0001 { bail!("as coordenadas não estão em graus de latitude e longitude. Converta o arquivo para WGS 84") } Ok((p.0, p.1.clamp(-90.0, 90.0))) }
fn texto(v: &Value) -> String { match v { Value::Null => String::new(), Value::String(s) => s.clone(), v => v.to_string() } }
fn props(f: &Value) -> BTreeMap<String, String> { let mut p: BTreeMap<String, String> = f["properties"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), texto(v))).collect(); if !f["id"].is_null() { p.entry("id".into()).or_insert_with(|| texto(&f["id"])); } p }

// ---------- GeoJSON e TopoJSON ----------
fn pt(v: &Value) -> Result<Pt> { ok((v[0].as_f64().ok_or_else(|| anyhow!("coordenada inválida"))?, v[1].as_f64().ok_or_else(|| anyhow!("coordenada inválida"))?)) }
fn um<T>(v: &Value, f: &dyn Fn(&Value) -> Result<T>) -> Result<Vec<T>> { v.as_array().ok_or_else(|| anyhow!("geometria sem coordenadas"))?.iter().map(f).collect() }
fn geojson_g(g: &Value, o: &mut Vec<Geo>, n: usize) -> Result<()> {
    if n > 20 { bail!("geometria aninhada demais") } let c = &g["coordinates"]; let lin = |v: &Value| um(v, &pt);
    match g["type"].as_str().unwrap_or("") { "Point" => o.push(Geo::Ponto(pt(c)?)), "MultiPoint" => o.extend(lin(c)?.into_iter().map(Geo::Ponto)), "LineString" => o.push(Geo::Linha(lin(c)?)), "MultiLineString" => o.extend(um(c, &lin)?.into_iter().map(Geo::Linha)), "Polygon" => o.push(Geo::Area(um(c, &lin)?)), "MultiPolygon" => o.extend(um(c, &|p| um(p, &lin))?.into_iter().map(Geo::Area)), "GeometryCollection" => for x in g["geometries"].as_array().into_iter().flatten() { geojson_g(x, o, n + 1)? }, "" => {} x => bail!("geometria desconhecida: {x}") } Ok(())
}
fn geojson(v: &Value) -> Result<Vec<Forma>> {
    let uma = |f: &Value| -> Result<Forma> { let mut geo = vec![]; geojson_g(&f["geometry"], &mut geo, 0)?; Ok(Forma { props: props(f), geo }) };
    match v["type"].as_str().unwrap_or("") { "FeatureCollection" => um(&v["features"], &uma), "Feature" => Ok(vec![uma(v)?]), "Topology" => topo(v), _ => { let mut geo = vec![]; geojson_g(v, &mut geo, 0)?; Ok(vec![Forma { props: Default::default(), geo }]) } }
}
fn topo(v: &Value) -> Result<Vec<Forma>> {
    let t = &v["transform"]; let q = t.is_object(); let k = |a: &str, i: usize, d: f64| t[a][i].as_f64().unwrap_or(d); let (sx, sy, tx, ty) = (k("scale", 0, 1.0), k("scale", 1, 1.0), k("translate", 0, 0.0), k("translate", 1, 0.0));
    let nu = |v: &Value| -> Result<Pt> { Ok((v[0].as_f64().ok_or_else(|| anyhow!("arco inválido"))?, v[1].as_f64().ok_or_else(|| anyhow!("arco inválido"))?)) };
    let arcos: Vec<Vec<Pt>> = um(&v["arcs"], &|a| { let (mut x, mut y) = (0.0, 0.0); um(a, &|p| nu(p))?.into_iter().map(|p| ok(if q { x += p.0; y += p.1; (x * sx + tx, y * sy + ty) } else { p })).collect() })?;
    let anel = |v: &Value| -> Result<Vec<Pt>> { let mut o: Vec<Pt> = vec![]; for i in v.as_array().ok_or_else(|| anyhow!("arcos inválidos"))? { let i = i.as_i64().ok_or_else(|| anyhow!("arco inválido"))?; let a = arcos.get(if i < 0 { !i } else { i } as usize).ok_or_else(|| anyhow!("o arquivo cita um arco que não existe"))?; let s = usize::from(!o.is_empty()); if i < 0 { o.extend(a.iter().rev().skip(s)) } else { o.extend(a.iter().skip(s)) } } Ok(o) };
    let ponto = |v: &Value| -> Result<Pt> { let p = nu(v)?; ok(if q { (p.0 * sx + tx, p.1 * sy + ty) } else { p }) };
    fn geo(g: &Value, anel: &dyn Fn(&Value) -> Result<Vec<Pt>>, ponto: &dyn Fn(&Value) -> Result<Pt>, o: &mut Vec<Geo>, n: usize) -> Result<()> { if n > 20 { bail!("geometria aninhada demais") } let a = &g["arcs"]; match g["type"].as_str().unwrap_or("") { "Point" => o.push(Geo::Ponto(ponto(&g["coordinates"])?)), "MultiPoint" => o.extend(um(&g["coordinates"], ponto)?.into_iter().map(Geo::Ponto)), "LineString" => o.push(Geo::Linha(anel(a)?)), "MultiLineString" => o.extend(um(a, anel)?.into_iter().map(Geo::Linha)), "Polygon" => o.push(Geo::Area(um(a, anel)?)), "MultiPolygon" => o.extend(um(a, &|p| um(p, anel))?.into_iter().map(Geo::Area)), "GeometryCollection" => for x in g["geometries"].as_array().into_iter().flatten() { geo(x, anel, ponto, o, n + 1)? }, _ => {} } Ok(()) }
    let mut o = vec![]; for (_, ob) in v["objects"].as_object().into_iter().flatten() { let l: Vec<&Value> = if ob["type"] == "GeometryCollection" { ob["geometries"].as_array().into_iter().flatten().collect() } else { vec![ob] }; for g in l { let mut x = vec![]; geo(g, &anel, &ponto, &mut x, 0)?; o.push(Forma { props: props(g), geo: x }) } } Ok(o)
}

// ---------- KML ----------
fn curto(s: &str) -> &str { s.rsplit(':').next().unwrap_or(s) }
fn coords(s: &str) -> Result<Vec<Pt>> { s.split_whitespace().map(|t| { let mut p = t.split(',').map(|x| x.trim().parse::<f64>()); match (p.next(), p.next()) { (Some(Ok(x)), Some(Ok(y))) => ok((x, y)), _ => bail!("coordenada inválida no KML: {t}") } }).collect() }
fn acha<'a>(n: &'a No, k: &str) -> Option<&'a No> { n.filhos.iter().find(|f| curto(&f.nome) == k) }
fn kml_g(n: &No, o: &mut Vec<Geo>) -> Result<()> {
    let co = |n: &No| acha(n, "coordinates").map_or(Ok(vec![]), |c| coords(&c.txt)); let anel = |n: &No| acha(n, "LinearRing").map_or(Ok(vec![]), co);
    for f in &n.filhos { match curto(&f.nome) { "Point" => o.extend(co(f)?.into_iter().take(1).map(Geo::Ponto)), "LineString" | "LinearRing" => o.push(Geo::Linha(co(f)?)), "Polygon" => { let mut r = vec![]; for b in f.filhos.iter().filter(|b| curto(&b.nome) == "outerBoundaryIs").chain(f.filhos.iter().filter(|b| curto(&b.nome) == "innerBoundaryIs")) { r.push(anel(b)?) } o.push(Geo::Area(r)) } "MultiGeometry" => kml_g(f, o)?, _ => {} } } Ok(())
}
fn kml(n: &No, o: &mut Vec<Forma>) -> Result<()> {
    for f in &n.filhos { if curto(&f.nome) != "Placemark" { kml(f, o)?; continue } let mut p = BTreeMap::new(); for k in ["name", "description"] { if let Some(x) = acha(f, k) { p.insert(k.into(), x.txt.trim().to_owned()); } } if let Some(e) = acha(f, "ExtendedData") { for d in e.filhos.iter().chain(e.filhos.iter().flat_map(|s| &s.filhos)) { if let Some(k) = d.attr.iter().find(|a| a.0 == "name") { p.insert(k.1.clone(), acha(d, "value").unwrap_or(d).txt.trim().to_owned()); } } } let mut geo = vec![]; kml_g(f, &mut geo)?; o.push(Forma { props: p, geo }) } Ok(())
}

// ---------- WKT ----------
struct W<'a>(&'a str);
impl W<'_> {
    fn sp(&mut self) { self.0 = self.0.trim_start() }
    fn come(&mut self, c: char) -> bool { self.sp(); if let Some(r) = self.0.strip_prefix(c) { self.0 = r; true } else { false } }
    fn pal(&mut self) -> String { self.sp(); let n = self.0.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(self.0.len()); let p = self.0[..n].to_uppercase(); self.0 = &self.0[n..]; p }
    fn vazio(&mut self) -> bool { self.sp(); if self.0.get(..5).is_some_and(|x| x.eq_ignore_ascii_case("EMPTY")) { self.0 = &self.0[5..]; true } else { false } }
    fn pt(&mut self) -> Result<Pt> { let par = self.come('('); let mut n = vec![]; loop { self.sp(); let k = self.0.find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c))).unwrap_or(self.0.len()); if k == 0 { break } n.push(self.0[..k].parse::<f64>().context("número inválido no WKT")?); self.0 = &self.0[k..] } if par && !self.come(')') { bail!("WKT sem fechar parênteses") } if n.len() < 2 { bail!("ponto inválido no WKT") } ok((n[0], n[1])) }
    fn lista<T>(&mut self, f: &mut dyn FnMut(&mut Self) -> Result<T>) -> Result<Vec<T>> { if self.vazio() { return Ok(vec![]) } if !self.come('(') { bail!("WKT inválido: esperava '('") } let mut o = vec![f(self)?]; while self.come(',') { o.push(f(self)?) } if !self.come(')') { bail!("WKT sem fechar parênteses") } Ok(o) }
    fn geo(&mut self, o: &mut Vec<Geo>, n: usize) -> Result<()> {
        if n > 20 { bail!("geometria aninhada demais") } let t = self.pal(); let r = self.0.trim_start(); for z in ["ZM", "Z", "M"] { if r.get(..z.len()).is_some_and(|x| x.eq_ignore_ascii_case(z)) { self.0 = &r[z.len()..]; break } }
        let mut li = |s: &mut Self| s.lista(&mut |s| s.pt()); match &*t { "POINT" => o.extend(li(self)?.into_iter().map(Geo::Ponto)), "MULTIPOINT" => o.extend(li(self)?.into_iter().map(Geo::Ponto)), "LINESTRING" => o.push(Geo::Linha(li(self)?)), "POLYGON" => o.push(Geo::Area(self.lista(&mut li)?)), "MULTILINESTRING" => o.extend(self.lista(&mut li)?.into_iter().map(Geo::Linha)), "MULTIPOLYGON" => o.extend(self.lista(&mut |s| s.lista(&mut li))?.into_iter().map(Geo::Area)), "GEOMETRYCOLLECTION" => { if self.vazio() { return Ok(()) } if !self.come('(') { bail!("WKT inválido") } loop { self.geo(o, n + 1)?; if !self.come(',') { break } } if !self.come(')') { bail!("WKT sem fechar parênteses") } } "" => bail!("isto não é WKT"), x => bail!("geometria desconhecida no WKT: {x}") } Ok(())
    }
}
fn wkt(s: &str) -> Result<Vec<Forma>> { let mut w = W(s); let mut o = vec![]; loop { w.sp(); while w.come(';') {} if w.0.trim().is_empty() { return Ok(o) } if let Some(r) = w.0.strip_prefix("SRID=") { w.0 = r.split_once(';').map_or("", |x| x.1) } let mut geo = vec![]; w.geo(&mut geo, 0)?; o.push(Forma { props: BTreeMap::from([("nome".into(), format!("{}", o.len() + 1))]), geo }) } }

// ---------- SHP e DBF ----------
fn shp(b: &[u8]) -> Result<Vec<Vec<Geo>>> {
    let i4 = |i: usize| b.get(i..i + 4).map(|x| i32::from_le_bytes([x[0], x[1], x[2], x[3]])).ok_or_else(|| anyhow!("o arquivo SHP está cortado")); let f8 = |i: usize| b.get(i..i + 8).map(|x| f64::from_le_bytes(x.try_into().unwrap_or_default())).ok_or_else(|| anyhow!("o arquivo SHP está cortado")); if b.get(..4) != Some(&[0, 0, 0x27, 0x0a]) { bail!("isto não é um arquivo SHP") }
    let xy = |i: usize| -> Result<Pt> { ok((f8(i)?, f8(i + 8)?)) }; let mut o = vec![]; let mut p = 100;
    while p + 8 <= b.len() { let n = u32::from_be_bytes([b[p + 4], b[p + 5], b[p + 6], b[p + 7]]) as usize * 2; let q = p + 8; if n < 4 { bail!("registro inválido no SHP") } p = q + n; let mut g = vec![];
        match i4(q)? % 10 { 0 => {} 1 => g.push(Geo::Ponto(xy(q + 4)?)), 8 => { let k = i4(q + 36)?.max(0) as usize; if k > n / 16 { bail!("registro inválido no SHP") } for j in 0..k { g.push(Geo::Ponto(xy(q + 40 + j * 16)?)) } }
            t @ (3 | 5) => { let (np, nt) = (i4(q + 36)?.max(0) as usize, i4(q + 40)?.max(0) as usize); if np > n / 4 || nt > n / 16 { bail!("registro inválido no SHP") } let base = q + 44 + np * 4; let mut an: Vec<Vec<Pt>> = vec![]; for j in 0..np { let (a, z) = (i4(q + 44 + j * 4)?.max(0) as usize, if j + 1 < np { i4(q + 48 + j * 4)?.max(0) as usize } else { nt }); an.push((a..z.min(nt)).map(|k| xy(base + k * 16)).collect::<Result<_>>()?) }
                if t == 3 { g.extend(an.into_iter().map(Geo::Linha)) } else { for r in an { if area(&r) > 0.0 { if let Some(Geo::Area(u)) = g.last_mut() { u.push(r); continue } } g.push(Geo::Area(vec![r])) } } }
            x => bail!("tipo de forma {x} do SHP não é aceito") } o.push(g) } Ok(o)
}
fn dbf(b: &[u8], utf8: bool) -> Result<Vec<BTreeMap<String, String>>> {
    if b.len() < 33 { bail!("DBF inválido") } let n = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize; let (h, r) = (u16::from_le_bytes([b[8], b[9]]) as usize, u16::from_le_bytes([b[10], b[11]]) as usize); let tx = |x: &[u8]| if utf8 { String::from_utf8_lossy(x).into_owned() } else { x.iter().map(|c| *c as char).collect() };
    let mut cs = vec![]; let mut i = 32; let mut p = 1; while i + 32 <= h.min(b.len()) && b[i] != 0x0d { let nome = b[i..i + 11].split(|c| *c == 0).next().unwrap_or(&[]); let k = b[i + 16] as usize; cs.push((tx(nome), p, k)); p += k; i += 32 }
    Ok((0..n).map_while(|j| b.get(h + j * r..h + (j + 1) * r)).map(|l| cs.iter().map(|(n, p, k)| (n.clone(), tx(l.get(*p..p + k).unwrap_or(&[])).trim().to_owned())).collect()).collect())
}
fn zipado(b: &[u8]) -> Result<Vec<Forma>> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(b)).map_err(|_| anyhow!("o ZIP está danificado"))?; let ns: Vec<String> = (0..z.len()).filter_map(|i| z.by_index(i).ok().and_then(|f| f.name().ok().map(|n| n.into_owned()))).collect(); let mut le = |n: &str| -> Result<Vec<u8>> { let mut v = vec![]; z.by_name(n)?.take(200_000_000).read_to_end(&mut v)?; Ok(v) }; let com = |e: &str| ns.iter().find(|n| n.to_lowercase().ends_with(e));
    if let Some(s) = com(".shp") { let base = &s[..s.len() - 4]; let irmao = |e: &str| ns.iter().find(|n| n.len() == base.len() + 4 && n.starts_with(base) && n.to_lowercase().ends_with(e)); if let Some(p) = irmao(".prj") { projetado(&String::from_utf8_lossy(&le(p)?))? } let utf = match irmao(".cpg") { Some(c) => String::from_utf8_lossy(&le(c)?).to_uppercase().contains("UTF"), None => false }; let ps = match irmao(".dbf") { Some(d) => dbf(&le(d)?, utf)?, None => vec![] }; return Ok(shp(&le(s)?)?.into_iter().enumerate().map(|(i, geo)| Forma { props: ps.get(i).cloned().unwrap_or_default(), geo }).collect()) }
    for (e, t) in [(".kml", "kml"), (".geojson", "json"), (".topojson", "json"), (".json", "json")] { if let Some(n) = com(e) { return ler(&format!("x.{t}"), &le(n)?) } } bail!("o ZIP não tem SHP, KML nem GeoJSON")
}
fn projetado(p: &str) -> Result<()> { if p.trim_start().to_uppercase().starts_with("PROJCS") { bail!("este SHP usa coordenadas projetadas. Converta para WGS 84 (graus)") } Ok(()) }

// ---------- CSV ----------
fn csv(b: &[u8]) -> Result<Vec<Forma>> {
    let mut t = tabela::csv(b, None)?; let cab = t.rows.remove(0); t.cols = cab.iter().map(tabela::V::txt).collect(); let acha = |l: &[&str]| t.cols.iter().position(|c| l.contains(&&*norm(c.trim()))); let (la, lo, w) = (acha(&["latitude", "lat", "y"]), acha(&["longitude", "lon", "lng", "long", "x"]), acha(&["wkt", "geometry", "geometria", "geom", "the_geom"])); if w.is_none() && (la.is_none() || lo.is_none()) { bail!("o CSV precisa das colunas latitude e longitude, ou de uma coluna WKT") }
    let nu = |s: String| s.trim().replace(',', ".").parse::<f64>().ok(); let mut o = vec![]; for (i, r) in t.rows.iter().enumerate() { let geo = if let Some(w) = w { let mut g = vec![]; W(&r[w].txt()).geo(&mut g, 0).with_context(|| format!("linha {}", i + 2))?; g } else { match (nu(r[la.unwrap_or(0)].txt()), nu(r[lo.unwrap_or(0)].txt())) { (Some(a), Some(b)) => vec![Geo::Ponto(ok((b, a))?)], _ => continue } }; o.push(Forma { props: t.cols.iter().enumerate().filter(|(j, _)| Some(*j) != w).map(|(j, c)| (c.clone(), r[j].txt())).collect(), geo }) } Ok(o)
}

/// Lê um arquivo geográfico pelo nome e pelo conteúdo.
pub fn ler(nome: &str, b: &[u8]) -> Result<Vec<Forma>> {
    let e = nome.rsplit('.').next().unwrap_or("").to_lowercase(); let tx = || String::from_utf8_lossy(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b)).into_owned();
    let mut o = if b.starts_with(b"PK\x03\x04") { zipado(b)? } else { match &*e { "json" | "geojson" | "topojson" => geojson(&serde_json::from_slice(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b)).context("o JSON do mapa está inválido")?)?, "kml" | "xml" => { let r = xml(&tx()).map_err(|_| anyhow!("o KML está inválido"))?; let mut o = vec![]; kml(&r, &mut o)?; o } "wkt" | "txt" => wkt(&tx())?, "shp" => shp(b)?.into_iter().map(|geo| Forma { props: Default::default(), geo }).collect(), "csv" | "tsv" => csv(b)?, x => bail!("formato '{x}' não é aceito. Use GeoJSON, TopoJSON, KML, KMZ, WKT, SHP (ou ZIP com SHP e DBF) ou CSV") } };
    o.retain(|f| f.geo.iter().any(|g| g.pontos().next().is_some())); if o.is_empty() { bail!("o arquivo não tem nenhuma forma") } Ok(o)
}

// ---------- projeções: o mundo inteiro cabe em 0..1 na horizontal ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Proj { Mercator, Equi, Orto(f64, f64) }
impl Proj {
    pub fn vai(self, (lon, lat): Pt) -> Option<Pt> { match self {
        Proj::Mercator => { let s = lat.clamp(-85.0511, 85.0511).to_radians().sin(); Some(((lon + 180.0) / 360.0, 0.5 - ((1.0 + s) / (1.0 - s)).ln() / (4.0 * std::f64::consts::PI))) }
        Proj::Equi => Some(((lon + 180.0) / 360.0, (90.0 - lat) / 360.0)),
        Proj::Orto(l0, f0) => { let (l, f, f0) = ((lon - l0).to_radians(), lat.to_radians(), f0.to_radians()); if f0.sin() * f.sin() + f0.cos() * f.cos() * l.cos() < 0.0 { return None } let r = 1.0 / std::f64::consts::TAU; Some((0.5 + r * f.cos() * l.sin(), 0.5 - r * (f0.cos() * f.sin() - f0.sin() * f.cos() * l.cos()))) }
    } }
    pub fn volta(self, (x, y): Pt) -> Pt { match self { Proj::Mercator => (x * 360.0 - 180.0, (std::f64::consts::PI * (1.0 - 2.0 * y)).sinh().atan().to_degrees()), Proj::Equi => (x * 360.0 - 180.0, 90.0 - y * 360.0), Proj::Orto(l0, f0) => { let t = std::f64::consts::TAU; let (x, y) = ((x - 0.5) * t, (0.5 - y) * t); let r = x.hypot(y).min(1.0); if r < 1e-9 { return (l0, f0) } let c = r.asin(); let f = f0.to_radians(); (l0 + (x * c.sin()).atan2(r * f.cos() * c.cos() - y * f.sin() * c.sin()).to_degrees(), (c.cos() * f.sin() + y * c.sin() * f.cos() / r).asin().to_degrees()) } } }
}

// ---------- lugares conhecidos ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo { Pais, Estado, Cidade }
fn lugares() -> &'static HashMap<String, Vec<(Tipo, Pt)>> {
    static L: OnceLock<HashMap<String, Vec<(Tipo, Pt)>>> = OnceLock::new();
    L.get_or_init(|| { let mut m: HashMap<String, Vec<(Tipo, Pt)>> = HashMap::new(); let mut t = Tipo::Pais; for l in include_str!("lugares.txt").lines() { match l.trim() { "" => {} "[paises]" => t = Tipo::Pais, "[estados]" => t = Tipo::Estado, "[cidades]" => t = Tipo::Cidade, l => { let mut p = l.split('|'); if let (Some(n), Some(Ok(a)), Some(Ok(o))) = (p.next(), p.next().map(str::parse::<f64>), p.next().map(str::parse::<f64>)) { for n in n.split(';') { m.entry(norm(n)).or_default().push((t, (o, a))) } } } } } m })
}
/// Todos os nomes de cada lugar, para casar "SP" com "São Paulo".
pub fn sinonimos() -> &'static HashMap<String, String> { static S: OnceLock<HashMap<String, String>> = OnceLock::new(); S.get_or_init(|| { let mut m = HashMap::new(); let mut cid = false; for l in include_str!("lugares.txt").lines() { if l.starts_with('[') { cid = l == "[cidades]"; continue } if cid { continue } let mut n = l.split('|').next().unwrap_or("").split(';').map(norm); if let Some(a) = n.next() { for x in n { m.entry(x).or_insert_with(|| a.clone()); } } } m }) }
pub fn unico(s: &str) -> String { let n = norm(s.trim()); sinonimos().get(&n).cloned().unwrap_or(n) }
/// Localiza uma coluna inteira de nomes. Sem categoria, usa o tipo que mais aparece entre os nomes.
pub fn localiza(ns: &[&str], cat: &str) -> Vec<Option<Pt>> {
    let l = lugares(); let q = |s: &str| -> Option<&Vec<(Tipo, Pt)>> { let n = norm(s.trim()); l.get(&n).or_else(|| l.get(n.split([',', '/', '(']).next()?.trim())).or_else(|| l.get(n.rsplit_once(" - ")?.0.trim())) }; let ts = [Tipo::Pais, Tipo::Estado, Tipo::Cidade];
    let pref = match cat { "pais" => Tipo::Pais, "estado" => Tipo::Estado, "cidade" | "lugar" => Tipo::Cidade, _ => { let n = |t: Tipo| ns.iter().filter(|s| q(s).is_some_and(|v| v.iter().any(|x| x.0 == t))).count(); let mut m = ts[0]; for t in ts { if n(t) > n(m) { m = t } } m } };
    ns.iter().map(|s| { let v = q(s)?; v.iter().find(|x| x.0 == pref).or(if matches!(cat, "pais" | "estado") { None } else { v.first() }).map(|x| x.1) }).collect()
}
/// Mapa pronto dos estados do Brasil em blocos do mesmo tamanho, sem contorno real.
pub fn blocos_br() -> Vec<Forma> {
    "RR10 AP30 AM11 PA21 MA31 PI41 CE51 RN61 AC02 RO12 MT22 TO32 BA42 PE52 PB62 MS23 GO33 DF43 SE53 AL63 SP34 MG44 ES54 PR35 RJ45 SC36 RS37".split(' ').map(|s| { let d = |i: usize| (s.as_bytes()[i] - b'0') as f64; let (x, y) = (d(2) * 4.0 - 70.0, 6.0 - d(3) * 4.0); let nome = include_str!("lugares.txt").lines().find_map(|l| { let p: Vec<&str> = l.split('|').next()?.split(';').collect(); (p.get(1) == Some(&&s[..2]) && l.ends_with("|br")).then(|| p[0].to_owned()) }).unwrap_or_default(); Forma { props: BTreeMap::from([("sigla".into(), s[..2].into()), ("nome".into(), nome)]), geo: vec![Geo::Area(vec![vec![(x, y), (x + 3.8, y), (x + 3.8, y - 3.8), (x, y - 3.8), (x, y)]])] } }).collect()
}
/// Nomes das propriedades e exemplos: as chaves que os dados podem usar.
pub fn chaves(f: &[Forma]) -> Value { let mut m: BTreeMap<&str, Vec<&str>> = BTreeMap::new(); for x in f { for (k, v) in &x.props { let l = m.entry(k).or_default(); if !v.is_empty() && l.len() < 6000 { l.push(v) } } } json!(m.into_iter().map(|(k, v)| json!({"nome": k, "valores": v})).collect::<Vec<_>>()) }

#[cfg(test)]
mod testes {
    use super::*;
    fn quad(a: f64) -> Vec<Pt> { vec![(a, 0.0), (a, 2.0), (a + 2.0, 2.0), (a + 2.0, 0.0), (a, 0.0)] }
    #[test]
    fn formatos() {
        let g = ler("a.geojson", br#"{"type":"FeatureCollection","features":[{"type":"Feature","id":7,"properties":{"nome":"A"},"geometry":{"type":"Polygon","coordinates":[[[0,0],[0,2],[2,2],[2,0],[0,0]]]}},{"type":"Feature","properties":null,"geometry":null}]}"#).unwrap(); assert_eq!((g.len(), g[0].props["id"].as_str(), g[0].centro()), (1, "7", Some((1.0, 1.0)))); assert_eq!(g[0].geo, [Geo::Area(vec![quad(0.0)])]);
        let t = ler("a.json", br#"{"type":"Topology","transform":{"scale":[2,2],"translate":[0,0]},"arcs":[[[0,0],[0,1],[1,0]],[[0,0],[1,0],[0,1]]],"objects":{"x":{"type":"GeometryCollection","geometries":[{"type":"Polygon","arcs":[[0,-2]],"properties":{"nome":"T"}}]}}}"#).unwrap(); assert_eq!(t[0].geo, [Geo::Area(vec![quad(0.0)])]); assert_eq!(t[0].props["nome"], "T");
        let k = ler("a.kml", "<kml xmlns='x'><Document><Folder><Placemark><name>Loja</name><ExtendedData><Data name='uf'><value>SP</value></Data></ExtendedData><MultiGeometry><Point><coordinates>-46.6,-23.5,0</coordinates></Point><Polygon><outerBoundaryIs><LinearRing><coordinates>0,0 0,2 2,2 2,0 0,0</coordinates></LinearRing></outerBoundaryIs></Polygon></MultiGeometry></Placemark></Folder></Document></kml>".as_bytes()).unwrap(); assert_eq!((k[0].props["name"].as_str(), k[0].props["uf"].as_str(), k[0].geo.len()), ("Loja", "SP", 2));
        let w = ler("a.wkt", b"POLYGON((0 0, 0 2, 2 2, 2 0, 0 0))\nMULTIPOINT((1 2), (3 4)); GEOMETRYCOLLECTION(POINT Z (1 2 3), LINESTRING(0 0, 1 1))").unwrap(); assert_eq!(w.len(), 3); assert_eq!(w[0].geo, [Geo::Area(vec![quad(0.0)])]); assert_eq!(w[2].geo[0], Geo::Ponto((1.0, 2.0)));
        let c = ler("a.csv", "nome;latitude;longitude\nLoja;-23,5;-46,6\nSem;;".as_bytes()).unwrap(); assert_eq!((c.len(), &c[0].geo[0]), (1, &Geo::Ponto((-46.6, -23.5))));
        assert!(ler("a.wkt", b"POINT(500000 7000000)").unwrap_err().to_string().contains("WGS 84")); for (n, b) in [("a.json", "{"), ("a.csv", "a;b\n1;2"), ("a.png", "x"), ("a.geojson", r#"{"type":"FeatureCollection","features":[]}"#), ("a.wkt", "POLYGON((0 0"), ("a.kml", "<!DOCTYPE x><kml/>"), ("a.shp", "nada")] { assert!(ler(n, b.as_bytes()).is_err(), "{n}") }
    }
    fn arquivo_shp(rs: &[Vec<Vec<Pt>>]) -> Vec<u8> { let mut b = vec![0, 0, 0x27, 0x0a]; b.resize(100, 0); for (i, r) in rs.iter().enumerate() { let mut c = vec![]; c.extend(5i32.to_le_bytes()); c.extend([0u8; 32]); c.extend((r.len() as i32).to_le_bytes()); c.extend((r.iter().map(Vec::len).sum::<usize>() as i32).to_le_bytes()); let mut n = 0i32; for a in r { c.extend(n.to_le_bytes()); n += a.len() as i32 } for p in r.iter().flatten() { c.extend(p.0.to_le_bytes()); c.extend(p.1.to_le_bytes()) } b.extend((i as u32 + 1).to_be_bytes()); b.extend((c.len() as u32 / 2).to_be_bytes()); b.extend(c) } b }
    #[test]
    fn shapefile() {
        use std::io::Write; let furo: Vec<Pt> = vec![(0.5, 0.5), (1.5, 0.5), (1.5, 1.5), (0.5, 0.5)]; let s = arquivo_shp(&[vec![quad(0.0), furo.clone()], vec![quad(5.0)]]); let l = ler("a.shp", &s).unwrap(); assert_eq!((l.len(), &l[0].geo), (2, &vec![Geo::Area(vec![quad(0.0), furo])])); assert!(ler("a.shp", &s[..s.len() - 20]).is_err());
        let mut d = vec![3u8, 0, 0, 0]; d.extend(2u32.to_le_bytes()); d.extend(65u16.to_le_bytes()); d.extend(7u16.to_le_bytes()); d.resize(32, 0); d.extend(b"NOME\0\0\0\0\0\0\0C\0\0\0\0\x06\0"); d.resize(64, 0); d.push(0x0d); d.extend(b" Cear\xe1  Acre  ");
        let faz = |prj: &str| { let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); let o = zip::write::SimpleFileOptions::default(); for (n, b) in [("m/a.shp", &s[..]), ("m/a.dbf", &d[..]), ("m/a.prj", prj.as_bytes())] { z.start_file(n, o).unwrap(); z.write_all(b).unwrap() } z.finish().unwrap().into_inner() }; let l = ler("a.zip", &faz("GEOGCS[...]")).unwrap(); assert_eq!((l[0].props["NOME"].as_str(), l[1].props["NOME"].as_str()), ("Ceará", "Acre")); assert!(ler("a.zip", &faz("PROJCS[...]")).is_err());
    }
    #[test]
    fn projecoes_e_lugares() {
        for p in [Proj::Mercator, Proj::Equi, Proj::Orto(-50.0, -10.0)] { let q = p.volta(p.vai((-46.6, -23.5)).unwrap()); assert!((q.0 + 46.6).abs() < 1e-6 && (q.1 + 23.5).abs() < 1e-6, "{p:?} {q:?}") } assert!(Proj::Orto(0.0, 0.0).vai((180.0, 0.0)).is_none());
        let l = localiza(&["Brasil", "France", "JPN", "Nada"], ""); assert!(l[0].unwrap().0 < -40.0 && l[1].unwrap().1 > 40.0 && l[2].unwrap().0 > 130.0 && l[3].is_none());
        let g = |c| localiza(&["Georgia"], c)[0].unwrap(); assert!(g("pais").0 > 0.0 && g("estado").0 < 0.0); assert!(localiza(&["Curitiba, PR", "Belém"], "").iter().all(Option::is_some)); assert_eq!((unico("SP"), unico("são paulo")), ("sao paulo".into(), "sao paulo".into()));
        let b = blocos_br(); assert_eq!(b.len(), 27); assert!(b.iter().all(|f| !f.props["nome"].is_empty())); assert!(lugares().values().flatten().all(|x| x.1 .0.abs() <= 180.0 && x.1 .1.abs() <= 90.0));
    }
}
