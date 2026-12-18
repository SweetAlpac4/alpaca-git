# Alpaca Git

Buka proyek lokal, periksa aktivitas di GitHub dan baca feed dalam satu terminal. Gunakan angka **1–8** untuk berpindah langsung, atau tekan **h** untuk memilih modul dari sidebar.

![Hub di Ghostty dengan profil dan kalender kontribusi nyata](screenshots/garden.png)

[Instalasi](#instalasi) · [Local Git](#local-git) · [Repositories](#repositories) · [Panduan Alpaca Feed](FEED.md) · [Benchmark](BENCHMARK.md) · [Arsitektur dan lisensi](ARCHITECTURE.md) · [Progres](PROGRESS.md)

## Instalasi

Pada Ubuntu 26.04, siapkan dependensi build dan GitHub CLI. Panduan ini diuji dengan Rust 1.99.1, Cargo dan Python 3.11+. Pastikan `rustc --version` dan `cargo --version` berjalan sebelum memasang. Untuk mengunduh repo privat, masuk dengan akun yang punya akses.

```sh
sudo apt install git gh python3 build-essential pkg-config libsqlite3-dev xdg-utils
gh auth status
gh repo clone SweetAlpac4/alpaca-git ~/alpaca-git
cd ~/alpaca-git
python3 install.py
export PATH="$HOME/.local/bin:$PATH"
alpaca-git
```

Jika belum masuk ke GitHub, jalankan `gh auth login` sebelum clone. LazyGit diperlukan untuk Advanced Mode. Bat, Delta, Neovim, curl dan kitten menambah fitur sesuai kebutuhan.

Installer membangun `alpaca-git` dan `alpaca-feed` dari lockfile dan memasang keduanya di `~/.local/bin/`. Simpan direktori itu di PATH shell agar perintah tersedia di terminal baru. Uji kedua perintah dengan `alpaca-git --help` dan `alpaca-feed --help`.

<details>
<summary>Screenshot instalasi dan verifikasi</summary>

![Installer memasang kedua executable dan menampilkan bantuan masing-masing](screenshots/install.png)

</details>

### Perbarui atau pulihkan

- Untuk memperbarui, jalankan `git pull --ff-only` lalu `python3 install.py`. Cadangan executable yang diganti tersimpan di `~/.local/state/backup/`.
- Untuk menguji instalasi terpisah, jalankan `python3 install.py --home "$(mktemp -d)"`.
- Dari Alpaca Ecosystem Backup, jalankan `./restore.py --only alpaca-git --install-deps` untuk memasang revisi yang dipatok. Tambahkan `--alpaca-git-rev SHA` untuk memilih revisi lain. [Panduan restore](https://github.com/SweetAlpac4/alpaca-ecosystem-backup/tree/main/apps/alpaca-feed)
- Untuk melepas aplikasi sekaligus menyimpan data dan konfigurasi, hapus kedua executable dari `~/.local/bin/`.

## Dari terminal

```sh
alpaca-git
alpaca-git feed                       # sama dengan alpaca-feed
alpaca-git local ~/alpaca-git
alpaca-git repos
alpaca-git issues LadybirdBrowser/ladybird#19106
alpaca-git prs --repo OWNER/REPO
alpaca-git actions --repo OWNER/REPO
alpaca-git inbox
alpaca-git --offline
alpaca-feed --offline
```

Prioritas target adalah --repo, remote origin GitHub dari direktori aktif, lalu repository di TOML. Di luar repo tanpa target, Issues dan PR menampilkan karya akun. Kartu **My open issues and pull requests** di Hub memuat ringkasan lintas repo, notifikasi belum dibaca, run terbaru pada target dan aktivitas saat diminta. Kalender memerlukan gh dengan akses GraphQL. Akses publik GitHub dan Feed tetap tersedia tanpa login. GitHub CLI menangani kredensial dan izin. Mode publik menggunakan username konfigurasi. Untuk login kedaluwarsa periksa `gh auth status` dan pulihkan sesi melalui gh.

| Konteks | Tombol |
|---|---|
| Navigasi | j/k pilih atau gulir, h/l atau Tab pindah panel, Enter buka, Esc kembali, q keluar |
| Global | : nama modul, ? bantuan, / filter teks, r muat ulang, A ganti akun gh secara global |
| Repos | O buka owner/repo, S cari di GitHub, s starred, f favorit, F daftar favorit, c clone ke direktori aktif |
| Lokal | g Alpaca Mode, L LazyGit, v Neovim dengan konfigurasi LazyVim pengguna, b lihat file dengan bat atau patch dengan delta jika tersedia |
| Review | t lacak atau lepas owner/repo#nomor, T daftar, S pencarian GitHub termasuk is:open dan label, n buat dari daftar dengan target repo |
| Issue | c komentar, e edit milik sendiri, X tutup, U buka kembali |
| PR | Enter untuk percakapan, file, review dan CI. V review berupa komentar, c komentar, C checkout, M merge |
| Actions | Enter workflow lalu d dispatch. Pada run, X cancel dan R ulangi job gagal. w pantau run atau job, D unduh artifact atau aset rilis terpilih |
| Inbox | / ketik nama repo atau alasan notifikasi, Enter buka target, m tandai dibaca |
| LazyGit | F2 Hub, F3 Repos, F4 Issues, F5 PR, F6 Actions. q kembali. Konfigurasi khusus terpisah dari LazyGit biasa |

Pada 112 kolom ke atas tersedia tiga panel. Ukuran 64–111 kolom memakai dua panel, dan di bawah 64 satu panel. Tekan l untuk membuka preview dan Esc untuk kembali. Minimum Hub 28×10. Untuk membuka dari tmux gunakan `tmux new-window -c '#{pane_current_path}' alpaca-git`. Dari desktop gunakan `ghostty -e alpaca-git`. Contoh integrasi opsional tersedia di [integrations](integrations/). Tidak ada perubahan otomatis pada dotfiles.

## Contribution Garden

Hub langsung menampilkan heatmap saat profil terautentikasi atau tersimpan di cache. Tabel memakai header bulan, latar selang-seling pada baris hari, dan titik redup untuk hari tanpa kontribusi. Empat tingkat aktivitas GitHub memakai warna hijau dan simbol pendek `▁ ▂ ▃ ▄`. Simbol ◆ menandai tanggal pilihan. Tampilan ini diuji dengan Rosé Pine Moon dan `minimum-contrast = 3` di Ghostty.

Dari Garden gunakan ←/→ untuk berpindah minggu, ↑/↓ untuk hari, Home/End untuk awal dan akhir rentang. Tekan Enter untuk memuat aktivitas hari itu. Gunakan Y lalu tahun dan Enter. Angka 0 mengembalikan rentang berjalan. Tekan w untuk memperluas kalender. Jika split terlalu pendek untuk seluruh rentang, kalender mengikuti minggu yang dipilih. Tekan r untuk menyegarkan, j untuk memilih kartu workspace, dan h untuk membuka sidebar. Rekor streak berlaku untuk rentang yang dimuat. Hari ini yang masih kosong mempertahankan streak kemarin.

[Garden di split sempit](screenshots/garden-small.png) · [Pengukuran dan perbandingan dengan profil publik](BENCHMARK.md)

## Local Git

![Alpaca Mode dalam worktree uji sementara](screenshots/local.png)

Dari worktree jalankan `alpaca-git local`, atau pilih worktree di modul 3. Mode default memakai Git CLI. Pada split sempit Tab berpindah antara file dan riwayat. L menyerahkan terminal ke LazyGit untuk rebase, cherry-pick, konflik dan operasi lanjutan. Tutup LazyGit untuk memuat ulang Alpaca Mode.

| Konteks | Tombol |
|---|---|
| Umum | : atau ? palet yang dapat dicari, j/k pilih, r refresh, Enter atau d diff, Esc kembali, v Neovim |
| Perubahan | Space pilih beberapa, s stage, u unstage dengan konfirmasi. Tanpa pilihan, operasi mengenai file di kursor. F file, H riwayat |
| Commit | c tulis pesan sambil melihat ringkasan staged, Ctrl+n baris baru, ↑↓ gulir preview, Enter tinjau, y setuju |
| Remote | p push, P pull fast-forward, f fetch. Periksa remote, branch dan identitas sebelum y. --offline mematikan ketiga operasi ini di Alpaca Mode |
| Branch | b pilih branch lalu Enter untuk berpindah, n membuat dan berpindah branch |
| Stash | z daftar, Z simpan termasuk untracked, Enter diff, a terapkan tanpa menghapus, x hapus dengan konfirmasi |

Local berarti branch tanpa upstream. Unpushed menandai commit yang belum dijangkau upstream, dan Synced menandai yang sudah dijangkau. [Lihat pratinjau diff](screenshots/local-diff.png). Informasi berasal dari ref lokal. Gunakan fetch untuk memperbaruinya. Alpaca Mode menampilkan 80 commit terakhir dan preview patch hingga 256 KiB. Esc membatalkan konfirmasi. Git mengikuti konfigurasi transport, hook dan penandatanganan setempat.

## Repositories

![Halaman repository di Ghostty](screenshots/projects.png)

Gunakan 4 untuk katalog, S untuk mencari di GitHub dan / untuk memfilter. F membuka favorit, s starred, R worktree terakhir, dan 3 repo lokal. Jalankan `alpaca-git repos --repo OWNER/REPO` atau tekan O untuk membuka target. Tekan B untuk memilih branch tanpa checkout. Enter membuka folder atau bagian terpilih dan Esc kembali ke induknya. g membuka Alpaca Mode, L LazyGit dan v Neovim jika origin cocok dengan worktree lokal.

![README dengan heading, tautan dan syntax highlighting](screenshots/readme.png)

Markdown dibaca langsung dalam terminal. Gunakan i untuk daftar tautan dan gambar, j/k memilih, lalu Ctrl+klik Open link jika terminal mendukung OSC 8. Untuk gambar PNG atau JPEG yang didukung, Enter meminta pratinjau melalui `kitten icat`. Gunakan Ghostty langsung bila tmux memblokir grafis. Teks alternatif tetap tersedia. Gambar eksternal di luar host GitHub tidak diambil otomatis. Untuk file sumber dengan bat gunakan b jika memerlukan pager penuh.

[File explorer di terminal 57 kolom](screenshots/repository-small.png)

## Menulis dengan aman

Draf dibuka memakai $EDITOR atau nvim. Gunakan executable dan argumen sederhana tanpa ekspansi shell. Untuk issue tulis judul pada baris pertama lalu isi. Untuk PR tulis judul, branch sumber yang sudah di-push, branch tujuan, lalu deskripsi. Dispatch memakai JSON dengan ref dan inputs, misalnya `{"ref":"dev","inputs":{"target":"test"}}`. Simpan draf lalu keluar dari editor. Draf kosong atau tidak berubah dibatalkan. Periksa akun, target dan isi dengan j/k, tekan y untuk menyetujui atau Esc untuk membatalkan. Identitas gh diperiksa ulang sebelum pengiriman. Perubahan di dalam LazyGit mengikuti kontrol bawaan LazyGit. Auto-fetch dan force push dimatikan di profil khusus.

## Data dan batasan

Konfigurasi opsional ~/.config/alpaca-git/config.toml dapat diisi seperti ini.

```toml
roots = ["~/projects"]
repository = "SweetAlpac4/alpaca-git"
username = "SweetAlpac4"
```

Hanya direktori aktif, worktree terakhir, roots dan anak langsungnya diperiksa, maksimal 2.000 entri per root. Tema dan maskot bersama berasal dari ~/.config/alpaca-feed/config.toml dan [default.toml](default.toml). Database, subscription, bookmark dan status baca Feed tetap memakai jalur lama. Aplikasi menghormati direktori XDG absolut.

Hub menyimpan favorit, pelacakan dan 30 worktree terakhir di ~/.local/share/alpaca-git/workspace.sqlite3 dalam direktori 0700. Penanda lokal berlaku untuk pengguna OS. Profil dan indeks repositori yang tersimpan dibatasi 24 halaman, 128 KiB per halaman, umur 30 hari. Saat offline gunakan username sesuai login yang pernah dimuat. Isi issue, Inbox, kode dan log GitHub perlu jaringan. Daftar API memakai halaman pertama. Cari atau gunakan target spesifik untuk item lain. Patch besar bisa dipotong GitHub. Pemantauan w membaca status step secara adaptif setiap 10–60 detik dan berhenti setelah selesai. Log teks tersedia melalui gh setelah job selesai. Tidak ada streaming baris log job yang masih berjalan.

## Verifikasi

```sh
cargo fmt --check
cargo test --locked --release
cargo build --locked --release --bins
python3 tests/smoke.py tests/github.atom
python3 tests/workspace.py
python3 tests/local_git.py
python3 tests/migration.py
```

Tes tmux terisolasi memakai server HTTP lokal dan gh tiruan. Tes migrasi juga menerima path database lama untuk memeriksa salinan sementara secara read-only. Lihat [hasil pengukuran](BENCHMARK.md).
