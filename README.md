# BannerCalc

Aplikasi desktop Windows untuk menghitung harga banner di percetakan: harga bahan per meter lari berdasarkan lebar bahan, finishing, pesanan, dan stok roll. Berjalan offline, data tersimpan di SQLite lokal.

Stack: Rust + Tauri 2, React + TypeScript, Tailwind CSS, SQLite (SQLx).

## Status

Versi 1.0.0. Phase 1–9 selesai: fondasi proyek, skema database & Material Management, lebar bahan & pricing engine, finishing engine, kalkulator harga, penyimpanan & riwayat pesanan, stok roll, laporan keuntungan dengan export Excel/PDF, serta backup/restore dan konfigurasi installer Windows. Status tiap fase ada di [docs/PROGRESS.md](docs/PROGRESS.md), keputusan teknis di [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Prasyarat (Windows)

1. **Microsoft C++ Build Tools**, dengan workload *Desktop development with C++*.
2. **WebView2 Runtime**. Sudah terpasang di Windows 11 dan Windows 10 yang diperbarui.
3. **Rust 1.94 atau lebih baru** (toolchain MSVC) lewat [rustup](https://rustup.rs). Jika Rust sudah ada, jalankan `rustup update`.
4. **Node.js 22.12 atau lebih baru** (LTS).

Setelah `npm install`, cek semuanya sekaligus:

```powershell
npm run tauri info
```

Baris `@tauri-apps/plugin-log: not installed!` di laporan itu normal: log hanya ditulis dari sisi Rust.

## Perintah

| Perintah | Fungsi |
|---|---|
| `npm install` | Pasang dependensi frontend |
| `npm run tauri dev` | Jalankan aplikasi dalam mode pengembangan |
| `npm test` | Test frontend (Vitest) |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Test backend Rust |
| `npm run build` | Typecheck dan build frontend |
| `npm run tauri build` | Build rilis dan installer Windows (NSIS) |

Kompilasi Rust pertama memakan beberapa menit; kompilasi berikutnya jauh lebih cepat.

## Lokasi data

- Database: `%LOCALAPPDATA%\com.bannercalc.desktop\bannercalc.db`
- Log: `%LOCALAPPDATA%\com.bannercalc.desktop\logs\`

Database dan tabelnya dibuat otomatis saat aplikasi pertama kali dibuka.

- Backup otomatis: `%LOCALAPPDATA%\com.bannercalc.desktop\backups\` (sekali sehari saat aplikasi dibuka, 7 terakhir disimpan; salinan pengaman sebelum pemulihan juga di sini).

Backup manual dan pemulihan ada di menu **Backup**. Simpan backup manual di luar komputer (flashdisk, cloud), karena backup otomatis ada di disk yang sama dengan database.

## Membuat installer Windows

Installer berupa NSIS `.exe` yang memasang aplikasi per pengguna (tanpa hak admin). Data di `%LOCALAPPDATA%` tidak dihapus saat aplikasi di-uninstall, kecuali pengguna mencentang opsi hapus data.

Di komputer Windows dengan prasyarat di atas:

```powershell
npm ci
npm test
cargo test --locked --manifest-path src-tauri/Cargo.toml
npx tauri build --bundles nsis
```

Hasilnya: `src-tauri\target\release\bundle\nsis\BannerCalc_1.0.0_x64-setup.exe`.

Tanpa komputer Windows: push proyek ke GitHub, lalu jalankan workflow **Installer Windows** (`.github/workflows/windows-installer.yml`) dari tab Actions, atau push tag `v1.0.0`. Installer bisa diunduh dari bagian *Artifacts* hasil workflow.

Catatan:
- Installer memakai WebView2 yang sudah ada di Windows 10/11. Bila belum ada, installer mengunduhnya (perlu internet sekali itu saja).
- Installer belum ditandatangani (code signing), jadi Windows SmartScreen bisa menampilkan peringatan "Windows protected your PC". Pilih *More info* → *Run anyway*.
- Teks installer berbahasa Inggris; templat NSIS Tauri belum menyediakan bahasa Indonesia.

## Struktur

```
src/                    frontend React
  components/           komponen UI
  pages/                halaman per modul
  services/             pemanggilan command Rust (satu-satunya tempat invoke)
  hooks/                hook React
  types/                tipe TypeScript, cermin models Rust
  utils/                format tampilan angka (Rupiah, meter) tanpa float, periode laporan WIB
src-tauri/
  migrations/           migrasi SQL (SQLx), dijalankan otomatis saat start
  src/commands/         command Tauri (IPC)
  src/engine/           perhitungan harga, finishing, stok, laporan (fungsi murni)
  src/export/           export laporan ke Excel dan PDF
.github/workflows/      build installer Windows di GitHub Actions
  src/models/           struktur data
  src/database/         akses SQLite
  src/validators/       validasi input
  src/error.rs          AppError
docs/                   keputusan arsitektur & progres fase
app-icon.png            sumber ikon; buat ulang dengan `npx tauri icon app-icon.png`
```
