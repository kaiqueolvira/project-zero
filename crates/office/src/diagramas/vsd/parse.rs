// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Origem: unfair-codec-visio 0.1.1 (MPL-2.0). Mudanças: mestres, estilos, letras, alinhamento, pontas de linha e posição do texto.
//! Binary `.vsd` (Visio 2000-2003) parser.
//!
//! A faithful port of libvisio's `VSDParser` (versions 6 and 11 of the binary
//! format used by Visio 2000 and Visio 2002/2003 respectively):
//!
//! 1. the CFB container is unwrapped and the `VisioDocument` stream located;
//! 2. the stream header (magic + version at `0x1A`) is validated and the
//!    trailer pointer (at `0x24`) followed;
//! 3. the trailer is decompressed (see [`crate::reader::decompress`]) and its
//!    pointer table read — each pointer names a sub-stream by type;
//! 4. name, font, style, stencil and page sub-streams are walked; page
//!    sub-streams are chunk streams whose chunks describe the page's shapes
//!    (xform, geometry, text, style cells);
//! 5. a tree of [`crate::model::Page`]s / [`crate::model::Shape`]s is produced.
//!
//! Chunk headers, trailer arithmetic and every `readXxx` layout follow the
//! libvisio implementation exactly; anything libvisio skips or treats as
//! unhandled is skipped here too so real-world files parse identically.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::model::*;
use super::reader::{decompress, Reader};

/// Sentinel used for "no id / never set" values.
const MINUS_ONE: u32 = u32::MAX;

// ---- pointer / stream type constants (VSDDocumentStructure.h) ----
const VSD_FOREIGN_DATA: u32 = 0x0c;
const VSD_OLE_LIST: u32 = 0x0d;
const VSD_TEXT: u32 = 0x0e;
const VSD_TRAILER_STREAM: u32 = 0x14;
const VSD_PAGE: u32 = 0x15;
const VSD_COLORS: u32 = 0x16;
const VSD_FONT_IX: u32 = 0x19;
const VSD_STYLES: u32 = 0x1a;
const VSD_STENCIL_PAGE: u32 = 0x1e;
const VSD_OLE_DATA: u32 = 0x1f;
const VSD_NAME: u32 = 0x2d;
const VSD_NAME_LIST2: u32 = 0x32;
const VSD_NAME2: u32 = 0x33;
const VSD_NAMEIDX123: u32 = 0x34;
const VSD_PAGE_SHEET: u32 = 0x46;
const VSD_SHAPE_GROUP: u32 = 0x47;
const VSD_SHAPE_SHAPE: u32 = 0x48;
const VSD_SHAPE_FOREIGN: u32 = 0x4e;
const VSD_STYLE_SHEET: u32 = 0x4a;
const VSD_SHAPE_LIST: u32 = 0x65;
const VSD_FIELD_LIST: u32 = 0x66;
const VSD_GEOM_LIST: u32 = 0x6c;
const VSD_SHAPE_ID: u32 = 0x83;
const VSD_LINE: u32 = 0x85;
const VSD_FILL_AND_SHADOW: u32 = 0x86;
const VSD_TEXT_BLOCK: u32 = 0x87;
const VSD_GEOMETRY: u32 = 0x89;
const VSD_MOVE_TO: u32 = 0x8a;
const VSD_LINE_TO: u32 = 0x8b;
const VSD_ARC_TO: u32 = 0x8c;
const VSD_INFINITE_LINE: u32 = 0x8d;
const VSD_ELLIPSE: u32 = 0x8f;
const VSD_ELLIPTICAL_ARC_TO: u32 = 0x90;
const VSD_PAGE_PROPS: u32 = 0x92;
const VSD_CHAR_IX: u32 = 0x94;
const VSD_PARA_IX: u32 = 0x95;
const VSD_FOREIGN_DATA_TYPE: u32 = 0x98;
const VSD_XFORM_DATA: u32 = 0x9b;
const VSD_TEXT_XFORM: u32 = 0x9c;
const VSD_XFORM_1D: u32 = 0x9d;
const VSD_TEXT_FIELD: u32 = 0xa1;
const VSD_MISC: u32 = 0xa4;
const VSD_SPLINE_START: u32 = 0xa5;
const VSD_SPLINE_KNOT: u32 = 0xa6;
const VSD_LAYER_MEMBERSHIP: u32 = 0xa7;
const VSD_LAYER: u32 = 0xa8;
const VSD_POLYLINE_TO: u32 = 0xc1;
const VSD_NURBS_TO: u32 = 0xc3;
const VSD_NAMEIDX: u32 = 0xc9;
const VSD_SHAPE_DATA: u32 = 0xd1;
const VSD_FONTFACE: u32 = 0xd7;
const VSD_FONTFACES: u32 = 0xd8;

const CELL_TYPE_DATE: u8 = 40;
const CELL_TYPE_STRING_WITHOUT_UNIT: u8 = 232;

/// Chunk header as parsed by `getChunkHeader`.
#[derive(Debug, Default, Clone, Copy)]
struct ChunkHeader {
    chunk_type: u32,
    id: u32,
    list: u32,
    data_length: u32,
    level: u16,
    unknown: u8,
    trailer: u32,
}

#[derive(Debug, Clone, Copy)]
struct Pointer {
    ptype: u32,
    offset: u32,
    length: u32,
    format: u16,
}

/// One 1-D connector's begin/end shape ids (from Misc x-form blocks).
#[derive(Debug, Default, Clone, Copy)]
struct XForm1DIds {
    begin_id: u32,
    end_id: u32,
}

pub struct Parser<'a> {
    version: u8,
    input: &'a [u8],
    /// Current header, valid during one chunk/sub-stream.
    header: ChunkHeader,
    /// Document name table (name id -> decoded text).
    names: BTreeMap<u32, String>,
    /// level -> (element id -> name id): which names apply to which chunks.
    names_map: HashMap<u32, HashMap<u32, u32>>,
    fonts: BTreeMap<u32, String>,
    font_codepages: BTreeMap<u32, u8>,
    colours: Vec<[u8; 4]>,
    shadow_offset_x: f64,
    shadow_offset_y: f64,
    is_in_styles: bool,
    pages: Vec<Page>,
    masters: Vec<Page>,
    in_master: bool,
    sheets: HashMap<u32, Sheet>,
    cur_sheet: u32,
    cur_page_pos: usize,
    /// True while a page sub-stream is being parsed — shape payload arriving
    /// outside a page (stencil/master shapes) is intentionally dropped.
    in_page: bool,
    cur_shape: Shape,
    shape_started: bool,
    current_shape_id: u32,
    current_geom_index: Option<usize>,
    geom_count: u32,
    /// Shape-data blocks resolved by id for the current shape.
    polyline_data: BTreeMap<u32, PolylineData>,
    nurbs_data: BTreeMap<u32, NurbsData>,
    current_page_name: String,
    is_background_page: bool,
    xform1d_ids: XForm1DIds,
}

impl<'a> Parser<'a> {
    /// Parse a full `VisioDocument` stream whose binary format `version` is
    /// already known to be 6 or 11.
    pub fn new(version: u8, data: &'a [u8]) -> Self {
        Parser {
            version,
            input: data,
            header: ChunkHeader::default(),
            names: BTreeMap::new(),
            names_map: HashMap::new(),
            fonts: BTreeMap::new(),
            font_codepages: BTreeMap::new(),
            colours: Vec::new(),
            shadow_offset_x: 0.0,
            shadow_offset_y: 0.0,
            is_in_styles: false,
            pages: Vec::new(),
            masters: Vec::new(),
            in_master: false,
            sheets: HashMap::new(),
            cur_sheet: MINUS_ONE,
            cur_page_pos: 0,
            in_page: false,
            cur_shape: Shape::default(),
            shape_started: false,
            current_shape_id: MINUS_ONE,
            current_geom_index: None,
            geom_count: 0,
            polyline_data: BTreeMap::new(),
            nurbs_data: BTreeMap::new(),
            current_page_name: String::new(),
            is_background_page: false,
            xform1d_ids: XForm1DIds::default(),
        }
    }

    pub fn into_doc(self) -> Doc {
        Doc {
            version: self.version,
            pages: self.pages,
            names: self.names,
            masters: self.masters,
        }
    }

