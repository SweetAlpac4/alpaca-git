# Alpaca Feed

[English](#english) · [Bahasa Indonesia](#bahasa-indonesia)

## English

Read RSS, Atom, and GitHub activity in your terminal. Open `alpaca-feed`, select a card with `j` or `k`, and press Enter to read it. Press `a` and enter a feed URL to add a source.

![Alpaca Feed in Ghostty showing issue and push cards](ghostty.png)

[Narrow layout](ghostty-small.png) · [Text preview from tmux](preview.txt) · [Newsboat benchmark](BENCHMARK.md) · [Implementation notes](PROGRESS.md)

### Installation

On Ubuntu, install a recent version of Rust and Cargo, plus build-essential, pkg-config, libsqlite3-dev, and xdg-utils. The build was tested with rustc 1.99.1. Run these commands from the repository root as a regular user.

```sh
python3 install.py
export PATH="$HOME/.local/bin:$PATH"
alpaca-feed
```

The installer builds both commands using the lockfile. See the [Alpaca Git guide](README.md) for restore and integration instructions.

To try it from this checkout, run `cargo run --locked --release --bin alpaca-feed`. Run `alpaca-feed --offline` to read without syncing. The application runs only while you have it open. To uninstall while keeping your data, remove only the executable in `~/.local/bin`.

### Reading

At 112 columns or wider, the library, timeline, and preview are visible together. At 64–111 columns, Enter opens a full preview from the timeline. Below 64 columns, press `h` from the timeline to open the library. The minimum size is 25×8. Cards fit the terminal width, and long titles wrap. Issues, pull requests, and articles show excerpts of up to three lines. Push and star events use compact cards. If the terminal is too short to show the full title, press Enter to open a scrollable preview. A green dot marks unread activity. A › and a pink line indicate the selection.

The default colors follow Rosé Pine Moon. Cards, dialogs, and the mascot use colored backgrounds. The rest of the interface follows terminal transparency. If your shell sets `NO_COLOR`, try `env -u NO_COLOR alpaca-feed` to preview the colors for one session without editing your shell config.

| Keys | Action |
|---|---|
| `j/k` or ↓/↑ | Select a feed, move between cards, or scroll content in the current pane |
| `h/l` or ←/→, Tab | Switch panes. Tab cycles back to the library |
| Enter, Esc | Open the selection or apply input, go back or cancel |
| `r`, `R` | Refresh the selected card's source or selected feed, refresh all feeds |
| `/`, `f` | Search text, filter by RSS/Atom category or activity type such as Push or PR merged |
| `b`, `m` | Toggle the bookmark or read status. Opening the preview leaves read status as it was |
| `o` | Open the source URL with the browser command |
| `a`, `e`, `d` | Add a URL, rename a subscription, or delete it. Select the subscription in the library to rename or delete it |
| `?`, `q` | Show help or quit |

Choose GitHub to see activity, RSS Feeds to read articles, or a subscription to view a single source. Text search and category filters work together. Press Esc in the timeline to clear both. SQLite search is case-insensitive for ASCII. Deleting a subscription also removes its articles and bookmarks after confirmation.

### Import and export

```sh
alpaca-feed --import-newsboat ~/.newsboat/urls
alpaca-feed --import-opml subscriptions.opml
alpaca-feed --export-opml alpaca-export.opml
```

Use the path to your Newsboat URLs file, such as `~/.config/newsboat/urls`. The importer reads the file, keeps HTTP(S) URLs and names in the form `"~Feed name"`, and skips queries, commands, tags, and duplicate URLs. OPML import flattens nested outlines. Export creates a new file with names and URLs. Avoid URLs containing secrets because the URLs are stored in SQLite and included in exports.

### Configuration and data

See [default.toml](default.toml) for the default options. Create `~/.config/alpaca-feed/config.toml` to override individual settings. This example hides the orange cat and reassigns the add shortcut.

```toml
mascot = false
refresh_minutes = 60
browser = ["xdg-open"]

[keys]
add = "+"
```

Use a unique character for each shortcut. Special keys such as Enter, Esc, and Tab stay fixed. The browser command is a list of arguments with the URL appended as the last argument, without invoking a shell. When the database is first created, `github_username` adds SweetAlpac4's public feed by default. Set it to an empty string before the first launch to start with an empty library. After that, manage feeds in the library. GitHub activity comes from public Atom data, including content and status. GitHub may truncate long issues and commit messages. Press `o` to open the full version. Unrecognized event types use a generic Activity card.

- `~/.local/share/alpaca-feed/feed.sqlite3` stores subscriptions, read status, bookmarks, articles, HTTP validators, and retry times. Back up this file with the app closed.
- `~/.cache/alpaca-feed/` holds temporary SQLite files. The app honors absolute `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, and `XDG_CACHE_HOME` paths.
- Automatic sync runs every 30 minutes and at startup if the cache is stale. Set the interval to 0 to turn off periodic sync. New feeds still load. Relative timestamps are recalculated when the display changes.
- Sync allows up to three concurrent requests, 20 seconds per request, 4 MiB per response, the first 500 entries, and 128 KiB of text per article. ETag and Last-Modified reduce transfers. Failed requests back off exponentially starting at 30 seconds. The app respects rate limits in Retry-After or a reset time when provided. Press `r` after the wait expires or wait for the next scheduled refresh.
- After a successful sync, cleanup keeps the 2,000 most recent articles across all subscriptions and removes entries unseen for 90 days. Bookmarked items are exempt. Deduplication within each subscription uses the article ID or URL. GitHub activity uses event IDs so multiple events in a repository stay separate.

### Development

```sh
cargo fmt --check
cargo test --locked --release
cargo build --locked --release
python3 tests/smoke.py tests/github.atom
```

The integration test uses Python 3.11 or newer, a loopback server, a separate tmux socket, and a temporary HOME. The two-entry fixture follows the public Atom format. See the [benchmark](BENCHMARK.md) for measurements with a full feed.

The terminal loop is in `main.rs`, interactions and queuing in `app.rs`, panes in `ui.rs`, and card measurement and scrolling in `cards.rs`. The app caches rendered text for visible cards and at most one neighboring card on either side. Data and terminal size changes invalidate that cache. HTTP uses Reqwest with rustls and two Tokio workers. Parsing runs outside the input loop. `parse.rs` uses feed-rs, quick-xml to limit XML nesting, and html-escape for entities. `exchange.rs` also uses quick-xml for OPML. Chrono handles local dates and httpdate handles Retry-After. `db.rs` uses the system SQLite library through rusqlite. Ratatui and Reqwest default features are disabled so the build includes only the backends and protocols the app uses.

## Bahasa Indonesia

Pembaca RSS, Atom dan aktivitas GitHub untuk terminal. Buka `alpaca-feed`, pilih kartu dengan `j` atau `k`, lalu tekan Enter untuk membaca. Tekan `a` dan masukkan URL feed untuk menambah sumber.

![Alpaca Feed dengan kartu issue dan push di Ghostty](ghostty.png)

[Tampilan sempit](ghostty-small.png) · [Teks dari tmux](preview.txt) · [Benchmark Newsboat](BENCHMARK.md) · [Catatan implementasi](PROGRESS.md)

### Instalasi

Di Ubuntu, siapkan Rust dan Cargo modern, build-essential, pkg-config, libsqlite3-dev dan xdg-utils. Build diuji dengan rustc 1.99.1. Dari akar repo jalankan sebagai pengguna biasa.

```sh
python3 install.py
export PATH="$HOME/.local/bin:$PATH"
alpaca-feed
```

Installer membangun kedua perintah dari lockfile. Lihat [panduan utama](README.md#bahasa-indonesia) untuk pemulihan dan integrasi.

Untuk mencoba langsung dari folder ini gunakan `cargo run --locked --release --bin alpaca-feed`. Jalankan `alpaca-feed --offline` untuk membaca tanpa sinkronisasi. Tidak ada daemon. Untuk melepas aplikasi, hapus hanya peluncur di `~/.local/bin` jika ingin mempertahankan data.

### Membaca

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

### Impor dan ekspor

```sh
alpaca-feed --import-newsboat ~/.newsboat/urls
alpaca-feed --import-opml subscriptions.opml
alpaca-feed --export-opml alpaca-export.opml
```

Sesuaikan lokasi file Newsboat, misalnya `~/.config/newsboat/urls`. Importer hanya membaca file, mengambil URL HTTP(S) dan nama `"~Nama feed"`, serta mengabaikan query, perintah, tag dan URL duplikat. OPML mengimpor outline bertingkat sebagai daftar datar. Ekspor membuat berkas baru berisi nama dan URL. Hindari URL berisi rahasia karena URL tersimpan di SQLite dan ikut diekspor.

### Konfigurasi dan data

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
- `~/.cache/alpaca-feed/` menampung file sementara SQLite. Program menghormati XDG_CONFIG_HOME, XDG_DATA_HOME dan XDG_CACHE_HOME absolut.
- Sinkronisasi otomatis setiap 30 menit, termasuk saat startup jika cache kedaluwarsa. Nilai 0 mematikan interval berkala. Feed baru tetap dimuat. Waktu relatif dihitung ulang saat tampilan berubah.
- Maksimum tiga request bersamaan, 20 detik per request, 4 MiB per respons, 500 entri pertama dan 128 KiB teks per artikel. ETag dan Last-Modified menghemat transfer. Kegagalan menunda percobaan berikutnya secara eksponensial mulai 30 detik. Pembatasan server mengikuti Retry-After atau waktu reset bila tersedia. Coba `r` setelah waktu tunggu habis atau tunggu jadwal berikutnya.
- Pembersihan setelah sinkronisasi berhasil mempertahankan 2.000 artikel terbaru secara global dan membuang yang tidak terlihat lagi selama 90 hari. Bookmark dikecualikan. Deduplikasi per subscription memakai ID atau URL artikel. Aktivitas GitHub memakai ID event agar beberapa event pada repo yang sama tetap terpisah.

### Pengembangan

```sh
cargo fmt --check
cargo test --locked --release
cargo build --locked --release
python3 tests/smoke.py tests/github.atom
```

Uji integrasi memakai Python 3.11+, server loopback dan socket tmux terpisah dengan HOME sementara. Fixture dua entri disederhanakan dari pola Atom publik. Lihat [benchmark](BENCHMARK.md) untuk mengukur dengan feed lengkap.

Loop terminal ada di `main.rs`, interaksi dan antrean di `app.rs`, panel di `ui.rs` dan pengukuran serta pengguliran kartu di `cards.rs`. Aplikasi menyimpan hasil rendering teks kartu yang terlihat dan maksimal satu tetangga di setiap sisi. Perubahan data dan ukuran terminal membatalkan cache tampilan. Tidak ada timer animasi. HTTP memakai Reqwest dengan rustls dan dua worker Tokio. Parsing dijalankan di luar loop input. `parse.rs` memakai feed-rs, quick-xml untuk batas kedalaman XML dan html-escape untuk entitas. `exchange.rs` memakai kembali quick-xml untuk OPML. Chrono menangani tanggal lokal dan httpdate menangani Retry-After. `db.rs` memakai SQLite sistem melalui rusqlite. Fitur bawaan Ratatui dan Reqwest dinonaktifkan agar hanya backend dan protokol yang dipakai ikut dibangun.
