## Yang disimpan di laptop lu

| Apa | Di mana | Siapa yang bisa membacanya |
| --- | --- | --- |
| Angka ciri wajah, tanpa foto | `/var/lib/sapa` | Administrator |
| Password login, hanya kalau lu mengizinkan | `/var/lib/sapa`, dikunci dengan TPM dan satu kunci di disk | Administrator di laptop itu |
| Pilihan kamera dan tombol di aplikasi | `/etc/sapa` | Semua akun |

Nggak ada yang dikirim ke internet. Service-nya bahkan nggak punya akses jaringan.

## Yang ditolak tanpa melihat wajah

- Login lewat SSH, dan semua program yang dijalankan dari sana.
- Akun lain di laptop yang sama, juga saat mereka memakai `su` atau `pkexec`.
- Service sistem.
- Permintaan saat layar laptop ditutup.
- Kamera bawaan palsu. Kamera asli dikenali dari letaknya di dalam laptop.

Setelah lima wajah salah berturut-turut, hanya password yang diterima. Hitungannya tetap ada walaupun laptop dinyalakan ulang.

## Kalau yang minta adalah program

Kalau lu sendiri yang mengetik `sudo` atau mengklik di aplikasi, wajah lu langsung dicek. Agent AI, skrip, dan tugas terjadwal harus lewat jendela dulu. Isinya siapa yang minta dan perintah lengkapnya, dan wajah lu baru dicek setelah lu menggeser slidernya. Slider itu butuh mouse, touchpad, atau keyboard sungguhan, jadi program yang mengendalikan layar nggak bisa menyetujui dirinya sendiri.

Buat membedakannya, Sapa mendengarkan Enter, panah kanan, klik, dan sentuhan. Tombol lain dibuang sistem sebelum sampai ke Sapa.

## Seberapa sering orang lain lolos

Di pengaturan bawaan, sekitar 1 dari sejuta perbandingan antar orang yang berbeda lolos. Angka itu diukur dari 87 juta pasang foto publik bernama LFW. Itu foto biasa, jadi hasil dengan gambar inframerah bisa berbeda.

## Riwayatnya

Versi 0.1 punya celah serius: akun lain bisa memakai wajah lu buat mendapat hak admin. Celah itu ditemukan lewat audit keamanan dan diperbaiki di versi 1.0. Semuanya ditulis di [riwayat perubahan](https://github.com/azvyae/sapa/blob/main/CHANGELOG.md).

Menemukan celah? Tolong [laporkan secara tertutup](https://github.com/azvyae/sapa/security/advisories/new). Untuk gambaran yang lebih umum, baca [apakah face unlock aman](/apakah-face-unlock-aman).