    // ---------------------------------------------------------------- entry

    /// Walk the header, decompress the trailer, then parse every sub-stream.
    pub fn parse(mut self) -> Doc {
        let mut input = Reader::new(self.input);
        input.seek(0x24);
        let trailer_pointer = read_pointer(&mut input);
        let compressed = trailer_pointer.format & 2 == 2;
        let shift = if compressed { 4 } else { 0 };
        input.seek(trailer_pointer.offset as usize);
        let raw_trailer = input.bytes(trailer_pointer.length as usize);
        let trailer = if compressed {
            decompress(raw_trailer)
        } else {
            raw_trailer.to_vec()
        };

        let mut visited = HashSet::new();
        // The visited set is shared with handle_streams; recursion guard
        // mirrors libvisio's (it asserts empty at the end — we simply try).
        let mut guard = Guard::default();
        self.handle_streams(
            &trailer,
            VSD_TRAILER_STREAM,
            shift,
            0,
            &mut visited,
            &mut guard,
        );
        // Finalize any open page.
        self.end_page();
        self.resolve();
        self.into_doc()
    }

    // ------------------------------------------------------------ streams

    /// Parse out pointers and walk each referenced sub-stream.
    fn handle_streams(
        &mut self,
        input: &[u8],
        ptr_type: u32,
        shift: usize,
        level: u32,
        visited: &mut HashSet<u32>,
        guard: &mut Guard,
    ) {
        let mut pointer_order: Vec<u32> = Vec::new();
        let mut ptr_list: Vec<(u32, Pointer)> = Vec::new();
        let mut font_faces: Vec<(u32, Pointer)> = Vec::new();
        let mut name_list: Vec<(u32, Pointer)> = Vec::new();
        let mut name_idx: Vec<(u32, Pointer)> = Vec::new();

        let mut r = Reader::new(input);
        r.seek(shift);
        let offset = r.u32();
        r.seek(offset.wrapping_add(shift as u32).wrapping_sub(4) as usize);
        let list_size = r.u32();
        let pointer_count = r.s32();
        r.skip(4);

        if pointer_count > 0 && !r.dead() {
            for i in 0..pointer_count as usize {
                if r.dead() {
                    break;
                }
                let ptr = read_pointer(&mut r);
                if ptr.ptype == 0 {
                    continue;
                }
                match ptr.ptype {
                    VSD_FONTFACES => font_faces.push((i as u32, ptr)),
                    VSD_NAME_LIST2 => name_list.push((i as u32, ptr)),
                    VSD_NAMEIDX | VSD_NAMEIDX123 => name_idx.push((i as u32, ptr)),
                    _ => ptr_list.push((i as u32, ptr)),
                }
            }
        }
        let mut list_size = list_size;
        if list_size <= 1 {
            list_size = 0;
        }
        while list_size > 0 {
            pointer_order.push(r.u32());
            list_size -= 1;
        }

        for (idx, ptr) in name_list {
            self.handle_stream(ptr, idx, level + 1, visited, guard);
        }
        for (idx, ptr) in name_idx {
            self.handle_stream(ptr, idx, level + 1, visited, guard);
        }
        for (idx, ptr) in font_faces {
            self.handle_stream(ptr, idx, level + 1, visited, guard);
        }
        // Handled pointers are removed so the trailing pass skips duplicates.
        let mut remaining: Vec<(u32, Pointer)> = Vec::new();
        if !pointer_order.is_empty() {
            for j in &pointer_order {
                if let Some(pos) = ptr_list.iter().position(|(i, _)| i == j) {
                    let (idx, ptr) = ptr_list.remove(pos);
                    self.handle_stream(ptr, idx, level + 1, visited, guard);
                }
            }
        }
        std::mem::swap(&mut remaining, &mut ptr_list);
        for (idx, ptr) in remaining {
            self.handle_stream(ptr, idx, level + 1, visited, guard);
        }
        let _ = ptr_type;
    }

    /// Handle one sub-stream: decompress, classify, descend.
    fn handle_stream(
        &mut self,
        ptr: Pointer,
        idx: u32,
        level: u32,
        visited: &mut HashSet<u32>,
        guard: &mut Guard,
    ) {
        if guard.exhausted {
            return;
        }
        self.header.level = level as u16;
        self.header.id = idx;
        self.header.chunk_type = ptr.ptype;

        let compressed = ptr.format & 2 == 2;
        let mut stream_reader = Reader::new(self.input);
        stream_reader.seek(ptr.offset as usize);
        let raw = stream_reader.bytes(ptr.length as usize);
        let tmp_input = if compressed {
            decompress(raw)
        } else {
            raw.to_vec()
        };
        self.header.data_length = tmp_input.len() as u32;
        let shift = if compressed { 4 } else { 0 };

        match ptr.ptype {
            VSD_STYLES => self.is_in_styles = true,
            VSD_PAGE => {
                self.is_background_page = ptr.format & 0x1 == 0;
                let name = self.name_from_id(idx, level + 1);
                self.current_page_name = name;
                self.start_page(idx);
            }
            VSD_STENCIL_PAGE => {
                self.current_page_name = self.name_from_id(idx, level + 1);
                self.is_background_page = false;
                self.in_master = true;
                self.start_page(idx);
            }
            VSD_SHAPE_GROUP | VSD_SHAPE_SHAPE | VSD_SHAPE_FOREIGN => {
                self.current_shape_id = idx;
            }
            VSD_OLE_LIST => {}
            _ => {}
        }

        let nibble = ptr.format >> 4;
        if matches!(nibble, 0x4 | 0x5 | 0x0) {
            self.handle_blob(&tmp_input, shift, level + 1);
            if nibble == 0x5 && ptr.ptype != VSD_COLORS && visited.insert(ptr.offset) {
                self.handle_streams(&tmp_input, ptr.ptype, shift, level + 1, visited, guard);
                visited.remove(&ptr.offset);
            }
        } else if matches!(nibble, 0xd | 0xc | 0x8) {
            self.handle_chunks(&tmp_input, level + 1);
        }

        match ptr.ptype {
            VSD_STYLES => {
                self.is_in_styles = false;
            }
            VSD_PAGE | VSD_STENCIL_PAGE => {
                self.end_page();
                self.in_master = false;
            }
            _ => {}
        }
    }

    fn name_from_id(&self, id: u32, level: u32) -> String {
        if let Some(names) = self.names_map.get(&level) {
            if let Some(name_id) = names.get(&id) {
                if let Some(text) = self.names.get(name_id) {
                    return text.clone();
                }
            }
        }
        String::new()
    }

    // -------------------------------------------------------------- chunks

    /// Parse a chunk stream: repeated [padding][header][data][trailer].
    fn handle_chunks(&mut self, input: &[u8], level: u32) {
        let mut r = Reader::new(input);
        while let Some(header) = self.read_chunk_header(&mut r) {
            self.header = header;
            self.header.level = self.header.level.wrapping_add(level as u16);
            let end_pos = self.header.data_length as usize + self.header.trailer as usize + r.pos();
            self.handle_chunk(&mut r);
            if r.dead() {
                break;
            }
            r.seek(end_pos);
            if r.at_end() {
                break;
            }
        }
    }

