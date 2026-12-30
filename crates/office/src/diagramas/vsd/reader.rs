// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Origem: unfair-codec-visio 0.1.1 (MPL-2.0). Mudanças: mestres, estilos, letras, alinhamento, pontas de linha e posição do texto.
//! Low-level byte access for the VisioDocument stream.
//!
//! [`Reader`] is a tolerant little-endian cursor over a byte slice: reads past
//! the end mark the reader "dead" (instead of panicking) and return zeroes —
//! mirroring libvisio, which throws an `EndOfStreamException` that the stream
//! handlers catch and use to stop consuming the rest of the current stream. The
//! top-level parsers check [`Reader::dead`] after a header read to bail out of
//! a broken chunk stream gracefully rather than failing the whole document.
//!
//! [`decompress`] implements the LZW-variant used by Visio 6/11 ("Visio
//! compression", a 4 KiB circular buffer with 12-bit back-references), as
//! documented by James A. Norman / vsdump and re-implemented in
//! `VSDInternalStream::VSDInternalStream`.

/// Tolerant little-endian cursor over a byte slice.
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    dead: bool,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader {
            data,
            pos: 0,
            dead: false,
        }
    }

    /// A reader whose stream is already exhausted (used to keep the borrow
    /// types uniform for optional sub-streams).
    pub fn empty() -> Self {
        Reader {
            data: &[],
            pos: 0,
            dead: true,
        }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// True when the underlying buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn at_end(&self) -> bool {
        self.pos >= self.data.len()
    }

    /// The reader failed (ran past the end) — callers stop consuming it.
    pub fn dead(&self) -> bool {
        self.dead
    }

    fn take(&mut self, n: usize) -> &'a [u8] {
        let end = match self.pos.checked_add(n) {
            Some(e) => e,
            None => {
                self.dead = true;
                self.pos = self.data.len();
                return &self.data[self.data.len()..];
            }
        };
        let Some(slice) = self.data.get(self.pos..end) else {
            self.dead = true;
            self.pos = self.data.len();
            return &self.data[self.data.len()..];
        };
        self.pos = end;
        slice
    }

    pub fn u8(&mut self) -> u8 {
        self.take(1).first().copied().unwrap_or(0)
    }

    pub fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().unwrap_or([0, 0]))
    }

    pub fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap_or([0, 0, 0, 0]))
    }

    pub fn s32(&mut self) -> i32 {
        self.u32() as i32
    }

    pub fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().unwrap_or([0, 0, 0, 0, 0, 0, 0, 0]))
    }

    /// Plain little-endian IEEE-754 double (Visio stores all cell values as raw
    /// doubles after a one-byte value-format marker).
    pub fn f64(&mut self) -> f64 {
        f64::from_bits(self.u64())
    }

    pub fn bytes(&mut self, n: usize) -> &'a [u8] {
        self.take(n)
    }

    /// Skip `n` bytes — never marks the reader dead (libvisio's seek is also
    /// clamped: seeking past the end just clamps the position).
    pub fn skip(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.data.len());
    }

    pub fn seek(&mut self, to: usize) {
        self.pos = to.min(self.data.len());
    }
}

/// Number of bytes still readable (used to bound record counts).
pub fn remaining(r: &Reader) -> usize {
    r.data.len().saturating_sub(r.pos)
}

/// Decompress the Visio LZW stream format.
///
/// The compressed layout is a sequence of 8-bit control flags; each set bit
/// means "the next byte is a literal", each clear bit means "the next two
/// bytes encode a (length, back-pointer) reference into the 4096-byte ring
/// buffer". Exact translation of libvisio's `VSDInternalStream` (which itself
/// is a C++ port of vsdump / oletoy's Python decompressor).
pub fn decompress(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if input.len() < 2 {
        return out;
    }
    // Worst-case output size: each flag byte can expand to 7x~18 bytes; cap to
    // a sane bound (input expands at most ~ 8*4096 per flag byte in practice,
    // but 16x is far beyond any real Visio stream).
    out.reserve((input.len() * 16).min(1 << 20));

    let mut buffer = [0u8; 4096];
    let mut pos: usize = 0;
    let mut offset = 0usize;
    while offset < input.len() {
        let flag = input[offset];
        offset += 1;
        if offset > input.len() - 1 {
            break;
        }
        let mut mask = 1u8;
        let mut bit = 0u8;
        while bit < 8 && offset < input.len() {
            if flag & mask != 0 {
                // Literal byte.
                let b = input[offset];
                offset += 1;
                buffer[pos & 4095] = b;
                out.push(b);
                pos += 1;
            } else {
                if offset > input.len() - 2 {
                    break;
                }
                let addr1 = input[offset];
                let addr2 = input[offset + 1];
                offset += 2;
                let length = (addr2 & 15) as usize + 3;
                let mut pointer = (((addr2 as u16) & 0xF0) << 4) as usize | addr1 as usize;
                if pointer > 4078 {
                    pointer -= 4078;
                } else {
                    pointer += 18;
                }
                for j in 0..length {
                    let b = buffer[(pointer + j) & 4095];
                    buffer[(pos + j) & 4095] = b;
                    out.push(b);
                }
                pos += length;
            }
            mask <<= 1;
            bit += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lzw_roundtrip_reproduces_literal_run() {
        // Hand-built stream: flag 0xFF then the 8 literal bytes.
        let input: Vec<u8> = vec![0xFF, b'a', b'b', b'c', b'd', b'e', b'f', b'g', b'h'];
        let out = decompress(&input);
        assert_eq!(out, b"abcdefgh");
    }

    #[test]
    fn lzw_empty_and_tiny_inputs() {
        assert!(decompress(b"").is_empty());
        assert!(decompress(&[0xFF]).is_empty());
        assert!(decompress(&[0x00, 0x00]).is_empty() || decompress(&[0x00, 0x00]).len() >= 3);
    }

    #[test]
    fn reader_marks_dead_on_oob() {
        let mut r = Reader::new(&[1, 2, 3, 4]);
        assert_eq!(r.u32(), 0x0403_0201);
        assert!(!r.dead());
        // A read past the end marks the reader dead; further reads return
        // zeroes, never panic.
        assert_eq!(r.u64(), 0);
        assert!(r.dead());
    }

    #[test]
    fn reader_skips_are_clamped() {
        let mut r = Reader::new(&[1, 2, 3]);
        r.skip(100);
        assert!(r.at_end());
        assert!(!r.dead());
    }
}
