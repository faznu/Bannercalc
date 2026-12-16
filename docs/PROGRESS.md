# Progres Pengembangan

| Phase | Lingkup | Status |
|---|---|---|
| 1 | Setup proyek: Tauri, Rust, React, SQLite | Selesai (16 Des 2026) |
| 2 | Skema database & Material Management | Selesai (16 Des 2026) |
| 3 | Material Width Options & Pricing Engine | Selesai (16 Des 2026) |
| 4 | Finishing Engine & unit testing | Selesai (16 Des 2026) |
| 5 | Calculator UI & integrasi backend | Selesai (16 Des 2026) |
| 6 | Order Management | Selesai (16 Des 2026) |
| 7 | Roll Inventory | Selesai (16 Des 2026) |
| 8 | Profit Analysis, export PDF/Excel | Selesai (16 Des 2026) |
| 9 | Backup, restore, testing, installer Windows | Selesai (16 Des 2026); installer belum dibuat di Windows |

## Phase 1: Setup proyek

### Yang dibangun

- Proyek Tauri 2 + React + TypeScript + Tailwind dengan struktur modul sesuai spesifikasi.
- SQLite lewat SQLx: database dibuat otomatis di folder data aplikasi; migrasi tertanam dijalankan saat start dengan WAL, foreign key ON, dan synchronous FULL.
- Migrasi pertama `0001_create_app_settings`.
- Command `get_system_status`. Dashboard menampilkan versi aplikasi, versi SQLite, versi skema, mode jurnal, status foreign key, dan lokasi database. Semua data dibaca dari SQLite lewat Rust, tidak ada data tiruan.
- `AppError` terstruktur `{ code, message }` dari Rust ke frontend.
- Log aplikasi ke file.

### Verifikasi

Dijalankan pada 16 Des 2026 di workspace Linux (Ubuntu 24.04, Rust 1.97, Node 22.23), bukan di Windows.

| Pemeriksaan | Hasil |
|---|---|
| `npm run build` (tsc + vite build) | Lulus |
| `npm test` (Vitest) | 4/4 lulus |
| `cargo fmt --check` | Lulus |
| `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 5/5 lulus |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release, LTO) | Lulus (4 m 41 d, binary 7,1 MB); dijalankan dengan database baru: migrasi diterapkan otomatis |
| Aplikasi hasil build dijalankan (layar virtual Xvfb) | Dashboard menampilkan data SQLite; file database dan log terbentuk; `PRAGMA integrity_check` = ok |
| `npm run tauri dev` dijalankan | Dashboard tampil sama; database yang sudah ada dibuka ulang tanpa migrasi ulang |

Belum diverifikasi: build dan menjalankan aplikasi di Windows, termasuk installer MSI/NSIS. Target Rust untuk Windows tidak bisa diunduh di workspace verifikasi.

### Checkpoint: jalankan di Windows sebelum Phase 2

1. Pasang prasyarat di README, lalu `npm ci` dan `npm run tauri info`.
2. `npm test` dan `cargo test --manifest-path src-tauri/Cargo.toml`: semua lulus.
3. `npm run tauri dev`: Dashboard menampilkan *Versi skema database* = 1, *Mode jurnal* = WAL, *Foreign key* = Aktif.
4. File `%LOCALAPPDATA%\com.bannercalc.desktop\bannercalc.db` dan folder `logs\` terbentuk.
5. Opsional: `npm run tauri build` menghasilkan installer di `src-tauri\target\release\bundle\`.

## Phase 2: Skema database & Material Management

### Yang dibangun

- Migrasi `0002_create_business_tables`: sembilan tabel bisnis dengan foreign key `RESTRICT`, `STRICT`, CHECK format desimal, kolom snapshot harga, dan index pada kolom foreign key. Keputusan skema ada di ADR-11.
- Material Management: daftar, tambah, edit, nonaktifkan/aktifkan material.
  - Rust: `validators/material.rs` → `database/materials.rs` → `commands/materials.rs`.
  - Error baru: `VALIDATION`, `CONFLICT`, `NOT_FOUND`.
- Navigasi sidebar (Dashboard, Material).
- Database Phase 1 (skema v1) otomatis naik ke v2 saat aplikasi dibuka, tanpa kehilangan data.

### Verifikasi

Dijalankan pada 16 Des 2026 di workspace Linux, bukan di Windows.

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 1) | Rust 5/5, Vitest 4/4 lulus |
| `cargo fmt --check` | Lulus |
| `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 22/22 lulus |
| `npm run build` | Lulus |
| `npm test` | 6/6 lulus |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release) | Lulus (1 m 48 d, binary 7,2 MB) |
| Uji UI sungguhan (Xvfb + xdotool) | Upgrade database v1 → v2; tambah 2 material; nama ganda → CONFLICT; nama spasi → VALIDATION; edit; nonaktifkan. Hasil dicek langsung di SQLite: cocok, `foreign_key_check` kosong, integrity ok |

