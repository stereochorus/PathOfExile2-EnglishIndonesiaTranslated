<div align="center">

<img src="assets/banner.svg" alt="Path of Exile 2 — Bahasa Indonesia" width="100%">

<br>

![Status](https://img.shields.io/badge/status-dalam%20pengerjaan-d4a94f?style=for-the-badge&labelColor=17141c)
![Bahasa](https://img.shields.io/badge/bahasa-Indonesia-b3261e?style=for-the-badge&labelColor=17141c)
![Installer](https://img.shields.io/badge/installer-Rust-dea584?style=for-the-badge&logo=rust&logoColor=white&labelColor=17141c)
![Platform](https://img.shields.io/badge/platform-Windows%20%C2%B7%20Steam-1b2838?style=for-the-badge&logo=steam&logoColor=white)
[![YouTube](https://img.shields.io/badge/YouTube-%40absurddreamers-ff0000?style=for-the-badge&logo=youtube&logoColor=white&labelColor=17141c)](https://www.youtube.com/@absurddreamers)

**Main Path of Exile 2 dalam Bahasa Indonesia — tanpa mengubah nama item, skill, dan istilah gameplay.**

[Cara Pasang](#-cara-pasang) &nbsp;•&nbsp; [Progres](#-progres-terjemahan) &nbsp;•&nbsp; [Aturan Terjemahan](#-aturan-terjemahan) &nbsp;•&nbsp; [Cara Kerja](#-cara-kerja) &nbsp;•&nbsp; [Kontribusi](#-kontribusi) &nbsp;•&nbsp; [YouTube](https://www.youtube.com/@absurddreamers)

</div>

---

## ✨ Sekilas

Game ini tidak punya bahasa Indonesia resmi. Mod ini **menimpa slot bahasa Thai** dengan terjemahan Indonesia, jadi Anda cukup memilih *ไทย* di menu bahasa dan semuanya tampil dalam Bahasa Indonesia.

| | |
|---|---|
| 🗣️ **Diterjemahkan** | Teks UI, quest tracker, dan dialog NPC |
| 🛡️ **Tetap English** | Nama item, skill, mod, area, NPC, dan istilah gameplay, supaya tetap cocok dengan wiki, build guide, dan trade site |
| 🔁 **Aman** | Installer membuat backup otomatis; uninstall mengembalikan file asli persis |
| 📦 **Portabel** | Satu exe + satu `translations.json`, bisa disalin ke PC lain |
| 🧪 **Divalidasi** | Setiap baris dicek: placeholder, tag markup, dan kurung `{}` harus identik dengan aslinya |

> **Penting:** teks yang berasal dari server GGG (misalnya layar perjanjian/ToS) tidak bisa diubah dari sisi klien.

---

## 📊 Progres Terjemahan

<table>
<tr><th align="left">Bagian</th><th align="left">Progres</th><th align="right">Selesai</th></tr>
<tr><td>Teks UI umum <code>clientstrings</code></td><td><code>████████████████████</code> 100%</td><td align="right">7.873 / 7.873</td></tr>
<tr><td>Quest tracker + judul quest</td><td><code>████████████████████</code> 100%</td><td align="right">2.582 / 2.582</td></tr>
<tr><td>UI percakapan <code>uitalktext</code></td><td><code>████████████████████</code> 100%</td><td align="right">98 / 98</td></tr>
<tr><td>UI tambahan <code>clientstrings2</code></td><td><code>█████████████░░░░░░░</code> 64%</td><td align="right">768 / 1.197</td></tr>
<tr><td>Dialog NPC</td><td><code>██░░░░░░░░░░░░░░░░░░</code> 9%</td><td align="right">2.677 / 28.388</td></tr>
<tr><td>Ucapan karakter pemain</td><td><code>░░░░░░░░░░░░░░░░░░░░</code> 0%</td><td align="right">0 / 15.877</td></tr>
<tr><td>Pesan error, tips, notifikasi, varian konsol</td><td><code>░░░░░░░░░░░░░░░░░░░░</code> 0%</td><td align="right">0 / ±1.200</td></tr>
<tr><td><b>Total</b></td><td><code>█████░░░░░░░░░░░░░░░</code> <b>24%</b></td><td align="right"><b>13.998 / 57.619</b></td></tr>
</table>

Teks yang belum diterjemahkan **tidak merusak game**: otomatis tampil dalam bahasa Inggris.

<details>
<summary><b>Dialog NPC yang sudah selesai</b></summary>

<br>

| Babak | Karakter |
|---|---|
| **Act 1** | Una, Renly, Finn, Leitis, Hooded One / Sin, Count Geonor, Lachlann, para bos hutan |
| **Act 2** | Asala, Zarka, Risu, Balbala, Azmadi, Zarokh, Shambrin, Rudja, Jamanra, para pembelot |
| **Act 3** | Alva, Servi, Oswald |
| **Lainnya** | Dialog Incursion (Alva) lewat `uitalktext` |

Berikutnya: Rog, Makoru, Tavakai, Kaimana, lalu Doryani (±1.900 baris).

</details>

---

## 🚀 Cara Pasang

1. **Tutup** Path of Exile 2.
2. Jalankan **`PoE2-Indonesia.exe`** dan pilih **`1`** (Install / Update). Folder game Steam dicari otomatis.
3. Buka game → **Options → Language → ไทย** → restart game.

```text
PoE2-Indonesia.exe
  1  Install / Update
  2  Uninstall (kembalikan file asli)
```

**Setelah game update:** patch akan menimpa terjemahan. Jalankan lagi exe dan pilih `1`.

**Uninstall:** jalankan exe dan pilih `2`, atau di Steam: *Properties → Installed Files → Verify integrity*.

**Pindah ke PC lain:** salin folder mod **tanpa** folder `backup` (backup hanya berlaku di PC tempat ia dibuat).

---

## 📖 Aturan Terjemahan

<table>
<tr>
<td width="50%" valign="top">

### Diterjemahkan
- Menu, tombol, dan pesan sistem
- Objektif dan judul quest
- Dialog NPC dan ucapan karakter
- Gaya bahasa UI: sopan, memakai **"Anda"**

</td>
<td width="50%" valign="top">

### Tetap English
- Nama item, skill, mod, gem, dan unique
- Nama area, NPC, boss, dan shrine
- Istilah gameplay: *Ascendancy, Waystone, Atlas*
- Teks stat (`+5% to ...`) dan kata kunci pencarian trade

</td>
</tr>
</table>

Contoh istilah standar (lengkapnya di [`GLOSSARY.md`](GLOSSARY.md)):

| English | Indonesia | | English | Indonesia |
|---|---|---|---|---|
| Log In | Masuk | | Inventory | Inventaris |
| Options | Pengaturan | | Respawn | Bangkit |
| Quest Complete | Quest Selesai | | Speak to | Bicaralah dengan |

---

## ⚙️ Cara Kerja

```mermaid
flowchart LR
    A[Data game<br/>Bundles2] -->|ekstrak| B[Worklist<br/>teks English]
    B -->|terjemahkan| C[translations/*.jsonl]
    C -->|validasi| D[translations.json]
    D --> E[PoE2-Indonesia.exe]
    E -->|tulis ulang bundle<br/>+ backup| F[(Slot Thai<br/>di game)]
```

- Format `.datc64`/`.datcl64` pada slot **Thai** ditulis ulang dengan teks Indonesia; nama file tetap Thai agar game memuatnya.
- Deskripsi stat (`.csd`) memakai fallback ke English.
- Installer ditulis dalam **Rust** dan membaca/menulis format bundle Oodle langsung, tanpa .NET.

---

## 🗂️ Isi Repo

```text
├─ installer/    Installer Rust (install · uninstall · selftest)
├─ scripts/      Pipeline Python: worklist → terjemah → validasi → ekspor
├─ translations/ Hasil terjemahan (id = sha1 teks English)
├─ dist/         translations.json + panduan pasang
├─ bundletool/   Alat C# (LibBundle3) untuk ekstrak data game
├─ assets/       Banner README
└─ GLOSSARY.md   Aturan & istilah standar
```

Repo ini **tidak** berisi file game, hasil ekstrak, backup, maupun binary. Exe dibuild sendiri lewat `sh build_dist.sh` (butuh Rust, dan data game hasil ekstrak untuk membangun worklist).

---

## 🤝 Kontribusi

Menemukan terjemahan yang janggal, salah konteks, atau typo? Buka **Issue** dengan menyebut teks English aslinya dan usulan terjemahan Anda.

Aturan singkat untuk setiap baris terjemahan:
- placeholder (`{0}`), tag (`<i>`, `<continue>`), dan `[Kata|Tampilan]` harus **identik** dengan aslinya
- nama item/skill/area tetap English
- ikuti [`GLOSSARY.md`](GLOSSARY.md)

---

## ⚠️ Catatan

- Mengubah file game melanggar *Terms of Use* Grinding Gear Games. **Risiko ditanggung sendiri.**
- Versi standalone (`Content.ggpk`) belum didukung, hanya Steam/Epic.
- Proyek ini tidak berafiliasi dengan Grinding Gear Games. *Path of Exile* adalah merek dagang milik pemiliknya.

<div align="center">

<sub>Dibuat oleh komunitas, dengan terjemahan bantuan Claude. 🇮🇩</sub>

<a href="https://www.youtube.com/@absurddreamers"><b>▶ Ikuti channel YouTube @absurddreamers</b></a>

</div>
