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

## 9. Revisi keterbacaan dan maskot
Audit sebelum revisi pada 137×34 menunjukkan bingkai ganda antarpanel, tiga penanda sebelum judul, judul satu baris terpotong, dan URL panjang sebelum isi. Pertahankan tiga panel, label pustaka, pintasan, latar transparan, status fokus, dan Rosé Pine Moon. Arah visual lebih tenang, dari variasi 5, gerak 0, kepadatan 7 ke 4, 0, 4. Gunakan ruang kosong dan tipografi untuk memisahkan kelompok. Ganti maskot dengan kucing oren statis. Cek di tmux lebar dan sempit.

## 10. Timeline kartu dan verifikasi
Permintaan lanjutan menetapkan kartu berwarna dengan bingkai membulat, tinggi dinamis dan judul terbungkus. src/cards.rs mengukur Paragraph dengan lebar internal yang sama saat render. Push, commit, star dan fork memakai bentuk ringkas. Kartu lain menyediakan hingga tiga baris ringkasan. Viewport mempertahankan posisi awal selama pilihan masih terlihat. Cache sel dibatasi ke layar dan tetangga terdekat. Penanda › tetap terlihat tanpa warna. Konfigurasi lama mewarisi token warna baru dari default.toml. Maskot kucing oren dua baris dapat dimatikan lewat mascot. Tidak ada animasi atau perubahan aplikasi lain.

Tujuh tes Rust lulus termasuk pengguliran dua arah pada lima ukuran, pemeriksaan latar transparan dan pembungkusan judul. Kedua tes tmux lulus dengan tests/github.atom dan sampel 30 entri. Capture Ghostty 1.4.0 aktual tersimpan di ghostty.png dan ghostty-small.png. Keduanya diambil dari binary terpasang dalam sesi Xvfb terisolasi dengan Rosé Pine Moon dan cache sampel publik. NO_COLOR dilepas khusus sesi capture.

Lihat BENCHMARK.md untuk pengukuran 800 navigasi per versi, startup dengan dan tanpa --offline, serta tiga putaran uji sumber daya. PSS idle 5938 KiB, naik 597 KiB. Respons navigasi median 0,815 ms. Build release dipasang ulang melalui restore.py, hash binary sama dengan target/release. Jika meneruskan pekerjaan, simpan binary pembanding sebelum rebuild. Isi judul commit yang sudah dipotong upstream tetap berakhir dengan elipsis. Lanjutkan dengan pengukuran banyak feed jika dibutuhkan.

## Alpaca Git · Phase 1 · 18 Desember 2026
Inspeksi ~/backup di 7d25254, main bersih dua commit lokal di atas origin. git subtree split mempertahankan dua commit Feed sebagai 19207bc dan c0f5f50. Tree sumber identik dengan HEAD:apps/alpaca-feed. LICENSE MIT dari induk. Data XDG Feed tetap di tempat lama, simpan checksum pembanding sementara di /tmp/ag-db-before. Integrasi induk mencakup restore.py, apps/alpaca-feed/install.py, README.md dan REQUIREMENTS.md. Belum diganti. Git 2.53, gh 2.46 dengan dua akun, LazyGit 0.57, Neovim dan batcat lokal. gh api read-only mengonfirmasi LadybirdBrowser/ladybird#19106 terbuka. Langkah berikutnya uji migrasi lalu bangun hub dan wrapper.

### Fondasi · migrasi terverifikasi
3393cb5 memulai repo independen. Repo privat SweetAlpac4/alpaca-git diverifikasi lalu main di-push tanpa force. Build terkunci, 7 tes Rust dan smoke tmux di HOME sementara berhasil sebelum integrasi diubah. SHA-256 database asli identik. Keputusan reuse dan sumber dicatat di ARCHITECTURE.md.

### Phase 1 · Hub dan Local Git
88a937e mencatat pilihan reuse dan profil LazyGit. Dua binary berbagi pembuat HTTP, konfigurasi, maskot dan tema. Hub memakai event stream dan hanya menjalankan gh ketika online. Uji tmux memuat profil akun aktif, membuka LazyGit 0.57 lewat modul 3, kembali ke Hub dan keluar. LazyGit dan Feed dijalankan di foreground. Belum mengganti instalasi atau restore. Berikutnya lengkapi rute GitHub baca dan pengujian kondisi offline.