## Phase 3: Material Width Options & Pricing Engine

### Yang dibangun

- `rust_decimal` untuk uang dan panjang; parser input format Indonesia (`validators/decimal.rs`) dan string kanonik ke frontend (ADR-13).
- Material Width Management: halaman *Lebar & harga* per material untuk tambah lebar (lebar, panjang roll, harga jual & modal per meter), ubah panjang roll & harga, serta nonaktifkan/aktifkan.
- Riwayat harga: setiap perubahan harga menjadi baris baru di `material_prices`; baris lama tidak diubah.
- Pricing engine `engine/pricing.rs` (metode INDIVIDUAL, tanpa pembulatan) dan command `quote_material` (validasi → harga berlaku dari SQLite → engine).
- Tidak ada migrasi baru: tabel dari migrasi 0002 sudah mencukupi.

### Verifikasi

Dijalankan pada 16 Des 2026 di workspace Linux, bukan di Windows.

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 2) | Rust 22/22, Vitest 6/6 lulus |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 49/49 lulus |
| `npm run build`, `npm test` | Lulus; Vitest 10/10 |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release) | Lulus (1 m 32 d, binary 7,3 MB) |
| Uji UI sungguhan (Xvfb + xdotool) | 4 lebar spesifikasi dimasukkan dengan format campuran (`3,2`, `2.2`, `50 m`, `Rp35.000`, `15.500`) dan tersimpan kanonik; `3.20` → CONFLICT; `48.5` → VALIDATION; ubah harga 3,2 m menjadi Rp50.000 menambah baris riwayat (Rp48.000 tetap ada); nonaktifkan lebar 1 m. Dicek langsung di SQLite: cocok, `foreign_key_check` kosong, integrity ok |

`quote_material` diverifikasi lewat test Rust terhadap SQLite sungguhan (contoh spesifikasi Rp288.000, harga terbaru setelah perubahan, penolakan lebar/material nonaktif). Command ini belum dipanggil dari UI; kalkulator memakainya di Phase 5.

## Phase 4: Finishing Engine & unit testing

### Yang dibangun

- Finishing Management: menu *Finishing* untuk tambah, ubah, nonaktifkan/aktifkan jenis finishing (nama, satuan per titik / per meter / harga tetap, harga jual & modal).
- Finishing engine `engine/finishing.rs` dan total item `engine/item.rs` (fungsi murni, tanpa pembulatan). Aturan jumlah ada di ADR-14.
- Command `quote_item`: bahan + finishing → subtotal, modal, total, keuntungan, dan saran keliling.
- Tidak ada migrasi baru: tabel `finishing_types` dari migrasi 0002 sudah mencukupi.

### Verifikasi

Dijalankan pada 16 Des 2026 di workspace Linux, bukan di Windows.

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 3) | Rust 49/49, Vitest 10/10 lulus |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 67/67 lulus |
| `npm run build`, `npm test` | Lulus; Vitest 11/11 |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release) | Lulus (1 m 31 d, binary 7,4 MB) |
| Uji UI sungguhan (Xvfb + xdotool) | 5 finishing (mata ayam, lipat press, slobokan, jahit/kelim, desain) dengan ketiga satuan; `mata ayam` → CONFLICT; ubah harga mata ayam → Rp700; nonaktifkan slobokan. Dicek langsung di SQLite: cocok, satuan tersimpan `per_point`/`per_meter`/`fixed`, `foreign_key_check` kosong, integrity ok |

`quote_item` diverifikasi lewat test Rust terhadap SQLite sungguhan: contoh spesifikasi + mata ayam 4 titik/PCS + lipat press 6 m/PCS + desain = Rp331.000 (modal Rp195.000, untung Rp136.000), serta penolakan finishing ganda, nonaktif, tidak dikenal, dan titik pecahan. Command ini belum dipanggil dari UI.

## Phase 5: Calculator UI & integrasi backend

### Yang dibangun

- Halaman *Kalkulator* (halaman pertama saat aplikasi dibuka):
  - Pilih material, lalu lebar bahan; harga per meter tampil di pilihan lebar.
  - Isi panjang, lebar, dan PCS.
  - Tambah/hapus finishing per item dengan jumlah per PCS dan tombol *Pakai keliling*.
  - Multi-item.
