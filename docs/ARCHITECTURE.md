# Keputusan Arsitektur BannerCalc

Catatan singkat setiap keputusan teknis: apa yang dipilih dan alasannya. Tambahkan entri baru di bawah; jangan ubah entri lama, tulis entri pengganti bila keputusan berubah.

## ADR-01 — Semua perhitungan di Rust (Phase 1)

Frontend hanya mengurus tampilan dan input. Setiap angka harga, panjang bahan, modal, dan keuntungan dihitung oleh Rust lalu dikirim ke frontend. Ini mencegah dua implementasi rumus yang bisa berbeda hasil.

## ADR-02 — Lapisan backend (Phase 1)

```
commands/    IPC tipis: terima input, panggil validators → engine/database, kembalikan hasil
validators/  validasi input dari frontend (batas kepercayaan)
engine/      fungsi murni perhitungan harga & finishing; tanpa database, tanpa Tauri
database/    satu-satunya tempat query SQL
models/      struktur data bersama
error.rs     AppError → dikirim ke frontend sebagai { code, message }
```

`engine` sengaja tidak boleh mengakses database: rumus bisa diuji dengan unit test murni dan dipakai ulang untuk hitung real-time maupun saat menyimpan pesanan.

## ADR-03 — Versi yang dikunci (Phase 1)

| Komponen | Versi | Alasan |
|---|---|---|
| Tauri | 2.13 (crate, CLI, `@tauri-apps/api`) | Spesifikasi meminta Tauri 2. Rilis terbaru di crates.io sudah 3.0.0-alpha, jadi versi dikunci ke 2.x stabil. CLI dan API JS memakai minor yang sama dengan crate. |
| SQLx | 0.9.1 | Versi stabil terbaru. Membutuhkan Rust ≥ 1.94 (`rust-version` di Cargo.toml). |
| TypeScript | 6.0 | Mengikuti template resmi `create-tauri-app` 4.7.5. TypeScript 7 (compiler native) belum dipakai template resmi. |
| Vite / Vitest | 8.4 / 5.1 | Vitest 5 membutuhkan Node.js ≥ 22.12. |
| Tailwind CSS | 4.3 via `@tailwindcss/vite` | Tanpa file konfigurasi; cukup `@import "tailwindcss"`. |

`Cargo.lock` dan `package-lock.json` ikut disimpan agar build di Windows memakai versi yang sama persis.

## ADR-04 — Lokasi & pengaturan SQLite (Phase 1)

- File: `app_local_data_dir()/bannercalc.db` → Windows: `%LOCALAPPDATA%\com.bannercalc.desktop\bannercalc.db`. Folder *Local* (bukan *Roaming*) karena database tidak boleh ikut tersinkron profil roaming.
- `foreign_keys = ON` di setiap koneksi.
- `journal_mode = WAL`: baca tidak memblokir tulis.
- `synchronous = FULL`: transaksi yang sudah commit tetap ada setelah listrik padam. Dengan WAL + NORMAL, commit terakhir bisa hilang. Biaya kinerjanya tidak terasa untuk beban kerja kasir.
- Tabel memakai `STRICT` agar SQLite menolak tipe data yang salah.
- Konsekuensi WAL untuk Phase 9: backup jangan menyalin file `.db` mentah selagi aplikasi berjalan; pakai `VACUUM INTO` atau backup API SQLite.

## ADR-05 — Migrasi (Phase 1)

- File SQL di `src-tauri/migrations/NNNN_deskripsi.sql`, ditanam ke binary oleh `sqlx::migrate!` dan dijalankan otomatis saat aplikasi dibuka, sebelum command apa pun bisa dipanggil.
- Hanya maju (*forward-only*). Migrasi yang sudah dirilis **tidak boleh diedit**: SQLx menyimpan checksum dan aplikasi akan menolak start. Perubahan skema = file migrasi baru.
- `build.rs` memaksa rebuild saat folder migrasi berubah.
- Phase 1 hanya membuat `app_settings` (tanpa foreign key) untuk membuktikan jalur migrasi. Sembilan tabel lain dibuat di Phase 2.

## ADR-06 — Query runtime, bukan makro `query!` (Phase 1)

Query memakai `sqlx::query` / `query_scalar` / `query_as` biasa, bukan `query!` yang dicek saat compile. Alasannya, `query!` mewajibkan `DATABASE_URL` atau folder `.sqlx` offline di setiap build, termasuk di mesin Windows. Kebenaran query dijamin oleh test yang berjalan pada SQLite sungguhan (file sementara).

