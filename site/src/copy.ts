// Every sentence of the site. Text between backticks becomes code.

export const LANGS = ["id", "en"] as const;
export type Lang = (typeof LANGS)[number];
export const ROOT: Record<Lang, string> = { id: "/", en: "/en/" };

export const ORIGIN = "https://sapa.azvya.dev";
export const REPO = "https://github.com/azvyae/sapa";
export const DOWNLOAD = `${REPO}/releases/latest`;
export const REPORT = `${REPO}/issues/new?template=device.yml`;
export const AZVYA: Record<Lang, string> = { id: "https://azvya.dev/", en: "https://azvya.dev/en" };

const id = {
    title: "Sapa, face unlock Linux pakai kamera Windows Hello",
    description:
        "Login, buka layar terkunci, sudo, dan pasang aplikasi di Ubuntu dan Debian pakai wajah. Gratis, satu file .deb, untuk laptop dengan kamera inframerah Windows Hello.",
    skip: "Langsung ke isi",
    menu: "Menu",
    nav: { how: "Cara kerja", devices: "Laptop", install: "Pasang", safety: "Keamanan" },
    other: "English",
    h1: "Buka laptop Linux lu pakai wajah",
    lead: "Sapa menyalakan kamera inframerah Windows Hello di laptop lu, lalu memakainya buat login, buka layar terkunci, sudo, dan pasang aplikasi. Di ruangan gelap juga jalan.",
    download: "Unduh .deb",
    report: "Laporkan laptop lu",
    needs: "Gratis dan open source. Untuk Ubuntu 24.04 atau Debian 13 ke atas, prosesor Intel atau AMD 64-bit.",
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
        ["Pasang aplikasi", "App Center, snap, dan perubahan pengaturan sistem."],
        ["Keyring", "Chrome nggak minta password lagi setelah lu login pakai wajah."],
    ],
    whereNote:
        "Password lu tetap berlaku. Kalau wajah nggak dikenali atau kameranya bermasalah, kolom password biasa muncul.",
    howTitle: "Lampunya dinyalakan ulang di setiap scan",
    howText:
        "Kamera Windows Hello melupakan setelan lampu inframerah begitu ditutup. Itu sebabnya face unlock di Linux sering berhenti jalan setelah restart. Sapa menyetelnya setiap kali lu mau masuk, lalu mengecek dari gambarnya apakah lampunya benar nyala.",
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
            "Sapa bekerja sebagai service sistem, jadi sudah siap di layar login. Secure Boot tetap menyala dan nggak ada modul kernel yang dipasang.",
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
        "Laporkan di GitHub supaya masuk daftar ini dan orang lain tahu sebelum memasang. Kalau nggak jalan, laporkan juga, karena itu yang membantu gw memperbaikinya.",
    askStep: "Jalankan perintah ini di terminal, lalu tempel hasilnya di formulir.",
    askNote: "Butuh akun GitHub. Hasilnya berisi model laptop, versi kernel, dan daftar kamera.",
    askButton: "Isi laporan di GitHub",
    installTitle: "Pasang dalam tiga langkah",
    steps: [
        ["Unduh", "Ambil file `.deb` terbaru dari halaman rilis di GitHub."],
        ["Klik dua kali", "App Center akan memasangnya. Lewat terminal juga bisa."],
        ["Buka Sapa", "Aplikasinya mencari kamera, mengenali wajah lu, lalu mengetesnya."],
    ],
    installNote:
        "Login lu baru berubah setelah lu menyalakan face unlock di aplikasinya. Untuk menghapus semuanya, jalankan `sudo apt purge sapa`.",
    shot: "Tiga layar aplikasi Sapa: halaman awal, pengenalan wajah, dan pengaturan",
    shotNote: "Foto di aplikasi: Eileen Collins, NASA.",
    copy: "Salin",
    copied: "Tersalin",
    safetyTitle: "Baca dulu sebelum lu andalkan",
    safety: [
        ["Password kuat tetap lebih aman", "Face unlock dibuat supaya praktis. Orang yang sangat mirip lu mungkin bisa lolos."],
        ["Foto dan layar HP belum dites", "Sapa dibuat untuk menolak wajah di layar, karena layar nggak memantulkan lampu inframerah. Foto cetak, topeng, dan layar belum pernah dicoba langsung."],
        ["Program lu bisa ikut minta hak admin", "Program yang lu jalankan bisa meminta hak administrator selagi lu duduk di depan laptop. Lu bisa mematikannya di aplikasi. Akun lain dan login lewat SSH selalu ditolak."],
        ["Enkripsi disk lu", "Password untuk keyring dikunci dengan chip TPM dan cuma dipakai di login pertama. Tanpa enkripsi disk, orang yang mencuri laptop lu masih bisa mengambilnya."],
        ["Semua tetap di laptop lu", "Nggak ada gambar yang disimpan atau dikirim. Yang disimpan cuma angka ciri wajah lu."],
    ],
    license: "Lisensi MIT",
    by: "Dibuat oleh Azvya Erstevan",
    source: "Kode di GitHub",
    lostTitle: "Halamannya nggak ada",
    lostText: "Alamatnya mungkin salah ketik atau sudah berubah.",
    home: "Kembali ke beranda",
};

