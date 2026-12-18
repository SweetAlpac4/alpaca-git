# Alpaca Feed · 18 Desember 2026

## 1. Inspeksi
Repo ~/backup (alpaca-ecosystem-backup), main bersih saat mulai. Ghostty Rosé Pine Moon dengan shader statis, tmux Pinfetch membagi lebar dengan Sonora. Pertahankan latar terminal dan sediakan mode sempit. Ramtop memakai sprite dan pembaruan berdasarkan kejadian. Gunakan modul apps/alpaca-feed dan installer untuk ~/.local/bin melalui restore.py. Tidak perlu mengubah aplikasi lain.

Rencana teknis: loop terminal berbasis event, Tokio untuk HTTP terbatas, SQLite untuk state dan isi, parser terpisah untuk GitHub. Uji dengan fixture dan PTY terisolasi. Cargo tidak ada di PATH, tersedia di ~/.cache/mayrell-build/rust/bin. Berikutnya bangun prototipe dan cek akses registry.

## 2. Prototipe
Kerangka tiga kolom Ratatui, Cargo release strip, TOML parsial dengan validasi dan jalur XDG. Registry dapat diakses di luar sandbox. Sampel /tmp/af.atom berisi 30 entri termasuk issue_created, pr_created, push, visibility_repo dan dua format tanggal. Build pertama masih berjalan, belum ada hasil pengukuran. Berikutnya simpan data secara transaksional dan uji tanggal.

## 3. Parser dan cache
Prototipe release berhasil dibangun. Tambah feed-rs, penghapusan tag HTML, tabel subscription dan artikel, indeks tanggal dan URL, upsert tanpa menimpa read/bookmark, batas cache menurut terakhir terlihat dan jumlah artikel. Preview memuat body lengkap sesuai pilihan. Tes integrasi menunggu pengenal event GitHub.

## 4. GitHub
Pengenal event berdasarkan ID, judul dan URL. Ekstraksi pesan commit, nomor issue/PR dan repo. Dua tes release lulus (RSS/Atom biasa serta 13 kasus event termasuk fallback). HTTP kondisional, batas 4 MiB dan parser OPML/Newsboat sudah ditulis, belum diuji. Tanpa REST atau token, teks dibatasi oleh cuplikan Atom. Berikutnya hubungkan loop input dan preview.

## 5. Interaksi dan jaringan
Loop input memblokir saat diam, dua worker Tokio dan tiga request paralel maksimum. Shortcut, modal, filter teks/kategori, perubahan subscription, browser argv tanpa shell. Tiga tes awal lulus termasuk round-trip OPML. Build release berhasil. Perlu pengujian PTY untuk backoff dan keluar saat sync.

## 6. Tema
Palet Rosé Pine Moon tanpa mengecat latar, sidebar dan preview adaptif (64 dan 112 kolom). Uji tmux 137×34 dengan salinan Atom lokal memuat 30 aktivitas. Perbaiki baris wajah yang tertimpa header, ringkasan repetitif, dan nomor issue ganda. Berikutnya uji resize, pengukuran Newsboat dan preview akhir.

## 7. Pengujian awal
4 unit test lulus. tests/smoke.py lulus pada tmux 137×34 dan 54×16, termasuk HTTP 304/429/401, parsing rusak, pemulihan, bookmark offline dan keluar saat server lambat. Benchmark lokal tiga kali per program menunjukkan median idle PSS 5684 KiB dan Newsboat 7356 KiB. Ulangi jika binary berubah. Selanjutnya verifikasi restore standar dan --install-deps.

## 8. Launcher dan verifikasi akhir
Modul 14 di restore.py, README utama dan REQUIREMENTS. Installer memasang release terkini, atau menyimpan kit source pada restore luring tanpa binary. Jalur --install-deps berhasil dan executable di ~/.local/bin/alpaca-feed cocok dengan target/release. Uji restore ke home sementara lulus, termasuk pemeriksaan sintaks launcher kit dan metadata Cargo. Kit belum dikompilasi dari nol di laptop kedua. Pengambilan HTTPS langsung tanpa token memuat 30 entri.

Perbaikan akhir mencakup batas kedalaman XML, penolakan XML terpotong, elipsis kartu, footer tanpa pintasan terpotong, konfigurasi parsial dan pengujian CRUD. cargo fmt --check dan 5 tes Rust lulus. Seluruh 15 tes tests/test_restore.py dari akar repo lulus. Uji tmux lulus pada fixture dan sampel publik. preview.txt adalah capture-pane aktual. BENCHMARK.md berisi pengukuran ulang versi terpasang, median PSS idle 5785 KiB dibanding 7522 KiB pada Newsboat.

### Melanjutkan
Dari apps/alpaca-feed, gunakan cargo test --release --locked dan cargo build --release --locked lalu python3 tests/smoke.py tests/github.atom. Di mesin ini PATH dapat diawali ~/.cache/mayrell-build/rust/bin dengan CARGO_HOME=~/.cache/mayrell-build/cargo. Tes tmux memerlukan socket dan loopback. Sampel mentah sementara /tmp/af.atom tidak dibutuhkan untuk unit test. Gunakan BENCHMARK.md untuk mengambil sampel baru.

Batas yang diketahui meliputi cuplikan Atom tanpa REST, impor OPML datar, pencarian case-insensitive ASCII, dan ukuran cache yang tidak membatasi bookmark. Pengujian lanjutan yang berguna adalah workload ratusan feed dan perubahan markup GitHub. Tidak ada perubahan konfigurasi Ghostty, tmux atau aplikasi lain.