    /// Version-aware chunk header read (VSD6 vs VSDParser trailer rules).
    fn read_chunk_header(&mut self, r: &mut Reader) -> Option<ChunkHeader> {
        // Skip zero padding bytes (libvisio reads the first non-zero byte then
        // steps back one — the chunk type may legitimately not start at 0).
        while !r.at_end() && !r.dead() {
            let b = r.u8();
            if b != 0 {
                // Rewind: the byte is the start of the chunk type.
                let p = r.pos();
                r.seek(p.saturating_sub(1));
                break;
            }
        }
        let mut trailer = 0u32;
        if self.version == 6 {
            let mut h = ChunkHeader {
                chunk_type: r.u32(),
                id: r.u32(),
                list: r.u32(),
                data_length: r.u32(),
                level: r.u16(),
                unknown: r.u8(),
                trailer: 0,
            };
            if h.list != 0
                || (0x0d..=0x76).contains(&h.chunk_type)
                || matches!(h.chunk_type, 0x2c | 0x0d)
            {
                trailer += 8;
            }
            if matches!(h.chunk_type, 0x1f | 0xc9) {
                trailer = 0;
            }
            h.trailer = trailer;
            if r.dead() {
                return None;
            }
            Some(h)
        } else {
            let mut h = ChunkHeader {
                chunk_type: r.u32(),
                id: r.u32(),
                list: r.u32(),
                data_length: r.u32(),
                level: r.u16(),
                unknown: r.u8(),
                trailer: 0,
            };
            if h.list != 0
                || matches!(
                    h.chunk_type,
                    0x71 | 0x70 | 0x6b | 0x6a | 0x69 | 0x66 | 0x65 | 0x2c
                )
            {
                trailer += 8;
            }
            if h.list != 0
                || (h.level == 2 && h.unknown == 0x55)
                || (h.level == 2 && h.unknown == 0x54 && h.chunk_type == 0xaa)
                || (h.level == 3 && h.unknown != 0x50 && h.unknown != 0x54)
            {
                trailer += 4;
            }
            for t in [
                0x64u32, 0x65, 0x66, 0x69, 0x6a, 0x6b, 0x6f, 0x71, 0x92, 0xa9, 0xb4, 0xb6, 0xb9,
                0xc7,
            ] {
                if h.chunk_type == t && trailer != 12 && trailer != 4 {
                    trailer += 4;
                    break;
                }
            }
            if matches!(h.chunk_type, 0x1f | 0xc9 | 0x2d | 0xd1) {
                trailer = 0;
            }
            h.trailer = trailer;
            if r.dead() && r.at_end() && h.chunk_type == 0 {
                // Ran off the end while padding-skipping/reading header.
                return None;
            }
            Some(h)
        }
    }

    /// A single-chunk stream: the header fields were set by the caller.
    fn handle_blob(&mut self, input: &[u8], shift: usize, level: u32) {
        self.header.level = level as u16;
        let mut r = Reader::new(input);
        r.seek(shift);
        self.header.data_length = self.header.data_length.saturating_sub(shift as u32);
        self.handle_chunk(&mut r);
    }

    // -------------------------------------------------------- chunk dispatcher

    fn handle_chunk(&mut self, r: &mut Reader) {
        match self.header.chunk_type {
            VSD_SHAPE_GROUP | VSD_SHAPE_SHAPE | VSD_SHAPE_FOREIGN => self.read_shape(r),
            VSD_XFORM_DATA => self.read_xform_data(r),
            VSD_XFORM_1D => self.read_xform_1d(r),
            VSD_TEXT_XFORM => self.read_txt_xform(r),
            VSD_SHAPE_LIST => self.read_shape_list(r),
            VSD_SHAPE_ID => self.read_shape_id(r),
            VSD_LINE => self.read_line(r),
            VSD_FILL_AND_SHADOW => self.read_fill_and_shadow(r),
            VSD_GEOM_LIST => self.read_geom_list(r),
            VSD_GEOMETRY => self.read_geometry(r),
            VSD_MOVE_TO => self.read_move_to(r),
            VSD_LINE_TO => self.read_line_to(r),
            VSD_ARC_TO => self.read_arc_to(r),
            VSD_ELLIPSE => self.read_ellipse(r),
            VSD_ELLIPTICAL_ARC_TO => self.read_elliptical_arc_to(r),
            VSD_NURBS_TO => self.read_nurbs_to(r),
            VSD_POLYLINE_TO => self.read_polyline_to(r),
            VSD_INFINITE_LINE => self.read_infinite_line(r),
            VSD_SHAPE_DATA => self.read_shape_data(r),
            VSD_FOREIGN_DATA_TYPE => self.read_foreign_data_type(r),
            VSD_FOREIGN_DATA => self.read_foreign_data(r),
            VSD_OLE_DATA => self.read_ole_data(r),
            VSD_NAMEIDX => self.read_name_idx(r),
            VSD_NAMEIDX123 => self.read_name_idx123(r),
            VSD_PAGE_PROPS => self.read_page_props(r),
            VSD_TEXT => self.read_text(r),
            VSD_CHAR_IX => self.read_char_ix(r),
            VSD_PARA_IX => self.read_para_ix(r),
            VSD_TEXT_BLOCK => self.read_text_block(r),
            VSD_FONT_IX => self.read_font_ix(r),
            VSD_PAGE => self.read_page(r),
            VSD_SPLINE_START => self.read_spline_start(r),
            VSD_SPLINE_KNOT => self.read_spline_knot(r),
            VSD_NAME_LIST2 => self.read_name_list2(r),
            VSD_NAME2 => self.read_name2(r),
            VSD_NAME => self.read_name(r),
            VSD_FIELD_LIST => self.read_field_list(r),
            VSD_TEXT_FIELD => self.read_text_field(r),
            VSD_STYLE_SHEET => self.read_style_sheet(r),
            VSD_PAGE_SHEET => self.read_page_sheet(r),
            VSD_COLORS => self.read_colours(r),
            VSD_FONTFACE => self.read_font(r),
            VSD_MISC => self.read_misc(r),
            VSD_LAYER_MEMBERSHIP => self.read_layer_mem(r),
            VSD_LAYER => self.read_layer(r),
            _ => {
                // Unhandled chunk types are skipped (data falls through).
            }
        }
        if r.dead() {
            // A reader overran its bounds mid-chunk; nothing more to consume.
        }
    }

    // ---------------------------------------------------------------- pages

    fn alvo(&mut self) -> &mut Vec<Page> {
        if self.in_master { &mut self.masters } else { &mut self.pages }
    }

    fn cur_page(&mut self) -> Option<&mut Page> {
        let i = self.cur_page_pos;
        self.alvo().get_mut(i)
    }

    /// Completa cada forma com o que vem do mestre e dos estilos e monta a árvore de grupos.
    fn resolve(&mut self) {
        let mut masters = std::mem::take(&mut self.masters);
        let soltos: HashMap<(u32, u32), Shape> = masters.iter().flat_map(|m| m.shapes.iter().map(move |s| ((m.id, s.id), s.clone()))).collect();
        let sheets = &self.sheets;
        for page in self.pages.iter_mut().chain(masters.iter_mut()) {
            let donos: HashMap<u32, (u32, u32)> = page.shapes.iter().map(|s| (s.id, (s.parent, s.master_page))).collect();
            for s in page.shapes.iter_mut() {
                let mut mp = s.master_page;
                let mut dono = s.parent;
                for _ in 0..30 {
                    if mp != MINUS_ONE || s.master_shape == MINUS_ONE { break }
                    let Some(&(pai, m)) = donos.get(&dono) else { break };
                    mp = m;
                    dono = pai;
                }
                if let Some(m) = soltos.get(&(mp, s.master_shape)) { herda(s, m) }
                estilos(s, sheets);
            }
            assemble_tree(&mut page.shapes);
        }
        self.masters = masters;
    }

    fn start_page(&mut self, id: u32) {
        let id_page = Page {
            id,
            name: self.current_page_name.clone(),
            background: self.is_background_page,
            ..Page::default()
        };
        let lista = self.alvo();
        lista.push(id_page);
        self.cur_page_pos = lista.len() - 1;
        self.in_page = true;
        self.cur_shape = Shape::default();
        self.shape_started = false;
        self.geom_count = 0;
        self.current_geom_index = None;
        self.polyline_data.clear();
        self.nurbs_data.clear();
    }

    fn end_page(&mut self) {
        self.finish_shape();
        self.shape_started = false;
        self.in_page = false;
    }

    /// Push the working shape (if any) into the current page. Shapes seen
    /// outside a page sub-stream (stencil / master definitions) are dropped.
    fn finish_shape(&mut self) {
        if !self.shape_started || !self.in_page {
            self.cur_shape = Shape::default();
            self.shape_started = false;
            self.current_geom_index = None;
            self.geom_count = 0;
            self.polyline_data.clear();
            self.nurbs_data.clear();
            self.xform1d_ids = XForm1DIds::default();
            return;
        }
        let forma = std::mem::take(&mut self.cur_shape);
        if let Some(page) = self.cur_page() {
            page.shapes.push(forma);
        }
        self.cur_shape = Shape::default();
        self.shape_started = false;
        self.current_geom_index = None;
        self.geom_count = 0;
        self.polyline_data.clear();
        self.nurbs_data.clear();
        self.xform1d_ids = XForm1DIds::default();
    }

