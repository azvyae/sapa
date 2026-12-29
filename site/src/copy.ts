// Every sentence of the site. Text between backticks becomes code.

const id = {
    pages: {
        home: {
            title: "Sapa, face unlock Linux pakai kamera Windows Hello",
            description:
                "Login, buka layar terkunci, sudo, dan install aplikasi di Ubuntu, Debian, Fedora, dan Arch pakai wajah. Gratis, untuk laptop berkamera Windows Hello.",
        },
        how: {
            title: "Cara kerja Sapa: dari lampu inframerah sampai login",
            description:
                "Lihat yang terjadi dalam satu scan wajah di Linux: lampu inframerah dinyalakan, frame dibandingkan, dan siapa saja yang permintaannya ditolak.",
        },
        laptops: {
            title: "Laptop yang didukung Sapa untuk face unlock Linux",
            description:
                "Cari model laptop atau webcam lu di daftar kamera Windows Hello yang jalan di Linux, cek statusnya, lalu laporkan hasil di laptop lu sendiri.",
        },
        install: {
            title: "Unduh Sapa untuk Ubuntu, Debian, Fedora, Red Hat, dan Arch",
            description:
                "Unduh paket .deb, .rpm, atau Arch, jalankan satu perintah, lalu kenalkan wajah lu. Ada juga cara memeriksa unduhan, memperbarui, dan menghapusnya.",
        },
        safety: {
            title: "Keamanan Sapa: yang dijaga dan yang belum dites",
            description:
                "Baca sebelum memakai face unlock: siapa yang bisa lolos, di mana data wajah dan password lu disimpan, dan apa yang belum pernah kami uji.",
        },
        guides: {
            title: "Panduan face unlock, keyring, dan login Linux",
            description:
                "Sepuluh panduan bahasa Indonesia soal login di Linux: kamera IR, face unlock Ubuntu, keyring, sudo, sidik jari, TPM, dan lupa password.",
        },
    },
    skip: "Langsung ke isi",
    menu: "Menu",
    nav: { how: "Cara kerja", laptops: "Laptop", install: "Unduh", safety: "Keamanan", guides: "Panduan" },
    language: "Bahasa",
    kofi: "Traktir kopi",
    kofiLong: "Traktir gw kopi di Ko-fi",
    h1: "Buka laptop Linux lu pakai wajah",
    lead: "Sapa menyalakan kamera inframerah Windows Hello di laptop lu, lalu memakainya buat login, buka layar terkunci, sudo, dan install aplikasi. Di ruangan gelap juga jalan.",
    download: "Unduh Sapa",
    check: "Cek laptop lu",
    report: "Laporkan laptop lu",
    needs: "Gratis dan open source. Untuk Ubuntu, Debian, Fedora, Red Hat, dan Arch di prosesor Intel atau AMD 64-bit.",
    off: "Lampu mati",
    on: "Lampu nyala",
    hello: "Halo, Budi",
    hint: "Gerakkan lampunya",
    picture:
        "Ilustrasi orang berkacamata melambai di ruangan gelap. Lingkaran cahaya inframerah menerangi wajahnya, dan Sapa mengenalinya.",
    whereTitle: "Tinggal lihat kamera di semua prompt password",
    where: [
        ["Login pertama", "Setelah laptop dinyalakan, pilih nama lu lalu lihat kamera."],
        ["Layar terkunci", "Tekan tombol apa saja, dan layar kebuka begitu wajah lu dikenali."],
        ["sudo", "Di terminal, tanpa mengetik password."],
        ["Install aplikasi", "App Center, snap, dan perubahan pengaturan sistem."],
        ["Keyring", "Chrome nggak minta password lagi setelah lu login pakai wajah."],
    ],
    whereNote:
        "Password lu tetap berlaku. Kalau wajah nggak dikenali atau kameranya bermasalah, kolom password biasa muncul.",
    pause: "Jeda",
    play: "Putar",
    more: { how: "Lihat cara kerjanya", install: "Petunjuk lengkap", safety: "Baca soal keamanannya", guides: "Semua panduan", laptops: "Lihat daftar laptop" },
    howPage: "Cara kerja Sapa",
    howTitle: "Lampunya dinyalakan ulang di setiap scan",
    howText:
        "Kamera butuh lampu inframerah buat melihat wajah lu. Windows menyalakannya, Linux nggak. Kalau lu nyalakan sendiri, banyak kamera mengembalikannya ke mati begitu ditutup, jadi face unlock berhenti jalan setelah restart. Sapa menyalakannya sebelum setiap scan, lalu mengecek dari gambarnya apakah benar nyala.",
    chartTitle: "Kecerahan 24 frame pertama setelah kamera dibuka",
    chartNote:
        "Direkam di Lenovo Yoga Pro 7 14IRH8, dalam skala 0 sampai 255. Lampunya kedip, jadi frame terang dan gelap bergantian. Sapa mengenali wajah dari frame yang terang.",
    frame: "Frame",
    level: "kecerahan",
    drag: "Geser untuk melihat tiap frame",
    facts: [
        [
            "Kameranya nggak tertukar",
            "Nomor `/dev/video` bisa bergeser setelah restart atau saat lu mencolokkan webcam. Sapa mengenali kamera bawaan dari ID USB dan letaknya di dalam laptop, jadi tiruan yang dicolokkan ditolak.",
        ],
        [
            "Hanya perintah resmi",
            "Menebak perintah kamera pernah menghapus firmware kamera di laptop orang. Sapa cuma menulis satu kontrol yang didokumentasikan Microsoft.",
        ],
        [
            "Jalan sebelum login",
            "Sapa bekerja sebagai service sistem, jadi sudah siap di layar login. Secure Boot tetap menyala dan nggak ada modul kernel yang ditambahkan.",
        ],
    ],
    devicesTitle: "Cek laptop lu",
    devicesText:
        "Sapa baru dites langsung di satu laptop. Untuk yang berstatus dilaporkan, pemiliknya menulis bahwa setelan yang sama menyalakan lampu kamera mereka lewat alat lain.",
    search: "Cari merek atau model",
    none: "Belum ada di daftar. Kalau kameranya dibuat untuk Windows Hello dan tersambung lewat USB, kemungkinan besar jalan.",
    cols: { device: "Laptop atau kamera", camera: "ID kamera", status: "Status", source: "Sumber" },
    status: { tested: "Dites dengan Sapa", reported: "Dilaporkan jalan", unknown: "Belum diketahui", problem: "Bermasalah" },
    issue: "Laporan",
    ask: "Laptop lu jalan?",
    askText:
        "Laporkan di GitHub supaya masuk daftar ini dan orang lain tahu sebelum mencobanya. Kalau nggak jalan, laporkan juga, karena itu yang membantu gw memperbaikinya.",
    askStep: "Jalankan perintah ini di terminal, lalu tempel hasilnya di formulir.",
    askNote: "Butuh akun GitHub. Hasilnya berisi model laptop, versi kernel, dan daftar kamera.",
    askButton: "Isi laporan di GitHub",
    installTitle: "Unduh, lalu jalankan satu perintah",
    installText: "Ambil filenya dari halaman rilis, lalu jalankan perintah ini di folder unduhan. Setelah itu buka Sapa di menu aplikasi, dan ikuti langkahnya.",
    systems: [
        { name: "Ubuntu dan Debian", from: "Ubuntu 24.04 atau Debian 13 ke atas", file: "Unduh .deb", command: "sudo apt install ./sapa_*_amd64.deb" },
        { name: "Fedora dan Red Hat", from: "Fedora 44 ke atas, RHEL 10, AlmaLinux 10, Rocky Linux 10", file: "Unduh .rpm", command: "sudo dnf install ./sapa-*.x86_64.rpm" },
        { name: "Arch Linux", from: "Arch, dan turunannya yang memakai file login bawaan Arch", file: "Unduh paket Arch", command: "sudo pacman -U sapa-*-x86_64.pkg.tar.zst" },
    ],
    installNote: "Login lu baru berubah setelah lu menyalakan face unlock di aplikasinya.",
    shot: "Tiga layar aplikasi Sapa: halaman awal, pengenalan wajah, dan pengaturan",
    shotNote: "Foto di aplikasi: Eileen Collins, NASA.",
    guidesTitle: "Panduan login di Linux",
    guidesText: "Jawaban buat masalah yang paling sering ditanyakan orang soal wajah, sidik jari, keyring, dan sudo.",
    contents: "Isi panduan",
    next: "Baca juga",
    written: "Ditulis oleh",
    updated: "Diperbarui",
    tryTitle: "Punya laptop dengan kamera Windows Hello?",
    tryText: "Sapa gratis, dan login lu belum berubah sebelum lu nyalakan.",
    copy: "Salin",
    copied: "Tersalin",
    safetyTitle: "Baca dulu sebelum lu andalkan",
    safetyLead: "Face unlock itu soal kepraktisan. Ini yang bisa dan nggak bisa dijaga Sapa, termasuk yang belum pernah kami uji.",
    safety: [
        ["Password kuat tetap lebih aman", "Face unlock dibuat supaya praktis. Orang yang sangat mirip lu mungkin bisa lolos."],
        ["Foto dan layar HP belum dites", "Sapa dibuat untuk menolak wajah di layar, karena layar nggak memantulkan lampu inframerah. Foto cetak, topeng, dan layar belum pernah dicoba langsung."],
        ["Agent AI dan skrip harus izin dulu", "Kalau program meminta hak administrator, muncul jendela berisi siapa yang minta dan perintahnya. Wajah lu baru dicek setelah lu menggeser slidernya. Akun lain dan login lewat SSH selalu ditolak."],
        ["Enkripsi disk lu", "Password untuk keyring dikunci dengan chip TPM dan cuma dipakai di login pertama. Tanpa enkripsi disk, orang yang mencuri laptop lu masih bisa mengambilnya."],
        ["Semua tetap di laptop lu", "Nggak ada gambar yang disimpan atau dikirim. Yang disimpan cuma angka ciri wajah lu."],
    ],
    foot: { site: "Sapa", guides: "Panduan", project: "Proyek", license: "Lisensi MIT", security: "Lapor celah keamanan", changes: "Riwayat perubahan" },
    by: "Dibuat oleh Azvya Erstevan",
    source: "Kode di GitHub",
    lostTitle: "Halamannya nggak ada",
    lostText: "Alamatnya mungkin salah ketik atau sudah berubah.",
    lostAbout: "Halaman ini nggak ada di situs Sapa. Mulai lagi dari beranda.",
    home: "Kembali ke beranda",
};