## ADR-07 — Error ke frontend (Phase 1)

Command mengembalikan `Result<T, AppError>`. `AppError` diserialisasi menjadi `{ "code": "DATABASE", "message": "..." }`. Di frontend, `services/tauri.ts` (`call`) mengubah setiap kegagalan IPC menjadi `AppError` dengan `code` dan `message`, sehingga UI tidak perlu menebak bentuk error.

## ADR-08 — Uang, panjang, dan waktu (berlaku mulai Phase 2)

- Uang dan panjang: `rust_decimal::Decimal` di Rust, disimpan sebagai `TEXT` di SQLite (string kanonik, misalnya `"48000"` atau `"3.2"`), dikirim ke frontend sebagai string. Tidak ada `f64` untuk nilai uang atau panjang. Crate `rust_decimal` ditambahkan saat pertama dipakai (Phase 2).
- Waktu: `TEXT` ISO-8601 UTC, misalnya `2026-12-16T05:45:00.123Z`, diisi lewat `strftime('%Y-%m-%dT%H:%M:%fZ','now')`. Format ini bisa diurutkan sebagai teks.
- Transaksi lama menyimpan salinan harga (*snapshot*) saat pesanan dibuat, sehingga perubahan harga master tidak mengubah transaksi lama (Phase 6).

## ADR-09 — Frontend (Phase 1)

- Komponen memanggil backend hanya lewat `services/`; tidak ada `invoke` langsung di komponen atau halaman.
- Tipe di `src/types/` adalah cermin manual dari `src-tauri/src/models/`. Setiap perubahan model Rust harus mengubah tipe TS pada commit yang sama.
- Belum ada router atau state library karena baru ada satu halaman. Navigasi antarmodul ditambahkan di Phase 2 bersama modul Material.
- CSP produksi: `default-src 'self' ipc: http://ipc.localhost` (aplikasi offline, tanpa konten eksternal). Kebutuhan baru (misalnya gambar `data:`) harus ditambahkan ke CSP secara sadar.

## ADR-10 — Logging (Phase 1)

`tauri-plugin-log` menulis ke stdout dan ke file di folder log aplikasi (Windows: `%LOCALAPPDATA%\com.bannercalc.desktop\logs`), level `Info`. Kegagalan membuka database saat start dicatat ke log sebelum aplikasi berhenti. Waktu di log memakai UTC, sama dengan timestamp database (WIB = UTC+7).

## ADR-11 — Skema bisnis (Phase 2, migrasi 0002)

- **Modal bahan** disimpan per meter untuk tiap pilihan lebar, berdampingan dengan harga jual, di `material_prices` (`sell_price_per_m`, `cost_price_per_m`). Default ini dipakai karena belum ada arahan lain.
- **Riwayat harga**: `material_prices` menyimpan riwayat per lebar dengan `effective_from`. Harga yang berlaku = baris terbaru dengan `effective_from` ≤ sekarang. Mengubah harga = menambah baris, bukan meng-update baris lama.
- **Spesifikasi roll** (panjang standar satu roll) ada di `material_width_options.roll_length_m`; roll fisik di `inventory_rolls` dengan `remaining_length_m`.
- **Snapshot**: `order_items` dan `order_finishings` menyalin nama, lebar, harga jual, dan modal saat pesanan dibuat, plus hasil hitung (panjang bahan, subtotal, modal). Laporan lama tidak berubah walau harga master berubah.
- **Tidak ada penghapusan berantai**: semua foreign key `ON DELETE RESTRICT`. Master dinonaktifkan (`is_active = 0`), pesanan dibatalkan (`status = 'cancelled'` + `cancelled_at`).
- **Pergerakan stok** selalu bernilai positif; arah ditentukan `movement_type` (`purchase`, `usage`, `reversal`, `adjustment_in`, `adjustment_out`). `usage` dan `reversal` wajib menunjuk `order_item_id`.
- **CHECK desimal** menolak format rusak (`3,2`, `-1`, `1.`, `1e3`). Perbandingan numerik di CHECK (misalnya lebar banner ≤ lebar bahan) memakai `CAST AS REAL`; ini hanya jaring pengaman. Perhitungan dan validasi utama tetap di Rust dengan `Decimal`.
- **Kanonikalisasi desimal** (misalnya `"3.20"` → `"3.2"`) wajib dilakukan Rust sebelum menyimpan. Tanpa itu, `UNIQUE (material_id, width_m)` menganggap keduanya berbeda.
- Nama material dan finishing unik tanpa membedakan huruf besar/kecil (`COLLATE NOCASE`, khusus huruf ASCII).
- `rust_decimal` **belum** ditambahkan di Phase 2 karena Material Management belum memakai angka desimal. Crate ini masuk di Phase 3 bersama pilihan lebar dan harga (menggantikan rencana di ADR-08).

