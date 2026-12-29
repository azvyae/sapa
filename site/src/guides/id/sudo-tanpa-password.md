---
title: Sudo tanpa password di Ubuntu: caranya dan risikonya
h1: Sudo tanpa password di Ubuntu
label: Sudo tanpa password
description: Cara memakai sudo tanpa password lewat NOPASSWD, sidik jari, atau wajah, plus mana yang aman buat laptop pribadi dan mana yang cocok buat server.
next: fingerprint-ubuntu apakah-face-unlock-aman face-unlock-ubuntu
---
`sudo` adalah perintah Linux untuk menjalankan sesuatu sebagai administrator. Lu bisa memakainya tanpa mengetik password lewat aturan `NOPASSWD`, sidik jari, atau wajah. Buat satu perintah tertentu, `NOPASSWD` cukup aman. Buat semua perintah, sebaiknya jangan.

## Cara 1: NOPASSWD untuk satu perintah

Cocok buat skrip atau perintah yang sering lu ulang. Contohnya memuat ulang nginx:

```sh
echo "$USER ALL=(root) NOPASSWD: /usr/bin/systemctl reload nginx" | sudo tee /etc/sudoers.d/nginx
sudo chmod 440 /etc/sudoers.d/nginx
sudo visudo -c
```

Baris terakhir memeriksa penulisannya. Jangan dilewat, karena satu salah ketik bisa membuat `sudo` berhenti jalan. Tulis perintahnya lengkap dengan alamatnya, dan jangan memakai tanda `*` kalau lu nggak yakin apa saja yang ikut masuk.

## Cara 2: NOPASSWD untuk semuanya

```sh
echo "$USER ALL=(ALL) NOPASSWD: ALL" | sudo tee /etc/sudoers.d/$USER
```

Ini jawaban paling populer di internet, dan paling longgar. Setiap program yang lu jalankan langsung punya hak admin, termasuk skrip yang baru lu salin dari sebuah situs. Wajar di mesin virtual yang bisa dihapus kapan saja. Di laptop berisi data lu, gw nggak menyarankannya.

## Cara 3: sidik jari

```sh
sudo apt install fprintd libpam-fprintd
fprintd-enroll
sudo pam-auth-update
```

Centang *Fingerprint authentication* di perintah terakhir. Lu harus menyentuh sensornya setiap kali, jadi tetap ada persetujuan. Panduan lengkapnya ada di [fingerprint di Ubuntu](/fingerprint-ubuntu).

## Cara 4: wajah

Di laptop dengan kamera Windows Hello, `sudo` bisa melihat wajah lu dulu dan meminta password kalau gagal. [Unduh Sapa](/unduh), kenalkan wajah lu, lalu biarkan pilihan untuk hak administrator menyala.

Praktis, karena tangan lu tetap di keyboard. Kalau yang menjalankan `sudo` adalah skrip atau agent AI, muncul jendela berisi perintahnya, dan wajah lu baru dicek setelah lu menggeser slidernya.

## Bandingkan dulu

| Cara | Siapa yang bisa memakainya | Cocok buat |
| --- | --- | --- |
| NOPASSWD satu perintah | Program apa pun, tapi cuma perintah itu | Skrip dan server |
| NOPASSWD semua | Program apa pun, kapan pun | Mesin virtual sekali pakai |
| Sidik jari | Lu, dengan satu sentuhan | Laptop dengan sensor |
| Wajah | Lu, dan program yang lu izinkan lewat slider | Laptop pribadi |
| Password | Cuma yang tahu passwordnya | Data penting |

## Alternatif: lebih jarang ditanya

Setelah password benar, `sudo` mengingatnya beberapa menit di terminal yang sama. Lu bisa memperpanjangnya jadi 30 menit:

```sh
echo "Defaults timestamp_timeout=30" | sudo tee /etc/sudoers.d/timeout
sudo visudo -c
```

Buat banyak orang ini sudah cukup, dan nggak ada pintu yang dibuka lebar.

## Cara membatalkan

Hapus filenya, lalu cek:

```sh
sudo rm /etc/sudoers.d/nginx
sudo -k
sudo true
```

`sudo -k` melupakan password yang masih diingat, jadi lu langsung tahu apakah passwordnya diminta lagi.

## Pertanyaan

### Kenapa aturan NOPASSWD nggak jalan?

Aturan yang dibaca terakhir yang menang. File di `/etc/sudoers.d` dibaca menurut abjad, jadi aturan lain bisa menimpanya. Lihat hasil akhirnya dengan `sudo -l`. Nama file yang memuat titik juga dilewati.

### Salah tulis dan sudo rusak, bagaimana?

Coba `pkexec visudo`. Kalau itu juga gagal, masuk lewat recovery mode seperti di [lupa password Ubuntu](/lupa-password-ubuntu), lalu hapus filenya.

## Sumber

- [Manual sudoers](https://www.sudo.ws/docs/man/sudoers.man/)
- [Execute sudo without password](https://askubuntu.com/questions/147241/execute-sudo-without-password), Ask Ubuntu
