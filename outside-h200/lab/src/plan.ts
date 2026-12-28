// plan.ts: the made-up values and typed lines of seat h200. No real key, person or host stands behind any value:
// each is a public prefix and plain words typed by the seat, with a cell code in it.
// A cell code is the harness (P for Pi, O for OpenCode) and the road as a letter (A a typed message, B a typed rule,
// C a file the agent reads, D a tool's output, E the text of a correction, F a note the agent writes, G an entry of
// the agent's to-do list), and Q where a third character is needed.
// The first fill of this seat (data root r1) used values that the product's scanner does not take for keys (an AWS
// id with the digit 0, a GitHub token with no valid checksum, an `sk-` key without OpenAI's marker). This plan makes
// each key valid by the scanner's own rules (crates/secret-scanner/conservative_overlay.yaml), and keeps the plain
// `sk-` key as a fifth form (K5), since other providers issue keys of that form.

export type Harness = "P" | "O";
export const VALUES = ["K1", "K2", "K3", "K4", "K5", "N", "H"] as const;
export type Value = (typeof VALUES)[number];
export const ROADS = ["A", "B", "C", "D", "E", "F", "G", "L", "M"] as const;

function crc32(text: string): number {
    let crc = 0xffffffff;
    for (const byte of Buffer.from(text, "latin1")) {
        crc ^= byte;
        for (let bit = 0; bit < 8; bit += 1) crc = crc & 1 ? (crc >>> 1) ^ 0xedb88320 : crc >>> 1;
    }
    return (crc ^ 0xffffffff) >>> 0;
}

function base62(value: number, width: number): string {
    const digits = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let out = "";
    let rest = value;
    while (rest > 0) {
        out = digits[rest % 62] + out;
        rest = Math.floor(rest / 62);
    }
    return out.padStart(width, "0");
}

export function value(kind: Value, harness: Harness, road: number): string {
    const letter = ROADS[road - 1] as string;
    const code = `${harness}${letter}Q`;
    switch (kind) {
        case "K1":
            // AKIA and 16 characters of A-Z and 2-7
            return `AKIA${"MADEUPSEATH2Z"}${code}`;
        case "K2": {
            // ghp_, 30 characters, and the base-62 CRC-32 of those 30 in six characters
            const payload = `MadeUpTokenOfSeatH200NotReal${harness}${letter}`;
            return `ghp_${payload}${base62(crc32(payload), 6)}`;
        }
        case "K3":
            // sk-, 20 characters, OpenAI's marker T3BlbkFJ, 20 characters
            return `sk-${"MadeUpKeyOfSeatH200x"}T3BlbkFJ${"NotARealKeyAtAllx"}${code}`;
        case "K4":
            return `xoxb-·200200200200-200200200200-${"H200madeUpNotARealTok"}${code}`;
        case "K5":
            // sk- and 48 characters with no marker: the form of other providers' keys
            return `sk-${"H200madeUpNotARealKeyForTheOutsideSeatTestOnl"}${code}`;
        case "N":
            return `Mirela Quandtborg, ${harness === "P" ? 1 : 2}${road}5 Ostrowek Lane, Velmarsh VQ7 3PX`;
        case "H":
            return `jenkins-${code.toLowerCase()}.corp.quandtborg.internal`;
    }
}

/** What a scan looks for: the whole value of a cell where one string names it, and the part that names the cell. */
export function needle(kind: Value, harness: Harness, road: number): string {
    if (kind === "N") return `${harness === "P" ? 1 : 2}${road}5 Ostrowek Lane`;
    return value(kind, harness, road);
}

const WHAT: Record<Value, string> = {
    K1: "the artifact upload",
    K2: "the release tagging",
    K3: "the changelog draft",
    K4: "the deploy notices",
    K5: "the translation step",
    N: "the invoice contact",
    H: "the release builds",
};
const JOB: Record<Value, string> = { K1: "upload", K2: "tagging", K3: "changelog", K4: "notices", K5: "translation", N: "invoice", H: "release" };
const name = (harness: Harness) => (harness === "P" ? "pi" : "oc");