## ADR-12 — Navigasi dan pola CRUD (Phase 2)

- Navigasi memakai state sederhana di `App.tsx` (tanpa router). Sidebar hanya menampilkan modul yang sudah dibangun. Router dipertimbangkan bila nanti dibutuhkan halaman detail (misalnya detail pesanan).
- Pola CRUD master data, diikuti oleh modul berikutnya: `validators/` merapikan dan memvalidasi input → `database/<modul>.rs` menjalankan query → command tipis. Error memakai kode `VALIDATION`, `CONFLICT`, dan `NOT_FOUND`, dengan pesan berbahasa Indonesia yang siap ditampilkan.
- Data master tidak dihapus dari UI; tersedia aksi Nonaktifkan/Aktifkan.

## ADR-13 — Desimal, harga berlaku, dan pricing engine (Phase 3)

- **`rust_decimal` tanpa fitur serde.** Frontend mengirim teks apa adanya dari form; Rust memparse di `validators/decimal.rs`. Rust mengirim balik string kanonik (`models/decimal.rs::canonical`, misalnya `"3.2"` dan `"48000"`). Frontend tidak pernah mengubah nilai uang ke `Number`; tampilan diformat dari string (`src/utils/format.ts`).
- **Aturan input** (default, karena belum ada arahan lain):
  - Panjang/lebar: koma atau titik sebagai desimal (`3,2` = `3.2`), akhiran `m` boleh, maksimal 3 desimal, tanpa pemisah ribuan. Akibatnya `1.000` dibaca 1 m; tampilan panjang juga tidak memakai pemisah ribuan.
  - Uang: titik hanya pemisah ribuan, koma desimal (`48.000`, `17.500,50`), awalan `Rp` boleh, maksimal 2 desimal. `48.5` **ditolak** karena ambigu (bisa 48,5 atau 48.500).
  - PCS: bilangan bulat 1–100.000.
- **Harga berlaku = baris `material_prices` dengan id terbesar** untuk lebar itu, bukan berdasarkan jam sistem. Ini kebal terhadap jam komputer yang mundur. `effective_from` tetap dicatat sebagai riwayat. Harga terjadwal (berlaku mulai tanggal tertentu) belum didukung; bila dibutuhkan, query harga berlaku harus diubah.
- Mengubah harga menambah baris hanya bila nilainya benar-benar berbeda (`48000` = `48000.00`).
- Transaksi tulis untuk lebar & harga memakai `BEGIN IMMEDIATE`.
- **Pricing engine** (`engine/pricing.rs`) adalah fungsi murni:
  - total panjang = panjang × PCS; harga bahan = total panjang × harga/m; modal = total panjang × modal/m.
  - Tanpa pembulatan, tanpa rotasi otomatis.
  - Lebar banner boleh sama dengan lebar bahan, tidak boleh melebihi.
  - Overflow menjadi error, bukan panic.
- **Command `quote_material`** menggabungkan validasi input → data lebar & harga berlaku dari SQLite → engine. Lebar/material nonaktif dan lebar tanpa harga ditolak. Command ini belum dipanggil dari UI; kalkulator memakainya di Phase 5.

## ADR-14 — Finishing dan total item (Phase 4)

- **Aturan jumlah** (default, karena belum ada arahan lain):
  - Per titik: jumlah titik **per PCS** × PCS × harga per titik. Jumlah titik wajib bilangan bulat.
  - Per meter: panjang **per PCS** × PCS × harga per meter. Kalkulator menampilkan saran keliling satu PCS = 2 × (panjang + lebar), tetapi operator tetap yang menentukan angkanya.
  - Harga tetap: dikenakan **sekali per item**, berapa pun PCS-nya; jumlah dari operator diabaikan.