const en: typeof id = {
    pages: {
        home: {
            title: "Sapa, face unlock for Linux with Windows Hello cameras",
            description:
                "Log in, unlock the screen, use sudo and install apps on Ubuntu, Debian, Fedora and Arch with your face. Free, for laptops with a Windows Hello camera.",
        },
        how: {
            title: "How Sapa works: from infrared light to login on Linux",
            description:
                "Follow one face scan on Linux: how the infrared light is switched on, how frames are compared, and whose requests get refused without a look.",
        },
        laptops: {
            title: "Laptops that work with Sapa face unlock on Linux",
            description:
                "Search your laptop or webcam in the list of Windows Hello cameras known to work on Linux, see its status, and report how yours turned out.",
        },
        install: {
            title: "Install Sapa on Ubuntu, Debian, Fedora, Red Hat and Arch",
            description:
                "Download the .deb, .rpm or Arch package, run one command and let Sapa learn your face. Also: how to check the download, update it and remove it again.",
        },
        safety: {
            title: "Sapa security: what it protects and what is untested",
            description:
                "Read this before you use face unlock: who might get past it, where your face data and password are kept, and what we have never tried for real.",
        },
        guides: {
            title: "Guides to face unlock, keyrings and login on Linux",
            description:
                "Ten guides about logging in to Linux: infrared cameras, Howdy on Ubuntu, face unlock on Fedora, keyring messages, and sudo with a finger or face.",
        },
    },
    skip: "Skip to content",
    menu: "Menu",
    nav: { how: "How it works", laptops: "Laptops", install: "Install", safety: "Safety", guides: "Guides" },
    language: "Language",
    kofi: "Buy a coffee",
    kofiLong: "Buy me a coffee on Ko-fi",
    h1: "Unlock your Linux laptop with your face",
    lead: "Sapa switches on the Windows Hello infrared camera in your laptop and uses it to log in, unlock the screen, run sudo and install apps. It works in the dark too.",
    download: "Install Sapa",
    check: "Check your laptop",
    report: "Report your laptop",
    needs: "Free and open source. For Ubuntu, Debian, Fedora, Red Hat and Arch on 64-bit Intel or AMD.",
    off: "Light off",
    on: "Light on",
    hello: "Hello, Budi",
    hint: "Move the light",
    picture:
        "Drawing of a person with glasses waving in a dark room. A circle of infrared light falls on their face, and Sapa recognises them.",
    whereTitle: "Look at the camera wherever Linux asks for a password",
    where: [
        ["First login", "Choose your name after starting the laptop, then look at the camera."],
        ["Lock screen", "Press any key, and the screen opens once your face is recognised."],
        ["sudo", "In the terminal, without typing a password."],
        ["Installing apps", "App Center, snaps and changes to system settings."],
        ["Keyring", "Chrome stops asking for a password after you log in with your face."],
    ],
    whereNote:
        "Your password keeps working. If your face is not recognised or the camera fails, the usual password field appears.",
    pause: "Pause",
    play: "Play",
    more: { how: "See how it works", install: "Full instructions", safety: "Read about its limits", guides: "All guides", laptops: "See the list of laptops" },
    howPage: "How Sapa works",
    howTitle: "The light is switched on again for every scan",
    howText:
        "The camera needs an infrared light to see your face. Windows switches it on, Linux does not. If you switch it on yourself, many cameras reset it as soon as they close, so face unlock stops working after a restart. Sapa switches it on before every scan, then checks in the picture that it is really on.",
    chartTitle: "Brightness of the first 24 frames after the camera opens",
    chartNote:
        "Recorded on a Lenovo Yoga Pro 7 14IRH8, on a scale from 0 to 255. The light blinks, so bright and dark frames take turns. Sapa recognises faces in the bright ones.",
    frame: "Frame",
    level: "brightness",
    drag: "Drag to see each frame",
    facts: [
        [
            "The right camera every time",
            "`/dev/video` numbers can move after a restart or when you plug in a webcam. Sapa knows the built-in camera by its USB ID and its place inside the laptop, so a plugged-in copy is refused.",
        ],
        [
            "Official commands only",
            "Guessing camera commands has erased camera firmware on people's laptops. Sapa writes a single control that Microsoft documents.",
        ],
        [
            "Ready before you log in",
            "Sapa runs as a system service, so it is there on the login screen. Secure Boot stays on and no kernel module is installed.",
        ],
    ],
    devicesTitle: "Check your laptop",
    devicesText:
        "Sapa itself has been tested on one laptop so far. For the ones marked as reported, owners wrote that the same setting switched on their camera light through another tool.",
    search: "Search brand or model",
    none: "Not on the list yet. If the camera was made for Windows Hello and is connected over USB, it will probably work.",
    cols: { device: "Laptop or camera", camera: "Camera ID", status: "Status", source: "Source" },
    status: { tested: "Tested with Sapa", reported: "Reported to work", unknown: "Not known yet", problem: "Has problems" },
    issue: "Report",
    ask: "Does yours work?",
    askText:
        "Report it on GitHub, so it joins this list and others know before they install. If it does not work, please report that too, because it helps me fix it.",
    askStep: "Run this command in a terminal and paste the result into the form.",
    askNote: "You need a GitHub account. The result holds the laptop model, kernel version and list of cameras.",
    askButton: "Fill in the report on GitHub",
    installTitle: "Install it with one command",
    installText: "Download the file from the release page and install it from your downloads folder. Then open Sapa from the app menu and follow the steps.",
    systems: [
        { name: "Ubuntu and Debian", from: "Ubuntu 24.04 or Debian 13 and newer", file: "Download .deb", command: "sudo apt install ./sapa_*_amd64.deb" },
        { name: "Fedora and Red Hat", from: "Fedora 44 and newer, RHEL 10, AlmaLinux 10, Rocky Linux 10", file: "Download .rpm", command: "sudo dnf install ./sapa-*.x86_64.rpm" },
        { name: "Arch Linux", from: "Arch, and systems based on it that keep its login files", file: "Download for Arch", command: "sudo pacman -U sapa-*-x86_64.pkg.tar.zst" },
    ],
    installNote: "Your login only changes once you switch face unlock on in the app.",
    shot: "Three screens of the Sapa app: the start page, learning a face, and settings",
    shotNote: "Photo in the app: Eileen Collins, NASA.",
    guidesTitle: "Guides to logging in on Linux",
    guidesText: "Answers to what people ask most about faces, fingerprints, keyrings and sudo.",
    contents: "In this guide",
    next: "Read next",
    written: "Written by",
    updated: "Updated",
    tryTitle: "Does your laptop have a Windows Hello camera?",
    tryText: "Sapa is free, and installing it changes nothing about your login until you switch it on.",
    copy: "Copy",
    copied: "Copied",
    safetyTitle: "Read this before you rely on it",
    safetyLead: "Face unlock is there for convenience. This is what Sapa can and cannot protect, including what we have never tested.",
    safety: [
        ["A strong password is still safer", "Face unlock is there for convenience. Someone who looks very much like you might get in."],
        ["Photos and phone screens are untested", "Sapa is built to refuse faces on screens, because screens do not reflect the infrared light. Printed photos, masks and screens have not been tried for real."],
        ["AI agents and scripts have to ask", "When a program wants administrator rights, a window shows who asks and the command. Your face is checked only after you move the slider. Other accounts and SSH logins are always refused."],
        ["Encrypt your disk", "The keyring password is locked with the TPM chip and used only at the first login. Without disk encryption, someone who steals the laptop can still get at it."],
        ["Everything stays on your laptop", "No picture is saved or sent. Only numbers describing your face are stored."],
    ],
    foot: { site: "Sapa", guides: "Guides", project: "Project", license: "MIT license", security: "Report a security problem", changes: "Changelog" },
    by: "Made by Azvya Erstevan",
    source: "Code on GitHub",
    lostTitle: "This page does not exist",
    lostText: "The address may be mistyped or may have changed.",
    lostAbout: "This page is not on the Sapa website. Start again from the home page.",
    home: "Back to the home page",
};

export const COPY = { id, en };
