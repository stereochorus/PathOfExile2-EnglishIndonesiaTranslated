//! `_.index.bin` parsing (Steam/Epic layout) and in-place record patching.

use crate::bundle::{err, Bundle, Res};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct BundleRec {
    pub name: String,
    /// offset of this bundle's uncompressed-size field inside the decoded index
    size_pos: usize,
    pub size: u32,
}

#[derive(Clone, Copy)]
pub struct FileRec {
    pub bundle: u32,
    pub offset: u32,
    pub size: u32,
    /// offset of the (bundle, offset, size) fields inside the decoded index
    pos: usize,
}

pub struct Index {
    pub dir: PathBuf, // the Bundles2 folder
    container: Bundle,
    original: Vec<u8>,
    pub data: Vec<u8>,
    pub bundles: Vec<BundleRec>,
    pub files: HashMap<u64, FileRec>,
    pub paths: Vec<String>,
}

fn rd32(b: &[u8], p: &mut usize) -> Res<u32> {
    let s = b.get(*p..*p + 4).ok_or("index truncated")?;
    *p += 4;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn rd64(b: &[u8], p: &mut usize) -> Res<u64> {
    let s = b.get(*p..*p + 8).ok_or("index truncated")?;
    *p += 8;
    let mut a = [0u8; 8];
    a.copy_from_slice(s);
    Ok(u64::from_le_bytes(a))
}

/// MurmurHash64A, seed 0x1337b33f, as used for PoE2 bundle paths (lowercase, no trailing slash).
pub fn path_hash(path: &str) -> u64 {
    let data = path.to_lowercase().into_bytes();
    const M: u64 = 0xc6a4a7935bd1e995;
    const R: u32 = 47;
    let seed: u64 = 0x1337b33f;
    let mut h = seed ^ (data.len() as u64).wrapping_mul(M);
    let mut chunks = data.chunks_exact(8);
    for c in &mut chunks {
        let mut k = u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
        k = k.wrapping_mul(M);
        k ^= k >> R;
        k = k.wrapping_mul(M);
        h ^= k;
        h = h.wrapping_mul(M);
    }
    let rem = chunks.remainder();
    if !rem.is_empty() {
        for (i, b) in rem.iter().enumerate() {
            h ^= (*b as u64) << (8 * i);
        }
        h = h.wrapping_mul(M);
    }
    h ^= h >> R;
    h = h.wrapping_mul(M);
    h ^= h >> R;
    h
}

impl Index {
    pub fn open(bundles2: &Path) -> Res<Index> {
        let raw = std::fs::read(bundles2.join("_.index.bin"))?;
        let container = Bundle::parse(raw)?;
        let data = container.decode_all()?;
        let mut p = 0usize;
        let nb = rd32(&data, &mut p)? as usize;
        let mut bundles = Vec::with_capacity(nb);
        for _ in 0..nb {
            let l = rd32(&data, &mut p)? as usize;
            let name = String::from_utf8_lossy(data.get(p..p + l).ok_or("index truncated")?).into_owned();
            p += l;
            let size_pos = p;
            let size = rd32(&data, &mut p)?;
            bundles.push(BundleRec { name, size_pos, size });
        }
        let nf = rd32(&data, &mut p)? as usize;
        let mut files = HashMap::with_capacity(nf);
        for _ in 0..nf {
            let h = rd64(&data, &mut p)?;
            let pos = p;
            let bundle = rd32(&data, &mut p)?;
            let offset = rd32(&data, &mut p)?;
            let size = rd32(&data, &mut p)?;
            files.insert(h, FileRec { bundle, offset, size, pos });
        }
        let nd = rd32(&data, &mut p)? as usize;
        let mut dirs = Vec::with_capacity(nd);
        for _ in 0..nd {
            let _h = rd64(&data, &mut p)?;
            let off = rd32(&data, &mut p)? as usize;
            let size = rd32(&data, &mut p)? as usize;
            let _rec = rd32(&data, &mut p)?;
            dirs.push((off, size));
        }
        let path_rep = Bundle::parse(data[p..].to_vec())?.decode_all()?;
        let paths = parse_paths(&path_rep, &dirs)?;
        Ok(Index { dir: bundles2.to_path_buf(), original: data.clone(), container, data, bundles, files, paths })
    }

    pub fn get(&self, path: &str) -> Option<FileRec> {
        self.files.get(&path_hash(path)).copied()
    }

    pub fn bundle_path(&self, b: u32) -> PathBuf {
        self.dir.join(format!("{}.bundle.bin", self.bundles[b as usize].name))
    }

    pub fn read(&self, path: &str) -> Res<Vec<u8>> {
        let f = match self.get(path) {
            Some(f) => f,
            None => return err(format!("file not in index: {path}")),
        };
        let b = Bundle::parse(std::fs::read(self.bundle_path(f.bundle))?)?;
        b.read(f.offset as usize, f.size as usize)
    }

    pub fn set_file(&mut self, path: &str, bundle: u32, offset: u32, size: u32) -> Res<()> {
        let h = path_hash(path);
        let f = match self.files.get_mut(&h) {
            Some(f) => f,
            None => return err(format!("file not in index: {path}")),
        };
        f.bundle = bundle;
        f.offset = offset;
        f.size = size;
        let p = f.pos;
        self.data[p..p + 4].copy_from_slice(&bundle.to_le_bytes());
        self.data[p + 4..p + 8].copy_from_slice(&offset.to_le_bytes());
        self.data[p + 8..p + 12].copy_from_slice(&size.to_le_bytes());
        Ok(())
    }

    pub fn set_bundle_size(&mut self, b: u32, size: u32) {
        let r = &mut self.bundles[b as usize];
        r.size = size;
        let p = r.size_pos;
        self.data[p..p + 4].copy_from_slice(&size.to_le_bytes());
    }

    /// Encoded `_.index.bin` with the current records (unchanged chunks keep original compression).
    pub fn encode(&self) -> Vec<u8> {
        self.container.rebuild(&self.original, &self.data)
    }
}

/// Decode the path representation: per directory, alternating "base" and "file" phases,
/// each entry = u32 (1-based index of a base string to prefix, 0 toggles phase) + NUL-terminated string.
fn parse_paths(rep: &[u8], dirs: &[(usize, usize)]) -> Res<Vec<String>> {
    let mut out = Vec::new();
    for &(off, size) in dirs {
        let end = off + size;
        if end > rep.len() {
            return err("path data out of range");
        }
        let mut p = off;
        let mut base = false;
        let mut temp: Vec<Vec<u8>> = Vec::new();
        while p + 4 <= end {
            let idx = u32::from_le_bytes([rep[p], rep[p + 1], rep[p + 2], rep[p + 3]]) as usize;
            p += 4;
            if idx == 0 {
                base = !base;
                if base {
                    temp.clear();
                }
                continue;
            }
            let s = p;
            while p < end && rep[p] != 0 {
                p += 1;
            }
            let piece = &rep[s..p];
            p += 1;
            let mut full = if idx - 1 < temp.len() { temp[idx - 1].clone() } else { Vec::new() };
            full.extend_from_slice(piece);
            if base {
                temp.push(full);
            } else {
                out.push(String::from_utf8_lossy(&full).into_owned());
            }
        }
    }
    Ok(out)
}
