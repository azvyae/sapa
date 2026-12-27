## Satu scan, dari awal sampai kebuka

1. Layar login, `sudo`, atau jendela hak admin bertanya ke modul login Sapa. Modul ini kecil, dan nggak pernah menyentuh kamera.
2. Modul itu meneruskan pertanyaannya ke service Sapa lewat soket lokal, beserta siapa yang bertanya.
3. Service memeriksa apakah orangnya memang duduk di depan laptop. Login SSH, akun lain, dan service sistem ditolak di sini, sebelum kamera menyala.
4. Kamera dibuka, dan lampu inframerahnya disetel ulang. Sapa melihat dari gambarnya apakah lampu itu benar menyala.
5. Wajah dicari di frame yang terang, lalu dibandingkan dengan frame gelap di sebelahnya. Layar HP atau monitor nggak ikut terang, jadi ditolak.
6. Dua frame berturut-turut harus cocok dengan wajah yang lu daftarkan. Baru setelah itu jawabannya ya.

Kalau salah satu langkah gagal, kolom password biasa muncul. Seluruh scan berhenti sendiri setelah lima detik.

## Kenapa kameranya dipegang service

Ubuntu, Debian, Fedora, dan Arch yang baru menjalankan jendela hak admin di ruang tertutup yang nggak bisa melihat kamera. Modul login yang membuka kamera sendiri akan gagal di situ. Di Fedora dan Red Hat, SELinux juga melarang layar login membuka kamera.

Sapa menyerahkan kamera ke satu service sistem. Programnya cuma boleh memakai kamera dan chip TPM, tanpa akses internet dan tanpa akses ke folder pribadi lu.

## Membuka keyring

Login pakai wajah nggak menghasilkan password, padahal keyring membutuhkannya. Kalau lu mengizinkan, Sapa menyimpan password login lu dalam keadaan terkunci oleh chip TPM dan satu kunci di disk. Password itu dipakai sekali, di login pertama setelah laptop dinyalakan. Selama lu masih login, service nggak akan memberikannya lagi.

Kalau password lu berubah, Sapa mencatat yang baru begitu lu login dengannya. Baca [keyring Ubuntu](/keyring-ubuntu) kalau lu mau tahu cara lainnya.

## Cara pengaturan login diubah

- **Ubuntu dan Debian** memakai `pam-auth-update`, alat bawaan mereka.
- **Fedora dan Red Hat** memakai `authselect`. Sapa membuat profil sendiri berdasarkan profil lu, dan mengembalikan yang lama saat dimatikan.
- **Arch** nggak punya alat seperti itu. Sapa menambahkan tiga baris ke `/etc/pam.d/system-auth`, dan mencabutnya lagi saat dimatikan, sampai filenya sama persis seperti semula.

File yang pernah lu ubah dengan tangan nggak ditimpa. Kodenya bisa dibaca di [GitHub](https://github.com/azvyae/sapa).
