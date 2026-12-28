import { expect, test } from "bun:test";
import { render } from "../scripts/build";
import { COPY } from "../src/copy";
import { DEVICES } from "../src/devices";
import { GUIDES } from "../src/guides";
import { boundedPosition, presets, retarget, motionAt, startMotion } from "../src/motion/smooth.js";
import { fileOf, KOFI, LANGS, ORIGIN, PATHS, REPO, REPORT } from "../src/site";

const files = await render();
const page = (path: string) => String(files.get(path));
/** Every page that search engines may show, by address. */
const pages = [...(page("/sitemap.xml") + page("/en/sitemap.xml")).matchAll(/<loc>([^<]+)<\/loc>/g)].map(([, url]) => {
    const path = url.slice(ORIGIN.length);
    return { path, html: page(fileOf(path)) };
});
const one = (html: string, pattern: RegExp) => pattern.exec(html)?.[1].replaceAll("&quot;", '"') ?? "";

test("every section of the device document is on the site", () => {
    for (const status of ["tested", "reported", "unknown", "problem"] as const)
        expect(DEVICES.some((d) => d.status === status)).toBe(true);
    for (const d of DEVICES) expect(d.name.length > 3 && !/[|`]/.test(d.name + d.camera)).toBe(true);
    // Whatever was not tested here names its source.
    for (const d of DEVICES) if (d.status !== "tested") expect(d.sources.length).toBeGreaterThan(0);
    for (const path of ["/laptop.html", "/en/laptops.html"])
        expect(page(path).match(/<tr data-name/g)?.length).toBe(DEVICES.length);
});

test("reports go to a form that exists in this repository", async () => {
    const form = new URL(REPORT).searchParams.get("template");
    expect(await Bun.file(`${import.meta.dir}/../../.github/ISSUE_TEMPLATE/${form}`).exists()).toBe(true);
    for (const { html } of pages) expect(html).toContain(`href="${REPORT}"`);
});

test("links to files and sections on this site lead somewhere", () => {
    for (const [path, body] of files) {
        if (!path.endsWith(".html")) continue;
        for (const [, link] of String(body).matchAll(/(?:href|src)="(\/[^"]*)"/g)) {
            const [file, id] = link.split("#");
            const target = files.has(file) ? file : fileOf(file);
            expect(files.has(target) ? "" : `${path} links to ${link}`).toBe("");
            if (id) expect(page(target)).toContain(`id="${id}"`);
        }
    }
});

test("nothing inline that the content policy would block", () => {
    for (const [path, body] of files) {
        if (!path.endsWith(".html")) continue;
        expect(String(body)).not.toMatch(/ style="| on[a-z]+="|<style/);
        expect(String(body)).not.toMatch(/<script(?![^>]*(src=|application\/ld\+json))/);
    }
});

test("copy keeps the house rules", () => {
    for (const text of JSON.stringify(COPY).split('","')) expect(text).not.toMatch(/[—–]/);
    for (const g of LANGS.flatMap((lang) => GUIDES[lang])) expect(g.body + g.title + g.description).not.toMatch(/[—–]/);
});

test("ten guides in each language, long enough to answer and with their sources", () => {
    for (const lang of LANGS) {
        expect(GUIDES[lang].length).toBe(10);
        for (const g of GUIDES[lang]) {
            expect(g.body.split(/\s+/).length).toBeGreaterThan(400);
            expect(g.body).toMatch(/\n## (Sources|Sumber)\n/);
            expect(g.next.length).toBe(3);
            expect(g.next).not.toContain(g.slug);
            // Someone in a hurry reads the first lines only, so the answer is there.
            expect(g.body.indexOf("\n## ")).toBeGreaterThan(180);
        }
    }
    expect(pages.length).toBe(2 * (Object.keys(PATHS).length + 10));
});

test("every page introduces itself to search engines in its own words", () => {
    const seen = new Set<string>();
    for (const { path, html } of pages) {
        const [title, about] = [one(html, /<title>([^<]+)/), one(html, /name="description" content="([^"]+)"/)];
        expect(title.length > 60 || title.length < 40 ? `${path}: ${title.length} ${title}` : "").toBe("");
        expect(about.length > 160 || about.length < 120 ? `${path}: ${about.length} ${about}` : "").toBe("");
        for (const text of [title, about]) {
            expect(seen.has(text)).toBe(false);
            seen.add(text);
        }
        expect(html.match(/<h1/g)?.length).toBe(1);
        expect(html).toContain(`<link rel="canonical" href="${ORIGIN}${path}">`);
        expect(html).toMatch(new RegExp(`<html lang="${path.startsWith("/en") ? "en" : "id"}">`));
        expect(files.has(one(html, /og:image" content="https:\/\/[^/]+([^"]+)"/))).toBe(true);
        const ids = [...html.matchAll(/ id="([^"]+)"/g)].map((m) => m[1]);
        expect(new Set(ids).size).toBe(ids.length);
        for (const [, data] of html.matchAll(/<script type="application\/ld\+json">(.+?)<\/script>/g)) JSON.parse(data);
    }
});

test("translations point at each other", () => {
    const links = (html: string) =>
        new Map([...html.matchAll(/hreflang="([\w-]+)" href="https:\/\/[^/]+([^"]+)"/g)].map((m) => [m[1], m[2]]));
    let paired = 0;
    for (const { path, html } of pages) {
        const mine = links(html);
        if (!mine.size) continue;
        paired++;
        expect(mine.get("x-default")).toBe(mine.get("en"));
        expect([mine.get("id"), mine.get("en")]).toContain(path);
        for (const to of mine.values()) expect(links(page(fileOf(to)))).toEqual(mine);
    }
    expect(paired).toBeGreaterThanOrEqual(12);
});

test("GitHub, both languages and Ko-fi are in the bar of every page", () => {
    for (const { html } of pages) {
        const bar = one(html, /<header class="top">(.+?)<\/header>/s);
        for (const part of [`href="${REPO}"`, `href="${KOFI}"`, ">ID</", ">EN</"]) expect(bar).toContain(part);
    }
});

test("springs keep their speed and pulls resist", () => {
    expect(boundedPosition(1688, 0, 844, 844) - 844).toBeCloseTo(299.48, 1);
    const rising = startMotion(presets.smooth, 0, 1, 0, 0);
    expect(motionAt(rising, 0.12).v).toBeCloseTo(4.19, 1);
    expect(motionAt(retarget(rising, 0, 0.12), 0.12).v).toBeCloseTo(4.19, 1);
});

test("each language has its own sitemap, and robots.txt lists both", () => {
    const paths = (file: string) => [...page(file).matchAll(/<loc>([^<]+)<\/loc>/g)].map(([, url]) => new URL(url).pathname);
    const [id, en] = [paths("/sitemap.xml"), paths("/en/sitemap.xml")];
    expect(en.length).toBe(id.length);
    expect(en.every((path) => /^\/en(\/|$)/.test(path))).toBe(true);
    expect(id.some((path) => /^\/en(\/|$)/.test(path))).toBe(false);
    for (const file of ["/sitemap.xml", "/en/sitemap.xml"]) expect(page("/robots.txt")).toContain(`Sitemap: ${ORIGIN}${file}\n`);
});

test("only the sitemaps may have inline styles, for Chrome's own XML viewer", () => {
    const blocks = page("/_headers").trim().split("\n\n");
    const loose = blocks.filter((block) => block.includes("unsafe"));
    expect(loose.map((block) => block.split("\n")[0])).toEqual(["/sitemap.xml", "/en/sitemap.xml"]);
    for (const block of loose) {
        expect(block.split("\n")[1]).toBe("  ! Content-Security-Policy");
        expect(block).toContain("style-src 'unsafe-inline'; img-src data:");
    }
});
