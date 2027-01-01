// Outside seat h583: a generated set of rejected-approach texts, and the plugin's verdict on each.
// Usage: bun gen.ts <count> <seed> <corpus-out> <ts-verdicts-out>
// Each corpus line: <hex of the summary's UTF-8> <now1> <now2> <now3>
// Each verdict line: three characters, 1 = expired at that instant, 0 = not.
import {
    antiMemoryExpired,
    parseAntiMemoryContent,
} from "/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/anti-memory";
import { writeFileSync } from "node:fs";

const [countArg, seedArg, corpusOut, verdictOut] = process.argv.slice(2);
const count = Number(countArg);
let state = BigInt(seedArg) || 1n;
function next(): number {
    // xorshift64*
    state ^= state >> 12n;
    state ^= (state << 25n) & 0xffffffffffffffffn;
    state ^= state >> 27n;
    return Number(((state * 0x2545f4914f6cdd1dn) & 0xffffffffffffffffn) >> 11n) / 2 ** 53;
}
const pick = <T>(list: readonly T[]): T => list[Math.floor(next() * list.length)] as T;
const chance = (p: number) => next() < p;

const WS = [
    " ", "\t", "\u000b", "\u000c", "\u00a0", "\ufeff", "\u1680", "\u2000", "\u2003", "\u200a",
    "\u2028", "\u2029", "\u202f", "\u205f", "\u3000", "\u0085", "\u180e", "\u200b", "\u200c",
    "\u200d", "\u2060", "\u001c", "\u001d", "\u001e", "\u001f", "\u0000", "\r", "",
];
const WS_TRIM = [" ", "\t", "\u000b", "\u000c", "\u00a0", "\ufeff", "\u1680", "\u2000", "\u2003", "\u200a", "\u2028", "\u2029", "\u202f", "\u205f", "\u3000", "\r"];
const EOL = ["\n", "\n", "\n", "\r\n", "\r", "\n\r", "\u2028", "\u2029", "\u0085", "\u000b", "\u000c", "\n\n", "\r\n\r\n"];
const LABELS = [
    "Trigger", "Rejected strategy", "Rejection reason", "Safer alternative", "Preconditions",
    "Attempted approach", "Observed failure", "Root cause", "Recovery", "Non-applicable when", "Expires at",
];
const ODD_LABELS = [
    "trigger", "TRIGGER", "Expires At", "expires at", "Expires  at", "Expires\u00a0at", "Expires_at", "ExpiresAt",
    "Expires at ", " Expires at", "Expiry", "Expires", "Note", "", " ", "Rejected Strategy", "Non-applicable When",
    "Expires at\u200b", "\ufeffExpires at", "Expires at\u0085", "Expires\tat", "Trigger\u3000",
];
const NOW = 1_800_000_000_000;
const EXPIRY = [
    "1", "0", "00", "01", "000000000000000000000000000000000000000000000007", String(NOW - 1), String(NOW),
    String(NOW + 1), "1800000000", "9007199254740991", "9007199254740992", "9007199254740993",
    "09007199254740991", "18446744073709551615", "18446744073709551616", "99999999999999999999999999",
    "+5", "-5", "5.0", "5e3", "0x10", "1_000", "\uff11\uff12\uff13", "\u0661\u0662\u0663", "", " ", "12 34",
    "12\t", "12\u00a0", "\ufeff12", "12\u200b", "12\u0085", "12\r", "Infinity", "NaN", "null", "2027-06-01",
    "2027-06-01T00:00:00Z", "in 90 days", "never", "1e15", "12,000", "12.", ".5", "1800000000000ms",
    "\u200b1800000000000", "1800000000000\u2028", "\u20281800000000000", "1800000000000\u180e",
];
const TEXT = ["deploy", "force push", "loses history", "a b", "x", "\u200b", "\u3000", "\u0085", "\u180e", "", " ", "a: b", ":", "\ufeff"];

