// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Origem: unfair-codec-visio 0.1.1 (MPL-2.0). Mudanças: mestres, estilos, letras, alinhamento, pontas de linha e posição do texto.
//! Intermediate model produced by the binary .vsd parser.
//!
//! The parser mirrors libvisio's `VSDParser` faithfully: a trailer stream is
//! decompressed, its pointer table locates the sub-streams (pages, page
//! sheets, shape streams, style sheets, …), and each sub-stream is either a
//! "blob" (a single chunk) or a sequence of chunks with a common header.
//! Geometry and text land per-shape; the tree is reassembled from each
//! shape's `parent` id afterwards (libvisio does the same in its collector).

use std::collections::BTreeMap;

/// Text encoding of a raw text buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextFormat {
    /// Visio 6 / 2000: 8-bit text (defaults to windows-1252).
    #[default]
    Ansi,
    /// Visio 11 / 2002-2003: UTF-16LE.
    Utf16,
}

/// XForm cell (position/size of a shape), in Visio world units (inches).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct XForm {
    pub pin_x: f64,
    pub pin_y: f64,
    pub width: f64,
    pub height: f64,
    pub pin_loc_x: f64,
    pub pin_loc_y: f64,
    pub angle: f64,
    pub flip_x: bool,
    pub flip_y: bool,
}

/// End-points of a 1-dimensional (connector) shape.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct XForm1D {
    pub begin_x: f64,
    pub begin_y: f64,
    pub end_x: f64,
    pub end_y: f64,
}

/// Line style cell group.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LineStyle {
    pub stroke_width: f64,
    pub colour: [u8; 4], // r,g,b,a
    pub pattern: u8,
    pub rounding: f64,
    pub start_marker: u8,
    pub end_marker: u8,
    pub cap: u8,
}

/// Fill & shadow cell group.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FillStyle {
    pub fg: [u8; 4],
    pub bg: [u8; 4],
    pub pattern: u8,
    pub shadow_fg: [u8; 4],
    pub shadow_bg: [u8; 4],
    pub shadow_pattern: u8,
    pub shadow_offset_x: f64,
    pub shadow_offset_y: f64,
}

/// Text block properties (margins, vertical align, background, direction).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextBlockStyle {
    pub left_margin: f64,
    pub right_margin: f64,
    pub top_margin: f64,
    pub bottom_margin: f64,
    pub vertical_align: u8,
    pub is_bg_filled: bool,
    pub text_colour: [u8; 4],
    pub default_tab_stop: f64,
    pub text_direction: u8,
}

/// A formula/value field referenced from shape text (`0x1e` placeholder).
#[derive(Debug, Clone, PartialEq)]
pub enum Field {
    /// String-valued field resolved against the document name table.
    Text { name_id: i32, format_string_id: i32 },
    /// Numeric (or date) valued field.
    Numeric {
        format: u16,
        cell_type: u8,
        number: f64,
        format_string_id: i32,
    },
}

