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
