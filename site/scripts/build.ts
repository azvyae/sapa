// Writes the whole site into ./build: pages, hashed assets, sitemap, robots and headers.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, extname, join } from "node:path";
import { FRAMES, PEAK } from "../src/frames";
import { COPY } from "../src/copy";
import { GUIDES } from "../src/guides";
import { corePage, guidePage, lostPage } from "../src/page";
import { fileOf, LANGS, ORIGIN, type PageKey, PATHS, shareImage, UPDATED } from "../src/site";

const SITE = join(import.meta.dir, "..");
const read = (path: string) => readFileSync(join(SITE, path));

// Chrome styles an XML file with inline CSS of its own, so the sitemaps need a policy that allows it and its small arrows.
const SITEMAP_POLICY = `  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'`;
const HEADERS = `/*
  Strict-Transport-Security: max-age=31536000; includeSubDomains
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), geolocation=(), microphone=(), payment=()

/assets/*
  Cache-Control: public, max-age=31536000, immutable

/sitemap.xml
${SITEMAP_POLICY}

/en/sitemap.xml
${SITEMAP_POLICY}
`;

/** The site in a few lines, for programs that read rather than look. */
const overview = () =>
    `# Sapa\n\n> ${COPY.en.pages.home.description}\n${LANGS.flatMap((lang) => {
        const t = COPY[lang];
        const pages = (Object.keys(PATHS) as PageKey[]).map((key) => [t.pages[key].title, PATHS[key][lang], t.pages[key].description]);
        const guides = GUIDES[lang].map((g) => [g.h1, g.path, g.description]);
        const list = (rows: string[][]) => rows.map(([name, path, about]) => `- [${name}](${ORIGIN}${path}): ${about}`).join("\n");
        const name = { id: "Bahasa Indonesia", en: "English" }[lang];
        return [`\n## ${name}\n\n${list(pages)}\n`, `\n## ${t.nav.guides} (${name})\n\n${list(guides)}\n`];
    }).join("")}`;

/** The whole site, as the path of each file and what is in it. */
export async function render(): Promise<Map<string, string | Uint8Array>> {
    const files = new Map<string, string | Uint8Array>();
    const served = new Map<string, string>();
    const publish = (name: string, data: string | Uint8Array) => {
        const ext = extname(name);
        const hash = new Bun.CryptoHasher("sha256").update(data).digest("hex").slice(0, 8);
        const path = `/assets/${name.slice(0, -ext.length)}.${hash}${ext}`;
        files.set(path, data);
        served.set(name, path);
    };
    const asset = (name: string) => {
        const path = served.get(name);
        if (!path) throw new Error(`No asset named ${name}`);
        return path;
    };
    publish("gabarito.woff2", read("src/assets/gabarito.woff2"));
    publish("app.webp", read("src/assets/app.webp"));
    publish("icon.svg", read("../packaging/dev.azvya.Sapa.svg"));
    // Bar heights are data, and the content policy allows no inline styles.
    const heights = FRAMES.map((v, i) => `.bars i:nth-child(${i + 1}){--v:${(v / PEAK).toFixed(3)}}`).join("");
    const css = read("src/styles.css").toString().replace("gabarito.woff2", asset("gabarito.woff2"));
    publish("styles.css", css + heights);
    const bundle = await Bun.build({ entrypoints: [join(SITE, "src/main.js")], minify: true, target: "browser" });
    publish("main.js", await bundle.outputs[0].text());

    const version = /^version = "(.+)"$/m.exec(read("../Cargo.toml").toString())?.[1];
    if (!version) throw new Error("No version in Cargo.toml");
    const places: [path: string, updated: string][] = [];
    const add = (path: string, updated: string, html: string) => {
        files.set(fileOf(path), html);
        files.set(shareImage(path), read(`src/assets${shareImage(path)}`));
        places.push([path, updated]);
    };
    for (const lang of LANGS) {
        for (const key of Object.keys(PATHS) as PageKey[])
            add(PATHS[key][lang], UPDATED, corePage(key, lang, asset, version));
        for (const guide of GUIDES[lang]) add(guide.path, guide.updated, guidePage(guide, asset));
        files.set(`${PATHS.home[lang]}404.html`, lostPage(lang, asset));
    }
    // One sitemap per language, like the other azvya.dev sites.
    const english = (path: string) => /^\/en(\/|$)/.test(path);
    const sitemap = (en: boolean) =>
        `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${places
            .filter(([path]) => english(path) === en)
            .map(([path, updated]) => `<url><loc>${ORIGIN}${path}</loc><lastmod>${updated}</lastmod></url>`)
            .join("")}</urlset>\n`;
    files.set("/sitemap.xml", sitemap(false));
    files.set("/en/sitemap.xml", sitemap(true));
    files.set("/llms.txt", overview());
    files.set("/robots.txt", `User-agent: *\nAllow: /\n\nSitemap: ${ORIGIN}/sitemap.xml\nSitemap: ${ORIGIN}/en/sitemap.xml\n`);
    files.set("/_headers", HEADERS);
    // The address this page had until 28 December 2026.
    files.set("/_redirects", `/pasang ${PATHS.install.id} 301\n`);
    return files;
}

if (import.meta.main) {
    const out = join(SITE, "build");
    rmSync(out, { force: true, recursive: true });
    for (const [path, data] of await render()) {
        mkdirSync(dirname(join(out, path)), { recursive: true });
        writeFileSync(join(out, path), data);
    }
    console.log("Built ./build");
}
