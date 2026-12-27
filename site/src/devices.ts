// The device list comes from docs/SUPPORTED_DEVICES.md, so the site and the repository never disagree.

import { readFileSync } from "node:fs";
import { join } from "node:path";

export type Status = "tested" | "reported" | "unknown" | "problem";
export interface Device {
    name: string;
    camera: string;
    status: Status;
    sources: string[];
}

const SECTIONS: Record<string, Status> = {
    "Tested with Sapa": "tested",
    "Reported by others to work with the same control": "reported",
    "Has the control, result unknown": "unknown",
    "Reported problems": "problem",
};

export function parseDevices(markdown: string): Device[] {
    const devices: Device[] = [];
    let status: Status | undefined;
    for (const line of markdown.split("\n")) {
        if (line.startsWith("## ")) status = SECTIONS[line.slice(3).trim()];
        if (!status || !line.startsWith("| ") || /^\| (Device|---)/.test(line)) continue;
        const cells = line.split("|").slice(1, -1).map((cell) => cell.trim());
        devices.push({
            name: cells[0],
            camera: cells[1].replaceAll("`", ""),
            status,
            sources: [...line.matchAll(/\]\((https:[^)]+)\)/g)].map((match) => match[1]),
        });
    }
    return devices;
}

export const DEVICES = parseDevices(
    readFileSync(join(import.meta.dir, "../../docs/SUPPORTED_DEVICES.md"), "utf8"),
);