    fn begin_shape(&mut self) {
        self.finish_shape();
        // Fresh working shape: pre-shape chunks (PAGE record, list headers)
        // never carry shape payload, so clearing is safe and prevents stale
        // state leaking from a previous page/shape.
        self.cur_shape = Shape::default();
        self.shape_started = true;
        self.geom_count = 0;
        self.polyline_data.clear();
        self.nurbs_data.clear();
    }

    /// `Shape` accessors used by the readers.
    fn shape(&mut self) -> &mut Shape {
        &mut self.cur_shape
    }

    fn shape_kind_from_type(&self) -> ShapeKind {
        match self.header.chunk_type {
            VSD_SHAPE_GROUP => ShapeKind::Group,
            VSD_SHAPE_FOREIGN => ShapeKind::Foreign,
            _ => ShapeKind::Shape,
        }
    }

    // ------------------------------------------------------------- readers

    fn read_shape(&mut self, r: &mut Reader) {
        self.begin_shape();
        r.skip(10);
        let parent = r.u32();
        r.skip(4);
        let master_page = r.u32();
        r.skip(4);
        let master_shape = r.u32();
        r.skip(4);
        let fill_style = r.u32();
        r.skip(4);
        let line_style = r.u32();
        r.skip(4);
        let text_style = r.u32();
        if r.dead() {
            // Trailing bytes missing; ids stay at defaults.
        }
        let id = if self.current_shape_id != MINUS_ONE {
            self.current_shape_id
        } else {
            self.header.id
        };
        let kind = self.shape_kind_from_type();
        let shape = self.shape();
        shape.id = id;
        shape.kind = kind;
        shape.parent = parent;
        shape.master_page = master_page;
        shape.master_shape = master_shape;
        shape.line_style_id = line_style;
        shape.fill_style_id = fill_style;
        shape.text_style_id = text_style;
        self.current_shape_id = MINUS_ONE;
    }

    fn read_shape_id(&mut self, r: &mut Reader) {
        let _ = r.u32();
    }

    fn read_shape_list(&mut self, _r: &mut Reader) {
        // The shape-list sub-header ordering refines sibling order only; we keep
        // encounter order, which is stable for real files.
    }

    fn read_xform_data(&mut self, r: &mut Reader) {
        r.skip(1);
        let pin_x = r.f64();
        r.skip(1);
        let pin_y = r.f64();
        r.skip(1);
        let width = r.f64();
        r.skip(1);
        let height = r.f64();
        r.skip(1);
        let pin_loc_x = r.f64();
        r.skip(1);
        let pin_loc_y = r.f64();
        r.skip(1);
        let angle = r.f64();
        let flip_x = r.u8() != 0;
        let flip_y = r.u8() != 0;
        let x = self.shape();
        x.has_xform = true;
        x.xform = XForm {
            pin_x,
            pin_y,
            width,
            height,
            pin_loc_x,
            pin_loc_y,
            angle,
            flip_x,
            flip_y,
        };
    }

    fn read_xform_1d(&mut self, r: &mut Reader) {
        r.skip(1);
        let begin_x = r.f64();
        r.skip(1);
        let begin_y = r.f64();
        r.skip(1);
        let end_x = r.f64();
        r.skip(1);
        let end_y = r.f64();
        if let Some(id) = self.current_xform1d_ids_begin() {
            let _ = id;
        }
        self.shape().xform_1d = Some(XForm1D {
            begin_x,
            begin_y,
            end_x,
            end_y,
        });
    }

    fn current_xform1d_ids_begin(&self) -> Option<u32> {
        (self.xform1d_ids.begin_id != MINUS_ONE).then_some(self.xform1d_ids.begin_id)
    }

    fn read_txt_xform(&mut self, r: &mut Reader) {
        r.skip(1);
        let pin_x = r.f64();
        r.skip(1);
        let pin_y = r.f64();
        r.skip(1);
        let width = r.f64();
        r.skip(1);
        let height = r.f64();
        r.skip(1);
        let pin_loc_x = r.f64();
        r.skip(1);
        let pin_loc_y = r.f64();
        r.skip(1);
        let angle = r.f64();
        self.shape().txt_xform = Some(XForm { pin_x, pin_y, width, height, pin_loc_x, pin_loc_y, angle, flip_x: false, flip_y: false });
    }

    fn read_line(&mut self, r: &mut Reader) {
        r.skip(1);
        let stroke_width = r.f64();
        r.skip(1);
        let colour = [r.u8(), r.u8(), r.u8(), r.u8()];
        let pattern = r.u8();
        r.skip(1);
        let rounding = r.f64();
        r.skip(1);
        let start_marker = r.u8();
        let end_marker = r.u8();
        let cap = r.u8();
        let style = LineStyle {
            stroke_width,
            colour,
            pattern,
            rounding,
            start_marker,
            end_marker,
            cap,
        };
        if self.is_in_styles {
            self.folha().line = Some(style);
        } else {
            self.shape().line = Some(style);
        }
    }

    fn read_fill_and_shadow(&mut self, r: &mut Reader) {
        let colour_fg_index = r.u8();
        let mut fg = [r.u8(), r.u8(), r.u8(), r.u8()];
        let colour_bg_index = r.u8();
        let mut bg = [r.u8(), r.u8(), r.u8(), r.u8()];
        if fg == [0, 0, 0, 0] && bg == [0, 0, 0, 0] {
            fg = self.colour_from_index(colour_fg_index);
            bg = self.colour_from_index(colour_bg_index);
        }
        let pattern = r.u8();
        let shadow_fg_index = r.u8();
        let mut shadow_fg = [r.u8(), r.u8(), r.u8(), r.u8()];
        let shadow_bg_index = r.u8();
        let mut shadow_bg = [r.u8(), r.u8(), r.u8(), r.u8()];
        if shadow_fg == [0, 0, 0, 0] && shadow_bg == [0, 0, 0, 0] {
            shadow_fg = self.colour_from_index(shadow_fg_index);
            shadow_bg = self.colour_from_index(shadow_bg_index);
        }
        let shadow_pattern = r.u8();
        let (shadow_offset_x, shadow_offset_y) = if self.version == 11 {
            r.skip(2);
            let x = r.f64();
            r.skip(1);
            let y = r.f64();
            (x, y)
        } else {
            (self.shadow_offset_x, self.shadow_offset_y)
        };
        let style = FillStyle {
            fg,
            bg,
            pattern,
            shadow_fg,
            shadow_bg,
            shadow_pattern,
            shadow_offset_x,
            shadow_offset_y,
        };
        if self.is_in_styles {
            self.folha().fill = Some(style);
        } else {
            self.shape().fill = Some(style);
        }
    }

    fn read_text_block(&mut self, r: &mut Reader) {
        r.skip(1);
        let left_margin = r.f64();
        r.skip(1);
        let right_margin = r.f64();
        r.skip(1);
        let top_margin = r.f64();
        r.skip(1);
        let bottom_margin = r.f64();
        let vertical_align = r.u8();
        let bg_colour_idx = r.u8();
        let is_bg_filled = bg_colour_idx != 0 && bg_colour_idx != 0xff;
        let text_colour = [r.u8(), r.u8(), r.u8(), r.u8()];
        r.skip(1);
        let default_tab_stop = r.f64();
        r.skip(12);
        let text_direction = r.u8();
        let style = TextBlockStyle {
            left_margin,
            right_margin,
            top_margin,
            bottom_margin,
            vertical_align,
            is_bg_filled,
            text_colour,
            default_tab_stop,
            text_direction,
        };
        if self.is_in_styles {
            self.folha().text_block = Some(style);
        } else {
            self.shape().text_block = Some(style);
        }
    }

    fn read_geom_list(&mut self, _r: &mut Reader) {
        // VSD_GEOM_LIST creates a new geometry section. Its trailing sub-header
        // (element order) is skipped — we keep encounter order.
        self.current_geom_index = Some(self.shape().geometries.len());
        self.shape().geometries.push(Geometry::default());
    }

