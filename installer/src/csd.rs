//! Stat description (.csd, UTF-16LE) cleanup: drop `lang "<X>"` blocks so the game falls back to English.
//! A block is: `\tlang "X"` line, a count line, then lines that start with two tabs.

pub fn strip_lang(raw: &[u8], lang: &str) -> Option<Vec<u8>> {
    let (bom, body) = if raw.starts_with(&[0xFF, 0xFE]) { (true, &raw[2..]) } else { (false, raw) };
    if body.len() % 2 != 0 {
        return None;
    }
    let units: Vec<u16> = body.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let text = String::from_utf16(&units).ok()?;
    let needle = format!("lang \"{lang}\"");
    if !text.contains(&needle) {
        return None;
    }
    let mut out: Vec<&str> = Vec::new();
    let mut state = 0u8;
    for line in text.split('\n') {
        let t = line.trim();
        if state == 0 && t == needle {
            state = 1;
            continue;
        }
        if state == 1 {
            if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
                state = 2;
                continue;
            }
            state = 0;
        }
        if state == 2 {
            if line.starts_with("\t\t") {
                continue;
            }
            state = 0;
        }
        out.push(line);
    }
    let joined = out.join("\n");
    let mut v = Vec::with_capacity(joined.len() * 2 + 2);
    if bom {
        v.extend([0xFF, 0xFE]);
    }
    for u in joined.encode_utf16() {
        v.extend(u.to_le_bytes());
    }
    Some(v)
}
