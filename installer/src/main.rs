//! PoE2 Bahasa Indonesia — installer/uninstaller.
//! Replaces one language slot (normally English) with Indonesian UI/dialogue (names and gameplay terms stay English).
//!
//! Usage: poe2-indonesia.exe [install|uninstall] [path to "Path of Exile 2" folder]
//! Without arguments it shows a menu.

mod bundle;
mod csd;
mod dat;
mod index;
mod package;

use bundle::{err, Res};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

const PACKAGE_FILE: &str = "translations.json";
const BACKUP_DIR: &str = "backup";

#[derive(Serialize, Deserialize)]
struct State {
    game_dir: String,
    bundle_file: String,
    /// FNV-1a of _.index.bin right after install; if it differs, the game was patched/verified since.
    installed_index_hash: u64,
}

fn fnv(path: &Path) -> Res<u64> {
    let b = std::fs::read(path)?;
    let mut h: u64 = 0xcbf29ce484222325;
    for x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    Ok(h)
}

fn exe_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."))
}

fn is_game_dir(p: &Path) -> bool {
    p.join("Bundles2").join("_.index.bin").is_file()
}

fn steam_libraries() -> Vec<PathBuf> {
    let mut libs = Vec::new();
    let mut roots = Vec::new();
    if let Ok(k) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
        if let Ok(p) = k.get_value::<String, _>("SteamPath") {
            roots.push(PathBuf::from(p));
        }
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    let re = Regex::new(r#""path"\s+"([^"]+)""#).expect("regex");
    for r in roots {
        libs.push(r.clone());
        if let Ok(vdf) = std::fs::read_to_string(r.join("steamapps").join("libraryfolders.vdf")) {
            for c in re.captures_iter(&vdf) {
                libs.push(PathBuf::from(c[1].replace("\\\\", "\\")));
            }
        }
    }
    libs
}

fn find_game(arg: Option<&str>) -> Res<PathBuf> {
    if let Some(a) = arg {
        let p = PathBuf::from(a);
        if is_game_dir(&p) {
            return Ok(p);
        }
        return err(format!("Folder game tidak valid (Bundles2\\_.index.bin tidak ada): {a}"));
    }
    let here = exe_dir();
    for p in [here.clone(), here.join("..")] {
        if is_game_dir(&p) {
            return Ok(p);
        }
    }
    for lib in steam_libraries() {
        let p = lib.join("steamapps").join("common").join("Path of Exile 2");
        if is_game_dir(&p) {
            return Ok(p);
        }
    }
    for p in [r"C:\Program Files\Epic Games\PathOfExile2", r"C:\Program Files\Epic Games\Path of Exile 2"] {
        if is_game_dir(Path::new(p)) {
            return Ok(PathBuf::from(p));
        }
    }
    print!("Folder game tidak ditemukan otomatis.\nMasukkan path folder \"Path of Exile 2\": ");
    io::stdout().flush().ok();
    let mut s = String::new();
    io::stdin().lock().read_line(&mut s)?;
    let p = PathBuf::from(s.trim().trim_matches('"'));
    if is_game_dir(&p) {
        Ok(p)
    } else {
        err("Folder game tidak valid. Versi standalone (Content.ggpk) belum didukung, hanya Steam/Epic.")
    }
}

fn game_running() -> bool {
    std::process::Command::new("tasklist")
        .args(["/FO", "CSV", "/NH"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("pathofexile"))
        .unwrap_or(false)
}

fn load_state() -> Option<State> {
    let s = std::fs::read_to_string(exe_dir().join(BACKUP_DIR).join("state.json")).ok()?;
    serde_json::from_str(&s).ok()
}

/// Write `data` to `path` via a temp file + rename so a crash never leaves a half-written file.
fn write_atomic(path: &Path, data: &[u8]) -> Res<()> {
    let tmp = path.with_extension("tmp_id");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// If our install is still in place, put the original files back. Returns true if restored.
fn restore_if_installed(game: &Path) -> Res<bool> {
    let Some(st) = load_state() else { return Ok(false) };
    let b2 = game.join("Bundles2");
    if !Path::new(&st.game_dir).eq(game) && PathBuf::from(&st.game_dir).canonicalize().ok() != game.canonicalize().ok() {
        return Ok(false);
    }
    if fnv(&b2.join("_.index.bin"))? != st.installed_index_hash {
        return Ok(false); // game was updated or verified: files are already original
    }
    let bk = exe_dir().join(BACKUP_DIR);
    write_atomic(&b2.join(format!("{}.bundle.bin", st.bundle_file)), &std::fs::read(bk.join("bundle.bin"))?)?;
    write_atomic(&b2.join("_.index.bin"), &std::fs::read(bk.join("_.index.bin"))?)?;
    Ok(true)
}

fn install(game: &Path, test_out: Option<&Path>) -> Res<()> {
    let pkg_path = exe_dir().join(PACKAGE_FILE);
    let pkg: package::Package = serde_json::from_slice(&std::fs::read(&pkg_path).map_err(|e| format!("{PACKAGE_FILE} tidak ditemukan di samping program: {e}"))?)?;
    println!("Paket: {} v{} ({} teks terjemahan)", pkg.name, pkg.version, pkg.strings.len());

    if test_out.is_none() && restore_if_installed(game)? {
        println!("Instalasi lama dikembalikan dulu ke kondisi asli.");
    }
    let b2 = game.join("Bundles2");
    println!("Membaca index game...");
    let mut idx = index::Index::open(&b2)?;

    // English is the game's default language: its tables sit directly in data/balance/ and need no font,
    // layout or stat description changes. Server-sent text (e.g. trade filters) then arrives in English too.
    let english = pkg.slot == "english";
    let slot = if english { "data/balance/".to_string() } else { format!("data/balance/{}/", pkg.slot) };
    let mut outputs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let keeps: HashMap<&str, Regex> = pkg
        .tables
        .iter()
        .filter_map(|(k, t)| t.keep_id.as_ref().and_then(|r| Regex::new(r).ok()).map(|r| (k.as_str(), r)))
        .collect();
    let (mut cells, mut changed_layout) = (0usize, Vec::new());

    let paths: Vec<String> = idx.paths.clone();
    // 1) language tables: English content (+ Indonesian for the configured columns) under the slot's file names
    for p in paths.iter().filter(|p| p.starts_with(&slot) && !p[slot.len()..].contains('/')) {
        if outputs.contains_key(p) {
            continue;
        }
        let name = &p[slot.len()..];
        let en_path = format!("data/balance/{name}");
        let Ok(en) = idx.read(&en_path) else { continue };
        let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
        let wide = ext == "datcl64";
        let translated = match pkg.tables.get(stem) {
            Some(t) if ext == "datc64" || ext == "datcl64" => match dat::apply(&en, wide, t, keeps.get(stem), &pkg.strings) {
                dat::Outcome::Applied(v, n) => {
                    cells += n;
                    (n > 0).then_some(v)
                }
                dat::Outcome::LayoutChanged => {
                    changed_layout.push(name.to_string());
                    None
                }
            },
            _ => None,
        };
        // English slot: untouched files stay where they are
        if english && translated.is_none() {
            continue;
        }
        let content = translated.unwrap_or(en);
        outputs.insert(p.clone(), content);
    }
    // 2) stat descriptions: drop the slot language so mods show in English
    for p in paths.iter().filter(|p| !english && p.starts_with("data/statdescriptions/") && p.ends_with(".csd")) {
        if outputs.contains_key(p) {
            continue;
        }
        if let Some(v) = csd::strip_lang(&idx.read(p)?, &pkg.stat_lang) {
            outputs.insert(p.clone(), v);
        }
    }
    // 3) UI: English fonts and English layouts for the slot
    let ui_settings = format!("metadata/ui/uisettings.{}.xml", pkg.slot);
    if idx.get(&ui_settings).is_some() {
        let xml = "<?xml version=\"1.0\"?>\r\n<Props id=\"PathOfExile\">\r\n</Props>\r\n";
        let mut v = vec![0xFF, 0xFE];
        for u in xml.encode_utf16() {
            v.extend(u.to_le_bytes());
        }
        outputs.insert(ui_settings, v);
    }
    let ui_dir = format!("/{}/", pkg.slot);
    for p in paths.iter().filter(|p| p.starts_with("metadata/ui/") && p.contains(&ui_dir)) {
        let en_path = p.replacen(&ui_dir, "/", 1);
        if let Ok(v) = idx.read(&en_path) {
            outputs.insert(p.clone(), v);
        }
    }
    if outputs.is_empty() {
        return err(format!("Tidak ada file bahasa '{}' di game ini.", pkg.slot));
    }

    // target bundle = the one holding the slot's ClientStrings; new data is appended to it
    let anchor = format!("{slot}clientstrings.datc64");
    let target = idx.get(&anchor).ok_or("ClientStrings bahasa target tidak ditemukan")?.bundle;
    let bundle_file = idx.bundles[target as usize].name.clone();
    let bundle_path = idx.bundle_path(target);

    let mut blob = Vec::new();
    let mut places = Vec::new();
    for (p, v) in &outputs {
        places.push((p.clone(), blob.len(), v.len()));
        blob.extend_from_slice(v);
    }
    let original = bundle::Bundle::parse(std::fs::read(&bundle_path)?)?;
    let (new_bundle, base) = original.append(idx.bundles[target as usize].size as usize, &blob)?;
    let new_size = (base + blob.len()) as u32;
    for (p, off, len) in &places {
        idx.set_file(p, target, (base + off) as u32, *len as u32)?;
    }
    idx.set_bundle_size(target, new_size);
    let new_index = idx.encode();

    if let Some(out) = test_out {
        // self-test: write the would-be files elsewhere, never touching the game
        let bp = out.join(format!("{bundle_file}.bundle.bin"));
        std::fs::create_dir_all(bp.parent().ok_or("bad path")?)?;
        std::fs::write(&bp, &new_bundle)?;
        std::fs::write(out.join("_.index.bin"), &new_index)?;
        let mut list = String::new();
        for (p, _, _) in &places { list.push_str(p); list.push('\n'); }
        std::fs::write(out.join("files.txt"), list)?;
        println!("TEST: {} files, {} cells, bundle {}, written to {}", outputs.len(), cells, bundle_file, out.display());
        return Ok(());
    }

    // backup originals (we restored any previous install above, so these are the game's own files)
    let bk = exe_dir().join(BACKUP_DIR);
    std::fs::create_dir_all(&bk)?;
    println!("Membuat backup file asli...");
    std::fs::copy(b2.join("_.index.bin"), bk.join("_.index.bin"))?;
    std::fs::copy(&bundle_path, bk.join("bundle.bin"))?;

    println!("Menulis file ke game...");
    write_atomic(&bundle_path, &new_bundle)?;
    write_atomic(&b2.join("_.index.bin"), &new_index)?;

    let st = State { game_dir: game.to_string_lossy().into_owned(), bundle_file, installed_index_hash: fnv(&b2.join("_.index.bin"))? };
    std::fs::write(bk.join("state.json"), serde_json::to_string_pretty(&st)?)?;

    println!("\nSelesai! {} file dipasang, {} teks diganti ke Bahasa Indonesia.", outputs.len(), cells);
    if !changed_layout.is_empty() {
        println!("Catatan: {} tabel berubah struktur setelah update game dan dibiarkan English: {}", changed_layout.len(), changed_layout.join(", "));
    }
    if english {
        println!("Di game: Options > Language > pilih \"English\", lalu restart game.");
    } else {
        println!("Di game: Options > Language > pilih \"ไทย\" (Thai), lalu restart game.");
    }
    Ok(())
}

fn uninstall(game: &Path) -> Res<()> {
    if restore_if_installed(game)? {
        println!("Selesai. File asli game sudah dikembalikan.");
    } else {
        println!("Tidak ada instalasi aktif (atau game sudah di-update/verify, sehingga file sudah asli).");
    }
    println!("Ganti bahasa kembali di Options > Language bila perlu.");
    Ok(())
}

fn run() -> Res<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut action = args.get(1).cloned();
    let game_arg = args.get(2).map(String::as_str);
    println!("=== PoE2 Bahasa Indonesia ===\n");
    if action.is_none() {
        print!("1. Install / Update terjemahan\n2. Uninstall (kembalikan file asli)\n3. Keluar\nPilih [1-3]: ");
        io::stdout().flush().ok();
        let mut s = String::new();
        io::stdin().lock().read_line(&mut s)?;
        action = Some(match s.trim() {
            "1" => "install".into(),
            "2" => "uninstall".into(),
            _ => return Ok(()),
        });
    }
    let game = find_game(game_arg)?;
    println!("Folder game: {}", game.display());
    // selftest only reads the game files, so it may run while the game is open
    if action.as_deref() != Some("selftest") && game_running() {
        return err("Path of Exile 2 sedang berjalan. Tutup game dulu, lalu jalankan lagi.");
    }
    match action.as_deref() {
        Some("install") => install(&game, None),
        Some("selftest") => install(&game, Some(Path::new(args.get(3).map(String::as_str).unwrap_or("selftest_out")))),
        Some("uninstall") => uninstall(&game),
        Some(a) => err(format!("Perintah tidak dikenal: {a} (pakai install / uninstall)")),
        None => Ok(()),
    }
}

fn main() {
    let interactive = std::env::args().len() == 1;
    let code = match run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("\nGAGAL: {e}");
            1
        }
    };
    if interactive {
        print!("\nTekan Enter untuk keluar...");
        io::stdout().flush().ok();
        let _ = io::stdin().lock().read_line(&mut String::new());
    }
    std::process::exit(code);
}