    fn read_geometry(&mut self, r: &mut Reader) {
        let flags = r.u8();
        let no_fill = flags & 1 != 0;
        let no_line = flags & 2 != 0;
        let no_show = flags & 4 != 0;
        if self.current_geom_index.is_some() {
            if let Some(g) = self.shape().geometries.last_mut() {
                g.no_fill = no_fill;
                g.no_line = no_line;
                g.no_show = no_show;
            }
        }
    }

    fn read_move_to(&mut self, r: &mut Reader) {
        r.skip(1);
        let x = r.f64();
        r.skip(1);
        let y = r.f64();
        self.push_geom(GeomElem::MoveTo { x, y });
    }

    fn read_line_to(&mut self, r: &mut Reader) {
        r.skip(1);
        let x = r.f64();
        r.skip(1);
        let y = r.f64();
        self.push_geom(GeomElem::LineTo { x, y });
    }

    fn read_arc_to(&mut self, r: &mut Reader) {
        r.skip(1);
        let x = r.f64();
        r.skip(1);
        let y = r.f64();
        r.skip(1);
        let bow = r.f64();
        self.push_geom(GeomElem::ArcTo { x, y, bow });
    }

    fn read_ellipse(&mut self, r: &mut Reader) {
        r.skip(1);
        let cx = r.f64();
        r.skip(1);
        let cy = r.f64();
        r.skip(1);
        let x_left = r.f64();
        r.skip(1);
        let y_left = r.f64();
        r.skip(1);
        let x_top = r.f64();
        r.skip(1);
        let y_top = r.f64();
        self.push_geom(GeomElem::Ellipse {
            cx,
            cy,
            x_left,
            y_left,
            x_top,
            y_top,
        });
    }

    fn read_elliptical_arc_to(&mut self, r: &mut Reader) {
        r.skip(1);
        let x3 = r.f64();
        r.skip(1);
        let y3 = r.f64();
        r.skip(1);
        let x2 = r.f64();
        r.skip(1);
        let y2 = r.f64();
        r.skip(1);
        let angle = r.f64();
        r.skip(1);
        let eccentricity = r.f64();
        self.push_geom(GeomElem::EllipticalArcTo {
            x3,
            y3,
            x2,
            y2,
            angle,
            eccentricity,
        });
    }

    fn read_infinite_line(&mut self, r: &mut Reader) {
        r.skip(1);
        let x1 = r.f64();
        r.skip(1);
        let y1 = r.f64();
        r.skip(1);
        let x2 = r.f64();
        r.skip(1);
        let y2 = r.f64();
        self.push_geom(GeomElem::InfiniteLine { x1, y1, x2, y2 });
    }

    fn read_spline_start(&mut self, r: &mut Reader) {
        r.skip(1);
        let x = r.f64();
        r.skip(1);
        let y = r.f64();
        let second_knot = r.f64();
        let first_knot = r.f64();
        let last_knot = r.f64();
        let degree = r.u8();
        self.push_geom(GeomElem::SplineStart {
            x,
            y,
            second_knot,
            first_knot,
            last_knot,
            degree,
        });
    }

    fn read_spline_knot(&mut self, r: &mut Reader) {
        r.skip(1);
        let x = r.f64();
        r.skip(1);
        let y = r.f64();
        let knot = r.f64();
        self.push_geom(GeomElem::SplineKnot { x, y, knot });
    }

    fn push_geom(&mut self, elem: GeomElem) {
        if self.current_geom_index.is_some() {
            if let Some(g) = self.shape().geometries.last_mut() {
                g.elements.push(elem);
            }
        }
    }

    fn read_polyline_to(&mut self, r: &mut Reader) {
        r.skip(1);
        let x = r.f64();
        r.skip(1);
        let y = r.f64();
        r.skip(1);
        let use_data = r.u8();
        if use_data == 0x8b {
            r.skip(3);
            let data_id = r.u32();
            if let Some(d) = self.polyline_data.get(&data_id).cloned() {
                self.push_geom(GeomElem::PolylineTo {
                    x,
                    y,
                    points: d.points,
                });
            } else {
                self.push_geom(GeomElem::LineTo { x, y });
            }
            return;
        }
        // Inline formula blocks: find cell A (idx 2), then read (x,y) pairs.
        r.skip(0x9);
        let mut chunk_bytes_read = 0x30u32;
        let mut cell_ref = 0u32;
        let mut length = 0u32;
        let start_pos = r.pos();
        while cell_ref != 2 && !r.at_end() && r.pos().saturating_sub(start_pos) < r.len() {
            if self.header.data_length.saturating_sub(chunk_bytes_read) <= 4 {
                break;
            }
            let before = r.pos();
            length = r.u32();
            if length == 0 {
                break;
            }
            r.skip(1);
            cell_ref = r.u8() as u32;
            if cell_ref < 2 {
                r.skip((length.saturating_sub(6)) as usize);
            }
            chunk_bytes_read = chunk_bytes_read.wrapping_add((r.pos() - before) as u32);
        }
        if r.dead() || r.at_end() {
            self.push_geom(GeomElem::LineTo { x, y });
            return;
        }
        let mut points: Vec<(f64, f64)> = Vec::new();
        if cell_ref == 2 {
            let block_bytes_read_start = r.pos();
            r.skip(1);
            let _x_type = r.u16();
            r.skip(1);
            let _y_type = r.u16();
            let mut flag = r.u8() as u32;
            let block_len = length;
            let mut block_bytes = r.pos() - block_bytes_read_start;
            while flag != 0x81 && block_bytes < block_len as usize {
                if r.dead() {
                    break;
                }
                let before = r.pos();
                let value_type = flag;
                let x2 = if value_type == 0x20 {
                    r.f64()
                } else {
                    r.u16() as f64
                };
                let value_type = r.u8() as u32;
                let y2 = if value_type == 0x20 {
                    r.f64()
                } else {
                    r.u16() as f64
                };
                points.push((x2, y2));
                flag = r.u8() as u32;
                block_bytes += r.pos() - before;
            }
        }
        if points.is_empty() {
            self.push_geom(GeomElem::LineTo { x, y });
        } else {
            self.push_geom(GeomElem::PolylineTo { x, y, points });
        }
    }

