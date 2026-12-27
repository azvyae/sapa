---
title: Lupa password Ubuntu? Reset tanpa instal ulang
h1: Lupa password Ubuntu
label: Lupa password Ubuntu
description: Reset password Ubuntu yang lupa lewat recovery mode tanpa kehilangan file, lalu bereskan keyring dan face unlock yang masih memakai password lama.
next: keyring-ubuntu tpm-adalah apakah-face-unlock-aman
---
Password Ubuntu yang lupa bisa diganti lewat recovery mode tanpa kehilangan file. Lu butuh waktu sekitar sepuluh menit dan akses langsung ke laptopnya. Kalau disknya terenkripsi, lu juga harus tahu passphrase atau recovery key-nya.

## Kalau masih bisa masuk pakai wajah atau sidik jari

Lu tetap butuh password lama buat menggantinya sendiri. Tapi kalau wajah atau jari lu juga berlaku buat `sudo`, ini cukup:

```sh
sudo passwd $USER
```

Selesai. Lanjut ke bagian keyring di bawah.

## Reset lewat recovery mode

1. Nyalakan ulang laptop. Setelah logo merek muncul, tekan `Esc` beberapa kali sampai menu GRUB terbuka. Di laptop lama tanpa UEFI, tahan `Shift`.
2. Pilih **Advanced options for Ubuntu**.
3. Pilih baris teratas yang berakhiran **(recovery mode)**.
4. Di menu yang muncul, pilih **root**, lalu tekan Enter.
5. Buka disk supaya bisa ditulis:

```sh
mount -o remount,rw /
```

6. Kalau lupa nama akunnya juga, lihat daftarnya:

```sh
ls /home
```

7. Ganti passwordnya. Hurufnya nggak kelihatan saat diketik, dan itu normal:

```sh
passwd namalu
```

8. Nyalakan ulang dengan `reboot`.

Kalau yang muncul malah tulisan `grub>`, `Esc`-nya kebanyakan. Ketik `normal`, tekan Enter, lalu tekan `Esc` sekali lagi.

## Setelah itu: keyring masih memakai password lama

Begitu login, akan muncul jendela yang meminta password keyring. Password yang diganti lewat root nggak ikut mengganti kunci keyring, karena password lamanya nggak diketahui.

- **Kalau nanti ingat password lama**, masukkan di jendela itu, lalu samakan lewat aplikasi Passwords and Keys.
- **Kalau nggak ingat**, isinya nggak bisa dibuka lagi. Mulai dengan keyring baru:

```sh
mv ~/.local/share/keyrings/login.keyring ~/login.keyring.lama
```

Lu harus masuk ulang ke Chrome dan aplikasi lain. Cara lengkapnya ada di [keyring Ubuntu](/keyring-ubuntu).

Kalau lu memakai Sapa dan menyimpan password untuk keyring, login sekali dengan password baru. Sapa mencatat perubahannya sendiri.

## Kalau disknya terenkripsi

Password akun dan kunci disk adalah dua hal berbeda. Recovery mode baru bisa dibuka setelah disknya terbuka.

- **Enkripsi dengan passphrase:** masukkan passphrase itu dulu seperti biasa. Kalau itu juga lupa, datanya nggak bisa diselamatkan.
- **Enkripsi dengan TPM di Ubuntu baru:** siapkan recovery key yang diberikan waktu instalasi. Ubuntu bisa memintanya saat cara menyalakannya berubah.

## Kenapa semudah ini?

Siapa pun yang memegang laptop lu bisa melakukan langkah yang sama, dan membaca semua file lu. Password login cuma menjaga layar. Kalau lu baru sadar soal itu, enkripsi disk adalah langkah berikutnya. Penjelasannya ada di [TPM adalah](/tpm-adalah).

## Biar nggak terulang

- Simpan password di pengelola password di HP lu.
- Kalau sehari-hari login pakai wajah atau jari, tetap ketik password sesekali. Banyak orang lupa justru karena nggak pernah memakainya.
- Catat recovery key di kertas dan simpan di rumah, jangan di laptop yang sama.

## Pertanyaan

### File gw hilang nggak?

Nggak. Cuma password akunnya yang berubah.

### Bisa lewat USB Ubuntu?

Bisa. Nyalakan dari USB, buka disknya, lalu jalankan `passwd` lewat `chroot`. Recovery mode lebih singkat, jadi coba itu dulu.

### Ini jalan di Linux Mint?

Ya, langkahnya sama karena Mint memakai dasar Ubuntu.

## Sumber

- [Recovery mode](https://wiki.ubuntu.com/RecoveryMode), wiki Ubuntu
- [Enkripsi disk dengan TPM](https://documentation.ubuntu.com/desktop/en/latest/explanation/hardware-backed-disk-encryption/), dokumentasi Ubuntu
- [GNOME Keyring dan PAM](https://wiki.gnome.org/Projects/GnomeKeyring/Pam), arsip wiki GNOME