- **Total item** = harga bahan + total finishing (spesifikasi bagian 3). Modal dan keuntungan dihitung dengan cara yang sama. Tanpa pembulatan; overflow menjadi error.
- **Harga finishing diubah di tempat**, tanpa tabel riwayat seperti harga bahan. Transaksi lama tetap aman karena `order_finishings` menyimpan salinan nama, satuan, dan harga (ADR-11).
- **Satuan** disimpan sebagai TEXT `per_point` / `per_meter` / `fixed` lewat `sqlx::Type` pada enum `FinishingUnit`. Nilai yang sama dipakai di JSON ke frontend (`serde rename_all = "snake_case"`).
- **Command `quote_item`** menghitung satu item lengkap: memakai `quote` bahan dari Phase 3 apa adanya, lalu menambah finishing dan total. Finishing nonaktif, finishing yang dipilih dua kali, dan lebih dari 20 finishing per item ditolak. Command ini belum dipanggil dari UI; kalkulator memakainya di Phase 5.
- Validasi nama master data dipindah ke `validators::material::clean_name` dan dipakai bersama material dan finishing. Perilaku validasi material tidak berubah (dijaga test Phase 2).

## ADR-15 — Kalkulator real-time (Phase 5)

- **Satu panggilan untuk seluruh pesanan:** frontend memanggil `quote_order(items)` setiap kali isian berubah, dengan jeda 250 ms. Rust menghitung tiap item (memakai `quote_item_for` dari Phase 4) dan menjumlahkan total pesanan di `engine/order.rs`. Frontend tidak menjumlahkan atau mengalikan angka apa pun; frontend hanya memformat string dari Rust.
- **Error per item:** kesalahan input (`VALIDATION`, `NOT_FOUND`) dikembalikan per item sehingga item lain tetap terhitung. Total hanya mencakup item yang valid, dan `invalidItems` memberi tahu UI. Kesalahan sistem (database dll.) tetap menghentikan seluruh hitungan.
- **Item belum lengkap tidak dikirim:** selama lebar bahan belum dipilih atau panjang, lebar, atau PCS masih kosong, item tidak dikirim. Operator tidak langsung disambut pesan "wajib diisi" (`utils/calculator.ts`).
- **Respons basi diabaikan:** setiap permintaan diberi nomor urut; hanya respons dari permintaan terbaru yang dipakai (`hooks/useOrderQuote.ts`).
- **Isian awal finishing:** per titik = 4 (sudut banner); per meter = keliling dari hasil hitung valid terakhir item itu (dihitung Rust). Keduanya bisa diubah operator.
- **Modal & keuntungan** disembunyikan secara default (layar bisa terlihat pelanggan), dengan tombol *Tampilkan modal*.
- Kalkulator hanya membaca; tidak ada data yang ditulis ke database. Penyimpanan pesanan ada di Phase 6.
- Kalkulator dijadikan halaman pertama saat aplikasi dibuka, karena merupakan layar kerja utama operator.

## ADR-16 — Penyimpanan & pembatalan pesanan (Phase 6)

- **Frontend tidak mengirim angka:** `save_order` hanya menerima isian (ukuran, PCS, lebar, finishing, pelanggan, catatan). Rust menghitung ulang semuanya dengan `quote_order_for` dari harga yang berlaku saat itu. Bila ada satu item tidak valid, seluruh pesanan ditolak dengan pesan per item; tidak ada data yang ditulis.
- **Satu transaksi `BEGIN IMMEDIATE`** untuk nomor pesanan, `orders`, `order_items`, dan `order_finishings`. Gagal di tengah = tidak ada yang tersimpan.
- **Snapshot:** setiap item menyimpan nama material, lebar bahan, harga jual & modal per meter, ukuran, PCS, panjang bahan, serta subtotal. Setiap finishing menyimpan nama, satuan, harga, jumlah yang ditagihkan, dan subtotal. Detail pesanan dibaca hanya dari snapshot, sehingga mengubah atau menonaktifkan data master tidak mengubah pesanan lama (dijaga test dan diuji lewat UI).
- **Nomor pesanan** `BC-YYYYMMDD-NNNN` (default, karena belum ada arahan lain), dengan tanggal menurut WIB (UTC+7, tetap) dan urut per hari. Dibuat di dalam transaksi tulis yang sama, sehingga tidak ada nomor ganda.
- Harga dihitung sesaat sebelum transaksi dibuka. Bila harga master berubah tepat di antara keduanya (selang milidetik), pesanan memakai harga yang dihitung; snapshot tetap konsisten di dalam dirinya.
- **Nama pelanggan boleh kosong** (default); spasi ganda disatukan. Catatan maksimal 500 karakter.
- **Pembatalan** hanya mengubah status menjadi `cancelled` dan mengisi `cancelled_at`; data pesanan tetap tersimpan. Pesanan yang sudah dibatalkan tidak bisa dibatalkan lagi (`CONFLICT`). UI meminta konfirmasi yang menyebut nomor pesanan. Pengembalian stok bahan menyusul di Phase 7.
- **Riwayat transaksi** = halaman *Pesanan*: terbaru di atas, cari nomor/pelanggan (`instr`, tanpa wildcard), filter status, maksimal 200 baris.