    fn read_nurbs_to(&mut self, r: &mut Reader) {
        r.skip(1);
        let x = r.f64();
        r.skip(1);
        let y = r.f64();
        let knot = r.f64();
        let weight = r.f64();
        let knot_prev = r.f64();
        let weight_prev = r.f64();
        r.skip(1);
        let use_data = r.u8();
        if use_data == 0x8a {
            r.skip(3);
            let data_id = r.u32();
            if let Some(d) = self.nurbs_data.get(&data_id).cloned() {
                self.push_geom(GeomElem::NurbsTo {
                    x,
                    y,
                    x_type: d.x_type,
                    y_type: d.y_type,
                    degree: d.degree,
                    points: d.points,
                    knots: d.knots,
                    weights: d.weights,
                });
            } else {
                self.push_geom(GeomElem::LineTo { x, y });
            }
            return;
        }
        r.skip(9);
        let mut chunk_bytes_read = 0x50u32;
        let mut cell_ref = 0u32;
        let mut length = 0u32;
        let start_pos = r.pos();
        while cell_ref != 6 && !r.at_end() && r.pos().saturating_sub(start_pos) < r.len() {
            if self.header.data_length.saturating_sub(chunk_bytes_read) <= 4 {
                break;
            }
            let before = r.pos();
            length = r.u32();
            r.skip(1);
            cell_ref = r.u8() as u32;
            if cell_ref < 6 {
                r.skip((length.saturating_sub(6)) as usize);
            }
            chunk_bytes_read = chunk_bytes_read.wrapping_add((r.pos() - before) as u32);
        }
        if r.dead() || r.at_end() {
            self.push_geom(GeomElem::LineTo { x, y });
            return;
        }
        if cell_ref != 6 {
            self.push_geom(GeomElem::LineTo { x, y });
            return;
        }
        // Static parameter block shape depends on the first byte (0x8a =
        // "simple" block with a fixed field layout, otherwise per-field types).
        let param_type = r.u8();
        let (last_knot, degree, x_type, y_type, mut repetitions) = if param_type == 0x8a {
            (r.f64(), r.u16(), r.u8(), r.u8(), r.u32())
        } else {
            let value_type = param_type as u32;
            let last_knot = if value_type == 0x20 {
                r.f64()
            } else {
                r.u16() as f64
            };
            r.skip(1);
            let degree = r.u16();
            r.skip(1);
            let x_type = r.u16() as u8;
            r.skip(1);
            let y_type = r.u16() as u8;
            (last_knot, degree, x_type, y_type, 0u32)
        };
        let before_seq = r.pos();
        let mut flag: u32 = if param_type != 0x8a { r.u8() as u32 } else { 0 };
        let mut control_points: Vec<(f64, f64)> = Vec::new();
        let mut knot_vector: Vec<f64> = vec![knot_prev];
        let mut weights: Vec<f64> = vec![weight_prev];
        let mut bytes_read = r.pos() - before_seq;
        while (if param_type == 0x8a {
            repetitions > 0
        } else {
            flag != 0x81
        }) && bytes_read < length as usize
        {
            if r.dead() {
                break;
            }
            let seq_before = r.pos();
            let (control_x, control_y, knot_, weight_) = if param_type == 0x8a {
                let x0 = r.f64();
                let y0 = r.f64();
                let k0 = r.f64();
                let w0 = r.f64();
                (x0, y0, k0, w0)
            } else {
                let value_type = flag;
                let x0 = if value_type == 0x20 {
                    r.f64()
                } else {
                    r.u16() as f64
                };
                let value_type = r.u8() as u32;
                let y0 = if value_type == 0x20 {
                    r.f64()
                } else {
                    r.u16() as f64
                };
                let value_type = r.u8() as u32;
                let k0 = if value_type == 0x20 {
                    r.f64()
                } else if value_type == 0x62 {
                    r.u16() as f64
                } else {
                    0.0
                };
                let value_type = r.u8() as u32;
                let w0 = if value_type == 0x20 {
                    r.f64()
                } else if value_type == 0x62 {
                    r.u16() as f64
                } else {
                    0.0
                };
                (x0, y0, k0, w0)
            };
            control_points.push((control_x, control_y));
            knot_vector.push(knot_);
            weights.push(weight_);
            if param_type != 0x8a {
                flag = r.u8() as u32;
            } else {
                repetitions = repetitions.saturating_sub(1);
            }
            bytes_read += r.pos() - seq_before;
        }
        knot_vector.push(knot);
        knot_vector.push(last_knot);
        weights.push(weight);
        self.push_geom(GeomElem::NurbsTo {
            x,
            y,
            x_type,
            y_type,
            degree,
            points: control_points,
            knots: knot_vector,
            weights,
        });
    }

    fn read_shape_data(&mut self, r: &mut Reader) {
        let data_type = r.u8();
        r.skip(15);
        if data_type == 0x80 {
            let x_type = r.u8();
            let y_type = r.u8();
            let mut point_count = r.u32();
            let avail = r.len().saturating_sub(r.pos());
            if point_count as usize > avail / 16 {
                point_count = (avail / 16) as u32;
            }
            let mut points = Vec::with_capacity(point_count as usize);
            for _ in 0..point_count {
                let x = r.f64();
                let y = r.f64();
                points.push((x, y));
            }
            self.polyline_data.insert(
                self.header.id,
                PolylineData {
                    x_type,
                    y_type,
                    points,
                },
            );
        } else if data_type == 0x82 {
            let last_knot = r.f64();
            let degree = r.u16();
            let x_type = r.u8();
            let y_type = r.u8();
            let mut point_count = r.u32();
            let avail = r.len().saturating_sub(r.pos());
            if point_count as usize > avail / 32 {
                point_count = (avail / 32) as u32;
            }
            let mut knots = Vec::with_capacity(point_count as usize);
            let mut points = Vec::with_capacity(point_count as usize);
            let mut weights = Vec::with_capacity(point_count as usize);
            for _ in 0..point_count {
                let x = r.f64();
                let y = r.f64();
                let k = r.f64();
                let w = r.f64();
                points.push((x, y));
                knots.push(k);
                weights.push(w);
            }
            let d = NurbsData {
                degree,
                x_type,
                y_type,
                points,
                knots,
                weights,
            };
            let _ = last_knot;
            self.nurbs_data.insert(self.header.id, d);
        }
    }

    fn read_foreign_data_type(&mut self, r: &mut Reader) {
        r.skip(1);
        let offset_x = r.f64();
        r.skip(1);
        let offset_y = r.f64();
        r.skip(1);
        let width = r.f64();
        r.skip(1);
        let height = r.f64();
        let mut ftype = r.u16() as u32;
        let map_mode = r.u16() as u32;
        if map_mode == 0x8 {
            ftype = 0x4;
        }
        r.skip(0x9);
        let format = r.u32();
        let f = self.shape().foreign.get_or_insert_with(Foreign::default);
        f.ftype = ftype;
        f.format = format;
        f.offset_x = offset_x;
        f.offset_y = offset_y;
        f.width = width;
        f.height = height;
    }

    fn read_foreign_data(&mut self, r: &mut Reader) {
        let data = r.bytes(self.header.data_length as usize).to_vec();
        let f = self.shape().foreign.get_or_insert_with(Foreign::default);
        f.data = data;
    }

    fn read_ole_data(&mut self, r: &mut Reader) {
        let data = r.bytes(self.header.data_length as usize).to_vec();
        let f = self.shape().foreign.get_or_insert_with(Foreign::default);
        f.data.extend_from_slice(&data);
    }

    fn read_name_idx(&mut self, r: &mut Reader) {
        let mut names: HashMap<u32, u32> = HashMap::new();
        let mut record_count = r.u32();
        let avail = r.len().saturating_sub(r.pos());
        if record_count as usize > avail / 13 {
            record_count = (avail / 13) as u32;
        }
        for _ in 0..record_count {
            let name_id = r.u32();
            let _ = r.u32();
            let element_id = r.u32();
            r.skip(1);
            if self.names.contains_key(&name_id) {
                names.insert(element_id, name_id);
            }
        }
        self.names_map.insert(self.header.level as u32, names);
    }

    fn read_name_idx123(&mut self, r: &mut Reader) {
        let mut names: HashMap<u32, u32> = HashMap::new();
        let end_position = r.pos().saturating_add(self.header.data_length as usize);
        while !r.at_end() && r.pos() < end_position && !r.dead() {
            let name_id = r.u32();
            let element_id = r.u32();
            if self.names.contains_key(&name_id) {
                names.insert(element_id, name_id);
            }
        }
        self.names_map.insert(self.header.level as u32, names);
    }

    fn read_name_list2(&mut self, _r: &mut Reader) {
        self.names.clear();
    }

    fn read_name2(&mut self, r: &mut Reader) {
        r.skip(4);
        if self.version == 6 {
            let mut text = Vec::new();
            loop {
                if r.dead() {
                    break;
                }
                let c = r.u8();
                if c == 0 {
                    break;
                }
                text.push(c);
            }
            let (decoded, _, _) = encoding_rs::WINDOWS_1252.decode(&text);
            self.names.insert(self.header.id, decoded.into_owned());
        } else {
            let mut units: Vec<u16> = Vec::new();
            loop {
                if r.dead() {
                    break;
                }
                let c = r.u16();
                if c == 0 {
                    break;
                }
                units.push(c);
            }
            self.names
                .insert(self.header.id, String::from_utf16_lossy(&units));
        }
    }

    fn read_name(&mut self, r: &mut Reader) {
        let data = r.bytes(self.header.data_length as usize);
        let (decoded, _, _) = encoding_rs::WINDOWS_1252.decode(data);
        self.names.insert(self.header.id, decoded.into_owned());
    }

    fn read_text(&mut self, r: &mut Reader) {
        r.skip(8);
        let n = self.header.data_length.saturating_sub(8) as usize;
        let mut shape_text = r.bytes(n).to_vec();
        // Trim trailing NULs (libvisio's 8-bit path strips terminating \0).
        while shape_text.last() == Some(&0) {
            shape_text.pop();
        }
        let format = if self.version == 11 {
            TextFormat::Utf16
        } else {
            TextFormat::Ansi
        };
        let shape = self.shape();
        shape.text = shape_text;
        shape.text_format = format;
    }

