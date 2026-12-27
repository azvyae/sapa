## Setelah terpasang

1. Buka **Sapa** dari menu aplikasi.
2. Aplikasinya mencari kamera inframerah dan menyalakan lampunya.
3. Lihat ke kamera sampai wajah lu selesai dipelajari, lalu coba tesnya.
4. Kalau mau Chrome dan aplikasi lain nggak minta password, simpan password login lu untuk keyring.
5. Nyalakan face unlock. Baru di sini login lu berubah.

Lebih suka terminal? Urutannya `sudo sapa scan`, `sudo sapa add`, `sudo sapa test`, lalu `sudo sapa on`.

## Yang dibutuhkan

- Laptop dengan kamera inframerah Windows Hello yang tersambung lewat USB. Cek di [daftar laptop](/laptop).
- Prosesor Intel atau AMD 64-bit.
- Ubuntu 24.04, Debian 13, Fedora 44, atau Red Hat Enterprise Linux 10, atau yang lebih baru. Arch Linux juga bisa.

Untuk Fedora, Red Hat, dan Arch, login, `sudo`, jendela hak admin, dan keyring sudah kami tes, tapi belum dengan kamera sungguhan. Kalau lu mencobanya, [ceritakan hasilnya](https://github.com/azvyae/sapa/issues/new?template=device.yml).

## Periksa unduhan lu

Setiap rilis punya bukti bahwa GitHub membuatnya dari kode yang terbuka. Dengan alat `gh`:

```sh
gh attestation verify sapa_*_amd64.deb --repo azvyae/sapa
```

Di Fedora dan Arch, ganti nama filenya dengan paket yang lu unduh. File `.rpm` nggak punya tanda tangan GPG, dan `dnf` akan memberi tahu soal itu.

## Memperbarui

Unduh versi baru, lalu pasang dengan perintah yang sama. Wajah, password, dan pengaturan lu tetap ada. Kabar versi baru bisa diikuti lewat tombol *Watch* di [GitHub](https://github.com/azvyae/sapa).

## Mematikan atau menghapus

Matikan sementara:

```sh
sudo sapa off
```

Hapus dari Ubuntu atau Debian:

```sh
sudo apt purge sapa
```

Hapus dari Fedora atau Red Hat:

```sh
sudo dnf remove sapa
```

Hapus dari Arch:

```sh
sudo pacman -R sapa
```

Pengaturan login lu kembali seperti semula. Data wajah dan password yang tersimpan ikut dihapus.

## Kalau nggak jalan

Password lu selalu bisa dipakai, jadi lu nggak akan terkunci di luar. Lihat catatannya dengan perintah ini, lalu [kirim laporan](https://github.com/azvyae/sapa/issues/new?template=device.yml):

```sh
journalctl -u sapa -n 50
```

Kalau memakai Ubuntu, [panduan face unlock di Ubuntu](/face-unlock-ubuntu) membahas masalah yang sering muncul.
