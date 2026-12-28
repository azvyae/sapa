---
title: Cara install file .deb di Ubuntu, plus solusi errornya
h1: Cara install file .deb di Ubuntu
label: Install file .deb
description: Install file .deb di Ubuntu lewat klik dua kali atau apt, cek dulu apakah filenya aman, dan atasi error dependensi atau arsitektur yang salah.
next: face-unlock-ubuntu sudo-tanpa-password lupa-password-ubuntu
---
Cara paling aman memasang file `.deb` adalah `sudo apt install ./namafile.deb` dari folder tempat file itu berada. `apt` ikut memasang semua yang dibutuhkan. Klik dua kali juga bisa di Ubuntu versi baru.

## Lewat terminal

```sh
cd ~/Downloads
sudo apt install ./namafile.deb
```

Tanda `./` wajib ada. Tanpa itu, `apt` mengira lu mencari paket di internet dan menjawab `Unable to locate package`. Ketik beberapa huruf pertama lalu tekan Tab supaya nama filenya terisi sendiri.

## Lewat klik dua kali

Buka folder unduhan dan klik dua kali filenya. App Center akan menampilkan isinya dan tombol untuk memasang. Kalau yang terbuka malah pengelola arsip, klik kanan filenya, pilih **Buka Dengan**, lalu App Center.

App Center akan memperingatkan bahwa paketnya dari pihak ketiga. Itu benar, dan memang perlu lu pikirkan sebentar.

## Sebelum memasang, cek dulu

File `.deb` berjalan sebagai administrator saat di-install, jadi bisa mengubah apa saja. Tiga hal ini cepat dicek.

1. **Dari mana asalnya?** Unduh dari situs pembuatnya atau halaman rilis di GitHub, jangan dari situs kumpulan unduhan.
2. **Apa isinya?**

```sh
dpkg-deb --info namafile.deb
dpkg-deb --contents namafile.deb
```

3. **Apakah filenya utuh?** Banyak proyek menulis kode SHA256. Bandingkan dengan milik lu:

```sh
sha256sum namafile.deb
```

Kalau proyeknya membuat bukti build di GitHub, lu bisa memeriksa asalnya langsung. Contohnya untuk Sapa:

```sh
gh attestation verify sapa_*_amd64.deb --repo azvyae/sapa
```

## Error yang sering muncul

### dependency problems - leaving unconfigured

Ini muncul kalau lu memakai `sudo dpkg -i`, karena `dpkg` nggak mengunduh kebutuhannya. Lengkapi dengan:

```sh
sudo apt --fix-broken install
```

### package architecture (arm64) does not match system (amd64)

Lu mengunduh file untuk prosesor lain. Laptop Intel dan AMD memakai `amd64`. Cek punya lu dengan `dpkg --print-architecture`.

### Depends: libc6 (>= 2.39) but 2.35 is to be installed

Paketnya dibuat untuk Ubuntu yang lebih baru. Cari versi yang cocok dengan sistem lu, atau perbarui Ubuntu. Jangan memasang `libc6` dari versi lain, karena hampir semua program bergantung padanya.

### Download is performed unsandboxed as root

Cuma pemberitahuan, dan paketnya tetap ter-install. Pesan ini muncul karena `apt` nggak boleh membaca folder pribadi lu.

### Could not get lock /var/lib/dpkg/lock-frontend

Ada pembaruan lain yang sedang jalan. Tunggu beberapa menit. Jangan menghapus file kuncinya, karena itu bisa merusak daftar paket.

## Cara menghapusnya

Yang dipakai adalah nama paket, bukan nama file:

```sh
dpkg-deb --field namafile.deb Package
sudo apt remove namapaket
```

Pakai `sudo apt purge namapaket` kalau pengaturannya mau ikut dihapus.

## Bagaimana dengan pembaruan?

File `.deb` yang berdiri sendiri nggak diperbarui bersama Ubuntu. Sebagian aplikasi, misalnya Chrome, menambahkan sumbernya sendiri saat di-install, jadi ikut diperbarui. Untuk yang lain, unduh versi baru dan install dengan cara yang sama. Pengaturan lama biasanya tetap ada.

## Pertanyaan

### Pilih .deb, snap, atau Flatpak?

Snap dan Flatpak berjalan di ruang terbatas dan diperbarui sendiri. `.deb` cocok buat program yang harus menyatu dengan sistem, seperti driver atau aplikasi login. Karena itu [face unlock untuk Ubuntu](/face-unlock-ubuntu) juga berupa `.deb`.

### Bisa dipakai di Fedora?

Nggak. Fedora dan Red Hat memakai `.rpm`, dengan perintah `sudo dnf install ./namafile.rpm`.

## Sumber

- [How to install a .deb file using the terminal](https://askubuntu.com/questions/335752/how-to-install-deb-file-in-ubuntu-using-terminal), Ask Ubuntu
- Manual `apt(8)` dan `dpkg(1)` di Ubuntu
