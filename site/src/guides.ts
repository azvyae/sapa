// The guides are Markdown files in guides/<language>/<slug>.md with a few lines about them on top.

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { COPY } from "./copy";
import { escape, LANGS, type Lang, other, PATHS } from "./site";

export interface Guide {
    lang: Lang;
    slug: string;
    path: string;
    title: string;
    h1: string;
    label: string;
    description: string;
    /** The same guide in the other language, when there is one. */
    pair?: string;
    next: string[];
    updated: string;
    body: string;
}

export const guidePath = (lang: Lang, slug: string) => `${PATHS.home[lang]}${slug}`;

function read(lang: Lang, file: string): Guide {
    const text = readFileSync(join(import.meta.dir, "guides", lang, file), "utf8");
    const [, top, body] = /^---\n(.+?)\n---\n(.+)$/s.exec(text) ?? [];
    if (!top) throw new Error(`${file} has no description on top`);
    const about = new Map(
        top.split("\n").map((line) => {
            const at = line.indexOf(": ");
            return [line.slice(0, at), line.slice(at + 2)] as const;
        }),
    );
    const need = (key: string) => {
        const value = about.get(key);
        if (!value) throw new Error(`${file} has no ${key}`);
        return value;
    };
    const slug = file.replace(/\.md$/, "");
    const pair = about.get("pair");
    return {
        lang,
        slug,
        path: guidePath(lang, slug),
        title: need("title"),
        h1: need("h1"),
        label: need("label"),
        description: need("description"),
        pair: pair && guidePath(other(lang), pair),
        next: need("next").split(" "),
        updated: about.get("updated") ?? "2026-12-27",
        body,
    };
}

/** In the order they are shown: the first ones answer the broadest questions. */
const ORDER: Record<Lang, string[]> = {
    id: [
        "windows-hello-di-linux",
        "face-unlock-ubuntu",
        "kamera-ir-laptop",
        "apakah-face-unlock-aman",
        "keyring-ubuntu",
        "sudo-tanpa-password",
        "fingerprint-ubuntu",
        "lupa-password-ubuntu",
        "cara-install-file-deb",
        "tpm-adalah",
    ],
    en: [
        "windows-hello-on-linux",
        "howdy-alternatives",
        "howdy-ubuntu",
        "face-unlock-fedora",
        "ir-camera-linux",
        "linux-enable-ir-emitter",
        "login-keyring-not-unlocked",
        "chrome-keyring-password",
        "is-face-unlock-safe",
        "sudo-fingerprint-face",
    ],
};

export const GUIDES = Object.fromEntries(
    LANGS.map((lang) => {
        const found = readdirSync(join(import.meta.dir, "guides", lang)).map((file) => read(lang, file));
        const place = (g: Guide) => {
            const at = ORDER[lang].indexOf(g.slug);
            if (at < 0) throw new Error(`${g.slug} is missing in the order`);
            return at;
        };
        return [lang, found.sort((a, b) => place(a) - place(b))];
    }),
) as Record<Lang, Guide[]>;

const idOf = (html: string) =>
    html
        .replace(/<[^>]+>|&\w+;/g, "")
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, "-")
        .replace(/^-|-$/g, "");

/** Markdown as HTML, and its main headings for the list of contents. */
export function article(lang: Lang, markdown: string): { html: string; contents: { id: string; text: string }[] } {
    const contents: { id: string; text: string }[] = [];
    const t = COPY[lang];
    const html = Bun.markdown.render(markdown, {
        text: (text) => escape(text),
        heading: (inner, { level }) => {
            const id = idOf(inner);
            if (level === 2) contents.push({ id, text: inner });
            return `<h${level} id="${id}">${inner}</h${level}>\n`;
        },
        paragraph: (inner) => `<p>${inner}</p>\n`,
        strong: (inner) => `<strong>${inner}</strong>`,
        emphasis: (inner) => `<em>${inner}</em>`,
        codespan: (inner) => `<code>${inner}</code>`,
        link: (inner, { href }) => `<a href="${escape(href)}">${inner}</a>`,
        list: (inner, { ordered, start }) =>
            ordered ? `<ol${start && start > 1 ? ` start="${start}"` : ""}>${inner}</ol>\n` : `<ul>${inner}</ul>\n`,
        listItem: (inner) => `<li>${inner}</li>`,
        // Only what can be typed gets a button; samples of output have no language.
        code: (inner, meta) => {
            const code = inner.trimEnd();
            const copy = `<button type="button" data-copy="${code}" data-done="${t.copied}">${t.copy}</button>`;
            return `<div class="code"><pre tabindex="0"><code>${code}</code></pre>${meta?.language ? copy : ""}</div>\n`;
        },
        table: (inner) => `<div class="wide" tabindex="0"><table>${inner}</table></div>\n`,
        thead: (inner) => `<thead>${inner}</thead>`,
        tbody: (inner) => `<tbody>${inner}</tbody>`,
        tr: (inner) => `<tr>${inner}</tr>`,
        th: (inner) => `<th scope="col">${inner}</th>`,
        td: (inner) => `<td>${inner}</td>`,
    });
    return { html, contents };
}
