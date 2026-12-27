// The drawings. Colours are CSS variables, so one drawing serves the dark and the lit room.

/** The room as the laptop's camera sees it. `--wave` turns the arm, `--blink` closes the eyes. */
export const ROOM = `<symbol id="room" viewBox="0 0 900 800" preserveAspectRatio="xMidYMid slice">
<path class="wall" d="M-300-200h1500v1200h-1500z"/>
<path class="wall2" d="M-300 640h1500v400h-1500z"/>
<g class="far">
<path class="pane" d="M40 60h210v300H40z"/>
<circle class="moon" cx="188" cy="136" r="34"/><circle class="pane" cx="204" cy="126" r="30"/>
<path class="line" d="M145 60v300M40 210h210M40 60h210v300H40z"/>
<path class="cloth" d="M4 34h86c10 120-6 250-40 356H4z"/><path class="cloth2" d="M4 34h34c8 130 0 250-20 356H4z"/>
<path class="wood" d="M650 300h330v20H650zM650 120h330v16H650z"/>
<path class="book1" d="M676 196h30v104h-30zM742 178h24v122h-24z"/><path class="book2" d="M708 176h32v124h-32zM768 206h34v94h-34z"/>
<path class="book1" d="m806 204 26-8 28 96-26 8z"/>
<path class="pot" d="M690 78h72l-10 42h-52z"/>
<path class="leaf" d="M724 82c-46-14-70-54-66-92 40 10 64 44 66 92zM728 82c42-20 62-60 52-104-38 18-56 56-52 104zM726 80c-10-44 0-84 24-110 18 34 10 78-24 110z"/>
</g>
<g class="chair"><rect class="seat" x="236" y="430" width="428" height="460" rx="84"/><rect class="seat2" x="266" y="462" width="368" height="420" rx="62"/></g>
<g class="person">
<path class="shirt2" d="M318 640c10-66 62-98 132-98s122 32 132 98c-36 34-82 50-132 50s-96-16-132-50z"/>
<path class="skin2" d="M402 486h96v112c-22 30-74 30-96 0z"/>
<path class="shirt" d="M150 860c4-140 72-214 196-250 26 46 62 66 104 66s78-20 104-66c124 36 192 110 196 250z"/>
<path class="shirt2" d="M554 610c124 36 192 110 196 250H610c12-96-8-176-56-250z"/>
<path class="cord" d="M408 672v78M492 672v66"/>
<g class="arm">
<path class="sleeve" d="M676 800 742 600"/><path class="cuff" d="M736 612l10-30"/>
<path class="finger" d="M724 500l-20-74M748 488l-6-90M774 490l10-88M798 504l24-72"/><path class="thumb" d="M716 536l-46-26"/>
<path class="palm" d="M706 512c0-30 26-40 56-40s54 14 54 44c0 40-22 74-58 74s-52-38-52-78z"/>
<path class="crease" d="M728 528c18 14 44 16 64 4"/>
</g>
<ellipse class="skin2" cx="334" cy="384" rx="22" ry="34"/><ellipse class="skin2" cx="566" cy="384" rx="22" ry="34"/>
<path class="skin" d="M340 340c0-100 48-150 110-150s110 50 110 150c0 118-44 208-110 208s-110-90-110-208z"/>
<path class="skin2" d="M560 340c0 118-44 208-110 208-14 0-28-4-40-12 78-10 112-94 112-210 0-46-8-84-22-110 38 22 60 66 60 124z"/>
<path class="hair" d="M326 366c-26-46-22-118 12-162 6-48 66-84 128-74 74-6 126 46 124 112 12 44 2 92-16 124-6-34-16-62-34-84-62 18-126 4-160-30-28 22-48 62-54 114z"/>
<path class="hair2" d="M338 204c6-48 66-84 128-74 40-3 74 10 96 34-60-14-148 0-176 88-28 22-54 62-60 114-26-46-22-118 12-162z"/>
<path class="brow" d="M372 326c14-12 34-14 50-6M478 320c16-8 36-6 50 6"/>
<g class="eyes"><circle class="ink" cx="400" cy="372" r="12"/><circle class="ink" cx="500" cy="372" r="12"/><circle class="glint" cx="404" cy="367" r="4.5"/><circle class="glint" cx="504" cy="367" r="4.5"/></g>
<g class="glasses"><circle cx="400" cy="372" r="42"/><circle cx="500" cy="372" r="42"/><path d="M442 366q8-6 16 0M358 364l-22-6M542 364l22-6"/></g>
<path class="nose" d="M452 392c8 18 10 32-6 36"/>
<path class="mouth" d="M404 462c28 12 66 12 92 0-6 34-24 50-46 50s-40-16-46-50z"/><path class="teeth" d="M412 465c26 9 54 9 76 0-2 8-4 12-6 16-20 6-44 6-64 0-2-4-4-8-6-16z"/>
</g></symbol>`;

/** Sapa's mark, as in the app icon. */
export const MARK = `<svg class="mark" viewBox="0 0 88 88" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width="8" stroke-linecap="round"><path d="M8 26v-6A12 12 0 0 1 20 8h8M60 8h8a12 12 0 0 1 12 12v6M80 62v6a12 12 0 0 1-12 12h-8M28 80h-8A12 12 0 0 1 8 68v-6M29 55c4 7 9 9 15 9s11-2 15-9"/></g><circle cx="29" cy="34" r="7" fill="currentColor"/><circle class="led" cx="59" cy="34" r="7"/></svg>`;

const LOCK = `<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" d="M8 11V8a4 4 0 0 1 8 0v3"/><rect x="5" y="11" width="14" height="10" rx="3" fill="currentColor"/></svg>`;
const OPEN = LOCK.replace("M8 11V8a4 4 0 0 1 8 0v3", "M8 11V7a4 4 0 0 1 7.6-1.8");
const user = (note: string) => `<div class="user"><b class="avatar">B</b><strong>Budi</strong><p>${note}</p></div>`;

/** What the laptop shows, before and after the face check. The words are the ones Linux shows. */
export const SCREENS: [string, string][] = [
    [
        `<div class="night">${user("Look at the camera")}</div>`,
        `<div class="desk"><i class="bar"></i><i class="dock"></i><div class="win"><i></i><i></i><i></i></div></div>`,
    ],
    [
        `<div class="night"><time>22.41</time><small>Sunday 27 December</small>${user("Look at the camera")}</div>`,
        `<div class="desk"><i class="bar"></i><i class="dock"></i><div class="win doc"><i></i><i></i><i></i><i></i><i></i></div></div>`,
    ],
    [
        `<pre class="term"><b>budi@laptop:~$</b> sudo apt update\nLook at the camera</pre>`,
        `<pre class="term"><b>budi@laptop:~$</b> sudo apt update\nLook at the camera\nHit:1 archive.ubuntu.com resolute\nReading package lists... Done\nAll packages are up to date.\n<b>budi@laptop:~$</b> <i class="caret"></i></pre>`,
    ],
    [
        `<div class="store"><i class="app"></i><strong>Spotify</strong><span class="get">Install</span><div class="dialog"><strong>Authentication required</strong><p>Look at the camera</p></div></div>`,
        `<div class="store"><i class="app"></i><strong>Spotify</strong><span class="get done">Open</span></div>`,
    ],
    [
        `<div class="ring"><span>${LOCK}</span><strong>Login keyring</strong><p>Locked</p></div>`,
        `<div class="ring open"><span>${OPEN}</span><strong>Login keyring</strong><p>Opened when you logged in</p></div>`,
    ],
];
