# Contribution Garden, Local Git dan Repositories · 18 Desember 2026

Pengukuran pada Intel N100 dan Ubuntu 26.04.1, release strip 5.449.448 byte. PTY 137×34, satu Alpaca aktif, idle lima detik per putaran. RSS dan PSS dari /proc/PID/smaps_rollup. CPU dari tick utime dan stime. Median tiga putaran, kecuali baris dengan keterangan satu sampel. Waktu mencakup peluncuran proses dan pengiriman teks ke PTY.

| Tampilan | Siap ms | CPU idle % | RSS idle KiB | PSS idle KiB | Puncak PSS teramati KiB |
|---|---:|---:|---:|---:|---:|
| Garden dari cache offline | 12,59 | 0,0 | 8780 | 5197 | 5197 |
| Garden pertama via gh, satu sampel | 1555,61 | 0,0 | 9168 | 5678 | 5678 |
| Alpaca Mode | 22,12 | 0,0 | 8628 | 5038 | 5038 |
| Detail repo lalu README | 1981,52 | 0,0 | 9284 | 5673 | 5673 |

Garden dihitung sampai judul kalender, Local sampai Recent commits di repo uji empat commit dengan dua perubahan. Pada baris repo, waktu sampai Latest commit, lalu j dan Enter membuka README. Memori diukur hingga dokumen terbaca dan setelah bat selesai. Waktu jaringan bergantung pada GitHub. Startup Garden offline berkisar 10,78–14,87 ms, Local 19,48–35,87 ms. Selisih Garden dari Hub offline terdahulu sekitar +0,49 MiB PSS. Versi sebelum koreksi tombol q saat refresh dipakai untuk tabel di atas. Ukuran binary tetap sama setelah koreksi. Putaran yang berbarengan dengan capture layar tidak dipakai karena berbagi halaman memori. Puncak bersifat sampel. Subproses gh, Git, bat dan renderer gambar tidak termasuk. Tes memastikan tidak ada anak saat idle. Tidak ada tick CPU terukur dalam lima detik, sehingga tidak membuktikan CPU selalu nol.

### Advanced Mode

Pada repo uji sementara yang sama, tekan L untuk memulai LazyGit. Median tiga pengukuran LazyGit 28.788 KiB RSS, 26.708 KiB PSS dan 0,0% CPU idle. Proses Alpaca Mode yang menunggu memakai 8.764 KiB RSS dan 5.093 KiB PSS. Setelah q, alat uji menunggu pembacaan ulang repo selesai sebelum menutup Alpaca Mode. Ketiga putaran kembali dan keluar tanpa proses tersisa.

### Keterbacaan Garden di Ghostty

Ghostty 1.4.0 dijalankan di Xvfb dengan konfigurasi aktif Rosé Pine Moon, shader statis, dan `minimum-contrast = 3`. Capture lebar 150×36 dan panel tmux 46×15 memakai salinan cache akun yang sama. Versi awal 4256232 menampilkan sel putih pada konfigurasi ini. Revisi c7119f1 memakai titik untuk hari kosong dan blok bertingkat untuk hari aktif. Revisi c167c7e sempat menghilangkan titik. Capture tabel terbaru mengembalikan titik dan memakai blok dengan tinggi 3, 5, 8, dan 11 piksel pada kedua ukuran. Regresi tmux dengan data uji mencakup 126×31, 46×15, dan 30×10.

Benchmark Garden offline memakai salinan cache yang sama untuk kedua binary, PTY 137×34, dan tiga peluncuran per versi dalam urutan AB, BA, AB. Waktu siap diukur sampai judul kalender masuk ke PTY. Idle diukur selama lima detik per peluncuran.

| Build | Median siap ms | CPU idle % | Median RSS KiB | Median PSS KiB | Ukuran byte |
|---|---:|---:|---:|---:|---:|
| 4256232 | 13,90 | 0,0 | 8616 | 5112 | 5449448 |
| c7119f1 | 9,98 | 0,0 | 8812 | 5264 | 5448344 |

PSS median bertambah 152 KiB dan tidak ada tick CPU idle yang terukur. Waktu siap berkisar 11,07–16,12 ms pada build lama dan 7,73–12,02 ms pada build baru.

Perbandingan ulang memakai salinan cache terbaru, dengan metode PTY dan urutan yang sama.

| Build | Median siap ms | CPU idle % | Median RSS KiB | Median PSS KiB | Ukuran byte |
|---|---:|---:|---:|---:|---:|
| c7119f1 | 8,00 | 0,0 | 8816 | 5176 | 5448344 |
| Sel kosong pada tingkat nol | 12,76 | 0,0 | 8780 | 5263 | 5448024 |

