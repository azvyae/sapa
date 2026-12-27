import { MARK, ROOM, SCREENS } from "./art";
import { AZVYA, COPY, DOWNLOAD, LANGS, type Lang, ORIGIN, REPO, REPORT, ROOT } from "./copy";
import { DEVICES, type Device } from "./devices";
import { FRAMES, isLit } from "./frames";

type Asset = (name: string) => string;

export const escape = (text: string) =>
    text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
/** Text as HTML; what stands between backticks becomes code. */
const rich = (text: string) => escape(text).replace(/`([^`]+)`/g, "<code>$1</code>");
const number = (lang: Lang, value: number) => value.toLocaleString(lang === "id" ? "id-ID" : "en-US");

const use = (state: string) => `<svg class="room ${state}" aria-hidden="true"><use href="#room"/></svg>`;

function head(lang: Lang, asset: Asset, version: string, lost: boolean): string {
    const t = COPY[lang];
    const url = ORIGIN + ROOT[lang];
    const data = {
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        name: "Sapa",
        description: t.description,
        url,
        applicationCategory: "SecurityApplication",
        operatingSystem: "Ubuntu 24.04 or newer, Debian 13 or newer",
        softwareVersion: version,
        license: "https://opensource.org/license/mit",
        isAccessibleForFree: true,
        offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
        author: { "@type": "Person", name: "Azvya Erstevan", url: "https://azvya.dev/" },
        sameAs: [REPO],
    };
    const title = lost ? `${t.lostTitle}, Sapa` : t.title;
    return `<!doctype html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)}</title>
<meta name="description" content="${escape(t.description)}">
<meta name="theme-color" content="#ff6b66">
${
    lost
        ? '<meta name="robots" content="noindex">'
        : `<link rel="canonical" href="${url}">
${LANGS.map((l) => `<link rel="alternate" hreflang="${l}" href="${ORIGIN}${ROOT[l]}">`).join("\n")}
<link rel="alternate" hreflang="x-default" href="${ORIGIN}/">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Sapa">
<meta property="og:title" content="${escape(t.title)}">
<meta property="og:description" content="${escape(t.description)}">
<meta property="og:url" content="${url}">
<meta property="og:image" content="${ORIGIN}/og-${lang}.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${escape(t.picture)}">
<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">${JSON.stringify(data).replaceAll("<", "\\u003c")}</script>`
}
<link rel="icon" type="image/svg+xml" href="${asset("icon.svg")}">
<link rel="preload" href="${asset("gabarito.woff2")}" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${asset("styles.css")}">
<script type="module" src="${asset("main.js")}"></script>
</head>`;
}

const header = (lang: Lang) => {
    const t = COPY[lang];
    const other = lang === "id" ? "en" : "id";
    return `<a class="skip" href="#main">${t.skip}</a>
<svg class="defs" aria-hidden="true">${ROOM}</svg>
<header class="top">
<a class="brand" href="${ROOT[lang]}">${MARK}Sapa</a>
<nav aria-label="${t.menu}">${Object.entries(t.nav)
        .map(([id, label]) => `<a href="${ROOT[lang]}#${id}">${label}</a>`)
        .join("")}</nav>
<a class="lang" href="${ROOT[other]}" hreflang="${other}" lang="${other}">${t.other}</a>
</header>`;
};

const footer = (lang: Lang) => {
    const t = COPY[lang];
    return `<footer class="end">
<p class="bye" aria-hidden="true">${MARK}Sapa</p>
<div class="links"><a href="${REPORT}">${t.report}</a><a href="${REPO}">${t.source}</a><a href="${REPO}/blob/main/LICENSE">${t.license}</a><a href="${AZVYA[lang]}">${t.by}</a></div>
</footer>
</body>
</html>
`;
};

const row = (lang: Lang) => (d: Device) => {
    const t = COPY[lang];
    const sources = d.sources
        .map((s) => `<a href="${escape(s)}">${t.issue}<span class="hide"> ${escape(d.name)}</span></a>`)
        .join(" ");
    return `<tr data-name="${escape(d.name.toLowerCase())}"><th scope="row">${escape(d.name)}</th><td data-l="${t.cols.camera}">${d.camera ? `<code>${escape(d.camera)}</code>` : ""}</td><td data-l="${t.cols.status}"><span class="state ${d.status}">${t.status[d.status]}</span></td><td data-l="${t.cols.source}">${sources}</td></tr>`;
};

const command = (lang: Lang, text: string) =>
    `<div class="cmd"><code>${escape(text)}</code><button type="button" data-copy="${escape(text)}" data-done="${COPY[lang].copied}">${COPY[lang].copy}</button></div>`;

export function homePage(lang: Lang, asset: Asset, version: string): string {
    const t = COPY[lang];
    const bars = FRAMES.map((v, i) => `<i class="${isLit(i) ? "lit" : "dim"}" data-v="${number(lang, v)}"></i>`);
    return `${head(lang, asset, version, false)}