### Phase 2 · workspace baca
Fondasi bc20fe3. Modul baca menambahkan heatmap 32 minggu dari contributionsCollection, pemuatan ringkasan melalui kartu Review, repositori, README, pohon, file, rilis, branch, tag, commit, issue, PR, checks, komentar, Actions dan Inbox. Uji langsung read-only via tmux memuat profil, kalender, repo, issue LadybirdBrowser/ladybird#19106, PR, Actions dan Inbox. Daftar dibatasi satu halaman. Berikutnya tambah adapter aksi, konfirmasi dan tes gh tiruan. Belum ada operasi tulis GitHub selain repo privat yang diminta.

### Phase 3 · interaksi
Reader di 65149ae. Editor lokal untuk issue, PR, komentar, review dan dispatch. Konfirmasi target, identitas ulang, switch akun, unduh, checkout, clone, mark read serta monitor adaptif atas permintaan. Sembilan tes Rust dan tests/workspace.py dengan gh tiruan lulus. Tidak mengirim operasi tulis untuk pengujian. Log lengkap mengikuti ketersediaan gh setelah job selesai. Berikutnya verifikasi cache, installer, capture terminal dan pengukuran.

### Phase 4 · cache, perubahan ukuran terminal dan migrasi
Interaksi fdaf096. Tambah cache indeks repos dan profil 30 hari dalam direktori 0700, dipisah per login. Abaikan hasil pemuatan lama, batasi riwayat dan koreksi seleksi saat jumlah kartu berubah. tests/workspace.py lulus di 126, 86, 45 dan 18 kolom termasuk penyekatan cache, pembuatan issue dan PR tiruan. Capture Ghostty aktual hub.png memakai sesi terisolasi dengan data profil aktif. Hash tree Feed sebelum migrasi dan c0f5f50 sama (27f6a38). Installer baru diuji dua kali di HOME sementara terhadap salinan database, dump SQLite identik setelah kedua entry point berjalan. Smoke Feed snapshot 30 entri lulus. Berikutnya dokumentasi dan penggantian modul restore setelah verifikasi remote.

### Phase 4 · pengukuran dan dokumentasi
31ac1f4 cache, d4ad115 installer. Sembilan unit test, cargo fmt, smoke Feed fixture dan snapshot publik, migrasi dengan salinan database, serta workspace tiruan lulus. Clippy tidak tersedia pada toolchain lokal. Median startup Hub online 13,29 ms untuk layar pertama, PSS idle 5035 KiB, CPU idle 0,0%. LazyGit perlu controlling terminal, ulangi dengan setsid -c. Proses LazyGit dan gh dihitung terpisah di BENCHMARK.md. Dokumentasi Feed menjadi FEED.md. Pemetaan tmux diuji pada server sendiri dan Neovim headless memuat contoh Lua. Jangan unggah data akun atau hasil Inbox. Gunakan SHA main terverifikasi sebagai REVISION dalam bridge ~/backup/apps/alpaca-feed/install.py. Langkah lanjutan setelah penggantian integrasi adalah paginasi, penanganan log besar dan perluasan jenis review. Tidak ada pengujian write pada target GitHub sungguhan.

### Verifikasi akhir · instalasi dan restore
Rilis teruji 75a396f sudah di-push ke main privat, diambil ulang lewat Git dengan helper gh dan dibangun ke HOME sementara. Kedua TUI dari checkout remote membuka tampilan offline dan keluar normal. Setelah verifikasi, commit lokal 0bfb0a3 di ~/backup mengganti salinan source dengan bridge yang dipatok ke 75a396f. Revisi eksplisit, alias alpaca-git, nama lama, bootstrap saat pemakaian pertama, instalasi segera dan perlindungan executable lama diuji. Seluruh 16 tes restore lulus. Repo backup belum di-push.

Installer memasang dua binary di ~/.local/bin dengan cadangan Feed lama di ~/.local/state/backup. Uji tmux memakai direktori data terisolasi dan binary terpasang, dari Hub ke Feed, kembali, ke LazyGit, kembali, palet repos, lalu keluar tanpa proses tersisa. SHA-256 database Feed asli konsisten sepanjang migrasi. Artefak kompilasi lama dipindahkan ke ~/.cache/alpaca-feed-legacy-OZofHN. Untuk rebuild lokal di mesin ini tambahkan ~/.cache/mayrell-build/rust/bin ke PATH dan gunakan CARGO_HOME=~/.cache/mayrell-build/cargo. Tidak mengubah dotfiles. Saat memperbarui rilis lakukan pengujian di HOME sementara, verifikasi SHA remote sebelum mengganti REVISION. Commit catatan ini hanya memperbarui dokumentasi.