Waktu siap berkisar 6,68–13,66 ms pada c7119f1 dan 6,97–14,10 ms pada revisi sel kosong. Median PSS bertambah 87 KiB dan tidak ada tick CPU idle yang terukur.

Tabel berblok pendek diuji lagi dengan dua salinan executable terisolasi dan metode PTY yang sama.

| Build | Median siap ms | CPU idle % | Median RSS KiB | Median PSS KiB | Ukuran byte |
|---|---:|---:|---:|---:|---:|
| c167c7e | 17,58 | 0,0 | 8672 | 5085 | 5448024 |
| Tabel dengan blok pendek | 14,80 | 0,0 | 8624 | 5021 | 5448728 |

### Akurasi kalender

Sampel 18 Desember pukul 23 WIB. GraphQL viewer dan [profil publik](https://github.com/SweetAlpac4) sama-sama menampilkan total 414, 370 tanggal, 53 pekan dan 370 tingkat warna yang sama. Sebanyak 366 hitungan harian sama persis. Pada 4, 6, 8 dan 9 Desember, GraphQL melaporkan 5, 17, 6 dan 15 sedangkan profil publik 6, 16, 7 dan 14. Kueri terpisah untuk setiap tanggal mengonfirmasi hasil GraphQL. Penetapan rentang UTC eksplisit tidak mengubah selisihnya. Penyebab perbedaan belum diketahui. Garden memakai data GraphQL. Detail 18 Desember menunjukkan 30, sama dengan sel kalender. Statistik saat capture menunjukkan 65 pada minggu berjalan, 210 bulan berjalan serta streak aktif dan terpanjang 26 hari dalam rentang itu.

### Reproduksi

```sh
cargo build --release --locked --bins
python3 tests/workstation_bench.py --online
python3 tests/hub_bench.py --online
```

Gunakan akun yang dapat membaca SweetAlpac4/alpaca-git untuk benchmark README. Tanpa --online, pengukuran tidak memakai jaringan. Untuk membandingkan sendiri, simpan hasil GraphQL dan profil yang diambil berdekatan di direktori privat sementara.

```sh
tmp=$(mktemp -d)
gh api graphql -f query='query{viewer{contributionsCollection{contributionCalendar{totalContributions weeks{contributionDays{date contributionCount contributionLevel}}}}}}' >"$tmp/calendar.json"
curl -fsSL "https://github.com/users/$(gh api user --jq .login)/contributions" >"$tmp/profile.html"
python3 tests/calendar_check.py "$tmp/calendar.json" "$tmp/profile.html"
```

Opsi --strict menuntut setiap jumlah dan level sama. Perbandingan publik bisa berbeda dari akses privat. Fixture pengujian dan hasil nyata selalu dipisahkan.

---

# Alpaca Git · 18 Desember 2026

Pengukuran lokal pada Intel N100, Ubuntu 26.04.1, empat core dan RAM sekitar 7 GiB. Kedua binary release di-strip. Median tiga putaran per kolom dalam PTY Linux 137×34. Waktu awal dihitung sampai tulisan Workspace pertama. Hasil jaringan masuk kemudian. CPU dihitung dari selisih tick /proc/PID/stat selama lima detik, RSS dan PSS dari /proc/PID/smaps_rollup. Nilai 0,0% berarti tidak ada tick CPU yang terukur selama jendela tersebut.

| Proses | Awal ms | CPU idle % | RSS idle KiB | PSS idle KiB | PSS sinkronisasi KiB | Ukuran byte |
|---|---:|---:|---:|---:|---:|---:|
| Hub online | 13,29 | 0,0 | 8576 | 5035 | 4773 | 4479320 |
| Hub offline dengan cache | 15,01 | 0,0 | 8280 | 4697 | — | 4479320 |
| gh api user | — | — | — | — | 33982 | — |
| LazyGit | — | 0,0 | 29104 | 27028 | — | — |
| Wrapper CLI saat LazyGit aktif | — | — | 6868 | 3255 | — | — |

Uji Hub online mencakup satu awal tanpa cache, dua awal dengan cache dan login gh aktif. Puncak sinkronisasi adalah sampel maksimum tiap putaran sebelum pesan Connected, interval sekitar 20 ms. Pengukuran idle setelah kartu profil selesai dirender bisa lebih tinggi. Puncak RSS sinkronisasi Hub 8316 KiB. Waktu respons server tidak termasuk startup. Pengukuran gh dilakukan terpisah lewat permintaan identitas yang sama setiap sekitar 5 ms, median puncak RSS 35808 KiB. Biaya CLI lain seperti pembacaan log bisa berbeda. Anggaran 20 MiB berlaku untuk Hub idle saja. LazyGit dijalankan melalui alpaca-git local --offline dengan setsid -c untuk menyediakan /dev/tty. Tes memeriksa proses anak sudah berakhir setelah q. Lingkungan berbeda dari sesi Ghostty interaktif.

## Feed setelah migrasi

| Proses | Awal ms | CPU idle % | RSS idle KiB | PSS idle KiB | RSS refresh KiB | PSS refresh KiB | Ukuran byte |
|---|---:|---:|---:|---:|---:|---:|---:|
| alpaca-feed | 10,02 | 0,0 | 9404 | 5855 | 10708 | 6932 | 6452728 |
| Newsboat 2.38 | 23,26 | 0,0 | 17692 | 7031 | 19412 | 8208 | 4690352 |

Metode replay di bawah, snapshot SweetAlpac4.atom 30 entri dengan SHA-256 143391e91b57ebd2bd51d45ac5c3e4c57dca89f941441259ad38df678f3b88ea. Startup Feed 9,95–13,23 ms, Newsboat 11,58–29,92 ms. Dibanding baseline 9,48 ms dan 5,65 MiB, median Feed bertambah 0,54 ms dan sekitar 0,07 MiB. Selisih ini kecil terhadap variasi antarputaran. Binary Feed lebih besar dari Newsboat meski PSS lebih rendah pada beban ini.

Untuk mengulang dari direktori Git yang berisi kedua binary hasil build, jalankan perintah berikut. Opsi --online hanya membaca profil. Gunakan snapshot lokal yang sama untuk kedua reader.

```sh
cargo build --release --locked --bins
python3 tests/hub_bench.py --online
python3 tests/bench.py /path/to/SweetAlpac4.atom
```

---

# Alpaca Feed dan Newsboat · 18 Desember 2026

Tiga pengulangan per program pada Intel N100 empat core, RAM 7.060.500 KiB, Ubuntu 26.04.1 LTS x86-64. Alpaca Feed 0.1.0 release dengan simbol di-strip, rustc 1.99.1 dan Newsboat 2.38.0 dari /usr/bin. Hasil berikut adalah median tiap kolom.

| Metrik | Daftar lama | Kartu | Newsboat |
|---|---:|---:|---:|
| Startup dengan cache (ms) | 4,60 | 14,11 | 28,10 |
| CPU idle (% satu core) | 0,0 | 0,0 | 0,0 |
| RSS idle (KiB) | 8928 | 9468 | 17696 |
| PSS idle (KiB) | 5341 | 5938 | 6670 |
| RSS maksimum saat refresh (KiB) | 10200 | 10764 | 19392 |
| PSS maksimum saat refresh (KiB) | 6358 | 7121 | 7821 |
| Executable (byte) | 6412960 | 6437240 | 4690352 |

PSS idle naik 597 KiB menjadi 5,80 MiB, masih di bawah sasaran 20 MiB. PSS tertinggi yang teramati saat refresh bertambah 763 KiB. Ukuran binary bertambah 24.280 byte. Pengukuran mencakup seluruh proses aplikasi. Angka tersebut tidak mengisolasi alokasi khusus kartu.

Waktu startup lebih tinggi dalam tiga pengulangan ini. Karena hasil bervariasi, dilakukan uji tambahan dengan 20 peluncuran berurutan per versi dalam mode `--offline`, bergantian dengan urutan AB lalu BA. PTY, cache 30 entri dan penanda teks awal sama. Median versi lama 4,31 ms dan versi kartu 4,23 ms. Rentang masing-masing 3,50–8,04 ms dan 3,62–10,06 ms. Selisih startup pada tabel belum terbukti konsisten di kedua kondisi.

## Respons navigasi

[Skrip navigasi](tests/navigation.py) membuka kedua versi dengan `--offline` di PTY 137×34. Skrip mengirim 20 kali j dan 20 kali k per putaran selama lima putaran per proses. Empat peluncuran tiap versi menghasilkan 800 perpindahan, termasuk pengguliran. Waktu dihitung sejak pengiriman tombol hingga urutan akhir frame Ratatui terbaca di PTY. Skrip juga memeriksa tidak adanya output baru selama 250 ms setelah frame awal.

| Waktu respons | Daftar lama | Kartu |
|---|---:|---:|
| Median | 0,896 ms | 0,815 ms |
| Persentil 95 | 2,414 ms | 2,116 ms |

Median dan persentil 95 membaik pada pengukuran akhir. Selisihnya kecil dan hasil percobaan bervariasi dengan beban mesin. Angka ini tidak mencakup biaya menggambar piksel oleh GPU. Sampel hanya memuat satu feed. Beban ribuan artikel dan banyak subscription belum diuji.

## Metode

- [Skrip pengukuran](tests/bench.py) memakai satu salinan publik `https://github.com/SweetAlpac4.atom` berisi 30 entri, 115.522 byte. SHA-256 `143391e91b57ebd2bd51d45ac5c3e4c57dca89f941441259ad38df678f3b88ea`. Binary kartu memiliki SHA-256 `7a8f48d3d8f3ce0211038120cf1655b7fe1a9706b1f0301d93f537ccb2d32648`. Versi lama dari commit `000af2c` memiliki SHA-256 `1a6ac8e18a75bdb7b007f19341fe311888be38a75d1dc77a16f3e4e28900d826`.
- Server HTTP loopback menunggu 200 ms dan mengirim respons penuh 200 yang sama. Cache masing-masing diisi sekali sebelum pengukuran. Tiga executable dijalankan bergantian dengan rotasi urutan dan cache yang sama untuk dua versi Alpaca Feed, HOME sementara, PTY Linux 137×34, TERM=xterm-256color dan LANG=C.UTF-8. Ghostty dan tmux tidak masuk pengukuran proses. Uji tampilan tmux dilakukan terpisah.
- Startup dimulai sebelum Popen dan berakhir saat teks SweetAlpac4 pertama diterima dari PTY. Ini mengukur munculnya konten pertama di layar bawaan masing-masing, bukan selesainya rendering grafis. Alpaca Feed membuka timeline, Newsboat membuka daftar feed.
- Setelah 0,5 detik, skrip membaca Rss dan Pss dari `/proc/<PID>/smaps_rollup`. Penggunaan CPU dihitung dari delta utime dan stime di `/proc/<PID>/stat` selama 5 detik. Ketiga proses mencatat nol tick tambahan. Pada 100 tick/detik, resolusi pengukuran sekitar 0,2 poin persentase.
- Tombol R memicu satu permintaan per pengulangan. Selama satu detik, skrip membaca smaps_rollup berulang dengan jeda select maksimum 5 ms, mengambil maksimum tiap metrik lalu mengirim q dan memeriksa exit code. Lonjakan singkat bisa terlewat. Nilai PSS dapat berubah akibat pemakaian pustaka bersama oleh proses lain.

## Sampel mentah sesuai urutan

| Program | ms | CPU % | RSS KiB | PSS KiB | RSS refresh KiB | PSS refresh KiB |
|---|---:|---:|---:|---:|---:|---:|
| Daftar lama | 4,39 | 0,0 | 8928 | 5389 | 10216 | 6410 |
| Kartu | 14,34 | 0,0 | 9632 | 6107 | 10892 | 7155 |
| Newsboat | 18,53 | 0,0 | 17532 | 6866 | 19144 | 7873 |
| Kartu | 7,08 | 0,0 | 9468 | 5938 | 10728 | 6947 |
| Newsboat | 28,1 | 0,0 | 17756 | 6558 | 19392 | 7623 |
| Daftar lama | 4,6 | 0,0 | 8936 | 5341 | 10200 | 6358 |
| Newsboat | 31,5 | 0,0 | 17696 | 6670 | 19400 | 7821 |
| Daftar lama | 5,6 | 0,0 | 8792 | 5225 | 10032 | 6311 |
| Kartu | 14,11 | 0,0 | 9392 | 5934 | 10764 | 7121 |

## Mengulang

Gunakan Python 3.11+, Newsboat, loopback dan salinan executable lama. Simpan binary lama di luar folder target sebelum membangun versi kartu. Sampel GitHub berubah seiring waktu, periksa hash dan gunakan sedikitnya 21 aktivitas untuk uji navigasi.

```sh
cargo build --release --locked
sample=$(mktemp)
curl -fsSL https://github.com/SweetAlpac4.atom -o "$sample"
python3 tests/navigation.py /tmp/af-pre-card "$sample"
python3 tests/bench.py "$sample" /tmp/af-pre-card
```

Tanpa binary lama, jalankan `python3 tests/bench.py "$sample"` untuk membandingkan versi saat ini dengan Newsboat.
