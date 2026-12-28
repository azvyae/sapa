---
title: Cara cek kamera IR laptop di Linux dan Windows
h1: Cara cek kamera IR laptop
label: Cek kamera IR laptop
description: Kamera IR adalah sensor inframerah untuk Windows Hello. Cari tahu dalam lima menit apakah laptop lu punya, nomor videonya, dan apakah lampunya menyala.
pair: ir-camera-linux
next: windows-hello-di-linux face-unlock-ubuntu apakah-face-unlock-aman
---
Kamera IR adalah kamera kedua di laptop yang melihat cahaya inframerah, dan dipakai Windows Hello buat mengenali wajah dalam gelap. Di Linux, jalankan `v4l2-ctl --list-devices`. Di Windows, buka Pengaturan, Akun, Opsi masuk.

## Cek dari Windows

Buka **Pengaturan**, **Akun**, **Opsi masuk**, lalu lihat bagian pengenalan wajah. Kalau tertulis bahwa kamera yang kompatibel nggak ditemukan, laptop lu nggak punya kamera IR atau drivernya belum ter-install.

Lu juga bisa membuka Device Manager. Di bagian kamera, biasanya ada dua nama, salah satunya memuat kata *IR*.

## Cek dari Linux

### Lihat daftar kameranya

```sh
sudo apt install v4l-utils     # Fedora: sudo dnf install v4l-utils
v4l2-ctl --list-devices
```

Laptop dengan Windows Hello biasanya menampilkan dua kamera, kadang dengan nama yang sama persis:

```
Integrated Camera: Integrated C (usb-0000:00:14.0-6):
        /dev/video0
        /dev/video1
        /dev/video2
        /dev/video3
```

### Cari yang abu-abu

```sh
v4l2-ctl -d /dev/video2 --list-formats-ext
```

- `MJPG` dan `YUYV` dengan ukuran seperti 1920x1080 adalah kamera berwarna.
- `GREY` dengan ukuran kecil, sering kali 640x360 atau 640x480, adalah kamera IR.
- Daftar kosong berarti perangkat bantu tanpa gambar. Lewati saja.

### Lihat gambarnya

```sh
ffplay /dev/video2
```

Tekan `q` untuk keluar. Kalau gambarnya gelap dan wajah lu cuma samar, kameranya jalan tapi lampunya mati. Kalau terang, atau bergantian terang dan gelap, lampunya menyala. Kedipannya memang disengaja, karena dari bedanya komputer tahu mana wajah asli dan mana layar.

<!-- frames -->

Lampunya sering terlihat sebagai titik merah redup di samping lensa, paling jelas di ruangan gelap.

### Cek kontrol Windows Hello

Kamera yang dibuat untuk Windows Hello punya kontrol standar buat lampunya. Sapa punya perintah yang memeriksanya tanpa mengubah apa pun:

```sh
sapa report
```

Baris yang memuat `Windows Hello control` berarti lampunya bisa dinyalakan dengan cara resmi. Bandingkan juga dengan [daftar laptop](/laptop).

## Laptop apa yang biasanya punya?

Seri bisnis dan kelas atas lebih sering punya, misalnya ThinkPad, ThinkBook, Yoga, Latitude, Precision, EliteBook, dan Zenbook. Tapi satu model bisa dijual dengan atau tanpa kamera IR. Pastikan di lembar spesifikasi varian yang mau lu beli, cari tulisan *IR camera* atau *Windows Hello*.

Lampu kecil di samping webcam saja belum membuktikan apa-apa. Lampu putih atau hijau cuma tanda kamera sedang dipakai.

## Kalau nggak ketemu

- **Tersambung lewat MIPI.** Microsoft Surface dan sebagian laptop tipis nggak memakai USB. Cek dengan `v4l2-ctl --list-devices | grep -i ipu`. Aplikasi face unlock untuk kamera USB nggak bisa memakainya.
- **Dimatikan.** Cek penutup geser, tombol kamera, dan pengaturan kamera di BIOS.
- **Memang nggak ada.** Webcam USB dengan Windows Hello bisa jadi jalan keluar. NexiGo HelloCam N930W ada di daftar kami dengan status dilaporkan jalan.

## Kenapa nomor videonya berubah?

`/dev/video2` dibagikan sesuai urutan kamera muncul, jadi bisa bergeser setelah restart atau saat lu mencolokkan webcam. Kalau sebuah aplikasi meminta alamat kamera, pakai yang ada di `/dev/v4l/by-path/`, karena alamat itu mengikuti colokannya.

## Sumber

- [Kontrol kamera Windows Hello](https://learn.microsoft.com/windows-hardware/drivers/stream/uvc-extensions-1-5), Microsoft
- [linux-enable-ir-emitter](https://github.com/EmixamPP/linux-enable-ir-emitter), soal beda kamera USB dan IPU
- [Howdy di Arch Wiki](https://wiki.archlinux.org/title/Howdy)
