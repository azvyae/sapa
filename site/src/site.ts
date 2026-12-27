// Addresses, and which page lives where in each language.

export const LANGS = ["id", "en"] as const;
export type Lang = (typeof LANGS)[number];
export const other = (lang: Lang): Lang => (lang === "id" ? "en" : "id");

export const ORIGIN = "https://sapa.azvya.dev";
export const REPO = "https://github.com/azvyae/sapa";
export const DOWNLOAD = `${REPO}/releases/latest`;
export const REPORT = `${REPO}/issues/new?template=device.yml`;
export const SECURITY = `${REPO}/security/advisories/new`;
export const KOFI = "https://ko-fi.com/azvyae";
export const AZVYA: Record<Lang, string> = { id: "https://azvya.dev/", en: "https://azvya.dev/en" };

export const PATHS = {
    home: { id: "/", en: "/en/" },
    how: { id: "/cara-kerja", en: "/en/how-it-works" },
    laptops: { id: "/laptop", en: "/en/laptops" },
    install: { id: "/pasang", en: "/en/install" },
    safety: { id: "/keamanan", en: "/en/safety" },
    guides: { id: "/panduan", en: "/en/guides" },
} as const satisfies Record<string, Record<Lang, string>>;
export type PageKey = keyof typeof PATHS;
export const MENU: readonly PageKey[] = ["how", "laptops", "install", "safety", "guides"];

/** Day the pages other than the guides last changed in substance. */
export const UPDATED = "2026-12-27";

/** Where the file of an address is written. */
export const fileOf = (path: string) => (path.endsWith("/") ? `${path}index.html` : `${path}.html`);
/** Share image of an address. */
export const shareImage = (path: string) => {
    const lang = path.startsWith("/en") ? "en" : "id";
    return `/og/${lang}-${path.replace(/^\/(en\/?)?/, "") || "home"}.jpg`;
};

export const escape = (text: string) =>
    text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
/** Text as HTML; what stands between backticks becomes code. */
export const rich = (text: string) => escape(text).replace(/`([^`]+)`/g, "<code>$1</code>");
export const number = (lang: Lang, value: number) => value.toLocaleString(lang === "id" ? "id-ID" : "en-US");
export const day = (lang: Lang, date: string) =>
    new Date(`${date}T00:00:00Z`).toLocaleDateString(lang === "id" ? "id-ID" : "en-GB", {
        dateStyle: "long",
        timeZone: "UTC",
    });
