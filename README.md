# Alpaca Feed

Pembaca RSS, Atom dan aktivitas GitHub untuk terminal. Buka `alpaca-feed`, pilih kartu dengan `j` atau `k`, lalu tekan Enter untuk membaca. Tekan `a` dan masukkan URL feed untuk menambah sumber.

![Alpaca Feed dengan kartu issue dan push di Ghostty](ghostty.png)

[Tampilan sempit](ghostty-small.png) · [Teks dari tmux](preview.txt) · [Benchmark Newsboat](BENCHMARK.md) · [Catatan implementasi](PROGRESS.md)

## Instalasi

Di Ubuntu, siapkan Rust dan Cargo modern, build-essential, pkg-config, libsqlite3-dev dan xdg-utils. Build diuji dengan rustc 1.99.1. Dari akar repo jalankan sebagai pengguna biasa.

```sh
./restore.py --only alpaca-feed --install-deps
export PATH="$HOME/.local/bin:$PATH"
alpaca-feed
```

Installer memanggil Cargo dengan lockfile lalu memasang executable di `~/.local/bin/alpaca-feed`. Restore tanpa `--install-deps` berjalan luring. Jika hasil release lokal belum tersedia atau source lebih baru, installer menyalin kit ke `~/.local/share/alpaca-feed/<versi>/`. Peluncur mengompilasinya saat pertama dipakai, dengan target di direktori cache XDG. Siapkan akses crates.io atau cache Cargo lengkap untuk build pertama.

Untuk mencoba langsung dari folder ini gunakan `cargo run --locked --release`. Jalankan `alpaca-feed --offline` untuk membaca tanpa sinkronisasi. Tidak ada daemon. Untuk melepas aplikasi, hapus hanya peluncur di `~/.local/bin` jika ingin mempertahankan data.

## Membaca

Di 112 kolom atau lebih, pustaka, timeline dan preview terlihat bersamaan. Pada lebar 64–111 kolom, Enter dari timeline membuka preview penuh. Di bawah 64 kolom gunakan `h` dari timeline untuk membuka pustaka. Ukuran minimum 25×8. Kartu mengikuti lebar terminal. Judul panjang berpindah baris. Issue, pull request dan artikel menampilkan cuplikan hingga tiga baris. Push dan star menggunakan kartu ringkas. Jika tinggi terminal tidak cukup untuk seluruh judul, Enter membuka preview yang bisa digulir. Titik hijau menandai aktivitas yang belum dibaca. Tanda › dan garis merah muda mengikuti pilihan.

Warna default mengikuti Rosé Pine Moon. Hanya kartu, dialog, dan maskot yang menggunakan latar berwarna. Ruang lain mengikuti transparansi terminal. Jika shell mengaktifkan NO_COLOR, coba `env -u NO_COLOR alpaca-feed` untuk melihat warna sekali tanpa mengubah konfigurasi shell.

| Tombol | Tindakan |
|---|---|
| `j/k` atau ↓/↑ | Pilih feed, pindah kartu atau gulir isi sesuai panel |
| `h/l` atau ←/→, Tab | Berpindah panel, Tab berputar kembali ke pustaka |
| Enter, Esc | Buka pilihan atau terapkan input, kembali atau batalkan |
| `r`, `R` | Refresh sumber kartu atau feed terpilih, refresh semua |
| `/`, `f` | Cari teks, filter kategori RSS/Atom atau jenis aktivitas seperti Push dan PR merged |
| `b`, `m` | Balik status bookmark atau sudah dibaca. Preview tidak mengubah status baca |
| `o` | Buka URL sumber dengan perintah browser |
| `a`, `e`, `d` | Tambah URL, ganti nama, hapus. Pilih subscription di pustaka untuk dua tindakan terakhir |
| `?`, `q` | Bantuan dan keluar |

Pilih GitHub untuk melihat aktivitas, RSS Feeds untuk artikel biasa, atau satu subscription untuk membatasi sumber. Pencarian dan kategori dapat digabung. Esc di timeline membersihkan keduanya. Pencarian SQLite mengabaikan kapitalisasi ASCII. Menghapus subscription juga menghapus artikel dan bookmark miliknya setelah konfirmasi.

## Impor dan ekspor

```sh
alpaca-feed --import-newsboat ~/.newsboat/urls
alpaca-feed --import-opml subscriptions.opml
alpaca-feed --export-opml alpaca-export.opml
```

