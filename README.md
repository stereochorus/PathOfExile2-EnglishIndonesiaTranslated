# Path of Exile 2 — Bahasa Indonesia (slot Thai)

Mod terjemahan Bahasa Indonesia untuk Path of Exile 2. Slot bahasa **Thai** pada game ditimpa
dengan terjemahan Indonesia (nama file tetap Thai agar game memuatnya).

- Diterjemahkan dari **English** (bukan dari Thai): teks UI, quest tracker, dan dialog NPC.
- Tetap **English**: nama item, skill, mod, area, NPC, dan istilah gameplay.
- Teks yang berasal dari server GGG (mis. perjanjian/ToS) tidak bisa diubah.

## Status
| Bagian | Status |
|---|---|
| Teks UI umum (`clientstrings`) | selesai |
| Quest tracker (`queststates`, `quest`) | selesai |
| Dialog NPC | sebagian (~2.7 ribu dari ~44 ribu baris) |
| Ucapan karakter pemain (`charactertextaudio`) | belum |

## Isi repo
- `installer/` — installer Rust (`install`, `uninstall`, `selftest`); menulis ulang bundle `Bundles2` dan membuat backup.
- `scripts/` — pipeline Python: `build_worklist.py`, `next.py`, `add.py`, `validate.py`, `apply.py`, `export_package.py`.
- `translations/` — hasil terjemahan (`id` = sha1 teks English, `tr` = teks Indonesia).
- `dist/PoE2-Bahasa-Indonesia/` — `translations.json` + `README.txt` (panduan pasang). Exe dibuild lewat `build_dist.sh`.
- `bundletool/` — alat C# (LibBundle3) untuk mengekstrak data game saat membangun worklist.
- `GLOSSARY.md` — aturan dan istilah standar terjemahan.

## Cara pakai singkat
1. Build: `sh build_dist.sh` (butuh Rust, dan data game hasil ekstrak untuk membangun worklist).
2. Tutup game, jalankan `PoE2-Indonesia.exe`, pilih **1**, lalu pilih bahasa "ไทย" di Options > Language.
3. Uninstall: jalankan exe lagi, pilih **2**, atau Verify integrity di Steam.

## Catatan
- Repo ini **tidak** menyertakan file game, hasil ekstrak, backup, maupun binary. `schema/` (dat-schema dari poe-tool-dev) juga tidak disertakan.
- Mengubah file game melanggar Terms of Use GGG; risiko ditanggung sendiri.
