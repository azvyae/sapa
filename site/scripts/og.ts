// Draws the share image of every page into src/assets/og. Run it after a title changed:
//   bun scripts/og.ts [word in the address]     (needs google-chrome and ffmpeg)
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $ } from "bun";
import { MARK } from "../src/art";
import { COPY } from "../src/copy";
import { GUIDES } from "../src/guides";
import { escape, LANGS, type PageKey, PATHS, shareImage } from "../src/site";

const SITE = join(import.meta.dir, "..");
const only = process.argv[2] ?? "";
const work = join(tmpdir(), `sapa-og-${process.pid}`);
mkdirSync(work);
mkdirSync(join(SITE, "src/assets/og"), { recursive: true });
const inline = (file: string, type: string) =>
    `data:${type};base64,${readFileSync(join(SITE, "src/assets", file)).toString("base64")}`;
const font = inline("gabarito.woff2", "font/woff2");

for (const lang of LANGS) {
    const t = COPY[lang];
    const scene = inline(`scene-${lang}.png`, "image/png");
    const pages: [string, string][] = [
        ...(Object.keys(PATHS) as PageKey[]).map((key): [string, string] => {
            const name = { home: t.h1, how: t.howPage, laptops: t.devicesTitle, install: t.installTitle, safety: t.safetyTitle, guides: t.guidesTitle };
            return [PATHS[key][lang], name[key]];
        }),
        ...GUIDES[lang].map((g): [string, string] => [g.path, g.h1]),
    ];
    for (const [path, title] of pages) {
        if (!shareImage(path).includes(only)) continue;
        const size = title.length > 40 ? 66 : title.length > 26 ? 76 : 88;
        const html = `<meta charset="utf-8"><style>@font-face{font-family:G;src:url(${font});font-weight:400 900}
body{margin:0;width:1200px;height:630px;background:url(${scene}) right/auto 630px no-repeat #ff6b66;font-family:G;color:#1f1729;overflow:hidden}
div{position:absolute;left:0;top:0;width:593px;height:630px;box-sizing:border-box;padding:52px 40px 60px 68px;display:flex;flex-direction:column;background:#ff6b66}
b{display:flex;align-items:center;gap:14px;font-size:40px;font-weight:800;letter-spacing:-.02em}svg{width:52px;height:52px}
h1{font-size:${size}px;line-height:1;letter-spacing:-.03em;font-weight:800;margin:auto 0;text-wrap:balance}</style><div><b>${MARK}Sapa</b><h1>${escape(title)}</h1></div>`;
        const file = join(work, "page.html");
        writeFileSync(file, html);
        await $`google-chrome --headless --no-first-run --user-data-dir=${work}/chrome --hide-scrollbars --window-size=1200,630 --screenshot=${work}/shot.png file://${file}`.quiet();
        await $`ffmpeg -v error -y -i ${work}/shot.png -q:v 3 ${join(SITE, `src/assets${shareImage(path)}`)}`;
        console.log(shareImage(path));
    }
}
rmSync(work, { recursive: true });
