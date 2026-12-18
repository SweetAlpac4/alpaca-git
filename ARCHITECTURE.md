# Alpaca Git · keputusan integrasi

Satu paket Cargo dengan dua binary. `alpaca-feed` tetap merupakan program mandiri. Hub menjalankannya di foreground dan menyerahkan kembali terminal setelah keluar. Modul berbagi TOML tema, kucing, pembuat klien HTTP dan pola kartu. Tidak ada salinan protokol Git. Batas proses menjaga pemakaian memori dan memastikan hanya satu pemilik input terminal. Tidak ada fork.

## Catatan asal dan lisensi

| Proyek dan rujukan | Lisensi | Keputusan |
|---|---|---|
| [Alpaca Feed](https://github.com/SweetAlpac4/alpaca-ecosystem-backup) 000af2c dan 7d25254 | MIT © 2026 SweetAlpac4 | git subtree split mempertahankan riwayat folder. Lisensi induk disertakan. Perubahan untuk berbagi komponen dan launcher. |
| [Git](https://git-scm.com/) 2.53.0 | GPL-2.0 | Proses sistem untuk deteksi worktree dan remote. Tidak ditautkan atau didistribusikan. |
| [LazyGit](https://github.com/jesseduffield/lazygit) 0.57.0 Debian +ds1-1 | MIT © 2018 Jesse Duffield | Launcher menggunakan --use-config-dir dan --use-config-file, tema, log grafis dan F2–F6. Pemeriksaan lazygit --config dan dokumentasi Custom Command Keybindings paket Ubuntu. Semua panel dan operasi Git dikelola upstream. |
| [GitHub CLI](https://github.com/cli/cli) 2.46.0 | MIT © 2019 GitHub Inc. | CLI eksternal, sesi dan keyring gh, API GitHub. Tidak mengekspor kredensial. |
| [gh-dash](https://github.com/dlvhdr/gh-dash) v4.27.0 | MIT | Referensi alur review. Tidak terpasang. Menggunakan gh resmi untuk mempertahankan preview konfirmasi, kartu dan navigasi yang sama di seluruh workspace. |
| [gh-graph](https://github.com/kawarimidoll/gh-graph) aa48340653403e137671349ceb22e38125930a04 | MIT | Referensi kalender. Gunakan data GraphQL lewat gh untuk pewarnaan Ratatui dan dukungan resize. |
| [gitui](https://github.com/gitui-org/gitui) v0.28.1 | MIT | Alternatif lokal dievaluasi. LazyGit sudah mendukung konfigurasi yang diperlukan. |
| [delta](https://github.com/dandavison/delta) 0.25.0 | MIT | Pager opsional jika tersedia. |
| [bat](https://github.com/sharkdp/bat) 0.25.0 | MIT atau Apache-2.0 | batcat sistem untuk kode. |
| [fzf](https://github.com/junegunn/fzf) v0.76.0 | MIT | Pilihan pencarian eksternal, tidak diwajibkan. Filter internal mempertahankan fokus dan state. |

Versi evaluasi mengacu ke paket lokal atau tag upstream saat inspeksi. Tidak menyalin source atau binary pihak ketiga tersebut. Perbarui aplikasi eksternal melalui manajer paket masing-masing, lalu uji shortcut terhadap lazygit --config, gh help dan uji integrasi. Cargo.lock mengunci dependency Rust. Hak cipta dan lisensi komponen masing-masing tetap pada upstream.

## Local Git · Alpaca Mode
Git CLI 2.53 (GPL-2.0, executable sistem) menjadi backend status porcelain v2 -z, log dan rev-list, staging, commit, remote, switch dan stash. src/workspace/worktree memisahkan adapter Git, input dan layout. Path byte asli menjadi argumen literal setelah --. Hanya perintah path yang mendapatkan --literal-pathspecs karena stash memerlukan pathspec internal. Tidak ada shell untuk input pengguna. Jendela riwayat 80 commit dan patch 256 KiB. Satu permintaan Git aktif per sesi. Tidak ada timer idle. Konfirmasi commit memeriksa ulang raw diff indeks, dan stash diperiksa berdasarkan object ID sebelum apply atau drop. Status sync mengacu ke upstream terakhir yang diambil. Pull hanya fast-forward. Push menyebut ref tujuan dan menonaktifkan force. Autentikasi transport mengikuti Git lokal, identitas gh bisa berbeda.
LazyGit 0.57.0 tetap upstream tanpa modifikasi, dipanggil eksplisit dengan L untuk rebase, konflik atau staging parsial. Saat keluar, Alpaca membuka kembali terminal dan membaca ulang state.

## Repositories dan dokumen

projects.rs memetakan metadata REST yang sudah ada di respons katalog. Saat repo dibuka, gh mengambil metadata dan satu commit pada ref aktif. Pemilihan branch hanya menetapkan ref untuk endpoint berikutnya. Konten folder, file dan README dibaca saat diminta. Repo publik tanpa gh memakai klien Reqwest. Pembacaan status worktree berjalan pada worker saat modul terkait dibuka. Indeks SQLite tidak memuat isi dokumen, diff, gambar atau log. Favorit mengambil metadata dari indeks yang sudah tersimpan bila tersedia. Tanpa cache, nama favorit tetap dapat dibuka.

| Komponen | Lisensi dan integrasi |
|---|---|
| [pulldown-cmark 0.13.6](https://github.com/raphlinus/pulldown-cmark) | MIT © Google Inc. Parser streaming Rust dengan fitur HTML dan CLI default dimatikan. Renderer Ratatui memakai event CommonMark, tabel, task list, tautan dan GFM. |
| [ansi-to-tui 9.0.0](https://github.com/ratatui/ansi-to-tui) | MIT © Uttarayan Mondal dan pengembang Ratatui. Mengonversi warna keluaran bat ke span Ratatui. Fitur default dimatikan. Lisensi dua crate dan dependency tambahan nom 8.0.0 serta unicase 2.10.0 disertakan di [licenses](licenses/). |
| [Glamour v2.1.0](https://github.com/charmbracelet/glamour) dan [Glow v2.1.1](https://github.com/charmbracelet/glow) | MIT. Referensi hierarki judul dan keterbacaan. Parsing native menjaga posisi scroll, tipe link dan wrapping Ratatui dalam satu event loop. Tidak menyertakan runtime Go atau source upstream. |
| [bat 0.25.0](https://github.com/sharkdp/bat) | MIT atau Apache-2.0. batcat atau bat lewat stdin dengan paging dimatikan. Maksimal delapan blok per dokumen, masing-masing kurang dari 128 KiB. Satu proses setiap kali, timeout tiga detik. Teks tetap tersedia tanpa bat. |
| [kitten icat 0.45.0](https://sw.kovidgoyal.net/kitty/kittens/icat/) | GPL-3.0, program eksternal © Kovid Goyal. Hanya dipanggil atas permintaan untuk pratinjau memakai protokol grafis Kitty. Diuji di Ghostty 1.4 melalui Xvfb. Tidak ada embedding kode atau distribusi executable. |

Renderer menyimpan satu dokumen aktif. Pergantian pilihan membatalkan pekerjaan lama. Source asli tetap tersedia untuk editor. Tautan HTTP(S) tervalidasi di dialog i menggunakan OSC 8 pada label khusus agar escape sequence tidak mengubah panjang teks. File gambar relatif repo bisa memakai GitHub Contents melalui sesi gh. Permintaan publik dibatasi ke host GitHub yang diizinkan, tanpa redirect, maksimal 4 MiB. Preview hanya PNG dan JPEG. Dukungan HTML terbatas, dan tabel lebar membungkus per baris.

## Contribution Garden

Kalender gh-graph yang dievaluasi di atas menjadi referensi. Data berasal dari [ContributionsCollection](https://docs.github.com/en/graphql/reference/objects#contributionscollection) melalui gh api graphql. Renderer khusus diperlukan untuk seleksi hari, rentang tahun, tampilan sempit dan cache bersama. Kalender default memakai rentang viewer dari server. Tahun pilihan memakai batas tahun kalender, sampai hari ini untuk tahun berjalan. Tanggal diperlakukan sebagai tanggal sipil. Detail memakai batas UTC pada tanggal yang dipilih. Permintaan detail mengambil sampai 20 repo, 20 issue, 20 PR dan 20 review yang diizinkan. Akses privat mengikuti izin akun. restrictedContributionsCount ditampilkan terpisah dan tidak ditambahkan lagi ke total.

Renderer memakai satu sel per tanggal dan menampilkan titik redup pada tingkat nol. Empat tingkat aktif dari `contributionLevel` menentukan warna dan tinggi simbol, dengan tinggi maksimum setengah sel. Header bulan dan latar selang-seling memakai palet kartu dan fokus Rosé Pine Moon yang diuji di Ghostty dengan `minimum-contrast = 3`. Jika jendela terlalu pendek untuk menampilkan semua pekan, renderer menjaga tanggal pilihan tetap terlihat dan memakai simbol yang sama.

Hari ini dan bulan mengikuti tanggal lokal. Minggu dimulai Minggu seperti kolom kalender. Streak dihitung dari urutan tanggal dengan aktivitas tanpa jeda, melintasi pergantian tahun dalam rentang default. Hari ini yang masih kosong tidak memutus streak kemarin. Rekor berlaku untuk rentang GraphQL yang dipilih. Cache SQLite per login dan rentang memakai batas global 24 halaman selama 30 hari. Hanya ringkasan kalender disimpan. Tidak ada polling atau animasi. Tombol panah membaca data di memori dan Enter meminta aktivitas tanggal terpilih.
