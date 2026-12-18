# Alpaca Feed dan Newsboat · 18 Desember 2026

Tiga pengulangan per program pada Intel N100 empat core, RAM 7.060.500 KiB, Ubuntu 26.04.1 LTS x86-64. Alpaca Feed 0.1.0 release dengan simbol di-strip, rustc 1.99.1 dan Newsboat 2.38.0 dari /usr/bin. Hasil berikut adalah median tiap kolom.

| Metrik | Alpaca Feed | Newsboat |
|---|---:|---:|
| Startup dengan cache | 9,48 ms | 21,29 ms |
| CPU idle, satu core | 0,0% | 0,0% |
| RSS idle | 9.300 KiB | 17.760 KiB |
| PSS idle | 5.785 KiB | 7.522 KiB |
| RSS tertinggi teramati saat refresh | 10.684 KiB | 19.348 KiB |
| PSS tertinggi teramati saat refresh | 6.903 KiB | 8.573 KiB |
| Ukuran executable | 6.412.960 byte | 4.690.352 byte |

PSS idle Alpaca Feed mencapai 5,65 MiB pada beban ini, di bawah sasaran 20 MiB. Startup dan penggunaan memori yang terukur lebih rendah dibandingkan Newsboat di sini. Executable Alpaca Feed lebih besar. Ukuran file mengecualikan pustaka dinamis dan data. Angka ini belum mewakili ribuan artikel, banyak feed, refresh berkala jangka panjang atau jaringan internet.

## Metode

- [Skrip pengukuran](tests/bench.py) memakai satu salinan publik `https://github.com/SweetAlpac4.atom` berisi 30 entri, 115.522 byte. SHA-256 `143391e91b57ebd2bd51d45ac5c3e4c57dca89f941441259ad38df678f3b88ea`. Binary Alpaca Feed memiliki SHA-256 `1a6ac8e18a75bdb7b007f19341fe311888be38a75d1dc77a16f3e4e28900d826`.
- Server HTTP loopback menunggu 200 ms dan mengirim respons penuh 200 yang sama. Cache masing-masing diisi sekali sebelum pengukuran. Kedua program berjalan bergantian, HOME sementara, PTY Linux 137×34, TERM=xterm-256color dan LANG=C.UTF-8. Ghostty dan tmux tidak masuk pengukuran proses. Uji tampilan tmux dilakukan terpisah.
- Startup dimulai sebelum Popen dan berakhir saat teks SweetAlpac4 pertama diterima dari PTY. Ini mengukur munculnya konten pertama di layar bawaan masing-masing, bukan selesainya rendering grafis. Alpaca Feed membuka timeline, Newsboat membuka daftar feed.
- Setelah 0,5 detik, skrip membaca Rss dan Pss dari `/proc/<PID>/smaps_rollup`. Penggunaan CPU dihitung dari delta utime dan stime di `/proc/<PID>/stat` selama 5 detik. Kedua proses mencatat nol tick tambahan. Pada 100 tick/detik, resolusi pengukuran sekitar 0,2 poin persentase.
- Tombol R memicu satu permintaan per pengulangan. Selama satu detik, skrip membaca smaps_rollup berulang dengan jeda select maksimum 5 ms, mengambil maksimum tiap metrik lalu mengirim q dan memeriksa exit code. Lonjakan singkat bisa terlewat. Nilai PSS dapat berubah akibat pemakaian pustaka bersama oleh proses lain.

## Sampel mentah sesuai urutan

| Program | ms | CPU % | RSS KiB | PSS KiB | RSS refresh KiB | PSS refresh KiB |
|---|---:|---:|---:|---:|---:|---:|
| Alpaca Feed | 9,48 | 0 | 9496 | 5916 | 10684 | 6903 |
| Newsboat | 21,29 | 0 | 17760 | 7522 | 19432 | 8623 |
| Newsboat | 26,07 | 0 | 17792 | 7523 | 19348 | 8508 |
| Alpaca Feed | 6,18 | 0 | 9300 | 5785 | 10852 | 7152 |
| Alpaca Feed | 9,89 | 0 | 9248 | 5728 | 10452 | 6741 |
| Newsboat | 15,63 | 0 | 17720 | 7458 | 19340 | 8573 |

## Mengulang

Dari direktori aplikasi, siapkan Python 3.11+, Newsboat dan akses loopback. Salinan feed publik berubah dari waktu ke waktu. Bandingkan hash yang dicetak skrip. Untuk uji kecil yang konsisten tersedia `tests/github.atom` dengan dua entri.

```sh
cargo build --release --locked
sample=$(mktemp)
curl -fsSL https://github.com/SweetAlpac4.atom -o "$sample"
python3 tests/bench.py "$sample"
```