const en: typeof id = {
    title: "Sapa, face unlock for Linux with Windows Hello cameras",
    description:
        "Log in, unlock the screen, use sudo and install apps on Ubuntu and Debian with your face. Free, one .deb file, for laptops with a Windows Hello infrared camera.",
    skip: "Skip to content",
    menu: "Menu",
    nav: { how: "How it works", devices: "Laptops", install: "Install", safety: "Safety" },
    other: "Bahasa Indonesia",
    h1: "Unlock your Linux laptop with your face",
    lead: "Sapa switches on the Windows Hello infrared camera in your laptop and uses it to log in, unlock the screen, run sudo and install apps. It works in the dark too.",
    download: "Download .deb",
    report: "Report your laptop",
    needs: "Free and open source. For Ubuntu 24.04 or Debian 13 and newer on 64-bit Intel or AMD.",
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
    howTitle: "The light is switched on again for every scan",
    howText:
        "Windows Hello cameras forget their infrared light setting as soon as they close. That is why face unlock on Linux often stops working after a restart. Sapa sets it each time you want in, then checks in the picture that the light is really on.",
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
    installTitle: "Install it in three steps",
    steps: [
        ["Download", "Get the latest `.deb` file from the release page on GitHub."],
        ["Double-click", "App Center installs it. The terminal works as well."],
        ["Open Sapa", "The app finds the camera, learns your face and tests it."],
    ],
    installNote:
        "Your login only changes once you switch face unlock on in the app. To remove everything, run `sudo apt purge sapa`.",
    shot: "Three screens of the Sapa app: the start page, learning a face, and settings",
    shotNote: "Photo in the app: Eileen Collins, NASA.",
    copy: "Copy",
    copied: "Copied",
    safetyTitle: "Read this before you rely on it",
    safety: [
        ["A strong password is still safer", "Face unlock is there for convenience. Someone who looks very much like you might get in."],
        ["Photos and phone screens are untested", "Sapa is built to refuse faces on screens, because screens do not reflect the infrared light. Printed photos, masks and screens have not been tried for real."],
        ["Your programs can ask for admin rights", "A program you run can request administrator rights while you sit in front of the laptop. You can turn that off in the app. Other accounts and SSH logins are always refused."],
        ["Encrypt your disk", "The keyring password is locked with the TPM chip and used only at the first login. Without disk encryption, someone who steals the laptop can still get at it."],
        ["Everything stays on your laptop", "No picture is saved or sent. Only numbers describing your face are stored."],
    ],
    license: "MIT license",
    by: "Made by Azvya Erstevan",
    source: "Code on GitHub",
    lostTitle: "This page does not exist",
    lostText: "The address may be mistyped or may have changed.",
    home: "Back to the home page",
};

export const COPY = { id, en };
