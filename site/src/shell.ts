// What every page shares: head, menu and footer.

import { MARK, ROOM } from "./art";
import { COPY } from "./copy";
import { GUIDES } from "./guides";
import { AZVYA, escape, KOFI, LANGS, type Lang, MENU, ORIGIN, other, PATHS, REPO, REPORT, SECURITY, shareImage } from "./site";

export type Asset = (name: string) => string;

const GITHUB = `<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>`;
const COFFEE = `<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M11.351 2.715c-2.7 0-4.986.025-6.83.26C2.078 3.285 0 5.154 0 8.61c0 3.506.182 6.13 1.585 8.493 1.584 2.701 4.233 4.182 7.662 4.182h.83c4.209 0 6.494-2.234 7.637-4a9.5 9.5 0 0 0 1.091-2.338C21.792 14.688 24 12.22 24 9.208v-.415c0-3.247-2.13-5.507-5.792-5.87-1.558-.156-2.65-.208-6.857-.208m0 1.947c4.208 0 5.09.052 6.571.182 2.624.311 4.13 1.584 4.13 4v.39c0 2.156-1.792 3.844-3.87 3.844h-.935l-.156.649c-.208 1.013-.597 1.818-1.039 2.546-.909 1.428-2.545 3.064-5.922 3.064h-.805c-2.571 0-4.831-.883-6.078-3.195-1.09-2-1.298-4.155-1.298-7.506 0-2.181.857-3.402 3.012-3.714 1.533-.233 3.559-.26 6.39-.26m6.547 2.287c-.416 0-.65.234-.65.546v2.935c0 .311.234.545.65.545 1.324 0 2.051-.754 2.051-2s-.727-2.026-2.052-2.026m-10.39.182c-1.818 0-3.013 1.48-3.013 3.142 0 1.533.858 2.857 1.949 3.897.727.701 1.87 1.429 2.649 1.896a1.47 1.47 0 0 0 1.507 0c.78-.467 1.922-1.195 2.623-1.896 1.117-1.039 1.974-2.364 1.974-3.897 0-1.662-1.247-3.142-3.039-3.142-1.065 0-1.792.545-2.338 1.298-.493-.753-1.246-1.298-2.312-1.298"/></svg>`;

export interface Page {
    lang: Lang;
    title: string;
    description: string;
    /** Nothing for a page that stays out of search. */
    path?: string;
    /** The same page in the other language. */
    twin?: string;
    data?: object[];
    kind?: "website" | "article";
    main: string;
}

export const PERSON = { "@type": "Person", name: "Azvya Erstevan", url: AZVYA.en };

function head({ lang, title, description, path, twin, data, kind }: Page, asset: Asset): string {
    const twins: [string, string][] = path && twin ? LANGS.map((l) => [l, l === lang ? path : twin]) : [];
    // Whoever speaks neither language is better served in English.
    if (path && twin) twins.push(["x-default", lang === "en" ? path : twin]);
    const search = path
        ? `<link rel="canonical" href="${ORIGIN}${path}">
${twins.map(([l, to]) => `<link rel="alternate" hreflang="${l}" href="${ORIGIN}${to}">\n`).join("")}<meta property="og:type" content="${kind ?? "website"}">
<meta property="og:site_name" content="Sapa">
<meta property="og:locale" content="${lang === "id" ? "id_ID" : "en_US"}">
<meta property="og:title" content="${escape(title)}">
<meta property="og:description" content="${escape(description)}">
<meta property="og:url" content="${ORIGIN}${path}">
<meta property="og:image" content="${ORIGIN}${shareImage(path)}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${escape(title)}">
<meta name="twitter:card" content="summary_large_image">`
        : '<meta name="robots" content="noindex">';
    const facts = data
        ? `\n<script type="application/ld+json">${JSON.stringify({ "@context": "https://schema.org", "@graph": data }).replaceAll("<", "\\u003c")}</script>`
        : "";
    return `<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(title)}</title>
<meta name="description" content="${escape(description)}">
<meta name="theme-color" content="#ff6b66">
${search}
<link rel="icon" type="image/svg+xml" href="${asset("icon.svg")}">
<link rel="preload" href="${asset("gabarito.woff2")}" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${asset("styles.css")}">
<script type="module" src="${asset("main.js")}"></script>${facts}
</head>`;
}

function header({ lang, path, twin }: Page): string {
    const t = COPY[lang];
    const links = MENU.map((key) => {
        const here = PATHS[key][lang] === path;
        return `<a href="${PATHS[key][lang]}"${here ? ' aria-current="page"' : ""}>${t.nav[key as keyof typeof t.nav]}</a>`;
    }).join("");
    const there = twin ?? (path && GUIDES[lang].some((g) => g.path === path) ? PATHS.guides : PATHS.home)[other(lang)];
    const tongues = LANGS.map((l) => {
        const name = { id: "Bahasa Indonesia", en: "English" }[l];
        return l === lang
            ? `<span aria-current="true" title="${name}">${l.toUpperCase()}</span>`
            : `<a href="${there}" hreflang="${l}" lang="${l}" title="${name}" aria-label="${name}">${l.toUpperCase()}</a>`;
    }).join("");
    return `<a class="skip" href="#main">${t.skip}</a>
<header class="top">
<a class="brand" href="${PATHS.home[lang]}">${MARK}Sapa</a>
<nav class="wide-menu" aria-label="${t.menu}">${links}</nav>
<div class="tools">
<div class="tongue" role="group" aria-label="${t.language}">${tongues}</div>
<a class="icon" href="${REPO}" aria-label="GitHub">${GITHUB}</a>
<a class="kofi" href="${KOFI}">${COFFEE}<span>Ko-fi</span></a>
<details class="small-menu"><summary>${t.menu}</summary><nav aria-label="${t.menu}">${links}<a href="${KOFI}">${t.kofiLong}</a></nav></details>
</div>
</header>`;
}

function footer(lang: Lang): string {
    const t = COPY[lang];
    const list = (title: string, links: [string, string][]) =>
        `<div><h2>${title}</h2><ul>${links.map(([name, to]) => `<li><a href="${to}">${escape(name)}</a></li>`).join("")}</ul></div>`;
    return `<footer class="end">
<div class="columns">
<div class="about"><a class="brand" href="${PATHS.home[lang]}">${MARK}Sapa</a><p>${escape(t.pages.home.description)}</p><a class="btn line" href="${KOFI}">${COFFEE}${t.kofiLong}</a></div>
${list(
    t.foot.site,
    MENU.map((key) => [t.nav[key as keyof typeof t.nav], PATHS[key][lang]]),
)}
${list(
    t.foot.guides,
    GUIDES[lang].map((g) => [g.label, g.path]),
)}
${list(t.foot.project, [
    [t.source, REPO],
    [t.report, REPORT],
    [t.foot.changes, `${REPO}/blob/main/CHANGELOG.md`],
    [t.foot.security, SECURITY],
    [t.foot.license, `${REPO}/blob/main/LICENSE`],
    [t.by, AZVYA[lang]],
])}
</div>
</footer>`;
}

export function document(page: Page, asset: Asset): string {
    // The drawing of the room is needed only where something shows it.
    const room = page.main.includes("#room") ? `<svg class="defs" aria-hidden="true">${ROOM}</svg>\n` : "";
    return `<!doctype html>
<html lang="${page.lang}">
${head(page, asset)}
<body>
${header(page)}
${room}<main id="main">
${page.main}
</main>
${footer(page.lang)}
</body>
</html>
`;
}