- Perhitungan real-time lewat command baru `quote_order` (jeda 250 ms). Total pesanan dihitung di Rust (`engine/order.rs`); error per item tidak menghentikan item lain.
- Ringkasan: harga bahan, finishing, total harga jual; estimasi modal & keuntungan disembunyikan default, dengan tombol *Tampilkan modal*.
- Tidak ada migrasi baru; kalkulator tidak menulis ke database.

### Verifikasi

Dijalankan pada 16 Des 2026 di workspace Linux, bukan di Windows.

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 4) | Rust 67/67, Vitest 11/11 lulus |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 73/73 lulus |
| `npm run build`, `npm test` | Lulus; Vitest 15/15 |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release) | Lulus (1 m 39 d, binary 7,5 MB) |
| Uji UI sungguhan (Xvfb + xdotool), data dari Phase 2–4 | Lihat di bawah |

Uji kalkulator dengan data SQLite sungguhan (Vinyl 340: 3,2 m @ Rp50.000, 2,2 m @ Rp35.000; mata ayam Rp700/titik, lipat press Rp1.500/m, desain Rp10.000):

- Hanya material, lebar berharga, dan finishing yang aktif yang tampil (lebar 1 m dan slobokan nonaktif tidak muncul).
- Item 1 (2 × 1 m, 3 PCS, 3,2 m + mata ayam 4/PCS + lipat press keliling 6 m/PCS + desain) = **Rp345.400**.
- Item 2: lebar banner 3 m pada bahan 2,2 m menampilkan error per item dan total item 1 tetap; setelah diperbaiki (1,5 × 2 m, 2 PCS) = **Rp105.000**.
- Total **Rp450.400**, modal Rp261.000, untung Rp189.400. Semuanya cocok dengan hitungan independen (Python + `decimal`) dari harga yang tersimpan di SQLite.
- Tabel `orders` tetap kosong; integrity ok.
- Ditemukan dan diperbaiki saat uji: finishing per meter yang baru ditambahkan (jumlah kosong) membuat tombol saran keliling hilang. Sekarang keliling dari hasil valid terakhir dipakai sebagai isian awal dan untuk tombol.

## Phase 6: Order Management

### Yang dibangun

- Simpan pesanan dari Kalkulator: nama pelanggan & catatan (opsional), tombol *Simpan pesanan* aktif hanya bila semua item lengkap dan valid. Rust menghitung ulang dan menulis pesanan + snapshot dalam satu transaksi (ADR-16).
- Nomor pesanan otomatis `BC-YYYYMMDD-NNNN` (tanggal WIB, urut per hari).
- Halaman *Pesanan* (Order Management & riwayat transaksi): daftar terbaru di atas, cari nomor/pelanggan, filter status, detail dari snapshot dengan tombol *Tampilkan modal*.
- Pembatalan pesanan dengan konfirmasi; data tetap tersimpan berstatus Dibatalkan.
- Tidak ada migrasi baru: tabel `orders`, `order_items`, `order_finishings` dari migrasi 0002 sudah mencukupi.

### Verifikasi

Dijalankan pada 16 Des 2026 di workspace Linux, bukan di Windows.

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 5) | Rust 73/73, Vitest 15/15 lulus |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 80/80 lulus |
| `npm run build`, `npm test` | Lulus; Vitest 16/16 |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release) | Lulus (1 m 36 d, binary 7,6 MB) |
| Uji UI sungguhan (Xvfb + xdotool) | Lihat di bawah |

Uji UI dengan data SQLite sungguhan:

1. Simpan pesanan Rp308.400 (pelanggan "Toko  Maju" → tersimpan "Toko Maju") → **BC-20261216-0001**; kalkulator kosong kembali.
2. Simpan pesanan kedua Rp35.000 → **BC-20261216-0002**.
3. Daftar pesanan menampilkan keduanya dengan jam lokal.
4. Harga master 3,2 m dinaikkan ke Rp55.000 lewat menu Material; detail pesanan 0001 tetap Rp50.000/m dan total Rp308.400.
5. Pembatalan dengan konfirmasi → status Dibatalkan + waktu batal; filter *Dibatalkan* dan pencarian "budi" bekerja.
6. Dicek langsung di SQLite: baris `orders`, `order_items`, `order_finishings` sesuai; `foreign_key_check` kosong; integrity ok.

## Phase 7: Roll Inventory

### Yang dibangun

