// Serves the site from memory on :4184, drawn anew for each page, with the real headers.
import { render } from "./build";

let files = await render();
Bun.serve({
    port: 4184,
    async fetch(request) {
        const { pathname } = new URL(request.url);
        if (!pathname.startsWith("/assets/")) files = await render();
        const path = [pathname, `${pathname}index.html`, `${pathname}.html`].find((p) => files.has(p));
        const lost = pathname.startsWith("/en/") ? "/en/404.html" : "/404.html";
        const headers = new Headers({ "Content-Type": Bun.file(path ?? lost).type });
        for (const [, name, value] of String(files.get("/_headers")).matchAll(/^ {2}([\w-]+): (.+)$/gm))
            if (!["Cache-Control", "Strict-Transport-Security"].includes(name)) headers.set(name, value);
        return new Response(files.get(path ?? lost), { headers, status: path ? 200 : 404 });
    },
});
console.log("http://localhost:4184");
