// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Origem: unfair-codec-visio 0.1.1 (MPL-2.0). Mudanças: mestres, estilos, letras, alinhamento, pontas de linha e posição do texto.
//! Emit the parsed Visio document as the unfair-office Drawing body (JSON).
//!
//! The Drawing payload is a `serde_json::Value` with schema:
//!
//! ```json
//! {
//!   "version": 6,                       // binary format version of the stream
//!   "pages": [ {
//!     "id": 2, "name": "Page-1", "background": false,
//!     "background_page_id": -1, "width_in": 8.5, "height_in": 11.0,
//!     "shapes": [ {
//!       "id": 5, "type": "shape"|"group"|"foreign", "parent": 0,
//!       "xform": {"pin_x": 1.25, "pin_y": 1.0, "width": 2.0, "height": 1.0,
//!                 "pin_loc_x": 1.0, "pin_loc_y": 0.5, "angle": 0.0,
//!                 "flip_x": false, "flip_y": false},
//!       "xform1d": {"begin_x":..,"begin_y":..,"end_x":..,"end_y":..},   // 1-D shapes
//!       "text": "label line 1\nline 2",                                  // \n = paragraph end
//!       "line": {"stroke_width":..,"colour":"#rrggbb","pattern":..},
//!       "fill": {"foreground":..,"background":..,"pattern":..},
//!       "geometry": [ {"cmd":"move","x":..,"y":..}, {"cmd":"line",..},
//!                     {"cmd":"arc","x":..,"y":..,"bow":..},
//!                     {"cmd":"ellipse",..}, {"cmd":"ellipse-arc",..},
//!                     {"cmd":"infinite-line",..}, {"cmd":"spline-start",..},
//!                     {"cmd":"spline-knot",..},
//!                     {"cmd":"polyline","x":..,"y":..,"points":[[x,y],..]},
//!                     {"cmd":"nurbs","x":..,"y":..,"points":[[x,y],..],
//!                      "knots":[..],"weights":[..]} ],
//!       "foreign": {"type":..,"format":..,"width":..,"height":..,
//!                   "data_b64":".."},    // image/OLE payload when present
//!       "children": [ ... ]              // nested shapes
//!     } ]
//!   } ]
//! }
//! ```
//!
//! Visio coordinates are world units (inches) with the origin at the page's
//! lower-left corner and positive y upward — consumers that use screen
//! coordinates must flip the y-axis.

use serde_json::{json, Map, Value};

use super::model::{Doc, Field, GeomElem, Page, Shape, TextFormat, XForm};

pub fn emit(doc: &Doc) -> Value {
    let pages: Vec<Value> = doc.pages.iter().map(|p| emit_page(p, doc)).collect();
    json!({
        "version": doc.version,
        "pages": pages,
        "masters": doc.masters.iter().map(|p| emit_page(p, doc)).collect::<Vec<Value>>(),
    })
}

fn emit_page(page: &Page, doc: &Doc) -> Value {
    let shapes: Vec<Value> = page.shapes.iter().map(|s| emit_shape(s, doc)).collect();
    json!({
        "id": page.id,
        "name": sanitize_name(&page.name),
        "background": page.background,
        "background_page_id": if page.background_page_id == u32::MAX {
            -1
        } else {
            page.background_page_id as i64
        },
        "width_in": page.width,
        "height_in": page.height,
        "scale": page.scale,
        "shapes": shapes,
    })
}

/// Page names are cosmetic; a few producers store them byte-padded (embedded
/// NULs) — strip those so the name reads naturally.
fn sanitize_name(name: &str) -> String {
    name.chars().filter(|c| *c != '\0').collect()
}

