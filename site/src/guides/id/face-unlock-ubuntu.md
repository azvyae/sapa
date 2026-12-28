---
title: Cara install face unlock di Ubuntu 24.04 dan 26.04
h1: Cara install face unlock di Ubuntu
label: Face unlock di Ubuntu
description: Login Ubuntu pakai wajah dari kamera Windows Hello. Langkahnya dari cek kamera sampai sudo, plus solusi kalau wajah nggak dikenali atau lampu mati.
next: kamera-ir-laptop keyring-ubuntu cara-install-file-deb
---
Face unlock di Ubuntu butuh laptop dengan kamera inframerah dan satu aplikasi tambahan, karena Ubuntu sendiri belum menyediakannya. Dengan Sapa, pemasangannya terdiri dari satu file `.deb` dan beberapa klik.

Panduan ini untuk Ubuntu 24.04 ke atas dan turunannya yang memakai dasar yang sama. Debian 13 juga bisa.

## 1. Cek kameranya

Cari model lu di [daftar laptop](/laptop). Kalau belum ada, lihat apakah ada kamera yang gambarnya abu-abu:

```sh
sudo apt install v4l-utils
v4l2-ctl --list-devices
```

Cara membaca hasilnya ada di [cek kamera IR laptop](/kamera-ir-laptop).

## 2. Unduh dan install

Ambil file `.deb` terbaru dari [halaman rilis](https://github.com/azvyae/sapa/releases/latest). Klik dua kali, atau install lewat terminal dari folder unduhan:

```sh
cd ~/Downloads
sudo apt install ./sapa_*_amd64.deb
```

Di Ubuntu berbahasa Indonesia, foldernya bisa bernama `Unduhan`. Kalau sebelumnya ada Howdy, hapus dulu, karena dua aplikasi akan berebut kamera.

## 3. Kenalkan wajah lu

Buka **Sapa** dari menu aplikasi, lalu ikuti urutannya.

1. Aplikasi mencari kamera inframerah dan menyalakan lampunya. Lu akan melihat titik merah kecil di dekat kamera berkedip.
2. Lihat ke kamera sambil sedikit menggerakkan kepala.
3. Coba tesnya. Lu akan tahu apakah wajah lu dikenali sebelum ada yang berubah di login.
4. Nyalakan face unlock.

Kalau lu berkacamata, tambahkan satu wajah lagi tanpa kacamata.

## 4. Coba, dan siapkan jalan mundur

Kunci layar dengan `Super+L`, tekan sembarang tombol, lalu lihat kamera. Setelah itu coba `sudo`:

```sh
sudo -k
sudo true
```

Password lu selalu tetap jalan. Kalau wajah nggak dikenali dalam beberapa detik, kolom password biasa muncul. Untuk mematikannya dari terminal, jalankan `sudo sapa off`.

## Kalau ada masalah

### Kamera nggak ditemukan

Cek penutup kamera, tombol kamera di keyboard, dan pengaturannya di BIOS. Kamera yang tersambung lewat MIPI, misalnya di Surface, belum didukung.

### Lampu inframerahnya tetap mati

Beberapa kamera butuh perintah rahasia dari pabriknya. Sapa nggak menebak, karena menebak pernah merusak kamera. Kirim hasil `sapa report` lewat [formulir di GitHub](https://github.com/azvyae/sapa/issues/new?template=device.yml) supaya bisa dilihat.

### Wajah nggak dikenali

Tambahkan wajah lagi dengan kacamata, jilbab, topi, atau cahaya yang biasa lu pakai. Cahaya matahari langsung dari belakang juga menyulitkan kamera.

### Chrome minta password setelah login

Itu keyring, dan bisa diatasi. Di aplikasi Sapa, simpan password login lu supaya keyring ikut terbuka. Kalau lu nggak mau menyimpannya, baca [pilihan lain untuk keyring](/keyring-ubuntu).

## Kalau mau pakai Howdy

Howdy 3 juga jalan di Ubuntu 24.04 dan 26.04:

```sh
sudo add-apt-repository ppa:boltgolt/howdy
sudo apt update
sudo apt install howdy-gtk
howdy-gtk
```

Howdy dipakai lebih banyak orang dan bisa diatur lebih rinci. Lampu inframerahnya perlu alat terpisah bernama linux-enable-ir-emitter, dan keyring belum ikut terbuka. Hindari tutorial lama untuk versi 2.6.1, karena pemasangnya gagal di Ubuntu baru dengan pesan `externally-managed-environment`.

## Cara menghapusnya

```sh
sudo apt purge sapa
```

Pengaturan login kembali seperti semula, dan data wajah lu ikut dihapus.

## Sumber

- [Petunjuk Sapa di GitHub](https://github.com/azvyae/sapa#install)
- [Petunjuk Howdy](https://github.com/boltgolt/howdy#installation) dan [catatan rilisnya](https://github.com/boltgolt/howdy/releases)
