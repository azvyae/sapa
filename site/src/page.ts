import { readFileSync } from "node:fs";
import { join } from "node:path";
import { SCREENS } from "./art";
import { COPY } from "./copy";
import { DEVICES, type Device } from "./devices";
import { FRAMES, isLit } from "./frames";
import { article, GUIDES, type Guide } from "./guides";
import { type Asset, document, PERSON } from "./shell";
import { AZVYA, day, DOWNLOAD, escape, type Lang, number, ORIGIN, other, type PageKey, PATHS, REPO, REPORT, rich, shareImage } from "./site";

const use = (state: string) => `<svg class="room ${state}" aria-hidden="true"><use href="#room"/></svg>`;

const row = (lang: Lang) => (d: Device) => {
    const t = COPY[lang];
    const sources = d.sources
        .map((s) => `<a href="${escape(s)}">${t.issue}<span class="hide"> ${escape(d.name)}</span></a>`)
        .join(" ");
    return `<tr data-name="${escape(d.name.toLowerCase())}"><th scope="row">${escape(d.name)}</th><td data-l="${t.cols.camera}">${d.camera ? `<code>${escape(d.camera)}</code>` : ""}</td><td data-l="${t.cols.status}"><span class="state ${d.status}">${t.status[d.status]}</span></td><td data-l="${t.cols.source}">${sources}</td></tr>`;
};

const command = (lang: Lang, text: string) =>
    `<div class="cmd"><code>${escape(text)}</code><button type="button" data-copy="${escape(text)}" data-done="${COPY[lang].copied}">${COPY[lang].copy}</button></div>`;

const more = (lang: Lang, key: Exclude<PageKey, "home">) =>
    `<a class="more" href="${PATHS[key][lang]}">${COPY[lang].more[key]}</a>`;

/** The recorded frames, which can be dragged through. */
function strip(lang: Lang, title: "h2" | "h3"): string {
    const t = COPY[lang];
    const bars = FRAMES.map((v, i) => `<i class="${isLit(i) ? "lit" : "dim"}" data-v="${number(lang, v)}"></i>`);
    const now = `${t.on}, ${t.level} ${number(lang, FRAMES[9])}`;
    return `<figure class="strip">
<div class="view">${use("dark")}${use("bright")}<output><b>${t.frame} 10</b> <span>${now}</span></output></div>
<div class="chart">
<${title} class="name">${escape(t.chartTitle)}</${title}>
<div class="plot" role="slider" tabindex="0" aria-label="${t.drag}" aria-valuemin="1" aria-valuemax="24" aria-valuenow="10" aria-valuetext="${now}" data-frame="${t.frame}" data-level="${t.level}" data-on="${t.on}" data-off="${t.off}"><div class="bars">${bars.join("")}</div><i class="head"><i></i></i></div>
<p class="key"><span class="lit">${t.on}</span><span class="dim">${t.off}</span><span class="pull">${t.drag}</span></p>
</div>
<figcaption>${escape(t.chartNote)}</figcaption>
</figure>`;
}

const systems = (lang: Lang) =>
    `<div class="systems">${COPY[lang].systems
        .map(
            (s) =>
                `<div><h3>${escape(s.name)}</h3><p>${escape(s.from)}</p>${command(lang, s.command)}<a class="btn" href="${DOWNLOAD}">${escape(s.file)}</a></div>`,
        )
        .join("")}</div>`;

const guideList = (guides: Guide[], tag: "h2" | "h3") =>
    `<ul class="titles">${guides.map((g) => `<li><${tag}><a href="${g.path}">${escape(g.h1)}</a></${tag}><p>${escape(g.description)}</p></li>`).join("")}</ul>`;

const crumbs = (lang: Lang, trail: [string, string][]) => ({
    "@type": "BreadcrumbList",
    itemListElement: [["Sapa", PATHS.home[lang]] as [string, string], ...trail].map(([name, path], i) => ({
        "@type": "ListItem",
        position: i + 1,
        name,
        item: ORIGIN + path,
    })),
});

