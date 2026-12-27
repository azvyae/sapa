---
title: TPM adalah chip keamanan laptop: fungsi dan cara ceknya
h1: TPM adalah apa, dan buat apa di laptop?
label: TPM adalah
description: TPM adalah chip yang menyimpan kunci rahasia laptop. Kenali fungsinya di Windows dan Linux, cara cek TPM 2.0, dan apa yang nggak bisa dilindunginya.
next: lupa-password-ubuntu keyring-ubuntu windows-hello-di-linux
---
TPM adalah singkatan dari Trusted Platform Module, yaitu chip kecil di laptop yang membuat dan menjaga kunci rahasia. Kunci itu nggak pernah keluar dari chipnya dalam bentuk yang bisa dibaca. Windows memakainya buat BitLocker dan Windows Hello, dan Linux juga bisa memakainya.

## Cara kerjanya

Bayangkan brankas yang dilas ke dalam satu laptop. Program boleh menitipkan rahasia, dan yang didapat kembali adalah paket terkunci. Paket itu cuma bisa dibuka lagi oleh chip yang sama. Kalau disknya dipindah ke laptop lain, paketnya nggak berguna.

TPM juga mencatat apa saja yang dijalankan waktu laptop menyala. Sebuah kunci bisa diatur supaya cuma terbuka kalau catatannya sama seperti biasanya. Karena itu, disk yang dikunci dengan TPM kadang meminta recovery key setelah BIOS diperbarui.

## Cek TPM di laptop lu

### Di Linux

```sh
cat /sys/class/tpm/tpm0/tpm_version_major
systemd-creds has-tpm2
```

Angka `2` berarti TPM 2.0. Kalau filenya nggak ada, chipnya nggak ada atau dimatikan di BIOS.

### Di Windows

Tekan `Win+R`, ketik `tpm.msc`, lalu lihat versi spesifikasinya. Windows 11 mewajibkan versi 2.0.

### Nggak ketemu?

Buka BIOS dan cari *Intel PTT*, *AMD fTPM*, atau *Security Device*. Banyak laptop punya TPM di dalam prosesornya, tapi pengaturannya mati.

## Dipakai buat apa di Linux?

| Kegunaan | Penjelasan |
| --- | --- |
| Enkripsi disk | Ubuntu dan Fedora bisa membuka disk lewat TPM, dengan atau tanpa PIN |
| Password tersimpan | `systemd-creds` mengunci rahasia supaya cuma laptop itu yang bisa membukanya |
| Kunci SSH | Kuncinya dibuat di dalam chip dan nggak bisa disalin |
| Membuka keyring | Aplikasi face unlock bisa memberikan password ke keyring saat login |

Yang terakhir dipakai Sapa. Login pakai wajah nggak menghasilkan password, padahal [keyring Ubuntu](/keyring-ubuntu) membutuhkannya. Kalau lu mengizinkan, Sapa mengunci password lu dengan TPM ditambah satu kunci di disk, lalu memakainya cuma di login pertama.

## Yang nggak bisa dilindungi TPM

- **Laptop yang sudah terbuka.** Begitu lu login, program yang lu jalankan melihat hal yang sama dengan lu.
- **Administrator.** Yang punya hak admin bisa meminta TPM membuka paket yang disimpan untuk laptop itu.
- **Laptop yang dicuri utuh.** Kalau disk terbuka sendiri tanpa PIN, malingnya ikut sampai ke layar login. Tambahkan PIN atau passphrase buat laptop yang sering lu bawa.
- **Lupa recovery key.** Kalau TPM direset dan kuncinya hilang, datanya ikut hilang.

## Boleh direset?

Jangan, kecuali lu tahu apa saja yang memakainya. Tombol *Clear TPM* di BIOS menghapus semua kunci. BitLocker akan meminta recovery key, PIN Windows Hello harus dibuat ulang, dan paket yang dikunci di Linux nggak bisa dibuka lagi. Cadangkan recovery key dulu.

## TPM dan Secure Boot itu sama?

Beda. Secure Boot menolak program boot yang nggak ditandatangani. TPM mencatat apa yang berjalan dan menjaga kunci. Keduanya sering dipakai bersama, tapi masing-masing bisa menyala sendiri. Ubuntu dan Fedora jalan dengan dua-duanya menyala.

## Pertanyaan

### Laptop tanpa TPM bisa pakai Linux?

Bisa. Linux nggak mewajibkannya. Lu cuma kehilangan fitur di tabel tadi. Sapa juga jalan tanpa TPM, hanya saja password yang disimpan untuk keyring terlindungi lebih lemah, dan aplikasinya memberi tahu.

### TPM bikin laptop lambat?

Nggak terasa. Chip ini cuma mengurus kunci, sedangkan enkripsi datanya dikerjakan prosesor.

## Sumber

- [Trusted Platform Module overview](https://learn.microsoft.com/en-us/windows/security/hardware-security/tpm/trusted-platform-module-overview), Microsoft
- [Hardware-backed disk encryption](https://documentation.ubuntu.com/desktop/en/latest/explanation/hardware-backed-disk-encryption/), dokumentasi Ubuntu
- [systemd-creds](https://www.freedesktop.org/software/systemd/man/latest/systemd-creds.html), dokumentasi systemd
