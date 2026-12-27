// Writes the whole site into ./build: pages, hashed assets, sitemap, robots and headers.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, extname, join } from "node:path";
import { LANGS, ORIGIN, ROOT } from "../src/copy";
import { FRAMES, PEAK } from "../src/frames";
import { homePage, lostPage } from "../src/page";

const SITE = join(import.meta.dir, "..");
const read = (path: string) => readFileSync(join(SITE, path));

const HEADERS = `/*
  Strict-Transport-Security: max-age=31536000; includeSubDomains
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), geolocation=(), microphone=(), payment=()

/assets/*
  Cache-Control: public, max-age=31536000, immutable
`;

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
    for (const lang of LANGS) {
        files.set(`${ROOT[lang]}index.html`, homePage(lang, asset, version));
        files.set(`${ROOT[lang]}404.html`, lostPage(lang, asset, version));
        files.set(`/og-${lang}.png`, read(`src/assets/og-${lang}.png`));
    }
    const alternates = LANGS.map((l) => `<xhtml:link rel="alternate" hreflang="${l}" href="${ORIGIN}${ROOT[l]}"/>`).join("");
    files.set(
        "/sitemap.xml",
        `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">${LANGS.map((l) => `<url><loc>${ORIGIN}${ROOT[l]}</loc>${alternates}</url>`).join("")}</urlset>\n`,
    );
    files.set("/robots.txt", `User-agent: *\nAllow: /\n\nSitemap: ${ORIGIN}/sitemap.xml\n`);
    files.set("/_headers", HEADERS);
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