function home(lang: Lang): string {
    const t = COPY[lang];
    return `<section class="hero">
<div class="pitch">
<h1>${escape(t.h1)}</h1>
<p class="lead">${escape(t.lead)}</p>
<p class="go"><a class="btn" href="${PATHS.install[lang]}">${t.download}</a><a class="btn line" href="${PATHS.laptops[lang]}">${t.check}</a></p>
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

<section class="where">
<h2>${escape(t.whereTitle)}</h2>
<div class="tour" data-play="${t.play}" data-pause="${t.pause}">
<ol>${t.where.map(([name, text], i) => `<li><button type="button"${i ? "" : ' aria-current="true"'}><strong>${escape(name)}</strong><span>${escape(text)}</span><i class="time"></i></button></li>`).join("")}</ol>
<div class="laptop" aria-hidden="true"><div class="lid"><i class="cam"></i><div class="screen">${SCREENS.map(
        ([before, after], i) =>
            `<div class="shot${i ? "" : " now"}"><div class="after">${after}</div><div class="before">${before}</div></div>`,
    ).join("")}</div></div><div class="base"></div></div>
</div>
<p class="note">${escape(t.whereNote)}</p>
</section>

<section class="how">
<div class="split"><h2>${escape(t.howTitle)}</h2><div><p>${escape(t.howText)}</p>${more(lang, "how")}</div></div>
${strip(lang, "h3")}
</section>

<section class="install">
<div class="split"><h2>${escape(t.installTitle)}</h2><div><p>${escape(t.installText)}</p>${more(lang, "install")}</div></div>
${systems(lang)}
</section>

<section class="reading">
<div class="split"><h2>${escape(t.guidesTitle)}</h2><div><p>${escape(t.guidesText)}</p>${more(lang, "guides")}</div></div>
<ul class="names">${GUIDES[lang].map((g) => `<li><a href="${g.path}">${escape(g.h1)}</a></li>`).join("")}</ul>
</section>`;
}

const how = (lang: Lang) => {
    const t = COPY[lang];
    return `${strip(lang, "h2")}
<div class="facts">${t.facts.map(([name, text]) => `<div><h2>${rich(name)}</h2><p>${rich(text)}</p></div>`).join("")}</div>`;
};

const laptops = (lang: Lang) => {
    const t = COPY[lang];
    return `<div class="list">
<div class="found">
<label for="find">${t.search}</label><input id="find" type="search" autocomplete="off">
<table><thead><tr><th scope="col">${t.cols.device}</th><th scope="col">${t.cols.camera}</th><th scope="col">${t.cols.status}</th><th scope="col">${t.cols.source}</th></tr></thead><tbody>${DEVICES.map(row(lang)).join("")}</tbody></table>
<p class="none" hidden>${escape(t.none)}</p>
</div>
<aside class="ask" id="report">
<h2>${escape(t.ask)}</h2>
<p>${escape(t.askText)}</p>
<p>${escape(t.askStep)}</p>
${command(lang, "sapa report")}
<a class="btn" href="${REPORT}">${escape(t.askButton)}</a>
<p class="small">${escape(t.askNote)}</p>
</aside>
</div>`;
};

const install = (lang: Lang, asset: Asset) => {
    const t = COPY[lang];
    return `${systems(lang)}
<p class="note">${escape(t.installNote)}</p>
<figure class="screens"><img src="${asset("app.webp")}" width="1908" height="680" alt="${escape(t.shot)}"><figcaption>${escape(t.shotNote)}</figcaption></figure>`;
};

const safety = (lang: Lang) =>
    `<dl>${COPY[lang].safety.map(([name, text]) => `<div><dt>${escape(name)}</dt><dd>${escape(text)}</dd></div>`).join("")}</dl>`;

const HEADINGS = {
    how: ["howPage", "howText"],
    laptops: ["devicesTitle", "devicesText"],
    install: ["installTitle", "installText"],
    safety: ["safetyTitle", "safetyLead"],
    guides: ["guidesTitle", "guidesText"],
} as const;

/** The written part of a main page: each heading beside its text. */
const written = (lang: Lang, key: PageKey) => {
    const text = readFileSync(join(import.meta.dir, "pages", lang, `${key}.md`), "utf8");
    const parts = article(lang, text).html.split(/(?=<h2)/);
    return `<section class="written">${parts.map((p) => `<div class="part prose">${p.replace("</h2>", "</h2><div>")}</div></div>`).join("\n")}</section>`;
};