fn emit_shape(shape: &Shape, doc: &Doc) -> Value {
    let mut m = Map::new();
    m.insert("id".into(), json!(shape.id));
    m.insert(
        "type".into(),
        json!(match shape.kind {
            super::model::ShapeKind::Group => "group",
            super::model::ShapeKind::Foreign => "foreign",
            super::model::ShapeKind::Shape => "shape",
        }),
    );
    m.insert("parent".into(), json!(shape.parent));
    m.insert("xform".into(), emit_xform(&shape.xform));
    if let Some(x1d) = &shape.xform_1d {
        m.insert(
            "xform1d".into(),
            json!({
                "begin_x": x1d.begin_x,
                "begin_y": x1d.begin_y,
                "end_x": x1d.end_x,
                "end_y": x1d.end_y,
            }),
        );
    }
    if let Some(line) = &shape.line {
        m.insert(
            "line".into(),
            json!({
                "stroke_width": line.stroke_width,
                "colour": colour_hex(&line.colour),
                "pattern": line.pattern,
                "rounding": line.rounding,
                "begin_arrow": line.start_marker,
                "end_arrow": line.end_marker,
                "cap": line.cap,
            }),
        );
    }
    if let Some(fill) = &shape.fill {
        m.insert(
            "fill".into(),
            json!({
                "foreground": colour_hex(&fill.fg),
                "background": colour_hex(&fill.bg),
                "pattern": fill.pattern,
                "shadow_pattern": fill.shadow_pattern,
                "shadow_colour": colour_hex(&fill.shadow_fg),
                "shadow_offset_x": fill.shadow_offset_x,
                "shadow_offset_y": fill.shadow_offset_y,
            }),
        );
    }
    if let Some(tb) = &shape.text_block {
        m.insert(
            "text_block".into(),
            json!({
                "left_margin": tb.left_margin,
                "right_margin": tb.right_margin,
                "top_margin": tb.top_margin,
                "bottom_margin": tb.bottom_margin,
                "vertical_align": tb.vertical_align,
                "text_colour": colour_hex(&tb.text_colour),
            }),
        );
    }
    let text = shape_text(shape, doc);
    if !text.is_empty() || !shape.text.is_empty() {
        m.insert("text".into(), json!(text));
        m.insert("runs".into(), json!(shape.chars.iter().map(|c| json!({"count": c.count, "font": c.font, "colour": colour_hex(&c.colour), "size": c.size, "style": c.style, "pos": c.pos, "strike": c.strike})).collect::<Vec<_>>()));
        if let Some(a) = shape.align { m.insert("align".into(), json!(a)); }
        if let Some(t) = &shape.txt_xform { m.insert("txt_xform".into(), emit_xform(t)); }
    }
    if !shape.geometries.is_empty() {
        let geoms: Vec<Value> = shape.geometries.iter().map(emit_geometry).collect();
        m.insert("geometry".into(), json!(geoms));
    }
    if let Some(foreign) = &shape.foreign {
        m.insert(
            "foreign".into(),
            json!({
                "type": foreign.ftype,
                "format": foreign.format,
                "width": foreign.width,
                "height": foreign.height,
                "data_b64": base64(&foreign.data),
            }),
        );
    }
    if !shape.children.is_empty() {
        let children: Vec<Value> = shape.children.iter().map(|s| emit_shape(s, doc)).collect();
        m.insert("children".into(), json!(children));
    }
    Value::Object(m)
}

fn emit_xform(x: &XForm) -> Value {
    json!({
        "pin_x": x.pin_x,
        "pin_y": x.pin_y,
        "width": x.width,
        "height": x.height,
        "pin_loc_x": x.pin_loc_x,
        "pin_loc_y": x.pin_loc_y,
        "angle": x.angle,
        "flip_x": x.flip_x,
        "flip_y": x.flip_y,
    })
}

fn emit_geometry(g: &super::model::Geometry) -> Value {
    let elements: Vec<Value> = g.elements.iter().map(emit_geom_elem).collect();
    let mut m = Map::new();
    if g.no_fill {
        m.insert("no_fill".into(), json!(true));
    }
    if g.no_line {
        m.insert("no_line".into(), json!(true));
    }
    if g.no_show {
        m.insert("no_show".into(), json!(true));
    }
    m.insert("elements".into(), json!(elements));
    Value::Object(m)
}

