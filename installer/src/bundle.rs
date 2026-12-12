//! GGG bundle (*.bundle.bin / _.index.bin) reading and raw-chunk writing.
//!
//! Layout: 60-byte header, u32 compressed size per chunk, then the Oodle-compressed chunks.
//! Every chunk holds 256 KiB of uncompressed data (the last one may be shorter).
//! New chunks are written as Oodle "uncompressed" blocks, so no Oodle compressor is needed.

use std::fmt;

pub const CHUNK: usize = 0x40000;
const HEADER: usize = 60;
/// Oodle block header: restart decoder + uncompressed block, decoder type Kraken.
const RAW_BLOCK: [u8; 2] = [0xCC, 0x06];

#[derive(Debug)]
pub struct Error(pub String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
pub type Res<T> = Result<T, Box<dyn std::error::Error>>;
pub fn err<T>(msg: impl Into<String>) -> Res<T> {
    Err(Box::new(Error(msg.into())))
}

fn u32_at(b: &[u8], o: usize) -> Res<u32> {
    match b.get(o..o + 4) {
        Some(s) => Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]])),
        None => err("bundle header truncated"),
    }
}

pub struct Bundle {
    raw: Vec<u8>,
    pub uncompressed_size: usize,
    compressor: u32,
    unknown: u32,
    granularity: u32,
    tail: [u32; 4],
    /// byte ranges of each compressed chunk inside `raw`
    chunks: Vec<(usize, usize)>,
}

impl Bundle {
    pub fn parse(raw: Vec<u8>) -> Res<Bundle> {
        let uncompressed_size = u32_at(&raw, 0)? as usize;
        let compressor = u32_at(&raw, 12)?;
        let unknown = u32_at(&raw, 16)?;
        let chunk_count = u32_at(&raw, 36)? as usize;
        let granularity = u32_at(&raw, 40)?;
        if granularity as usize != CHUNK {
            return err(format!("unexpected chunk size {granularity}"));
        }
        let tail = [u32_at(&raw, 44)?, u32_at(&raw, 48)?, u32_at(&raw, 52)?, u32_at(&raw, 56)?];
        let mut chunks = Vec::with_capacity(chunk_count);
        let mut pos = HEADER + 4 * chunk_count;
        for i in 0..chunk_count {
            let len = u32_at(&raw, HEADER + 4 * i)? as usize;
            if pos + len > raw.len() {
                return err("bundle chunk out of range");
            }
            chunks.push((pos, len));
            pos += len;
        }
        Ok(Bundle { raw, uncompressed_size, compressor, unknown, granularity, tail, chunks })
    }

    fn chunk_len(&self, i: usize) -> usize {
        if i + 1 == self.chunks.len() {
            self.uncompressed_size - i * CHUNK
        } else {
            CHUNK
        }
    }

    pub fn decode_chunk(&self, i: usize) -> Res<Vec<u8>> {
        let (p, l) = self.chunks[i];
        let mut out = vec![0u8; self.chunk_len(i)];
        let n = oozextract::Extractor::new()
            .read_from_slice(&self.raw[p..p + l], &mut out)
            .map_err(|e| Error(format!("Oodle decode failed: {e}")))?;
        if n != out.len() {
            return err("Oodle decode: short output");
        }
        Ok(out)
    }

    pub fn decode_all(&self) -> Res<Vec<u8>> {
        let mut out = Vec::with_capacity(self.uncompressed_size);
        for i in 0..self.chunks.len() {
            out.extend(self.decode_chunk(i)?);
        }
        Ok(out)
    }

    /// Read `size` bytes at uncompressed `offset`, decoding only the chunks needed.
    pub fn read(&self, offset: usize, size: usize) -> Res<Vec<u8>> {
        if size == 0 {
            return Ok(Vec::new());
        }
        if offset + size > self.uncompressed_size {
            return err("file outside bundle");
        }
        let first = offset / CHUNK;
        let last = (offset + size - 1) / CHUNK;
        let mut buf = Vec::with_capacity((last - first + 1) * CHUNK);
        for i in first..=last {
            buf.extend(self.decode_chunk(i)?);
        }
        let s = offset - first * CHUNK;
        Ok(buf[s..s + size].to_vec())
    }