### Local Git · dua mode · awal
Titik awal ea36930. Jalur local langsung, pilihan Hub, recent worktree dan g sebelumnya memanggil Store::lazy. Rencana gunakan modul workspace/worktree untuk status porcelain v2, kartu Git dan operasi CLI. Gunakan L untuk menyerahkan terminal ke profil LazyGit lama. Pisahkan tes perubahan Git di HOME sementara dengan bare remote lokal. Belum ada perubahan instalasi.

### Repositories · awal
Permintaan lanjutan mencakup katalog, navigasi cabang dan file, renderer bersama dan gambar opsional. Evaluasi lokal menemukan batcat 0.25.0, Glow 2.1.1, kitten 0.45.0. pulldown-cmark 0.13.6 dan ansi-to-tui 9.0.0 MIT tersedia.

### Local Git · implementasi dan tes
Alpaca Mode aktif lewat local, daftar worktree, g dan recent. L membuka LazyGit. tests/local_git.py dengan HOME terisolasi dan remote file lokal lulus untuk diff, multiselect, unstage, commit, fetch/pull/push, branch, stash, resize, palet dan kembali dari LazyGit. Temuan uji awal, --literal-pathspecs global mengganggu pembersihan untracked oleh stash. Batasi flag tersebut pada perintah path. Benchmark dan screenshot menyusul sesudah Repositories.

### Contribution Garden · awal
Pertahankan pekerjaan Local dan Repositories. Ganti kalender 32 minggu di preview dengan panel utama, data GraphQL dan navigasi tanggal, cache dan verifikasi streak lintas tahun.

### Repositories · struktur
Local Git 8f320e9. Tambah katalog, navigasi detail, status worktree dan pilihan ref yang diteruskan ke contents, readme serta commits API. Build release lulus. Pemeriksaan kalender awal pada 18 Desember menemukan batas hari perlu memakai tanggal UTC yang sama untuk from dan to agar tidak menjumlahkan dua tanggal.

### Garden · pengujian langsung
Repos 0d44f40. Tanggal kalender dipakai apa adanya dan query detail memakai 00:00:00Z–23:59:59Z untuk tanggal pilihan. Pada 18 Desember 2026 pukul 23 WIB, profil publik SweetAlpac4 dan GraphQL sama-sama 414 kontribusi. Uji tmux langsung berhasil membuka 18 Desember (30), berpindah seminggu, membuka 2025, mempersempit terminal dan membuka ulang kalender offline. Streak dan rekor dihitung di rentang yang terlihat dalam data pilihan. Tidak menyimpan isi aktivitas harian privat.

### Markdown dan gambar
Garden 66bf1d7. Parser pulldown-cmark, ansi-to-tui dan bat diintegrasikan untuk dokumen terpilih. Berkas lisensi ada di licenses/. Capture langsung Ghostty memverifikasi README berwarna serta gambar PNG yang diminta melalui i lalu Enter dari repo privat (kitten icat). Uji 11 unit Rust dan kedua tes tmux workspace dan local_git lulus. Perbandingan 370 tanggal menemukan 366 nilai persis sama dan semua level warna sama. Empat perbedaan kecil diperiksa ulang melalui empat permintaan harian GraphQL dan cocok dengan kalender GraphQL, termasuk bila rentang eksplisit UTC. Tetap ikuti GraphQL autentik.

### Regresi lintas modul
e5768f8 renderer dan dependensi terkunci. Tambah pemeriksaan status worktree di worker, pemilihan ref, kalender bertingkat di split sempit, dan tes path non-UTF-8, rename serta staged dan unstaged bersamaan. Uji markdown, batas tahun, cache offline, submenu repo, cabang topic/new, README, OSC 8, file Rust di 46 kolom dan return dari LazyGit. Tes Git yang menulis hanya menyentuh repo sementara dan remote bare sementara. Snapshot Feed sebelum sesi terdahulu bertanggal 22.20 tidak lagi cocok dengan database bertanggal 22.48 sebelum redesign. Validasi terhadap salinan database aktif tetap lulus dan tidak ada pemulihan data lama.