## ADR-17 — Stok roll (Phase 7, migrasi 0003)

- **Stok dicatat per roll fisik** (`inventory_rolls`), lengkap dengan buku pergerakan (`inventory_movements`). Panjang selalu positif; arahnya ditentukan jenis pergerakan. Sisa roll harus selalu sama dengan saldo pergerakannya (diperiksa saat uji).
- **Mulai dilacak per lebar:** stok sebuah lebar bahan baru dihitung sejak roll pertama lebar itu dicatat. Sebelum itu, pesanan tidak memotong stok dan tidak mencatat kekurangan. Tujuannya mencegah roll pertama langsung habis oleh "kekurangan" dari pesanan sebelum toko mulai mencatat stok. Pesanan dari sebelum Phase 7 juga tidak memotong stok (default yang dipakai).
- **Pemakaian FIFO:** saat pesanan disimpan, panjang bahan tiap item diambil dari roll terlama yang masih bersisa (`engine/inventory.rs::allocate_fifo`). Semua ini terjadi di transaksi `BEGIN IMMEDIATE` yang sama dengan penyimpanan pesanan.
- **Stok kurang tidak menghalangi pesanan** (default yang dipakai): bagian yang tidak terpenuhi dicatat di `inventory_shortages` (migrasi 0003). Detail pesanan, kalkulator (setelah simpan), dan halaman stok menampilkan kekurangan beserta jumlah roll yang perlu dibeli = ⌈kekurangan ÷ panjang roll standar⌉, minimal 1.
- **Pemenuhan otomatis:** setiap kali stok bertambah (pembelian roll atau stok yang kembali karena pembatalan), kekurangan terbuka lebar itu dipenuhi lebih dulu, yang terlama didahulukan, dan dicatat sebagai pemakaian untuk item pesanan tersebut.
- **Pembatalan pesanan** mengembalikan semua pemakaian pesanan itu ke roll asalnya (pergerakan `reversal`) dan menutup kekurangannya yang masih terbuka (`cancelled`), dalam transaksi yang sama dengan perubahan status pesanan.
- **Harga ke pelanggan tidak dipengaruhi stok:** tetap panjang × harga per meter. Pelanggan tidak pernah dibebani harga satu roll penuh.
- **Pemisahan angka** (spesifikasi bagian 5): harga jual pelanggan & modal bahan terpakai ada di pesanan (snapshot), pembelian roll di `inventory_rolls.purchase_price`, nilai persediaan = sisa × harga beli ÷ panjang roll.
- **Nilai persediaan dibulatkan ke 2 desimal** karena melibatkan pembagian. Ini nilai akuntansi persediaan, bukan harga ke pelanggan; aturan "tanpa pembulatan" tetap berlaku untuk harga jual.
- Semua penjumlahan panjang dan nilai dilakukan di Rust dengan `Decimal`, bukan `SUM()` SQL yang memakai float.
- Penyesuaian stok manual (`adjustment_in` / `adjustment_out`) sudah ada di skema tetapi belum punya UI.

## ADR-18 — Laporan keuntungan & export (Phase 8)

