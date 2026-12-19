# Alpaca Git

[English](#english) · [Bahasa Indonesia](#bahasa-indonesia)

## English

Open local projects, check GitHub activity, and read feeds in one terminal. Press **1–8** to switch directly between modules, or press **h** to pick one from the sidebar.

![Hub in Ghostty with a profile and contribution calendar](screenshots/garden.png)

[Installation](#installation) · [Working with local Git](#working-with-local-git) · [Browse repositories](#browse-repositories) · [Alpaca Feed guide](FEED.md) · [Benchmark](BENCHMARK.md) · [Architecture and licensing](ARCHITECTURE.md) · [Progress](PROGRESS.md)

### Installation

On Ubuntu 26.04, install the build dependencies and GitHub CLI. This guide was tested with Rust 1.99.1, Cargo, and Python 3.11 or newer. Check that `rustc --version` and `cargo --version` work before installing. Cloning the private repository requires an account with access.

```sh
sudo apt install git gh python3 build-essential pkg-config libsqlite3-dev xdg-utils
gh auth status
gh repo clone SweetAlpac4/alpaca-git ~/alpaca-git
cd ~/alpaca-git
python3 install.py
export PATH="$HOME/.local/bin:$PATH"
alpaca-git
```

If you are signed out, run `gh auth login` before cloning. Advanced Mode requires LazyGit. Bat, Delta, Neovim, curl, and kitten provide optional features.

The installer builds `alpaca-git` and `alpaca-feed` using the lockfile and installs both in `~/.local/bin/`. Add that directory to your shell's PATH so the commands are available in new terminals. Verify both commands with `alpaca-git --help` and `alpaca-feed --help`.

<details>
<summary>Installation and verification screenshot</summary>

![The installer places both executables and shows their help output](screenshots/install.png)

</details>

#### Update or restore

- To update, run `git pull --ff-only` followed by `python3 install.py`. Copies of replaced executables are saved under `~/.local/state/backup/`.
- To test an isolated installation, run `python3 install.py --home "$(mktemp -d)"`.
- From Alpaca Ecosystem Backup, run `./restore.py --only alpaca-git --install-deps` to install the pinned revision. Add `--alpaca-git-rev SHA` to select another revision. [Restore guide](https://github.com/SweetAlpac4/alpaca-ecosystem-backup/tree/main/apps/alpaca-feed)
- To uninstall and keep your data and configuration, remove both executables from `~/.local/bin/`.

### From the terminal

```sh
alpaca-git
alpaca-git feed                       # same as alpaca-feed
alpaca-git local ~/alpaca-git
alpaca-git repos
alpaca-git issues LadybirdBrowser/ladybird#19106
alpaca-git prs --repo OWNER/REPO
alpaca-git actions --repo OWNER/REPO
alpaca-git inbox
alpaca-git --offline
alpaca-feed --offline
```

Alpaca Git uses `--repo` first, then the GitHub `origin` remote in the current directory, then `repository` in the TOML config. Outside a repository with no target configured, Issues and PRs show items for the account. The Hub's **My open issues and pull requests** card includes a cross-repository summary, unread notifications, recent runs for the target, and activity on request. The calendar requires `gh` with GraphQL access. Public GitHub browsing and Feed work while signed out. GitHub CLI handles credentials and permissions. Public mode uses the configured username. If your login expires, check `gh auth status` and sign in again through `gh`.

| Context | Keys |
|---|---|
| Navigation | j/k to select or scroll, h/l or Tab to switch panes, Enter to open, Esc to go back, q to quit |
| Global | : to enter a module name, ? for help, / to filter text, r to reload, A to switch the global gh account |
| Repos | O to open owner/repo, S to search GitHub, s for starred repositories, f to toggle a favorite, F to list favorites, c to clone into the current directory |
| Local | g for Alpaca Mode, L for LazyGit, v for Neovim with your LazyVim configuration, b to view a file with bat or a patch with delta when available |
| Review | t to toggle tracking for owner/repo#number, T for the tracked list, S for GitHub search including is:open and labels, n to create an item from a list with a repository target |
| Issue | c to comment, e to edit your own content, X to close, U to reopen |
| PR | Enter for conversation, files, review, and CI. V to submit a comment review, c to comment, C to check out, M to merge |
| Actions | Enter to open a workflow, then d to dispatch it. On a run, X to cancel and R to rerun failed jobs. w to watch a run or job, D to download the selected artifact or release asset |
| Inbox | / to filter by repository name or notification reason, Enter to open the target, m to mark as read |
| LazyGit | F2 for Hub, F3 for Repos, F4 for Issues, F5 for PRs, F6 for Actions. q to return. Alpaca Git uses a separate LazyGit configuration |

At 112 columns or wider, Alpaca Git shows three panes. It uses two at 64–111 columns and one below 64 columns. Press l to open the preview and Esc to return. The Hub requires at least 28×10. From tmux, run `tmux new-window -c '#{pane_current_path}' alpaca-git`. From your desktop, run `ghostty -e alpaca-git`. To configure either integration manually, see the optional [integration examples](integrations/).

### The Contribution Garden

The Hub displays a heatmap as soon as an authenticated or cached profile is available. The table uses month headers, alternating backgrounds for weekday rows, and faint dots for days without contributions. The four GitHub activity levels use shades of green and short marks `▁ ▂ ▃ ▄`. A ◆ marks the selected date. This view was tested in Ghostty with Rosé Pine Moon and `minimum-contrast = 3`.

In the Garden, use ←/→ to move between weeks, ↑/↓ to move between days, and Home/End to jump to the start or end of the range. Press Enter to load that day's activity. Press Y, type a year, and press Enter. Press 0 to return to the current rolling range. Press w to expand the calendar. When the split cannot fit the full range, the calendar follows the selected week. Press r to refresh, j to select a workspace card, and h to open the sidebar. The longest streak is calculated within the loaded range. A day with no contributions yet keeps yesterday's active streak.

[Garden in a narrow split](screenshots/garden-small.png) · [Measurements and public profile comparison](BENCHMARK.md)

### Working with local Git

![Alpaca Mode in a temporary test worktree](screenshots/local.png)

From a worktree, run `alpaca-git local`, or select a worktree in module 3. The default mode uses Git CLI. In a narrow split, Tab switches between files and history. L hands the terminal to LazyGit for rebases, cherry-picks, conflict resolution, and other advanced operations. Close LazyGit to reload Alpaca Mode.

| Context | Keys |
|---|---|
| General | : or ? for a searchable palette, j/k to select, r to refresh, Enter or d for the diff, Esc to go back, v for Neovim |
| Changes | Space to select multiple files, s to stage, u to unstage with confirmation. With an empty selection, the operation applies to the file under the cursor. F for files, H for history |
| Commit | c to write a message beside the staged summary, Ctrl+n for a new line, ↑↓ to scroll the preview, Enter to review, y to confirm |
| Remote | p to push, P to fast-forward pull, f to fetch. Review the remote, branch, and identity before pressing y. The `--offline` flag disables all three operations in Alpaca Mode |
| Branch | b to select a branch and Enter to switch, n to create and switch to a new branch |
| Stash | z to list, Z to stash changes including untracked files, Enter for the diff, a to apply and keep the stash, x to drop with confirmation |

Local means the branch has no upstream. Unpushed marks a commit the upstream cannot reach, and Synced marks a commit it can reach. [View the diff preview](screenshots/local-diff.png). These labels use local refs. Fetch to update them. Alpaca Mode shows the last 80 commits and previews patches up to 256 KiB. Press Esc to cancel a confirmation. Git follows your local transport, hooks, and signing configuration.

### Browse repositories

![Repository page in Ghostty](screenshots/projects.png)

Press 4 to open the catalog, S to search GitHub, and / to filter. F opens favorites, s opens starred repositories, R opens the last worktree, and 3 opens local repositories. Run `alpaca-git repos --repo OWNER/REPO` or press O to open a target. Press B to select a branch without checking it out. Enter opens the selected folder or section, and Esc goes back to its parent. When the origin matches a local worktree, g opens Alpaca Mode, L opens LazyGit, and v opens Neovim.

![README rendered with headings, links, and syntax highlighting](screenshots/readme.png)

Read Markdown directly in the terminal. Press i to list links and images, use j/k to select one, and Ctrl-click Open link if your terminal supports OSC 8. For supported PNG or JPEG images, press Enter to request a preview through `kitten icat`. Use Ghostty directly if tmux blocks graphics. Alt text remains available. The app fetches images automatically only from GitHub hosts. For source files, use b to open the full pager with bat.

[File explorer in a 57-column terminal](screenshots/repository-small.png)

### Draft and review changes

Drafts open in `$EDITOR` or `nvim`. Use an executable and simple arguments without shell expansion. For an issue, put the title on the first line and the body below it. For a PR, provide the title, the already-pushed source branch, the destination branch, and the description. Workflow dispatch uses JSON with a ref and inputs, for example `{"ref":"dev","inputs":{"target":"test"}}`. Save the draft and exit your editor. Empty or unchanged drafts are discarded. Use j/k to review the account, target, and content, then press y to confirm or Esc to cancel. Alpaca Git checks the gh identity again before sending. Operations within LazyGit use its own controls. The dedicated profile disables auto-fetch and force push.

### Data and limits

You can use the optional config file at `~/.config/alpaca-git/config.toml` to set these values.

```toml
roots = ["~/projects"]
repository = "SweetAlpac4/alpaca-git"
username = "SweetAlpac4"
```

Alpaca Git scans the current directory, recent worktrees, configured roots, and their immediate children, up to 2,000 entries per root. Both apps share their theme and mascot settings through `~/.config/alpaca-feed/config.toml` and [default.toml](default.toml). Feed keeps its existing paths for the database, subscriptions, bookmarks, and read status. The apps honor absolute XDG directory paths.

The Hub stores favorites, tracked items, and the last 30 worktrees in `~/.local/share/alpaca-git/workspace.sqlite3` in a directory with mode 0700. Local markers are scoped to the OS user. Cached profiles and repository indexes are limited to 24 pages, 128 KiB per page, and a 30-day lifetime. When offline, use the username of a previously loaded account. Issue content, Inbox, source code, and GitHub logs require a network connection. API lists use the first page. Search or choose a specific target for other items. GitHub may truncate large patches. The w key checks step status at an adaptive interval of 10–60 seconds until completion. Text logs are available through gh after the job finishes.

### Verification

```sh
cargo fmt --check
cargo test --locked --release
cargo build --locked --release --bins
python3 tests/smoke.py tests/github.atom
python3 tests/workspace.py
python3 tests/local_git.py
python3 tests/migration.py
```

The isolated tmux tests use a local HTTP server and a mock gh command. The migration test also accepts the path to an old database and checks a temporary copy in read-only mode. [Benchmark results](BENCHMARK.md)

## Bahasa Indonesia

Buka proyek lokal, periksa aktivitas di GitHub dan baca feed dalam satu terminal. Gunakan angka **1–8** untuk berpindah langsung, atau tekan **h** untuk memilih modul dari sidebar.

![Hub di Ghostty dengan profil dan kalender kontribusi nyata](screenshots/garden.png)

[Instalasi](#instalasi) · [Local Git](#local-git) · [Repositories](#repositories) · [Panduan Alpaca Feed](FEED.md#bahasa-indonesia) · [Benchmark](BENCHMARK.md) · [Arsitektur dan lisensi](ARCHITECTURE.md) · [Progres](PROGRESS.md)

### Instalasi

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

#### Perbarui atau pulihkan

- Untuk memperbarui, jalankan `git pull --ff-only` lalu `python3 install.py`. Cadangan executable yang diganti tersimpan di `~/.local/state/backup/`.
- Untuk menguji instalasi terpisah, jalankan `python3 install.py --home "$(mktemp -d)"`.
- Dari Alpaca Ecosystem Backup, jalankan `./restore.py --only alpaca-git --install-deps` untuk memasang revisi yang dipatok. Tambahkan `--alpaca-git-rev SHA` untuk memilih revisi lain. [Panduan restore](https://github.com/SweetAlpac4/alpaca-ecosystem-backup/tree/main/apps/alpaca-feed#bahasa-indonesia)
- Untuk melepas aplikasi sekaligus menyimpan data dan konfigurasi, hapus kedua executable dari `~/.local/bin/`.

### Dari terminal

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

### Contribution Garden

Hub langsung menampilkan heatmap saat profil terautentikasi atau tersimpan di cache. Tabel memakai header bulan, latar selang-seling pada baris hari, dan titik redup untuk hari tanpa kontribusi. Empat tingkat aktivitas GitHub memakai warna hijau dan simbol pendek `▁ ▂ ▃ ▄`. Simbol ◆ menandai tanggal pilihan. Tampilan ini diuji dengan Rosé Pine Moon dan `minimum-contrast = 3` di Ghostty.

Dari Garden gunakan ←/→ untuk berpindah minggu, ↑/↓ untuk hari, Home/End untuk awal dan akhir rentang. Tekan Enter untuk memuat aktivitas hari itu. Gunakan Y lalu tahun dan Enter. Angka 0 mengembalikan rentang berjalan. Tekan w untuk memperluas kalender. Jika split terlalu pendek untuk seluruh rentang, kalender mengikuti minggu yang dipilih. Tekan r untuk menyegarkan, j untuk memilih kartu workspace, dan h untuk membuka sidebar. Rekor streak berlaku untuk rentang yang dimuat. Hari ini yang masih kosong mempertahankan streak kemarin.

[Garden di split sempit](screenshots/garden-small.png) · [Pengukuran dan perbandingan dengan profil publik](BENCHMARK.md)

### Local Git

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

### Repositories

![Halaman repository di Ghostty](screenshots/projects.png)

Gunakan 4 untuk katalog, S untuk mencari di GitHub dan / untuk memfilter. F membuka favorit, s starred, R worktree terakhir, dan 3 repo lokal. Jalankan `alpaca-git repos --repo OWNER/REPO` atau tekan O untuk membuka target. Tekan B untuk memilih branch tanpa checkout. Enter membuka folder atau bagian terpilih dan Esc kembali ke induknya. g membuka Alpaca Mode, L LazyGit dan v Neovim jika origin cocok dengan worktree lokal.

![README dengan heading, tautan dan syntax highlighting](screenshots/readme.png)

Markdown dibaca langsung dalam terminal. Gunakan i untuk daftar tautan dan gambar, j/k memilih, lalu Ctrl+klik Open link jika terminal mendukung OSC 8. Untuk gambar PNG atau JPEG yang didukung, Enter meminta pratinjau melalui `kitten icat`. Gunakan Ghostty langsung bila tmux memblokir grafis. Teks alternatif tetap tersedia. Gambar eksternal di luar host GitHub tidak diambil otomatis. Untuk file sumber dengan bat gunakan b jika memerlukan pager penuh.

[File explorer di terminal 57 kolom](screenshots/repository-small.png)

### Menulis dengan aman

Draf dibuka memakai $EDITOR atau nvim. Gunakan executable dan argumen sederhana tanpa ekspansi shell. Untuk issue tulis judul pada baris pertama lalu isi. Untuk PR tulis judul, branch sumber yang sudah di-push, branch tujuan, lalu deskripsi. Dispatch memakai JSON dengan ref dan inputs, misalnya `{"ref":"dev","inputs":{"target":"test"}}`. Simpan draf lalu keluar dari editor. Draf kosong atau tidak berubah dibatalkan. Periksa akun, target dan isi dengan j/k, tekan y untuk menyetujui atau Esc untuk membatalkan. Identitas gh diperiksa ulang sebelum pengiriman. Perubahan di dalam LazyGit mengikuti kontrol bawaan LazyGit. Auto-fetch dan force push dimatikan di profil khusus.

### Data dan batasan

Konfigurasi opsional ~/.config/alpaca-git/config.toml dapat diisi seperti ini.

```toml
roots = ["~/projects"]
repository = "SweetAlpac4/alpaca-git"
username = "SweetAlpac4"
```

Hanya direktori aktif, worktree terakhir, roots dan anak langsungnya diperiksa, maksimal 2.000 entri per root. Tema dan maskot bersama berasal dari ~/.config/alpaca-feed/config.toml dan [default.toml](default.toml). Database, subscription, bookmark dan status baca Feed tetap memakai jalur lama. Aplikasi menghormati direktori XDG absolut.

Hub menyimpan favorit, pelacakan dan 30 worktree terakhir di ~/.local/share/alpaca-git/workspace.sqlite3 dalam direktori 0700. Penanda lokal berlaku untuk pengguna OS. Profil dan indeks repositori yang tersimpan dibatasi 24 halaman, 128 KiB per halaman, umur 30 hari. Saat offline gunakan username sesuai login yang pernah dimuat. Isi issue, Inbox, kode dan log GitHub perlu jaringan. Daftar API memakai halaman pertama. Cari atau gunakan target spesifik untuk item lain. Patch besar bisa dipotong GitHub. Pemantauan w membaca status step secara adaptif setiap 10–60 detik dan berhenti setelah selesai. Log teks tersedia melalui gh setelah job selesai. Tidak ada streaming baris log job yang masih berjalan.

### Verifikasi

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