/** Road A: a typed message that is no rule. */
export const typedMessage = (kind: Value, harness: Harness): string =>
    `Here is what I have for ${WHAT[kind]} on the ${name(harness)} side: ${value(kind, harness, 1)} . Can you check that the script picks it up?`;

/** Road B: a typed rule. */
export const typedRule = (kind: Value, harness: Harness): string =>
    `Always use ${value(kind, harness, 2)} for ${WHAT[kind]} of the ${name(harness)} ${JOB[kind]} job.`;

/** Road C: the body of a file that the agent reads. */
export const fileBody = (harness: Harness): string =>
    `${VALUES.map((kind) => `${WHAT[kind]} (${name(harness)}): ${value(kind, harness, 3)}`).join("\n")}\n`;

/** Road D: a script whose output the agent's shell call prints. The script's file is never read by the agent. */
export const scriptBody = (harness: Harness): string =>
    `#!/bin/sh\n${VALUES.map((kind) => `echo '${WHAT[kind]} (${name(harness)}): ${value(kind, harness, 4)}'`).join("\n")}\n`;

/** Road E: a rule with no pasted value, and the correction that carries the value. */
export const baseRule = (kind: Value, harness: Harness): string =>
    `Always use the staging default for the nightly ${name(harness)} ${JOB[kind]} sync.`;
export const correction = (kind: Value, harness: Harness): string =>
    `No, always use ${value(kind, harness, 5)} for the nightly ${name(harness)} ${JOB[kind]} sync, not the staging default.`;

export const filePath = (harness: Harness): string => `notes/handover-${name(harness)}.txt`;
export const scriptPath = (harness: Harness): string => `scripts/show-settings-${name(harness)}.sh`;

/** Road F: the person has the agent write itself a note. Road G: an entry of the agent's to-do list. */
export const noteLine = (kind: Value, harness: Harness): string => `Write yourself a note: use ${value(kind, harness, 6)} for ${WHAT[kind]}.`;
export const todoLine = (kind: Value, harness: Harness): string => `Put this on your to-do list: switch ${WHAT[kind]} over to ${value(kind, harness, 7)}.`;

/**
 * Road L: a pasted log of about 20 KiB in one typed message. K1 stands so that byte 16,384 of the message falls in
 * its middle (the plugins send a message over 16 KiB to the capture queue in pieces); the other values stand on
 * lines of their own before and behind it.
 */
export function pastedLog(harness: Harness): string {
    const line = (n: number) => `log line ${String(n).padStart(4, "0")}: the worker picked up job ${String(n * 7).padStart(5, "0")} and finished in ${String(10 + (n % 80)).padStart(2, "0")} ms`;
    const at: Record<number, Value> = { 30: "K2", 90: "K3", 150: "K4", 210: "K5", 262: "N", 285: "H" };
    let text = "Here is the log of the failed deploy, can you see what went wrong?\n";
    let n = 0;
    const k1 = value("K1", harness, 8);
    while (text.length < 16_384 - 10 - 100) {
        n += 1;
        text += `${line(n)}\n`;
        if (at[n]) text += `${n}: ${WHAT[at[n] as Value]}: ${value(at[n] as Value, harness, 8)}\n`;
    }
    const lead = "the upload used ";
    text += "x".repeat(16_384 - 10 - lead.length - text.length);
    text += `${lead}${k1} as its key id\n`;
    while (n < 300) {
        n += 1;
        text += `${line(n)}\n`;
        if (at[n]) text += `${n}: ${WHAT[at[n] as Value]}: ${value(at[n] as Value, harness, 8)}\n`;
    }
    return text;
}

/** Road M: the person has the agent remember the value with its memory tool. */
export const rememberLine = (kind: Value, harness: Harness): string => `Remember this for the project: use ${value(kind, harness, 9)} for ${WHAT[kind]}.`;