fn emit_geom_elem(e: &GeomElem) -> Value {
    match e {
        GeomElem::MoveTo { x, y } => json!({"cmd": "move", "x": x, "y": y}),
        GeomElem::LineTo { x, y } => json!({"cmd": "line", "x": x, "y": y}),
        GeomElem::ArcTo { x, y, bow } => json!({"cmd": "arc", "x": x, "y": y, "bow": bow}),
        GeomElem::InfiniteLine { x1, y1, x2, y2 } => {
            json!({"cmd": "infinite-line", "x1": x1, "y1": y1, "x2": x2, "y2": y2})
        }
        GeomElem::Ellipse {
            cx,
            cy,
            x_left,
            y_left,
            x_top,
            y_top,
        } => json!({
            "cmd": "ellipse",
            "cx": cx, "cy": cy,
            "x_left": x_left, "y_left": y_left,
            "x_top": x_top, "y_top": y_top,
        }),
        GeomElem::EllipticalArcTo {
            x3,
            y3,
            x2,
            y2,
            angle,
            eccentricity,
        } => json!({
            "cmd": "ellipse-arc",
            "x": x3, "y": y3, "x2": x2, "y2": y2,
            "angle": angle, "eccentricity": eccentricity,
        }),
        GeomElem::SplineStart {
            x,
            y,
            second_knot,
            first_knot,
            last_knot,
            degree,
        } => json!({
            "cmd": "spline-start",
            "x": x, "y": y,
            "second_knot": second_knot, "first_knot": first_knot,
            "last_knot": last_knot, "degree": degree,
        }),
        GeomElem::SplineKnot { x, y, knot } => {
            json!({"cmd": "spline-knot", "x": x, "y": y, "knot": knot})
        }
        GeomElem::PolylineTo { x, y, points } => {
            json!({"cmd": "polyline", "x": x, "y": y, "points": point_array(points)})
        }
        GeomElem::NurbsTo {
            x,
            y,
            x_type,
            y_type,
            degree,
            points,
            knots,
            weights,
        } => json!({
            "cmd": "nurbs",
            "x": x, "y": y,
            "x_type": x_type, "y_type": y_type, "degree": degree,
            "points": point_array(points),
            "knots": knots,
            "weights": weights,
        }),
    }
}

fn point_array(points: &[(f64, f64)]) -> Value {
    Value::Array(points.iter().map(|(x, y)| json!([x, y])).collect())
}

