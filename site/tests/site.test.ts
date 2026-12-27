import { expect, test } from "bun:test";
import { render } from "../scripts/build";
import { COPY, REPORT } from "../src/copy";
import { DEVICES } from "../src/devices";
import { boundedPosition, presets, retarget, motionAt, startMotion } from "../src/motion/smooth.js";

const files = await render();
const page = (path: string) => String(files.get(path));

test("every section of the device document is on the site", () => {
    for (const status of ["tested", "reported", "unknown", "problem"] as const)
        expect(DEVICES.some((d) => d.status === status)).toBe(true);
    for (const d of DEVICES) expect(d.name.length > 3 && !/[|`]/.test(d.name + d.camera)).toBe(true);
    // Whatever was not tested here names its source.
    for (const d of DEVICES) if (d.status !== "tested") expect(d.sources.length).toBeGreaterThan(0);
    for (const path of ["/index.html", "/en/index.html"])
        expect(page(path).match(/<tr data-name/g)?.length).toBe(DEVICES.length);
});

test("reports go to a form that exists in this repository", async () => {
    const form = new URL(REPORT).searchParams.get("template");
    expect(await Bun.file(`${import.meta.dir}/../../.github/ISSUE_TEMPLATE/${form}`).exists()).toBe(true);
    for (const path of ["/index.html", "/en/index.html"])
        expect(page(path).split(`href="${REPORT}"`).length).toBeGreaterThan(3);
});

test("links to files and sections on this site lead somewhere", () => {
    for (const [path, body] of files) {
        if (!path.endsWith(".html")) continue;
        for (const [, link] of String(body).matchAll(/(?:href|src)="(\/[^"]*)"/g)) {
            const [file, id] = link.split("#");
            const target = file.endsWith("/") ? `${file}index.html` : file;
            expect(files.has(target)).toBe(true);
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
});

test("springs keep their speed and pulls resist", () => {
    expect(boundedPosition(1688, 0, 844, 844) - 844).toBeCloseTo(299.48, 1);
    const rising = startMotion(presets.smooth, 0, 1, 0, 0);
    expect(motionAt(rising, 0.12).v).toBeCloseTo(4.19, 1);
    expect(motionAt(retarget(rising, 0, 0.12), 0.12).v).toBeCloseTo(4.19, 1);
});