- Migrasi `0003_create_inventory_shortages`: tabel kekurangan stok + index FIFO roll.
- Halaman *Stok Roll*:
  - Ringkasan per lebar: jumlah roll, sisa, nilai persediaan, kekurangan, dan saran beli roll.
  - Detail per lebar: catat pembelian roll (jumlah, panjang, harga beli, catatan), daftar roll urut FIFO dengan nilai sisa, kekurangan yang menunggu, dan 100 pergerakan terbaru.
- Simpan pesanan memotong stok FIFO; stok kurang dicatat dan ditampilkan (kalkulator setelah simpan, detail pesanan).
- Pembelian roll dan stok yang kembali dari pembatalan otomatis memenuhi kekurangan terbuka.
- Pembatalan pesanan mengembalikan stok dan menutup kekurangannya.
- Aturan lengkap ada di ADR-17.

### Verifikasi

Dijalankan pada 16 Des 2026 di workspace Linux, bukan di Windows.

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 6) | Rust 80/80, Vitest 16/16 lulus |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 96/96 lulus |
| `npm run build`, `npm test` | Lulus; Vitest 17/17 |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release) | Lulus (1 m 33 d, binary 7,7 MB); binary rilis dijalankan dan mencatat pembelian roll |
| Uji UI sungguhan (Xvfb + xdotool) | Lihat di bawah |

Uji UI dengan database sungguhan dari Phase 6 (2 pesanan lama):

