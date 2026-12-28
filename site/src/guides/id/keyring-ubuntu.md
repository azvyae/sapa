---
title: Keyring Ubuntu: kenapa Chrome terus minta password
h1: Keyring Ubuntu yang terus minta password
label: Keyring Ubuntu
description: Apa itu keyring di Ubuntu, kenapa Chrome minta password keyring setiap dinyalakan, dan cara menghilangkannya tanpa membuka semua password lu.
pair: chrome-keyring-password
next: lupa-password-ubuntu tpm-adalah face-unlock-ubuntu
---
Keyring adalah brankas password bawaan Ubuntu, dan kuncinya sama dengan password login lu. Jendela "Enter password to unlock your login keyring" muncul kalau lu masuk ke desktop tanpa mengetik password itu, atau kalau password login lu sudah diganti dan kunci brankasnya belum.

Chrome cuma kebetulan aplikasi pertama yang membutuhkannya. VS Code, Brave, Slack, dan Wi-Fi juga menyimpan rahasia di sana.

## Cari penyebabnya

| Cara lu login | Penyebab | Solusi |
| --- | --- | --- |
| Login otomatis | Nggak ada yang mengetik password | Matikan login otomatis |
| Sidik jari atau wajah | Sensor cuma menjawab ya, tanpa password | Ketik password sekali setelah laptop dinyalakan, atau simpan lewat TPM |
| Password biasa | Keyring masih memakai password lama | Samakan password keyring |

## Samakan password keyring

Ini solusi paling sering dibutuhkan setelah ganti password.

1. Install aplikasinya dengan `sudo apt install seahorse`, lalu buka **Passwords and Keys**. Di Ubuntu berbahasa Indonesia namanya *Sandi dan Kunci*.
2. Klik kanan **Login**, pilih **Change Password**.
3. Masukkan password lama, lalu password login lu yang sekarang dua kali.

Setelah itu keyring terbuka sendiri setiap kali lu login dengan password.

## Lupa password keyring yang lama

Isinya terenkripsi, jadi nggak bisa dibuka tanpa password itu. Lu bisa mulai dari keyring kosong:

```sh
mv ~/.local/share/keyrings/login.keyring ~/login.keyring.lama
```

Keluar lalu login lagi. Aplikasi akan meminta lu masuk ulang. Simpan file lamanya, siapa tahu lu ingat passwordnya nanti.

## Muncul "Choose password for new keyring"

Ubuntu mau membuat brankas baru. Isi dengan **password login lu**, sama persis. Kalau beda, lu akan ditanya terus setiap hari.

## Boleh dimatikan saja?

Banyak jawaban menyarankan ini:

```sh
google-chrome --password-store=basic
```

Memang jendelanya hilang. Tapi menurut dokumentasi Chromium, itu penyimpanan teks biasa tanpa enkripsi. Siapa pun yang mendapat file lu bisa membaca password yang tersimpan. Mengosongkan password keyring sama saja akibatnya, malah untuk semua aplikasi.

Lakukan itu cuma kalau disk lu terenkripsi dan laptopnya lu pakai sendiri.

## Login pakai wajah atau sidik jari

Cara yang paling simpel adalah mengetik password sekali setelah laptop dinyalakan. Setelah itu wajah atau sidik jari cukup sampai lu keluar.

Kalau mau tanpa mengetik sama sekali, password harus disimpan di tempat yang cuma bisa dibuka laptop lu. Sapa melakukannya dengan [chip TPM](/tpm-adalah) dan memakainya sekali saja di login pertama. Risikonya, administrator di laptop itu bisa membacanya, dan tanpa enkripsi disk pencuri juga mungkin bisa. [Halaman keamanan](/keamanan) menjelaskannya apa adanya.

## Pertanyaan

### Apakah jendela itu virus?

Bukan. Itu GNOME Keyring, bagian dari Ubuntu. Password yang lu ketik nggak dikirim ke Google.

### Kenapa password di Chrome hilang setelah keyring dihapus?

Kunci untuk membacanya ada di keyring lama. Kembalikan filenya, atau masuk ke Chrome Sync kalau lu memakainya.

## Sumber

- [GNOME Keyring dan PAM](https://wiki.gnome.org/Projects/GnomeKeyring/Pam), arsip wiki GNOME
- [Linux password storage](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/docs/linux/password_storage.md), dokumentasi Chromium
- [Pertanyaan soal login keyring](https://askubuntu.com/questions/918712/the-login-keyring-did-not-get-unlocked-when-you-logged-into-your-computer) di Ask Ubuntu