function line(label: string, value: string): string {
    const sep = chance(0.04) ? pick(["", "\uff1a", "::", " - ", "=", ";"]) : ":";
    const pad = () => (chance(0.02) ? pick(WS) : chance(0.12) ? pick(WS_TRIM) : chance(0.3) ? " " : "");
    return `${pad()}${label}${pad()}${sep}${pad()}${value}${pad()}`;
}

function sample(): string {
    if (chance(0.005)) return pick(["", "\n", "\n\n\n", " ", "\ufeff", ":", "Expires at: 1"]);
    const lines: string[] = [];
    const required = LABELS.slice(0, 3);
    for (const label of required) {
        if (chance(0.01)) continue;
        lines.push(line(chance(0.01) ? pick(ODD_LABELS) : label, chance(0.03) ? pick(TEXT) : "zeta words"));
    }
    for (const label of LABELS.slice(3, 10)) {
        if (chance(0.25)) lines.push(line(chance(0.01) ? pick(ODD_LABELS) : label, chance(0.8) ? "some text" : pick(TEXT)));
    }
    if (chance(0.9)) {
        const label = chance(0.05) ? pick(ODD_LABELS) : "Expires at";
        lines.push(line(label, chance(0.5) ? String(NOW) : pick(EXPIRY)));
    }
    if (chance(0.02)) lines.push(line(pick(LABELS), pick(EXPIRY)));
    if (chance(0.05)) lines.push(pick(WS_TRIM));
    if (chance(0.01)) lines.push(pick(TEXT));
    if (chance(0.1)) lines.sort(() => next() - 0.5);
    let text = "";
    for (let i = 0; i < lines.length; i++) {
        text += lines[i];
        if (i + 1 < lines.length || chance(0.3)) text += chance(0.15) ? pick(EOL) : "\n";
    }
    if (chance(0.03)) text = pick(WS) + text;
    // One random edit now and then: insert, delete or double a character.
    if (chance(0.04) && text.length > 0) {
        const at = Math.floor(next() * text.length);
        const kind = pick(["insert", "delete", "double"]);
        if (kind === "insert") text = text.slice(0, at) + pick([...WS, ":", "\n", "0", "9"]) + text.slice(at);
        if (kind === "delete") text = text.slice(0, at) + text.slice(at + 1);
        if (kind === "double") text = text.slice(0, at) + text[at] + text.slice(at);
    }
    return text;
}

function expiryOf(text: string): number | null | "throws" {
    try {
        return parseAntiMemoryContent(text).expiresAt ?? null;
    } catch {
        return "throws";
    }
}
function expiredAt(text: string, now: number): boolean {
    // As `isServedMemoryDecisionRow` reads it: an unparseable summary never counts as expired.
    try {
        return antiMemoryExpired(parseAntiMemoryContent(text), now);
    } catch {
        return false;
    }
}

const corpus: string[] = [];
const verdicts: string[] = [];
const classes = { expiry: 0, none: 0, throws: 0 };
for (let i = 0; i < count; i++) {
    const text = sample();
    // A lone surrogate has no UTF-8; the generator makes none, and this guards an edit that split a pair.
    if (text !== text.toWellFormed()) {
        i--;
        continue;
    }
    const expiry = expiryOf(text);
    if (expiry === "throws") classes.throws++;
    else if (expiry === null) classes.none++;
    else classes.expiry++;
    const nows =
        typeof expiry === "number"
            ? [Math.max(expiry - 1, 0), expiry, Number.MAX_SAFE_INTEGER]
            : [1, NOW, Number.MAX_SAFE_INTEGER];
    corpus.push(`${Buffer.from(text, "utf8").toString("hex")} ${nows.join(" ")}`);
    verdicts.push(nows.map((now) => (expiredAt(text, now) ? "1" : "0")).join(""));
}
writeFileSync(corpusOut as string, `${corpus.join("\n")}\n`);
writeFileSync(verdictOut as string, `${verdicts.join("\n")}\n`);
console.log(JSON.stringify({ count, classes }));