    /// Serialize with new uncompressed content `data`. Chunks whose content is unchanged
    /// (compared with `old`) keep their original compressed bytes; changed or new chunks
    /// are stored as raw Oodle blocks.
    pub fn rebuild(&self, old: &[u8], data: &[u8]) -> Vec<u8> {
        let count = data.len().div_ceil(CHUNK);
        let mut sizes = Vec::with_capacity(count);
        let mut body = Vec::with_capacity(data.len() / 2);
        for i in 0..count {
            let a = i * CHUNK;
            let b = (a + CHUNK).min(data.len());
            let same = i < self.chunks.len() && b <= old.len() && self.chunk_len(i) == b - a && old[a..b] == data[a..b];
            if same {
                let (p, l) = self.chunks[i];
                body.extend_from_slice(&self.raw[p..p + l]);
                sizes.push(l as u32);
            } else {
                body.extend_from_slice(&RAW_BLOCK);
                body.extend_from_slice(&data[a..b]);
                sizes.push((b - a + RAW_BLOCK.len()) as u32);
            }
        }
        let mut out = Vec::with_capacity(HEADER + 4 * count + body.len());
        let comp = body.len() + 4 * count;
        out.extend((data.len() as u32).to_le_bytes());
        out.extend((comp as u32).to_le_bytes());
        out.extend(((48 + 4 * count) as u32).to_le_bytes());
        out.extend(self.compressor.to_le_bytes());
        out.extend(self.unknown.to_le_bytes());
        out.extend((data.len() as u64).to_le_bytes());
        out.extend((comp as u64).to_le_bytes());
        out.extend((count as u32).to_le_bytes());
        out.extend(self.granularity.to_le_bytes());
        for t in self.tail {
            out.extend(t.to_le_bytes());
        }
        for s in sizes {
            out.extend(s.to_le_bytes());
        }
        out.extend(body);
        out
    }

    /// Append `extra` after the existing content. Returns (new bundle bytes, offset of `extra`).
    /// Only the old last chunk and the new chunks are rewritten.
    /// `official_size` = size recorded for this bundle in the index; anything after it is a leftover
    /// from an earlier install and is dropped.
    pub fn append(&self, official_size: usize, extra: &[u8]) -> Res<(Vec<u8>, usize)> {
        let size = official_size.min(self.uncompressed_size);
        let keep = size / CHUNK; // full chunks reused untouched
        let mut tail_data = if size % CHUNK != 0 { self.decode_chunk(keep)? } else { Vec::new() };
        tail_data.truncate(size - keep * CHUNK);
        let offset = size;
        tail_data.extend_from_slice(extra);
        let total = keep * CHUNK + tail_data.len();
        let count = total.div_ceil(CHUNK);
        let mut sizes: Vec<u32> = Vec::with_capacity(count);
        let mut body = Vec::new();
        for i in 0..keep {
            let (p, l) = self.chunks[i];
            body.extend_from_slice(&self.raw[p..p + l]);
            sizes.push(l as u32);
        }
        for piece in tail_data.chunks(CHUNK) {
            body.extend_from_slice(&RAW_BLOCK);
            body.extend_from_slice(piece);
            sizes.push((piece.len() + RAW_BLOCK.len()) as u32);
        }
        let mut out = Vec::with_capacity(HEADER + 4 * count + body.len());
        let comp = body.len() + 4 * count;
        out.extend((total as u32).to_le_bytes());
        out.extend((comp as u32).to_le_bytes());
        out.extend(((48 + 4 * count) as u32).to_le_bytes());
        out.extend(self.compressor.to_le_bytes());
        out.extend(self.unknown.to_le_bytes());
        out.extend((total as u64).to_le_bytes());
        out.extend((comp as u64).to_le_bytes());
        out.extend((count as u32).to_le_bytes());
        out.extend(self.granularity.to_le_bytes());
        for t in self.tail {
            out.extend(t.to_le_bytes());
        }
        for s in sizes {
            out.extend(s.to_le_bytes());
        }
        out.extend(body);
        Ok((out, offset))
    }
}