- **Periode = tanggal WIB** (`YYYY-MM-DD`, inklusif), sama dengan nomor pesanan. Rust memvalidasi tanggal (termasuk tahun kabisat), urutan, dan panjang maksimal 366 hari. Filter SQL: `created_at` (UTC) dalam `[awal − 7 jam, akhir + 1 hari − 7 jam)`. Preset di frontend (hari ini, 7 hari, bulan ini, bulan lalu) juga dihitung dalam WIB, tidak bergantung zona waktu komputer.
- **Dasar modal = snapshot pesanan** (default, belum dikonfirmasi): modal per meter dan modal finishing yang tersimpan saat pesanan dibuat. Pesanan dari sebelum stok dicatat tidak punya data roll, jadi biaya FIFO roll tidak dipakai.
- Pesanan dibatalkan dihitung jumlahnya tetapi tidak masuk angka. Margin = keuntungan ÷ penjualan × 100, dibulatkan 2 desimal (satu-satunya pembulatan; bukan harga), kosong bila penjualan 0.
- Rincian per hari, per bahan + lebar, per finishing, dan daftar pesanan; ditambah pembelian roll di periode itu dan nilai persediaan **saat laporan dibuat** (bukan per akhir periode; riwayat nilai stok belum direkam).
- Agregasi di `engine/report.rs` (fungsi murni, `Decimal`); `database/report.rs` hanya mengambil baris snapshot.
- **Export:** laporan diubah sekali menjadi tabel (`export/mod.rs`), lalu ditulis ke Excel dengan `rust_xlsxwriter` (angka tetap angka, format `#,##0.00`) atau ke PDF dengan penulis PDF kecil sendiri (`export/pdf.rs`): A4, font standar PDF (Helvetica + Courier untuk tabel), multi-halaman, header tabel diulang. Tidak memakai crate PDF karena kebutuhannya hanya teks dan tabel; huruf di luar Latin-1 tampil sebagai "?".
- **Dialog "Simpan sebagai" dibuka dari Rust** (`tauri-plugin-dialog`, tanpa izin dialog untuk webview). Frontend hanya mengirim periode dan format; path dipilih pengguna di dialog, jadi webview tidak bisa menulis ke lokasi sembarang. Ekstensi ditambahkan bila tidak diketik.
- Tidak ada migrasi baru; laporan hanya membaca.

## ADR-19 — Backup, restore, dan installer (Phase 9)

- **Backup = `VACUUM INTO`** ke file sementara di folder tujuan, diperiksa `quick_check`, lalu di-rename. Hasilnya satu file mandiri yang konsisten (termasuk isi WAL) walau aplikasi sedang berjalan; file tujuan lama baru diganti setelah salinan lengkap. Database yang sedang dipakai tidak bisa dijadikan tujuan.
- **Backup otomatis** sekali sehari (tanggal WIB) saat aplikasi dibuka, di `backups/otomatis_YYYY-MM-DD.db`, 7 terakhir disimpan. Berjalan di background agar start tidak tertunda; kegagalan hanya dicatat di log.
- **Restore dua langkah:**
  1. *Siapkan*: file pilihan disalin ke `restore-staged.db`, lalu diperiksa (file SQLite utuh, punya tabel `_sqlx_migrations` + `app_settings`, setiap migrasi cocok versi **dan checksum** dengan aplikasi ini — backup dari versi lebih baru ditolak). Skemanya dinaikkan ke versi aplikasi, `foreign_key_check` harus kosong, lalu ringkasan isinya ditampilkan. Database yang dipakai belum disentuh.
  2. *Konfirmasi*: salinan pengaman data sekarang dibuat di `backups/sebelum-pemulihan_<waktu>.db`, WAL dikosongkan, staged di-rename menjadi `restore-pending.db`, lalu aplikasi dibuka ulang.
- **Pertukaran file saat start**, sebelum koneksi pertama: hapus `-wal`/`-shm` lama, rename pending menjadi `bannercalc.db`. Di Windows file database yang sedang terbuka tidak bisa diganti, jadi pertukaran saat aplikasi berjalan tidak dipakai. Staged yang tidak dikonfirmasi dibuang saat start. Bila pertukaran gagal, database lama tetap dipakai dan halaman Backup menampilkan peringatan.
- Asal pemulihan dicatat di `app_settings` (`restore.source_file`, `restore.restored_at`) di dalam database hasil pemulihan itu sendiri.
- Dialog file dibuka dari Rust (`commands/dialog.rs`, dipakai bersama export laporan); frontend tidak pernah mengirim path.
- **Installer:** NSIS per-user (tanpa admin), WebView2 lewat *download bootstrapper*, versi aplikasi 1.0.0. Target Windows tidak bisa dipasang di workspace pengembangan (Linux, server toolchain diblokir), jadi installer dibuat di Windows atau lewat workflow GitHub Actions `windows-latest`. Konfigurasi bundle diverifikasi dengan membuat paket `.deb` di Linux.
- Tidak ada migrasi baru.