1. Migrasi 0003 diterapkan pada database berisi data; pesanan lama utuh dan tidak memotong stok.
2. Catat roll #1 10 m @ Rp300.000 → sisa 10 m, nilai Rp300.000.
3. Pesanan BC-…-0003 (6 m) → roll #1 sisa 4 m. Pesanan BC-…-0004 (6 m) → ambil 4 m, kurang 2 m; kalkulator menampilkan "kurang 2 m — beli 1 roll". Harga ke pelanggan tetap Rp330.000 (6 m × Rp55.000).
4. Halaman stok menampilkan kekurangan 2 m untuk 0004 dan saran beli 1 roll @ 50 m.
5. Catat roll #2 50 m @ Rp1.500.000 → "kekurangan 2 m langsung dipenuhi"; sisa 48 m, nilai Rp1.440.000.
6. Batalkan 0003 → +6 m kembali ke roll #1 (nilai sisa Rp180.000).
7. Dicek di SQLite: sisa tiap roll = saldo buku pergerakannya (roll #1 6 m, roll #2 48 m); kekurangan `fulfilled`; `foreign_key_check` kosong; integrity ok.

## Phase 8: Profit Analysis & Export

### Yang dibangun

- Halaman **Laporan**: preset periode (hari ini, 7 hari terakhir, bulan ini, bulan lalu) dan rentang tanggal bebas, semuanya dalam WIB.
- Ringkasan: penjualan (bahan / finishing), modal, keuntungan, margin, jumlah pesanan tersimpan dan dibatalkan, pembelian roll di periode itu, nilai stok saat ini.
- Rincian per hari, per bahan + lebar, per finishing, dan daftar pesanan.
- Export Excel (.xlsx, 5 sheet) dan PDF (A4), disimpan lewat dialog *Simpan sebagai*.
- Command baru `profit_report`, `export_profit_report`. Tidak ada migrasi baru.
- Keputusan teknis: ADR-18.

### Verifikasi

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 7) | Rust 96/96, Vitest 17/17 lulus |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 113/113 lulus |
| `npm run build`, `npm test` | Lulus; Vitest 22/22 |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --no-bundle` (release) | Lulus (3 m 18 d, binary 9,7 MB); binary rilis dijalankan dan membuka laporan |
| File export | PDF lolos `qpdf --check`, dibaca `pdftotext`; xlsx dibaca openpyxl |
| Uji UI sungguhan (Xvfb + xdotool) | Lihat di bawah |

Uji UI dengan database sungguhan dari Phase 7:

1. Angka acuan dihitung terpisah dengan Python (`decimal`) langsung dari SQLite untuk 1–16 Des 2026: 2 pesanan tersimpan, 2 dibatalkan; penjualan Rp365.000, modal Rp202.000, keuntungan Rp163.000, margin 44,66%; 3 roll senilai Rp2.400.000; nilai stok Rp2.220.000.
2. Halaman Laporan "Bulan ini" menampilkan angka yang sama persis, juga per hari dan per bahan (3,2 m: Rp330.000; 2,2 m: Rp35.000).
3. "Bulan lalu" (1–30 Nov): semua Rp0, margin "–", tabel "Tidak ada data".
4. Export Excel lewat dialog GTK ke `/tmp/laporan-e2e.xlsx` → pesan "Laporan disimpan ke …"; isi file sama dengan angka acuan.
5. Export PDF dengan nama tanpa ekstensi → tersimpan sebagai `/tmp/laporan-e2e.pdf`; isi sama.
6. Dialog dibatalkan → tidak ada file, tidak ada pesan, tombol aktif lagi.
7. Database tetap utuh (integrity ok, migrasi [1, 2, 3]).

Belum diuji di UI: rincian per finishing (data uji belum punya pesanan tersimpan dengan finishing; logikanya diuji di test Rust), dan pesan validasi saat tanggal awal setelah tanggal akhir (diuji di test Rust).

## Phase 9: Backup, Restore, Installer

### Yang dibangun

- Menu **Backup**: buat backup ke lokasi pilihan (dialog *Simpan sebagai*), pulihkan dari file backup dengan ringkasan isi dan konfirmasi, daftar backup otomatis & salinan pengaman, info pemulihan terakhir.
- Backup otomatis harian saat aplikasi dibuka (7 terakhir disimpan).
- Pemulihan aman: validasi + naikkan skema, salinan pengaman data sekarang, aplikasi dibuka ulang, file ditukar sebelum database dibuka.
- Command baru: `backup_overview`, `backup_database`, `stage_restore`, `cancel_restore`, `commit_restore`. Dialog file dipindah ke `commands/dialog.rs` dan dipakai juga oleh export laporan.
- Installer: konfigurasi NSIS per-user, metadata, versi 1.0.0; workflow GitHub Actions untuk build di Windows; panduan di README.
- Tidak ada migrasi baru. Keputusan teknis: ADR-19.

### Verifikasi

| Pemeriksaan | Hasil |
|---|---|
| Test sebelum perubahan (baseline Phase 8) | Rust 113/113, Vitest 22/22 lulus |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | Lulus, 0 warning |
| `cargo test` | 122/122 lulus (9 test backup/restore dengan file sungguhan) |
| `npm run build`, `npm test` | Lulus; Vitest 24/24 |
| `tauri build --debug --no-bundle` | Lulus |
| `tauri build --bundles deb` (release) | Lulus (2 m 37 d, binary 9,9 MB, paket 4,2 MB, versi 1.0.0); binary rilis dijalankan |
| Installer NSIS Windows | **Belum dibuat**: target Windows tidak bisa dipasang di workspace ini |
| Uji UI sungguhan (Xvfb + xdotool) | Lihat di bawah |

Uji UI dengan database sungguhan dari Phase 8 (2 material, 4 pesanan, 3 roll):

1. Start pertama membuat `backups/otomatis_2026-12-16.db`; isinya sama dengan database. Start berikutnya di hari yang sama tidak membuat backup baru.
2. Buat backup ke `/tmp/e2e-backup` lewat dialog → tersimpan sebagai `.db`, integrity ok, isi sama.
3. Tambah material "Uji Pemulihan" lewat halaman Material (database: 3 material).
4. Pulihkan dari file teks `bukan-backup.db` → ditolak: "File ini bukan backup BannerCalc yang valid."; tidak ada file staged tertinggal.
5. Pulihkan dari `e2e-backup.db` → ringkasan: 2 material, 4 pesanan, 3 roll, pesanan terakhir 16 Des 2026 14.31, skema 3. Database belum berubah.
6. Konfirmasi → aplikasi dibuka ulang (proses baru); database berisi 2 material lagi, integrity ok, foreign key ok; `sebelum-pemulihan_2026-12-16_1806.db` berisi 3 material termasuk "Uji Pemulihan". Halaman Backup menampilkan "Data dipulihkan dari e2e-backup.db".
7. Siapkan pemulihan lagi lalu **Batal** → file staged dihapus.
8. Laporan setelah pemulihan tetap Rp365.000 / Rp202.000 / Rp163.000 (sama dengan Phase 8).

## Setelah Phase 9

Semua fase di master prompt sudah dikerjakan. Yang masih perlu dilakukan di luar workspace ini:

1. Buat installer di Windows (atau workflow GitHub Actions), pasang di komputer bersih, lalu uji: aplikasi terbuka, database dibuat di `%LOCALAPPDATA%`, kalkulator → simpan pesanan → laporan → export → backup → restore, uninstall/instal ulang tanpa kehilangan data.
2. Opsional: code signing agar tidak muncul peringatan SmartScreen; penyesuaian stok manual (skema sudah ada, belum ada UI).
