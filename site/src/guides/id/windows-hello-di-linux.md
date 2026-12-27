---
title: Windows Hello di Linux: apa yang bisa dan nggak bisa
h1: Windows Hello di Linux
label: Windows Hello di Linux
description: Windows Hello nggak ada di Linux, tapi kamera inframerahnya bisa dipakai. Cek syarat laptop, pilihan aplikasi face unlock, dan batas amannya di sini.
pair: windows-hello-on-linux
next: kamera-ir-laptop face-unlock-ubuntu apakah-face-unlock-aman
---
Windows Hello adalah fitur login Windows pakai wajah, sidik jari, atau PIN, dan Microsoft nggak membuatnya untuk Linux. Kabar baiknya, kamera inframerah yang dipakainya tetap jalan di Linux. Dengan aplikasi seperti Howdy, Biopass, atau Sapa, lu bisa login, buka layar terkunci, dan menjawab `sudo` pakai wajah.

## Yang harus ada di laptop lu

- **Kamera inframerah.** Webcam biasa sulit membedakan lu dari foto lu. Laptop dengan Windows Hello punya sensor kedua yang melihat cahaya inframerah, lengkap dengan lampu kecilnya.
- **Tersambung lewat USB.** Kebanyakan kamera laptop begitu, walaupun terpasang di dalam. Microsoft Surface dan sebagian laptop tipis dengan chip Intel baru memakai jalur lain bernama MIPI, dan aplikasi yang ada belum bisa membacanya.
- **Lampu yang bisa dinyalakan dari Linux.** Banyak kamera mulai dengan lampu mati. Windows menyalakannya lewat kontrol yang didokumentasikan Microsoft, dan aplikasi di Linux harus melakukan hal yang sama.

Belum tahu laptop lu punya atau nggak? Ikuti [cara cek kamera IR laptop](/kamera-ir-laptop), lima menit selesai.

## Yang sudah jalan di Linux

| Di mana | Bisa pakai wajah? |
| --- | --- |
| Layar login | Bisa |
| Layar terkunci | Bisa |
| `sudo` di terminal | Bisa |
| Jendela yang minta hak admin | Tergantung aplikasinya, karena sistem baru menyembunyikan kamera dari modul login |
| Password tersimpan di keyring | Hanya kalau aplikasinya bisa menyimpan password lu dengan aman |
| Masuk ke situs web pakai passkey | Belum ada padanannya |
| Login lewat SSH | Nggak bisa, dan memang sebaiknya nggak |

## Soal keyring yang sering bikin bingung

Chrome, Wi-Fi, dan banyak aplikasi lain menyimpan password di keyring, dan keyring dikunci dengan password login lu. Kalau lu login pakai wajah, nggak ada yang mengetik password itu. Akibatnya, sebentar kemudian muncul jendela yang memintanya.

Windows mengatasinya dengan chip TPM. Di Linux juga bisa: password dikunci dengan TPM, lalu diberikan ke keyring saat login. Sapa bisa melakukannya kalau lu mau, Biopass punya pilihan serupa, dan Howdy belum punya. Penjelasan lengkapnya ada di [keyring Ubuntu](/keyring-ubuntu) dan [TPM adalah](/tpm-adalah).

## Pilih yang mana?

- **Howdy** paling terkenal dan jalan di paling banyak sistem, termasuk openSUSE dan laptop ARM. Versi 3 baru keluar November 2026.
- **Biopass** menggabungkan wajah dan sidik jari dalam satu aplikasi.
- **Sapa** buatan gw. Satu file untuk Ubuntu, Debian, Fedora, Red Hat, atau Arch, lampunya dinyalakan ulang di setiap scan, dan jendela hak admin langsung jalan. Umurnya masih muda, dan kameranya baru dites di satu laptop.

Kalau lu pakai Ubuntu, lanjut ke [cara pasang face unlock di Ubuntu](/face-unlock-ubuntu).

## Seberapa aman?

Lebih lemah daripada password yang bagus. Microsoft mewajibkan Windows Hello meloloskan paling banyak 0,001% orang asing dan tahan terhadap foto. Belum ada aplikasi Linux yang diuji resmi dengan syarat itu. Anggap wajah sebagai jalan cepat, dan tetap pakai password yang kuat. Baca juga [apakah face unlock aman](/apakah-face-unlock-aman).

## Pertanyaan yang sering muncul

### Webcam biasa bisa dipakai?

Howdy mengizinkannya, tapi foto cetak mungkin sudah cukup buat masuk. Sapa menolak dan meminta kamera inframerah.

### Secure Boot harus dimatikan?

Nggak. Aplikasi di atas nggak memasang modul kernel, jadi Secure Boot boleh tetap menyala.

### Windows di laptop yang sama tetap normal?

Ya, selama aplikasinya cuma memakai kontrol resmi. Alat yang menebak perintah kamera [pernah merusak kamera orang](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/190), di Windows juga.

## Sumber

- [Syarat biometrik Windows Hello](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/windows-hello-biometric-requirements), Microsoft
- [Kontrol kamera Windows Hello](https://learn.microsoft.com/windows-hardware/drivers/stream/uvc-extensions-1-5), Microsoft
- [Howdy](https://github.com/boltgolt/howdy) dan [Biopass](https://github.com/TickLabVN/biopass) di GitHub, dibaca Desember 2026
