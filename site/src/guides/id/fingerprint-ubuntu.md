---
title: Fingerprint di Ubuntu: cara mengaktifkan sidik jari
h1: Cara mengaktifkan fingerprint di Ubuntu
label: Fingerprint di Ubuntu
description: Aktifkan sidik jari untuk login dan sudo di Ubuntu 24.04 atau 26.04, cek apakah sensornya didukung, dan atasi masalah yang paling sering muncul.
next: sudo-tanpa-password keyring-ubuntu windows-hello-di-linux
---
Di Ubuntu, sidik jari diaktifkan lewat Pengaturan, Sistem, Pengguna, lalu Login Sidik Jari. Kalau pilihan itu nggak muncul, sensor lu belum dikenali. Untuk `sudo`, ada satu langkah tambahan di terminal.

## Aktifkan untuk login

1. Buka **Pengaturan**, **Sistem**, **Pengguna**.
2. Pilih **Login Sidik Jari**.
3. Pilih jarinya, lalu sentuh sensor beberapa kali sampai selesai.
4. Kunci layar dengan `Super+L` dan coba.

Daftarkan dua jari, satu dari tiap tangan. Itu menolong waktu jari lu basah atau terluka.

## Aktifkan untuk sudo

```sh
sudo apt install fprintd libpam-fprintd
sudo pam-auth-update
```

Pindah ke *Fingerprint authentication* dengan tombol panah, centang dengan spasi, pindah ke OK dengan Tab, lalu tekan Enter. Coba di terminal baru:

```sh
sudo -k
sudo true
```

## Cek apakah sensornya didukung

```sh
lsusb
fprintd-list $USER
```

Cari nama seperti Goodix, Synaptics, Elan, atau Validity di hasil `lsusb`, dan cocokkan ID-nya dengan [daftar resmi fprint](https://fprint.freedesktop.org/supported-devices.html). `No devices available` berarti belum ada driver untuk sensor lu.

Kadang drivernya ada, tapi firmware sensornya terlalu lama. Perbarui dulu:

```sh
fwupdmgr refresh
fwupdmgr update
```

Beberapa merek menyediakan driver sendiri untuk Ubuntu, terutama di laptop yang dijual dengan Ubuntu. Cari di situs merek laptop lu, dan jangan memasang driver dari situs yang nggak jelas, karena driver ikut menentukan siapa yang boleh login.

## Masalah yang sering muncul

### Chrome minta password setelah login

Sensor sidik jari cuma menjawab cocok atau nggak, jadi password lu nggak pernah sampai ke keyring. Ketik password di login pertama setelah laptop dinyalakan, lalu pakai jari seterusnya. Penjelasannya ada di [keyring Ubuntu](/keyring-ubuntu).

### Sudo menunggu jari padahal mau mengetik

Setelan Ubuntu memberi satu kali percobaan dan berhenti menunggu setelah sepuluh detik. Kalau mengganggu, hapus centangnya di `pam-auth-update`. Sidik jari di layar login GNOME diatur terpisah dan tetap jalan.

### Sidik jari sering gagal

Hapus dan daftarkan ulang dengan jari yang kering, dari sudut yang biasa lu pakai:

```sh
fprintd-delete $USER
fprintd-enroll
```

## Sensornya nggak didukung?

Lihat apakah laptop lu punya kamera inframerah. Banyak laptop dengan Windows Hello punya keduanya, dan kameranya sering bisa dipakai walaupun sensor jarinya nggak. Ikuti [cara cek kamera IR laptop](/kamera-ir-laptop), lalu [install face unlock di Ubuntu](/face-unlock-ubuntu).

Keduanya juga bisa dipakai bersama. Di Sapa, wajah dicek dulu, lalu jari, lalu password.

## Jari atau wajah, mana yang lebih aman?

Dua-duanya cukup buat pemakaian sehari-hari. Untuk `sudo`, jari punya satu kelebihan karena lu harus menyentuh sesuatu. Wajah selalu ada di depan kamera, jadi program yang lu jalankan bisa mendapat persetujuan tanpa lu sadari. Pertimbangannya dibahas di [apakah face unlock aman](/apakah-face-unlock-aman).

## Sumber

- [Login dengan sidik jari](https://help.gnome.org/users/gnome-help/stable/session-fingerprint.html), Bantuan GNOME
- [Daftar sensor yang didukung](https://fprint.freedesktop.org/supported-devices.html), fprint