fn colour_hex(c: &[u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn base64(data: &[u8]) -> String {
    // serde_json has no direct base64; this small table-driven encoder avoids
    // pulling in another dependency for an edge-case payload.
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

// --------------------------------------------------------------------- text

/// OLE automation date cell-type id (CELL_TYPE_Date).
const CELL_TYPE_DATE: u8 = 40;

/// Decode a shape's text buffer to a plain string; `\n` separates paragraphs,
/// `\t` is a tabulator, and a field placeholder resolves to the field text.
fn shape_text(shape: &Shape, doc: &Doc) -> String {
    if shape.text.is_empty() {
        return String::new();
    }
    match shape.text_format {
        TextFormat::Utf16 => {
            let units: Vec<u16> = shape
                .text
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            process_units(units, shape, doc)
        }
        TextFormat::Ansi => {
            // `font_codepage` is the raw font-IX codepage id (0 = ANSI).
            let cp = shape.font_codepage.unwrap_or(0);
            let enc = codepage_encoding(cp);
            let (decoded, _, _) = enc.decode(&shape.text[..shape.text.len()]);
            let units: Vec<u16> = decoded.encode_utf16().collect();
            process_units(units, shape, doc)
        }
    }
}

/// Map a raw Visio font-IX codepage id to an `encoding_rs` encoding (libvisio's
/// `readFontIX` table; 0 / anything unknown falls back to windows-1252).
fn codepage_encoding(cp: u8) -> &'static encoding_rs::Encoding {
    match cp {
        0xa1 => encoding_rs::WINDOWS_1253, // Greek
        0xa2 => encoding_rs::WINDOWS_1254, // Turkish
        0xa3 => encoding_rs::WINDOWS_1258, // Vietnamese
        0xb1 => encoding_rs::WINDOWS_1255, // Hebrew
        0xb2 => encoding_rs::WINDOWS_1256, // Arabic
        0xba => encoding_rs::WINDOWS_1257, // Baltic
        0xcc => encoding_rs::WINDOWS_1251, // Russian/Cyrillic
        0xde => encoding_rs::WINDOWS_874,  // Thai
        0xee => encoding_rs::WINDOWS_1250, // Central Europe
        0x80 => encoding_rs::SHIFT_JIS,    // Japanese
        0x81 => encoding_rs::EUC_KR,       // Korean
        0x86 => encoding_rs::GBK,          // Chinese (simplified)
        0x88 => encoding_rs::BIG5,         // Chinese (traditional)
        _ => encoding_rs::WINDOWS_1252,
    }
}

fn process_units(units: Vec<u16>, shape: &Shape, doc: &Doc) -> String {
    let mut out = String::new();
    let mut fields = shape.fields.values().peekable();
    let mut pending: Option<u16> = None;
    let mut it = units.into_iter();
    let mut quebras: Vec<u32> = shape.chars.iter().scan(0u32, |t, c| { *t = t.saturating_add(c.count); Some(*t) }).collect();
    quebras.pop();
    let (mut lidas, mut q) = (0u32, 0usize);
    loop {
        let u = match pending.take() {
            Some(u) => u,
            None => match it.next() {
                Some(u) => u,
                None => break,
            },
        };
        while quebras.get(q).is_some_and(|x| *x <= lidas) { out.push('\u{1}'); q += 1 }
        lidas += 1;
        match u {
            0x0d | 0x0e | 0x0a => out.push('\n'),
            0x09 => out.push('\t'),
            0x1e | 0xfffc => {
                if let Some(field) = fields.next() {
                    out.push_str(&field_text(field, doc));
                }
            }
            0 => {}
            _ => {
                // Letras fora do plano básico vêm em dois pedaços.
                if (0xd800..0xdc00).contains(&u) { if let Some(b) = it.next() { lidas += 1; if let Some(Ok(c)) = char::decode_utf16([u, b]).next() { out.push(c) } } }
                else if let Some(c) = char::from_u32(u as u32).filter(|c| !c.is_control()) { out.push(c) }
            }
        }
    }
    out
}

fn field_text(field: &Field, doc: &Doc) -> String {
    match field {
        Field::Text {
            name_id,
            format_string_id,
        } => {
            let name = (*name_id >= 0)
                .then(|| doc.names.get(&(*name_id as u32)))
                .flatten();
            match name {
                Some(text) if !text.is_empty() => text.clone(),
                _ => {
                    if *format_string_id >= 0 {
                        doc.names
                            .get(&(*format_string_id as u32))
                            .cloned()
                            .unwrap_or_default()
                    } else {
                        String::new()
                    }
                }
            }
        }
        Field::Numeric {
            cell_type,
            number,
            format_string_id,
            ..
        } => {
            if *cell_type == CELL_TYPE_DATE {
                return iso_date(*number);
            }
            // A "{<n>}" picture from the format-string table means "n decimals".
            if *format_string_id >= 0 {
                if let Some(picture) = doc.names.get(&(*format_string_id as u32)) {
                    if let Some(n) = decimal_places(picture) {
                        return format!("{:.*}", n, number);
                    }
                }
            }
            let mut s = format!("{number}");
            if s.ends_with(".0") {
                s.truncate(s.len() - 2);
            }
            s
        }
    }
}

/// Parse `{<n>}` (or `esc(n)`) pictures into a decimal-place count.
fn decimal_places(picture: &str) -> Option<usize> {
    let trimmed = picture.trim();
    let inner = trimmed
        .strip_prefix("{<")
        .and_then(|s| s.strip_suffix(">}"))
        .or_else(|| {
            trimmed
                .strip_prefix("esc(")
                .and_then(|s| s.strip_suffix(')'))
        })?;
    inner.trim().parse().ok()
}

/// Convert an (old) OLE automation date — days since 1899-12-30 — to a
/// `YYYY-MM-DD` string (best effort for date fields).
fn iso_date(serial: f64) -> String {
    // Serial 0 = 1899-12-30; unix epoch (1970-01-01) is serial 25569.
    let days = serial.floor() as i64;
    let (y, m, d) = civil_from_days(days - 25_569);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Howard Hinnant's civil-from-days, offset for the 1899-12-30 epoch.
fn civil_from_days(z0: i64) -> (i64, u32, u32) {
    let z = z0 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mm = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if mm <= 2 { y + 1 } else { y }, mm, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_encoder() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foob"), "Zm9vYg==");
    }

    #[test]
    fn ole_date_conversion() {
        assert_eq!(iso_date(0.0), "1899-12-30");
        assert_eq!(iso_date(2.0), "1900-01-01");
        assert_eq!(iso_date(36526.0), "2000-01-01");
    }

    #[test]
    fn text_special_chars() {
        let mut shape = Shape {
            text_format: TextFormat::Utf16,
            ..Shape::default()
        };
        // "A<CR>B<LF>C" and a field placeholder.
        let mut raw = Vec::new();
        for u in ['A' as u16, 0x0d, 'B' as u16, 0x0a, 'C' as u16] {
            raw.extend_from_slice(&u.to_le_bytes());
        }
        shape.text = raw;
        assert_eq!(shape_text(&shape, &Doc::default()), "A\nB\nC");
    }

    #[test]
    fn decimal_pictures() {
        assert_eq!(decimal_places("{<2>}"), Some(2));
        assert_eq!(decimal_places("esc(0)"), Some(0));
        assert_eq!(decimal_places("0.###"), None);
    }
}
