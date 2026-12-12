//! .datc64 (UTF-16) / .datcl64 (UTF-32) string replacement.
//! File = u32 row count, rows * width fixed bytes, then the variable section that starts with 8x 0xBB.
//! String cells hold a u64 offset into the variable section.

use crate::package::Table;
use regex::Regex;
use std::collections::HashMap;

const MARK: [u8; 8] = [0xBB; 8];

pub enum Outcome {
    Applied(Vec<u8>, usize),
    LayoutChanged,
}

fn read_str(var: &[u8], off: usize, wide: bool) -> Option<String> {
    if off >= var.len() {
        return None;
    }
    if wide {
        let mut units = Vec::new();
        let mut p = off;
        while p + 4 <= var.len() {
            let u = u32::from_le_bytes([var[p], var[p + 1], var[p + 2], var[p + 3]]);
            if u == 0 {
                return Some(units.into_iter().filter_map(char::from_u32).collect());
            }
            units.push(u);
            p += 4;
        }
        None
    } else {
        let mut units = Vec::new();
        let mut p = off;
        while p + 4 <= var.len() {
            let a = u16::from_le_bytes([var[p], var[p + 1]]);
            let b = u16::from_le_bytes([var[p + 2], var[p + 3]]);
            if a == 0 && b == 0 {
                return Some(String::from_utf16_lossy(&units));
            }
            units.push(a);
            p += 2;
        }
        None
    }
}

fn encode(s: &str, wide: bool) -> Vec<u8> {
    let mut v = Vec::new();
    if wide {
        for c in s.chars() {
            v.extend((c as u32).to_le_bytes());
        }
    } else {
        for u in s.encode_utf16() {
            v.extend(u.to_le_bytes());
        }
    }
    v.extend([0u8; 4]);
    v
}

pub fn apply(src: &[u8], wide: bool, table: &Table, keep: Option<&Regex>, strings: &HashMap<String, String>) -> Outcome {
    if src.len() < 4 {
        return Outcome::LayoutChanged;
    }
    let rows = u32::from_le_bytes([src[0], src[1], src[2], src[3]]) as usize;
    let w = table.width;
    let fixed_end = 4 + rows * w;
    if src.get(fixed_end..fixed_end + 8) != Some(&MARK[..]) {
        return Outcome::LayoutChanged;
    }
    let mut fixed = src[4..fixed_end].to_vec();
    let mut var = src[fixed_end..].to_vec();
    let orig_var_len = var.len();
    let mut cache: HashMap<&str, u64> = HashMap::new();
    let mut count = 0;
    let get_off = |fixed: &[u8], r: usize, c: usize| -> usize {
        let p = r * w + c;
        let mut a = [0u8; 8];
        a.copy_from_slice(&fixed[p..p + 8]);
        u64::from_le_bytes(a) as usize
    };
    for r in 0..rows {
        if let (Some(re), Some(idc)) = (keep, table.id_column) {
            let off = get_off(&fixed, r, idc);
            if let Some(id) = read_str(&var[..orig_var_len], off, wide) {
                if re.is_match(&id) {
                    continue;
                }
            }
        }
        for &c in &table.columns {
            if c + 8 > w {
                return Outcome::LayoutChanged;
            }
            let off = get_off(&fixed, r, c);
            let Some(en) = read_str(&var[..orig_var_len], off, wide) else { continue };
            let Some((_, id_text)) = strings.get_key_value(&en) else { continue };
            let new_off = match cache.get(id_text.as_str()) {
                Some(&o) => o,
                None => {
                    let o = var.len() as u64;
                    var.extend(encode(id_text, wide));
                    cache.insert(id_text.as_str(), o);
                    o
                }
            };
            let p = r * w + c;
            fixed[p..p + 8].copy_from_slice(&new_off.to_le_bytes());
            count += 1;
        }
    }
    let mut out = Vec::with_capacity(4 + fixed.len() + var.len());
    out.extend((rows as u32).to_le_bytes());
    out.extend(fixed);
    out.extend(var);
    Outcome::Applied(out, count)
}