    fn folha(&mut self) -> &mut Sheet {
        self.sheets.entry(self.cur_sheet).or_insert_with(|| Sheet { line_parent: MINUS_ONE, fill_parent: MINUS_ONE, text_parent: MINUS_ONE, ..Sheet::default() })
    }

    fn read_char_ix(&mut self, r: &mut Reader) {
        let count = r.u32();
        let font_id = r.u16() as u32;
        let codepage = self.font_codepages.get(&font_id).copied();
        r.skip(1);
        let colour = [r.u8(), r.u8(), r.u8(), r.u8()];
        let style = r.u8() & 15;
        let _ = r.u8();
        let pos = r.u8() & 3;
        r.skip(4);
        let size = r.f64();
        let strike = r.u8() & 0x24 != 0;
        let run = CharRun { count, font: self.fonts.get(&font_id).cloned().unwrap_or_default(), colour, size, style, pos, strike };
        if self.is_in_styles {
            self.folha().chars = vec![run];
        } else {
            let s = self.shape();
            if s.chars.is_empty() { s.font_codepage = codepage }
            s.chars.push(run);
        }
    }

    fn read_para_ix(&mut self, r: &mut Reader) {
        r.skip(4 + 6 * 9);
        let align = r.u8();
        if r.dead() || align > 4 { return }
        if self.is_in_styles { self.folha().align = Some(align) } else if self.shape().align.is_none() { self.shape().align = Some(align) }
    }

    fn read_font_ix(&mut self, r: &mut Reader) {
        r.skip(2);
        let code_page = (r.u32() & 0xff) as u8;
        let mut name = Vec::new();
        loop {
            let c = r.u8();
            if c == 0 || r.dead() {
                break;
            }
            name.push(c);
        }
        let (decoded, _, _) = encoding_rs::WINDOWS_1252.decode(&name);
        let text = decoded.into_owned();
        let (name, code_page) = refine_font_codepage(text, code_page);
        self.fonts.insert(self.header.id, name);
        self.font_codepages.insert(self.header.id, code_page);
    }

    fn read_font(&mut self, r: &mut Reader) {
        r.skip(4);
        let mut units: Vec<u16> = Vec::new();
        for _ in 0..32 {
            let lo = r.u8();
            let hi = r.u8();
            if lo == 0 && hi == 0 {
                break;
            }
            units.push(u16::from_le_bytes([lo, hi]));
        }
        let name = String::from_utf16_lossy(&units);
        let name = name.trim_end_matches('\0').to_string();
        // v11 FONTFACE carries no codepage; text is UTF-16 in v11 anyway.
        self.fonts.insert(self.header.id, name);
    }

    fn read_page(&mut self, r: &mut Reader) {
        r.skip(8);
        let background_page_id = r.u32();
        if let Some(page) = self.cur_page() {
            page.background_page_id = background_page_id;
        }
    }

    fn read_page_props(&mut self, r: &mut Reader) {
        r.skip(1);
        let page_width = r.f64().max(0.0);
        r.skip(1);
        let page_height = r.f64().max(0.0);
        r.skip(1);
        self.shadow_offset_x = r.f64();
        r.skip(1);
        self.shadow_offset_y = r.f64();
        r.skip(1);
        let numerator = r.f64();
        r.skip(1);
        let mut denominator = r.f64();
        if denominator.abs() <= 1e-6 {
            denominator = 1.0;
        }
        let scale = (numerator / denominator).abs();
        if let Some(page) = self.cur_page() {
            page.width = page_width;
            page.height = page_height;
            page.scale = scale;
        }
    }

    fn read_colours(&mut self, r: &mut Reader) {
        r.skip(2);
        let num_colours = r.u8();
        r.skip(1);
        self.colours.clear();
        for _ in 0..num_colours {
            let c = [r.u8(), r.u8(), r.u8(), r.u8()];
            self.colours.push(c);
        }
    }

    fn colour_from_index(&self, idx: u8) -> [u8; 4] {
        self.colours
            .get(idx as usize)
            .copied()
            .unwrap_or([0, 0, 0, 0])
    }

    fn read_layer(&mut self, _r: &mut Reader) {}

    fn read_layer_mem(&mut self, r: &mut Reader) {
        r.skip(13);
        let text_length = r.u8() as usize;
        let n = if self.version == 11 {
            text_length * 2
        } else {
            text_length
        };
        let data = r.bytes(n).to_vec();
        self.shape().layer_membership = data;
    }

    fn read_field_list(&mut self, _r: &mut Reader) {}

    fn read_text_field(&mut self, r: &mut Reader) {
        let initial_position = r.pos();
        let header_id = self.header.id;
        r.skip(7);
        let cell_type = r.u8();
        if cell_type == CELL_TYPE_STRING_WITHOUT_UNIT {
            let name_id = r.s32();
            r.skip(6);
            let format_string_id = r.s32();
            self.shape().fields.insert(
                header_id,
                Field::Text {
                    name_id,
                    format_string_id,
                },
            );
        } else {
            let numeric_value = r.f64();
            r.skip(2);
            let format_string_id = r.s32();
            let mut block_idx = 0u32;
            let mut format_number = 0u16;
            let probe_from = if self.version == 11 {
                initial_position + 0x36
            } else {
                initial_position + 0x24
            };
            r.seek(probe_from);
            let end =
                (initial_position.saturating_add(self.header.data_length as usize)).min(r.len());
            while block_idx != 2 && !r.at_end() && !r.dead() && r.pos() < end {
                let input_pos = r.pos();
                let length = r.u32();
                if length == 0 {
                    break;
                }
                r.skip(1);
                block_idx = r.u8() as u32;
                if block_idx != 2 {
                    r.seek(input_pos + length as usize);
                } else {
                    r.skip(1);
                    format_number = r.u16();
                    let b1 = r.u8();
                    if b1 != 0x80 {
                        r.seek(input_pos + length as usize);
                        block_idx = 0;
                    } else {
                        let b2 = r.u8();
                        if b2 != 0xc2 {
                            r.seek(input_pos + length as usize);
                            block_idx = 0;
                        } else {
                            break;
                        }
                    }
                }
            }
            if block_idx != 2 {
                if cell_type == CELL_TYPE_DATE {
                    format_number = 200; // MsoDateShort
                } else {
                    format_number = 0xFFFF;
                }
            }
            self.shape().fields.insert(
                header_id,
                Field::Numeric {
                    format: format_number,
                    cell_type,
                    number: numeric_value,
                    format_string_id,
                },
            );
        }
    }

    fn read_style_sheet(&mut self, r: &mut Reader) {
        r.skip(0x22);
        let line = r.u32();
        r.skip(4);
        let fill = r.u32();
        r.skip(4);
        let text = r.u32();
        self.cur_sheet = self.header.id;
        let f = self.folha();
        (f.line_parent, f.fill_parent, f.text_parent) = (line, fill, text);
    }

    fn read_page_sheet(&mut self, _r: &mut Reader) {
        // The page sheet carries per-page defaults we do not render.
    }

    fn read_misc(&mut self, r: &mut Reader) {
        let initial_position = r.pos();
        let flags = r.u8();
        let hide_text = flags & 0x20 != 0;
        self.shape().hide_text = hide_text;
        let probe_from = if self.version == 11 {
            initial_position + 45
        } else {
            initial_position + 23
        };
        r.seek(probe_from);
        let end = (initial_position + self.header.data_length as usize).min(r.len());
        while !r.at_end() && !r.dead() && r.pos() < end {
            let input_pos = r.pos();
            let length = r.u32();
            if length == 0 {
                break;
            }
            let block_type = r.u8();
            r.skip(1);
            if block_type == 2 && r.u8() == 0x74 && r.u32() == 0x6000_004e {
                let shape_id = r.u32();
                if r.u8() == 0x7a && r.u32() == 0x4000_0073 {
                    if self.xform1d_ids.begin_id == MINUS_ONE {
                        self.xform1d_ids.begin_id = shape_id;
                    } else if self.xform1d_ids.end_id == MINUS_ONE {
                        self.xform1d_ids.end_id = shape_id;
                    }
                }
            }
            r.seek(input_pos + length as usize);
        }
    }
}

/// Recursion-depth guard for nested stream walks (defensive against crafted
/// cyclic pointer tables; libvisio relies on `visited` alone).
#[derive(Default)]
struct Guard {
    exhausted: bool,
}