### Rilis dua mode, Repositories dan Garden
5b6286d memperbaiki transisi UI dan penutupan saat status Git masih dimuat. Pengukuran PTY awal sempat timeout bila q dikirim segera setelah kartu sebelumnya terlihat lagi. Alat ukur sekarang menunggu hasil status setelah kembali dari LazyGit, sambil terus membaca PTY. Tiga pengulangan lengkap lulus. Semua 12 unit test Rust lulus. Uji Git lokal, workspace tiruan, Feed dan instalasi idempoten lulus. Hasil isolasi dan detail perbandingan profil ada di BENCHMARK.md. Median Garden cache 12,59 ms dan 5197 KiB PSS, Local Git 22,12 ms dan 5038 KiB. README 5673 KiB. Enam screenshot Ghostty di screenshots/ mencakup split sempit. Fixture Local Git berisi data repo sementara. Screenshot README dan repo menampilkan snapshot remote sebelum push rilis ini. Untuk pemeliharaan lanjutkan dengan paginasi, navigasi untuk konflik di Advanced Mode serta pengujian ekstensi Markdown. Verifikasi integrasi restore hanya dengan revisi privat tepercaya. Status repo induk tetap lokal.

### Dokumentasi publikasi
Panduan instalasi, pembaruan, dan restore ditautkan dari README. Capture Ghostty baru memakai installer di direktori sementara serta diff dari worktree uji. Kedua perintah diuji dengan --help setelah pemasangan.

### Contribution Garden · kontras Ghostty
Sesi dilanjutkan dari perubahan lokal di `ui_garden.rs` dan screenshot lebar. Binary terpasang dari 4256232 masih mereproduksi kotak putih pada Ghostty 1.4.0. Seluruh mode Garden kini memakai titik redup dan empat tinggi blok sesuai tingkat GitHub. Split pendek mengikuti tanggal pilihan dengan menampilkan bagian kalender yang muat. Capture lebar 150×36 dan split tmux 46×15 menggunakan konfigurasi Ghostty aktual di Xvfb dengan Rosé Pine Moon, shader statis, dan minimum-contrast 3. Salinan cache menghasilkan total 428 dan 44 untuk 18 Desember pada kedua ukuran.

Cargo fmt, 12 unit test Rust, regresi workspace di tmux, Local Git, smoke Feed, dan migrasi idempoten dengan salinan database lulus. Pada tiga putaran benchmark offline, median PSS naik dari 5112 ke 5264 KiB dengan nol tick CPU idle terukur. Binary baru terpasang di `~/.local/bin/alpaca-git` dan identik dengan hasil release (SHA-256 `265e7bbc87ccc9fe37b494f0429ef041b25f80f7dbc390b50661c55615086424`). Pin restore mengikuti SHA `main` yang diverifikasi di remote.

### Contribution Garden · sel kosong
Setelah c7119f1, titik di hari tanpa kontribusi dihapus karena memenuhi grid. Sel tingkat nol kini kosong dan penanda pilihan ◆ tetap muncul saat hari kosong dipilih. Keempat blok aktif memakai bentuk dan warna yang sama. Screenshot Ghostty lebar dan split tmux 46×15 memakai konfigurasi aktif dan satu salinan cache dengan total 429 dan 45 pada tanggal pilihan. Pemeriksaan piksel mengonfirmasi keempat warna aktif pada kedua ukuran. Cargo fmt, 12 unit test, dan regresi workspace tmux lulus. Benchmark ulang ada di BENCHMARK.md. Binary terpasang cocok dengan hasil release (SHA-256 `db74e27816f6c8dcffff361f7bf3cdb0301946afeeb21e63300bfa045ba3ea7f`).

### Contribution Garden · tabel dengan blok pendek
Pengguna mengoreksi bahwa blok tinggi memenuhi grid dan titik redup sudah sesuai. Titik dipulihkan. Empat tingkat aktif kini memakai ▁ ▂ ▃ ▄. Header bulan dan latar baris selang-seling menggunakan palet Rosé Pine Moon. Label terakhir dapat bergeser agar tetap muat di split. Capture Ghostty lebar dan tmux 46×15 dengan `minimum-contrast = 3` menampilkan total 430 dan 46 pada tanggal pilihan. Pemeriksaan piksel mengukur tinggi blok 3, 5, 8, dan 11 piksel pada kedua ukuran. Cargo fmt, 12 unit test, dan regresi workspace tmux lulus. Binary terpasang cocok dengan hasil release (SHA-256 `a23c704e8f6b7290ab1df8e80e5fbb1d4dad167f515b329c06e02f4a19c051d5`).