<body>
${header(lang)}
<main id="main">
<section class="hero">
<div class="pitch">
<h1>${escape(t.h1)}</h1>
<p class="lead">${escape(t.lead)}</p>
<p class="go"><a class="btn" href="${DOWNLOAD}">${t.download}</a><a class="btn line" href="${REPORT}">${t.report}</a></p>
<p class="small">${escape(t.needs)}</p>
</div>
<div class="scene" role="img" aria-label="${escape(t.picture)}">
${use("dark")}${use("bright")}
<i class="ring"></i>
<svg class="over" viewBox="0 0 900 800" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
<g class="lock"><path d="M306 236v-30a36 36 0 0 1 36-36h30M528 170h30a36 36 0 0 1 36 36v30M594 498v30a36 36 0 0 1-36 36h-30M372 564h-30a36 36 0 0 1-36-36v-30"/></g>
<g class="hello"><rect x="330" y="600" width="240" height="64" rx="32"/><text x="450" y="642" text-anchor="middle">${t.hello}</text></g>
</svg>
<i class="eye"><i></i></i>
<span class="hint">${t.hint}</span>
</div>
</section>

<section class="where" id="where">
<h2>${escape(t.whereTitle)}</h2>
<div class="tour">
<ol>${t.where.map(([name, text]) => `<li><h3>${escape(name)}</h3><p>${escape(text)}</p></li>`).join("")}</ol>
<div class="laptop" aria-hidden="true"><div class="lid"><i class="cam"></i><div class="screen">${SCREENS.map(
        ([before, after], i) =>
            `<div class="shot${i ? "" : " now"}"><div class="after">${after}</div><div class="before">${before}</div></div>`,
    ).join("")}</div></div><div class="base"></div></div>
</div>
<p class="note">${escape(t.whereNote)}</p>
</section>

<section class="how" id="how">
<div class="split"><h2>${escape(t.howTitle)}</h2><p>${escape(t.howText)}</p></div>
<figure class="strip">
<div class="view">${use("dark")}${use("bright")}<output><b>${t.frame} 10</b> <span>${t.on}, ${t.level} ${number(lang, FRAMES[9])}</span></output></div>
<div class="chart">
<h3>${escape(t.chartTitle)}</h3>
<div class="plot" role="slider" tabindex="0" aria-label="${t.drag}" aria-valuemin="1" aria-valuemax="24" aria-valuenow="10" aria-valuetext="${t.on}, ${t.level} ${number(lang, FRAMES[9])}" data-frame="${t.frame}" data-level="${t.level}" data-on="${t.on}" data-off="${t.off}"><div class="bars">${bars.join("")}</div><i class="head"><i></i></i></div>
<p class="key"><span class="lit">${t.on}</span><span class="dim">${t.off}</span><span class="pull">${t.drag}</span></p>
</div>
<figcaption>${escape(t.chartNote)}</figcaption>
</figure>
<div class="facts">${t.facts.map(([name, text]) => `<div><h3>${rich(name)}</h3><p>${rich(text)}</p></div>`).join("")}</div>
</section>

<section class="devices" id="devices">
<div class="split"><h2>${escape(t.devicesTitle)}</h2><p>${escape(t.devicesText)}</p></div>
<div class="list">
<div class="found">
<label for="find">${t.search}</label><input id="find" type="search" autocomplete="off">
<table><thead><tr><th scope="col">${t.cols.device}</th><th scope="col">${t.cols.camera}</th><th scope="col">${t.cols.status}</th><th scope="col">${t.cols.source}</th></tr></thead><tbody>${DEVICES.map(row(lang)).join("")}</tbody></table>
<p class="none" hidden>${escape(t.none)}</p>
</div>
<aside class="ask">
<h3>${escape(t.ask)}</h3>
<p>${escape(t.askText)}</p>
<p>${escape(t.askStep)}</p>
${command(lang, "sapa report")}
<a class="btn" href="${REPORT}">${escape(t.askButton)}</a>
<p class="small">${escape(t.askNote)}</p>
</aside>
</div>
</section>

<section class="install" id="install">
<h2>${escape(t.installTitle)}</h2>
<ol class="steps">${t.steps.map(([name, text]) => `<li><h3>${escape(name)}</h3><p>${rich(text)}</p></li>`).join("")}</ol>
<div class="do"><a class="btn" href="${DOWNLOAD}">${t.download}</a>${command(lang, "sudo apt install ./sapa_*_amd64.deb")}</div>
<figure><img src="${asset("app.webp")}" width="1908" height="680" alt="${escape(t.shot)}" loading="lazy"><figcaption>${escape(t.shotNote)}</figcaption></figure>
<p class="note">${rich(t.installNote)}</p>
</section>

<section class="safety" id="safety">
<h2>${escape(t.safetyTitle)}</h2>
<dl>${t.safety.map(([name, text]) => `<div><dt>${escape(name)}</dt><dd>${escape(text)}</dd></div>`).join("")}</dl>
</section>
</main>
${footer(lang)}`;
}

export function lostPage(lang: Lang, asset: Asset, version: string): string {
    const t = COPY[lang];
    return `${head(lang, asset, version, true)}
<body>
${header(lang)}
<main id="main" class="lost"><h1>${escape(t.lostTitle)}</h1><p class="lead">${escape(t.lostText)}</p><p class="go"><a class="btn" href="${ROOT[lang]}">${t.home}</a></p></main>
${footer(lang)}`;
}