export function corePage(key: PageKey, lang: Lang, asset: Asset, version: string): string {
    const t = COPY[lang];
    const path = PATHS[key][lang];
    const { title, description } = t.pages[key];
    const page = { lang, title, description, path, twin: PATHS[key][other(lang)] };
    if (key === "home") {
        const app = {
            "@type": "SoftwareApplication",
            name: "Sapa",
            description,
            url: ORIGIN + path,
            applicationCategory: "SecurityApplication",
            operatingSystem: "Ubuntu 24.04+, Debian 13+, Fedora 44+, Red Hat Enterprise Linux 10, Arch Linux",
            softwareVersion: version,
            license: "https://opensource.org/license/mit",
            isAccessibleForFree: true,
            offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
            author: PERSON,
            sameAs: [REPO],
        };
        const site = { "@type": "WebSite", name: "Sapa", url: `${ORIGIN}/`, inLanguage: ["id", "en"], publisher: PERSON };
        return document({ ...page, data: [site, app], main: home(lang) }, asset);
    }
    const [h1, lead] = HEADINGS[key];
    const parts = { how, laptops, install, safety, guides: () => guideList(GUIDES[lang], "h2") };
    const rest = key === "guides" ? "" : written(lang, key);
    const main = `<header class="intro"><h1>${escape(t[h1])}</h1><p class="lead">${escape(t[lead])}</p></header>
<section class="${key}">
${parts[key](lang, asset)}
</section>
${rest}`;
    return document({ ...page, data: [crumbs(lang, [[t.nav[key], path]])], main }, asset);
}

export function guidePage(guide: Guide, asset: Asset): string {
    const { lang, path, h1, title, description, updated } = guide;
    const t = COPY[lang];
    const [first, ...others] = guide.body.split("<!-- frames -->\n");
    const parts = [first, ...others].map((part) => article(lang, part));
    const text = parts.map((p) => p.html).join(strip(lang, "h3"));
    const contents = parts.flatMap((p) => p.contents);
    const next = guide.next.map((slug) => {
        const found = GUIDES[lang].find((g) => g.slug === slug);
        if (!found) throw new Error(`${guide.slug} points to ${slug}, which does not exist`);
        return found;
    });
    const list = `<ul>${contents.map((c) => `<li><a href="#${c.id}">${c.text}</a></li>`).join("")}</ul>`;
    const main = `<header class="intro guide">
<p class="trail"><a href="${PATHS.guides[lang]}">${t.nav.guides}</a></p>
<h1>${escape(h1)}</h1>
<p class="by">${t.written} <a href="${AZVYA[lang]}" rel="author">Azvya Erstevan</a>. ${t.updated} <time datetime="${updated}">${day(lang, updated)}</time>.</p>
</header>
<div class="sheet">
<details class="contents"><summary>${t.contents}</summary>${list}</details>
<aside class="side"><nav aria-label="${t.contents}"><h2>${t.contents}</h2>${list}</nav></aside>
<article class="prose">
${text}
</article>
</div>
<section class="try"><h2>${escape(t.tryTitle)}</h2><div><p>${escape(t.tryText)}</p><p class="go"><a class="btn" href="${PATHS.install[lang]}">${t.download}</a><a class="btn line" href="${PATHS.laptops[lang]}">${t.check}</a></p></div></section>
<section class="reading"><h2>${t.next}</h2>${guideList(next, "h3")}</section>`;
    const data = [
        {
            "@type": "TechArticle",
            headline: h1,
            description,
            inLanguage: lang,
            datePublished: updated,
            dateModified: updated,
            author: PERSON,
            publisher: PERSON,
            image: ORIGIN + shareImage(path),
            mainEntityOfPage: ORIGIN + path,
        },
        crumbs(lang, [
            [t.nav.guides, PATHS.guides[lang]],
            [guide.label, path],
        ]),
    ];
    return document({ lang, title, description, path, twin: guide.pair, data, kind: "article", main }, asset);
}

export function lostPage(lang: Lang, asset: Asset): string {
    const t = COPY[lang];
    return document(
        {
            lang,
            title: `${t.lostTitle}, Sapa`,
            description: t.lostAbout,
            twin: PATHS.home[other(lang)],
            main: `<header class="intro"><h1>${escape(t.lostTitle)}</h1><p class="lead">${escape(t.lostText)}</p><p class="go"><a class="btn" href="${PATHS.home[lang]}">${t.home}</a></p></header>`,
        },
        asset,
    );
}