/// One geometry element (a "row" of a geometry section).
#[derive(Debug, Clone, PartialEq)]
pub enum GeomElem {
    MoveTo {
        x: f64,
        y: f64,
    },
    LineTo {
        x: f64,
        y: f64,
    },
    ArcTo {
        x: f64,
        y: f64,
        bow: f64,
    },
    InfiniteLine {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
    Ellipse {
        cx: f64,
        cy: f64,
        x_left: f64,
        y_left: f64,
        x_top: f64,
        y_top: f64,
    },
    EllipticalArcTo {
        x3: f64,
        y3: f64,
        x2: f64,
        y2: f64,
        angle: f64,
        eccentricity: f64,
    },
    SplineStart {
        x: f64,
        y: f64,
        second_knot: f64,
        first_knot: f64,
        last_knot: f64,
        degree: u8,
    },
    SplineKnot {
        x: f64,
        y: f64,
        knot: f64,
    },
    PolylineTo {
        x: f64,
        y: f64,
        points: Vec<(f64, f64)>,
    },
    NurbsTo {
        x: f64,
        y: f64,
        x_type: u8,
        y_type: u8,
        degree: u16,
        points: Vec<(f64, f64)>,
        knots: Vec<f64>,
        weights: Vec<f64>,
    },
}

/// One geometry section of a shape.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Geometry {
    pub no_fill: bool,
    pub no_line: bool,
    pub no_show: bool,
    pub elements: Vec<GeomElem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShapeKind {
    #[default]
    Shape,
    Group,
    Foreign,
}

/// A drawn shape. Coordinates are Visio world units (inches), origin at the
/// page's lower-left corner with the y-axis pointing up.
#[derive(Debug, Clone, Default)]
pub struct Shape {
    pub id: u32,
    pub kind: ShapeKind,
    pub parent: u32,
    pub master_page: u32,
    pub master_shape: u32,
    pub line_style_id: u32,
    pub fill_style_id: u32,
    pub text_style_id: u32,
    pub xform: XForm,
    pub xform_1d: Option<XForm1D>,
    pub line: Option<LineStyle>,
    pub fill: Option<FillStyle>,
    pub text_block: Option<TextBlockStyle>,
    pub hide_text: bool,
    /// Raw text bytes; decode depends on [`TextFormat`].
    pub text: Vec<u8>,
    pub text_format: TextFormat,
    /// ANSI codepage of the shape's character-format font (v6 non-Latin text).
    pub font_codepage: Option<u8>,
    pub fields: BTreeMap<u32, Field>,
    /// Trechos de letra, na ordem do texto.
    pub chars: Vec<CharRun>,
    pub align: Option<u8>,
    pub has_xform: bool,
    pub txt_xform: Option<XForm>,
    pub geometries: Vec<Geometry>,
    /// Layer membership string (raw, undocumented beyond ordering).
    pub layer_membership: Vec<u8>,
    /// Foreign (image/OLE) payload, when this is a foreign shape.
    pub foreign: Option<Foreign>,
    pub children: Vec<Shape>,
}

#[derive(Debug, Clone, Default)]
pub struct Foreign {
    pub ftype: u32,
    pub format: u32,
    pub offset_x: f64,
    pub offset_y: f64,
    pub width: f64,
    pub height: f64,
    pub data: Vec<u8>,
}

/// NURBS definition stored in a shape-data chunk (referenced by NURBS_TO).
#[derive(Debug, Clone)]
pub struct NurbsData {
    pub degree: u16,
    pub x_type: u8,
    pub y_type: u8,
    pub points: Vec<(f64, f64)>,
    pub knots: Vec<f64>,
    pub weights: Vec<f64>,
}

/// Polyline definition stored in a shape-data chunk (referenced by POLYLINE_TO).
#[derive(Debug, Clone)]
pub struct PolylineData {
    pub x_type: u8,
    pub y_type: u8,
    pub points: Vec<(f64, f64)>,
}

/// One page of the drawing.
#[derive(Debug, Clone, Default)]
pub struct Page {
    pub id: u32,
    pub name: String,
    pub background: bool,
    pub background_page_id: u32,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    /// Flat shapes in stream order (tree built from `parent` ids later).
    pub shapes: Vec<Shape>,
}

/// Fully parsed Visio document.
#[derive(Debug, Clone, Default)]
pub struct Doc {
    /// Binary format version of the VisioDocument stream (6 or 11).
    pub version: u8,
    pub pages: Vec<Page>,
    /// Document name table: name id -> text (NAME2 / NAME chunks).
    pub names: BTreeMap<u32, String>,
    /// Formas dos estênceis do arquivo.
    pub masters: Vec<Page>,
}

/// Um trecho de texto com a mesma letra.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharRun {
    pub count: u32,
    pub font: String,
    pub colour: [u8; 4],
    pub size: f64,
    /// 1 negrito, 2 itálico, 4 sublinhado, 8 versalete.
    pub style: u8,
    /// 1 sobrescrito, 2 subscrito.
    pub pos: u8,
    pub strike: bool,
}

/// Folha de estilos: o que uma forma usa quando nem ela nem o mestre dizem.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    pub line: Option<LineStyle>,
    pub fill: Option<FillStyle>,
    pub text_block: Option<TextBlockStyle>,
    pub chars: Vec<CharRun>,
    pub align: Option<u8>,
    pub line_parent: u32,
    pub fill_parent: u32,
    pub text_parent: u32,
}
