---
title: Apakah face unlock laptop aman? Foto, maling, dan sudo
h1: Apakah face unlock laptop aman?
label: Apakah face unlock aman?
description: Bisakah face unlock laptop dibobol foto, orang mirip, atau maling? Ini batasnya di Linux, dan lima pengaturan yang lebih penting daripada aplikasinya.
pair: is-face-unlock-safe
next: tpm-adalah sudo-tanpa-password windows-hello-di-linux
---
Face unlock laptop cukup aman buat menghadapi orang iseng yang membuka laptop lu di kafe. Buat menghadapi orang yang sengaja menyiapkan diri, password yang bagus tetap lebih kuat. Pembuat Howdy menulis hal yang sama di halaman mereka, dan Sapa juga begitu.

## Bisa dibobol pakai foto?

Jawabannya lebih tergantung kameranya daripada aplikasinya.

- **Webcam biasa:** foto yang bagus mungkin sudah cukup.
- **Kamera inframerah:** layar HP dan monitor gelap di inframerah, jadi wajah di layar nggak kelihatan. Foto cetak lebih susah ditolak, karena kertas memantulkan inframerah.
- **Kamera inframerah dengan lampu berkedip:** aplikasi bisa membandingkan gambar saat lampu menyala dan mati. Wajah asli ikut terang di setiap kedipan. Sapa memakai cara ini.

Foto cetak, layar, dan topeng belum pernah dicoba langsung ke Sapa, jadi kami nggak menjanjikan bahwa semuanya pasti gagal.

## Kalau wajahnya mirip?

Setiap sistem pasti meloloskan sebagian kecil orang asing. Microsoft mewajibkan kurang dari 1 dari 100.000 untuk Windows Hello. Di pengaturan bawaan Sapa, sekitar 1 dari sejuta perbandingan antar orang yang berbeda lolos, diukur dari 87 juta pasang foto publik.

Angka itu jangan dibaca berlebihan. Yang dipakai foto biasa, bukan gambar inframerah. Saudara kandung dan anak kembar juga beda cerita dengan orang asing yang dipilih acak.

## Bahaya yang jarang dibahas: program lu sendiri

Lu duduk di depan laptop seharian, jadi wajah lu selalu siap berkata ya. Program jahat bisa menjalankan `sudo`, dan wajah lu menyetujuinya sebelum lu sempat membaca apa pun.

Karena itu, Sapa cuma langsung mengecek wajah kalau lu sendiri yang mengetik perintahnya atau mengklik. Kalau yang minta program, muncul jendela berisi perintahnya, dan lu harus menggeser slider dulu. Lu juga bisa mematikan wajah untuk hak administrator dan tetap memakainya buat layar terkunci. Perbandingannya dengan cara lain ada di [sudo tanpa password](/sudo-tanpa-password).

## Kalau laptopnya dicuri?

Layar terkunci nggak melindungi isi disk. Maling bisa mencabut disknya atau menyalakan laptop dari USB, lalu membaca semuanya, apa pun cara login lu. Yang melindungi cuma enkripsi disk. Cek punya lu:

```sh
lsblk -o NAME,TYPE,MOUNTPOINT | grep crypt
```

Kalau nggak ada hasil, disk lu belum dienkripsi.

## Yang perlu dicek sebelum pilih aplikasi

| Pertanyaan | Kenapa penting |
| --- | --- |
| Wajib kamera inframerah? | Tanpa itu, foto mungkin cukup |
| Terkunci setelah beberapa kali gagal? | Kalau nggak, orang bisa mencoba terus |
| Tahu siapa yang meminta? | Login SSH nggak boleh meminjam wajah orang yang duduk di meja |
| Menyimpan foto lu? | Foto itu justru bahan terbaik buat menipunya |
| Password tetap bisa dipakai? | Harus bisa saat kameranya rusak |

Sapa mewajibkan inframerah, hanya menerima password setelah lima wajah salah, menolak SSH dan akun lain, serta menyimpan angka ciri wajah tanpa foto. Versi 0.1 pernah punya celah serius. Celah itu ditemukan lewat audit keamanan dan [diperbaiki di 1.0](https://github.com/azvyae/sapa/blob/main/CHANGELOG.md).

## Lima hal yang lebih penting daripada aplikasinya

1. Enkripsi disk.
2. Password yang panjang, karena itu tetap kunci utamanya.
3. Wajah dimatikan buat hak admin kalau lu sering memasang program dari sumber yang nggak jelas.
4. Layar cepat terkunci sendiri.
5. Face unlock dimatikan sebelum lu bepergian ke tempat di mana orang bisa memaksa lu melihat kamera.

## Sumber

- [Catatan keamanan Howdy](https://github.com/boltgolt/howdy#a-note-on-security)
- [Syarat biometrik Windows Hello](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/windows-hello-biometric-requirements), Microsoft
- [Catatan keamanan Sapa](https://github.com/azvyae/sapa#security-honestly)