Sesuaikan lokasi file Newsboat, misalnya `~/.config/newsboat/urls`. Importer hanya membaca file, mengambil URL HTTP(S) dan nama `"~Nama feed"`, serta mengabaikan query, perintah, tag dan URL duplikat. OPML mengimpor outline bertingkat sebagai daftar datar. Ekspor membuat berkas baru berisi nama dan URL. Hindari URL berisi rahasia karena URL tersimpan di SQLite dan ikut diekspor.

## Konfigurasi dan data

Semua opsi punya nilai awal di [default.toml](default.toml). Buat `~/.config/alpaca-feed/config.toml` untuk mengubah sebagian opsi. Contoh berikut menonaktifkan kucing oren dan memindahkan tombol tambah.

```toml
mascot = false
refresh_minutes = 60
browser = ["xdg-open"]

[keys]
add = "+"
```

Gunakan karakter unik untuk tiap pintasan. Tombol khusus seperti Enter, Esc dan Tab tetap. Perintah browser berupa daftar argumen, URL ditambahkan terakhir tanpa shell. Pada pembuatan database pertama, `github_username` mengisi subscription publik SweetAlpac4. Atur ke string kosong sebelum pemakaian pertama untuk mulai kosong. Setelah itu, kelola feed lewat pustaka. Tidak ada token atau akses REST. Isi dan status bergantung pada data Atom. Issue panjang dan pesan commit bisa terpotong oleh GitHub. Gunakan `o` untuk versi lengkap. Aktivitas yang belum dikenal memakai kartu Activity.

- `~/.local/share/alpaca-feed/feed.sqlite3` menyimpan subscription, status baca, bookmark, artikel, validator HTTP dan waktu tunggu. Cadangkan file ini saat aplikasi tertutup.
- `~/.cache/alpaca-feed/` menampung file sementara SQLite dan hasil build peluncur bila diperlukan. Program menghormati XDG_CONFIG_HOME, XDG_DATA_HOME dan XDG_CACHE_HOME absolut.
- Sinkronisasi otomatis setiap 30 menit, termasuk saat startup jika cache kedaluwarsa. Nilai 0 mematikan interval berkala. Feed baru tetap dimuat. Waktu relatif dihitung ulang saat tampilan berubah.
- Maksimum tiga request bersamaan, 20 detik per request, 4 MiB per respons, 500 entri pertama dan 128 KiB teks per artikel. ETag dan Last-Modified menghemat transfer. Kegagalan menunda percobaan berikutnya secara eksponensial mulai 30 detik. Pembatasan server mengikuti Retry-After atau waktu reset bila tersedia. Coba `r` setelah waktu tunggu habis atau tunggu jadwal berikutnya.
- Pembersihan setelah sinkronisasi berhasil mempertahankan 2.000 artikel terbaru secara global dan membuang yang tidak terlihat lagi selama 90 hari. Bookmark dikecualikan. Deduplikasi per subscription memakai ID atau URL artikel. Aktivitas GitHub memakai ID event agar beberapa event pada repo yang sama tetap terpisah.

## Pengembangan

```sh
cargo fmt --check
cargo test --locked --release
cargo build --locked --release
python3 tests/smoke.py tests/github.atom
```

Uji integrasi memakai Python 3.11+, server loopback dan socket tmux terpisah dengan HOME sementara. Fixture dua entri disederhanakan dari pola Atom publik. Lihat [benchmark](BENCHMARK.md) untuk mengukur dengan feed lengkap.

Loop terminal ada di `main.rs`, interaksi dan antrean di `app.rs`, panel di `ui.rs` dan pengukuran serta pengguliran kartu di `cards.rs`. Aplikasi menyimpan hasil rendering teks kartu yang terlihat dan maksimal satu tetangga di setiap sisi. Perubahan data dan ukuran terminal membatalkan cache tampilan. Tidak ada timer animasi. HTTP memakai Reqwest dengan rustls dan dua worker Tokio. Parsing dijalankan di luar loop input. `parse.rs` memakai feed-rs, quick-xml untuk batas kedalaman XML dan html-escape untuk entitas. `exchange.rs` memakai kembali quick-xml untuk OPML. Chrono menangani tanggal lokal dan httpdate menangani Retry-After. `db.rs` memakai SQLite sistem melalui rusqlite. Fitur bawaan Ratatui dan Reqwest dinonaktifkan agar hanya backend dan protokol yang dipakai ikut dibangun.