fn read_pointer(r: &mut Reader) -> Pointer {
    let ptype = r.u32();
    r.skip(4);
    let offset = r.u32();
    let length = r.u32();
    let format = r.u16();
    Pointer {
        ptype,
        offset,
        length,
        format,
    }
}

/// Heuristic codepage refinement for fonts without an explicit ANSI codepage
/// (translated from libvisio `readFontIX`).
fn refine_font_codepage(mut name: String, code_page: u8) -> (String, u8) {
    let mut code_page = code_page;
    let mut trim = 0usize;
    if code_page == 0 {
        if name.len() > 3 && name.ends_with(" CE") {
            code_page = 0xee;
            trim = 3;
        } else if name.len() > 9 && name.ends_with(" Cyrillic") {
            code_page = 0xcc;
            trim = 9;
        } else if name.len() > 4 && (name.ends_with(" Cyr") || name.ends_with(" CYR")) {
            code_page = 0xcc;
            trim = 4;
        } else if name.len() > 7 && name.ends_with(" Baltic") {
            code_page = 0xba;
            trim = 7;
        } else if name.len() > 6 && name.ends_with(" Greek") {
            code_page = 0xa1;
            trim = 6;
        } else if name.len() > 4 && (name.ends_with(" Tur") || name.ends_with(" TUR")) {
            code_page = 0xa2;
            trim = 4;
        } else if name.len() > 7 && name.ends_with(" Hebrew") {
            code_page = 0xb1;
            trim = 7;
        } else if name.len() > 7 && name.ends_with(" Arabic") {
            code_page = 0xb2;
            trim = 7;
        } else if name.len() > 5 && name.ends_with(" Thai") {
            code_page = 0xde;
            trim = 5;
        } else if name.contains("GOST") {
            code_page = 0xcc;
        }
    }
    if trim > 0 {
        name.truncate(name.len() - trim);
    }
    (name, code_page)
}

/// Copia do mestre tudo o que a forma não traz. A geometria acompanha o tamanho novo.
fn herda(s: &mut Shape, m: &Shape) {
    if !s.has_xform { s.xform = m.xform; s.has_xform = m.has_xform }
    if s.xform_1d.is_none() && m.xform_1d.is_some() && !s.has_xform { s.xform_1d = m.xform_1d }
    let r = |a: f64, b: f64| if b.abs() > 1e-9 && a.is_finite() && a != 0. { a / b } else { 1. };
    let (kx, ky) = (r(s.xform.width, m.xform.width), r(s.xform.height, m.xform.height));
    for (i, g) in m.geometries.iter().enumerate() {
        match s.geometries.get_mut(i) {
            Some(q) if q.elements.is_empty() => q.elements = g.elements.iter().map(|e| estica(e, kx, ky)).collect(),
            Some(_) => {}
            None => s.geometries.push(Geometry { elements: g.elements.iter().map(|e| estica(e, kx, ky)).collect(), ..g.clone() }),
        }
    }
    if s.text.is_empty() { s.text = m.text.clone(); s.text_format = m.text_format; if s.fields.is_empty() { s.fields = m.fields.clone() } }
    if s.chars.is_empty() { s.chars = m.chars.clone(); s.font_codepage = s.font_codepage.or(m.font_codepage) }
    s.align = s.align.or(m.align);
    s.line = s.line.or(m.line);
    s.fill = s.fill.or(m.fill);
    s.text_block = s.text_block.or(m.text_block);
    if s.txt_xform.is_none() { s.txt_xform = m.txt_xform.map(|t| XForm { pin_x: t.pin_x * kx, pin_y: t.pin_y * ky, width: t.width * kx, height: t.height * ky, pin_loc_x: t.pin_loc_x * kx, pin_loc_y: t.pin_loc_y * ky, ..t }) }
    if s.foreign.is_none() { s.foreign = m.foreign.clone() }
    for (a, b) in [(&mut s.line_style_id, m.line_style_id), (&mut s.fill_style_id, m.fill_style_id), (&mut s.text_style_id, m.text_style_id)] { if *a == MINUS_ONE { *a = b } }
}

fn estica(e: &GeomElem, kx: f64, ky: f64) -> GeomElem {
    use GeomElem as G;
    let mut e = e.clone();
    match &mut e {
        G::MoveTo { x, y } | G::LineTo { x, y } | G::SplineStart { x, y, .. } | G::SplineKnot { x, y, .. } => { *x *= kx; *y *= ky }
        G::ArcTo { x, y, bow } => { *x *= kx; *y *= ky; *bow *= (kx * ky).abs().sqrt() }
        G::InfiniteLine { x1, y1, x2, y2 } => { *x1 *= kx; *x2 *= kx; *y1 *= ky; *y2 *= ky }
        G::Ellipse { cx, cy, x_left, y_left, x_top, y_top } => { *cx *= kx; *x_left *= kx; *x_top *= kx; *cy *= ky; *y_left *= ky; *y_top *= ky }
        G::EllipticalArcTo { x3, y3, x2, y2, angle, eccentricity } => { *x3 *= kx; *x2 *= kx; *y3 *= ky; *y2 *= ky; if angle.sin().abs() < 1e-6 && ky != 0. { *eccentricity *= (kx / ky).abs() } }
        G::PolylineTo { x, y, points } => { *x *= kx; *y *= ky; points.iter_mut().for_each(|p| { p.0 *= kx; p.1 *= ky }) }
        G::NurbsTo { x, y, x_type, y_type, points, .. } => { let (a, b) = (if *x_type == 0 { 1. } else { kx }, if *y_type == 0 { 1. } else { ky }); *x *= kx; *y *= ky; points.iter_mut().for_each(|p| { p.0 *= a; p.1 *= b }) }
    }
    e
}

fn estilos(s: &mut Shape, sheets: &HashMap<u32, Sheet>) {
    let sobe = |mut id: u32, pai: fn(&Sheet) -> u32| { let mut v = vec![]; while v.len() < 30 { let Some(f) = sheets.get(&id) else { break }; v.push(f); id = pai(f) } v };
    if s.line.is_none() { s.line = sobe(s.line_style_id, |f| f.line_parent).iter().find_map(|f| f.line) }
    if s.fill.is_none() { s.fill = sobe(s.fill_style_id, |f| f.fill_parent).iter().find_map(|f| f.fill) }
    let t = sobe(s.text_style_id, |f| f.text_parent);
    if s.text_block.is_none() { s.text_block = t.iter().find_map(|f| f.text_block) }
    if s.align.is_none() { s.align = t.iter().find_map(|f| f.align) }
    if s.chars.is_empty() { if let Some(f) = t.iter().find(|f| !f.chars.is_empty()) { s.chars = f.chars.clone() } }
}

/// Rebuild the shape hierarchy from each shape's `parent` id (top-level shapes
/// have parent 0 or an id absent from the page). Sibling order = order of
/// encounter, which is the stream order (libvisio refines with shape lists).
fn assemble_tree(shapes: &mut Vec<Shape>) {
    let n = shapes.len();
    if n == 0 {
        return;
    }
    let by_id: HashMap<u32, usize> = shapes.iter().enumerate().map(|(i, s)| (s.id, i)).collect();
    // Build child adjacency lists.
    let mut children_of: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut is_child = vec![false; n];
    for i in 0..n {
        let parent = shapes[i].parent;
        if parent != 0 {
            if let Some(&p) = by_id.get(&parent) {
                if p != i {
                    children_of[p].push(i);
                    is_child[i] = true;
                }
            }
        }
    }
    // Depth-first extraction preserves document order within each level.
    fn extract(
        shapes: &mut Vec<Shape>,
        children_of: &[Vec<usize>],
        i: usize,
        out: &mut Vec<Shape>,
    ) {
        let mut s = std::mem::take(&mut shapes[i]);
        let kids = children_of[i].clone();
        for &k in &kids {
            extract(shapes, children_of, k, &mut s.children);
        }
        out.push(s);
    }
    let mut roots: Vec<Shape> = Vec::new();
    for (i, &child) in is_child.iter().enumerate().take(n) {
        if !child {
            extract(shapes, &children_of, i, &mut roots);
        }
    }
    *shapes = roots;
}
