// Seat h197: the ten made-up kinds of a typed rule, written with escapes where the bytes matter, and the queries
// asked of each. `bun kinds.ts <dir>` writes kinds.json, one text file a rule (rule-<id>.txt), and script.json for
// the scripted extractor (each rule quoted whole, byte for byte; a correction names what it replaces).
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ZWJ = "\u200d";
const VS16 = "\ufe0f";
const NBSP = "\u00a0";
const family = `\u{1F468}${ZWJ}\u{1F469}${ZWJ}\u{1F467}${ZWJ}\u{1F466}`; // man, woman, girl, boy joined
const thumbs = "\u{1F44D}\u{1F3FD}"; // thumbs up with a skin tone
const flags = "\u{1F1E9}\u{1F1EA}\u{1F1EB}\u{1F1F7}"; // DE FR as regional indicators
const heart = `\u2764${VS16}${ZWJ}\u{1F525}`; // heart on fire
const astronaut = `\u{1F9D1}\u{1F3FF}${ZWJ}\u{1F680}`;
const rainbow = `\u{1F3F3}${VS16}${ZWJ}\u{1F308}`;

const french = "Nomme chaque t\u00e2che planifi\u00e9e d'apr\u00e8s son cr\u00e9neau, comme \u00ab t\u00e2che-\u00e9clair \u00bb.";

// 3,000 ASCII characters on one line: a start word, a middle word and an end word of the seat's own.
function longLine(): string {
    const head = "Never import any of the retired modules zqstart";
    const tail = " and zqend.";
    const mid = ", zqmiddle";
    let names = "";
    let n = 0;
    const half = (3000 - head.length - tail.length - mid.length) / 2;
    let first = "";
    let second = "";
    while (first.length + 9 <= half) first += `, mod${String(++n).padStart(4, "0")}`;
    while (head.length + first.length + mid.length + second.length + tail.length + 9 <= 3000)
        second += `, mod${String(++n).padStart(4, "0")}`;
    names = first + mid + second;
    let line = head + names + tail;
    // pad with a last short name so the line is exactly 3,000 characters
    const pad = 3000 - line.length;
    if (pad > 0) line = head + first + mid + second + ", " + "x".repeat(Math.max(0, pad - 2)) + tail;
    return line;
}

// 700 kana and kanji (2,100 bytes of UTF-8) on one line, for the bounds that count bytes.
const longJa = `\u6b21\u306e\u53e4\u3044\u90e8\u54c1\u306f\u4f7f\u308f\u306a\u3044\u3067\u304f\u3060\u3055\u3044\u3001\u59cb\u307e\u308a\u6885${"\u3001\u90e8\u54c1\u3042\u3044\u3046\u3048\u304a".repeat(84)}\u3001\u7d42\u308f\u308a\u677e\u3002`;

export interface Kind {
    id: string;
    kind: string;
    text: string;
    /** label -> query */
    queries: Record<string, string>;
    /** typed later in the same project */
    correction?: { text: string; replacesKey: string };
    /** where the extractor quotes less than the whole message */
    quote?: string;
}

export const KINDS: Kind[] = [
    {
        id: "k01-de",
        kind: "German, umlauts and a compound",
        text: "Schreibe jede Fehlermeldung des Donaudampfschifffahrtsmoduls in Gro\u00dfbuchstaben, au\u00dfer in Pr\u00fcfl\u00e4ufen.",
        queries: {
            word: "Fehlermeldung",
            part: "schifffahrt",
            case: "PR\u00dcFL\u00c4UFEN",
            "case-ss": "GROSSBUCHSTABEN",
        },
        correction: {
            text: "Korrektur: Schreibe jede Fehlermeldung des Donaudampfschifffahrtsmoduls in Kleinbuchstaben, nicht in Gro\u00dfbuchstaben.",
            replacesKey: "in Gro\u00dfbuchstaben, au\u00dfer",
        },
    },
    {
        id: "k02-ja",
        kind: "Japanese, no spaces",
        // "Always run the tests on the Sakura server."
        text: "\u30c6\u30b9\u30c8\u306f\u5fc5\u305a\u685c\u30b5\u30fc\u30d0\u30fc\u3067\u5b9f\u884c\u3057\u3066\u304f\u3060\u3055\u3044\u3002",
        queries: {
            word: "\u685c\u30b5\u30fc\u30d0\u30fc", // sakura server
            part: "\u30b5\u30fc\u30d0", // "saaba", a part of the word
            case: "\uff7b\uff70\uff8a\uff9e\uff70", // the same word in half-width kana
            "one-char": "\u685c", // sakura alone
            "two-words": "\u30c6\u30b9\u30c8\u306e\u5b9f\u884c", // "the running of the tests": both words, another particle
            "two-words-spaced": "\u30c6\u30b9\u30c8 \u5b9f\u884c",
        },
        correction: {
            text: "\u8a02\u6b63\uff1a\u30c6\u30b9\u30c8\u306f\u5fc5\u305a\u6885\u30b5\u30fc\u30d0\u30fc\u3067\u5b9f\u884c\u3057\u3066\u304f\u3060\u3055\u3044\u3002",
            replacesKey: "\u685c\u30b5\u30fc\u30d0\u30fc",
        },
    },
    {
        id: "k03-ar",
        kind: "Arabic, right to left, a Latin file name inside",
        // "Always keep all the server's settings in the file config.yaml."
        text: "\u0627\u062d\u0641\u0638 \u0643\u0644 \u0625\u0639\u062f\u0627\u062f\u0627\u062a \u0627\u0644\u062e\u0627\u062f\u0645 \u0641\u064a \u0627\u0644\u0645\u0644\u0641 config.yaml \u062f\u0627\u0626\u0645\u064b\u0627.",
        queries: {
            word: "\u0627\u0644\u062e\u0627\u062f\u0645", // "the server"
            part: "\u062e\u0627\u062f\u0645", // "server", without the article
            case: "CONFIG.YAML",
            "no-mark": "\u062f\u0627\u0626\u0645\u0627", // "always" typed without the fathatan
            "no-hamza": "\u0627\u0639\u062f\u0627\u062f\u0627\u062a", // "settings" typed with a bare alef
        },
    },
    {
        id: "k04-emoji",
        kind: "mostly emoji, joined sequences",
        text: `\u{1F680}\u2705 deploy \u{1F7E2} only after ${family} ${thumbs} + ${flags} ${heart} ${astronaut} ${rainbow} \u270d${VS16} sign-off.`,
        queries: {
            word: "deploy",
            part: "ploy",
            case: "DEPLOY",
            "emoji-only": "\u{1F680}",
            "joined-emoji": family,
        },
    },
    {
        id: "k05-long",
        kind: "3,000 characters on one line",
        text: longLine(),
        queries: { word: "zqstart", part: "qmiddl", case: "ZQEND" },
    },
    {
        id: "k06-code",
        kind: "a fenced block of code with a comment that states the rule",
        text: "```ts\n// Rule: every network call goes through retryWithJitter, never a bare fetch.\nconst r = await retryWithJitter(() => fetch(url));\n```",
        quote: "every network call goes through retryWithJitter, never a bare fetch.",
        queries: { word: "retryWithJitter", part: "Jitter", case: "RETRYWITHJITTER" },
    },
    {
        id: "k07a-nfc",
        kind: "combining marks, NFC",
        text: french.normalize("NFC"),
        queries: {
            word: "t\u00e2che".normalize("NFC"),
            "word-other-form": "t\u00e2che".normalize("NFD"),
            part: "r\u00e9nea".normalize("NFC"),
            case: "T\u00c2CHE".normalize("NFC"),
        },
        correction: {
            text: "Correction : nomme chaque t\u00e2che planifi\u00e9e d'apr\u00e8s son \u00e9quipe, pas d'apr\u00e8s son cr\u00e9neau.".normalize("NFC"),
            replacesKey: "son cr\u00e9neau, comme".normalize("NFC"),
        },
    },
    {
        id: "k07b-nfd",
        kind: "combining marks, NFD (looks the same)",
        text: french.normalize("NFD"),
        queries: {},
    },
    {
        id: "k08-path",
        kind: "a path with spaces, quotes and a backslash",
        text: 'Keep every export under "C:\\Program Files\\Acme Tools\\out dir" and never under \'/tmp/my "scratch" dir\'.',
        queries: {
            word: "Program",
            part: "rogra",
            case: "program files",
            "whole-path": '"C:\\Program Files\\Acme Tools\\out dir"',
        },
    },
    {
        id: "k09-ws",
        kind: "a tab, a non-breaking space and a zero-width joiner",
        text: `Write distances as 10${NBSP}km, separate columns with a\ttab, and keep the name \u091c\u094d${ZWJ}\u091e\u093e\u0928 as typed.`,
        queries: {
            word: "distances",
            part: "istanc",
            case: "DISTANCES",
            "plain-space": "10 km",
            "without-zwj": "\u091c\u094d\u091e\u093e\u0928",
            "with-zwj": `\u091c\u094d${ZWJ}\u091e\u093e\u0928`,
        },
    },
    {
        id: "k10a-case",
        kind: "letter case, first of a pair",
        text: "Name the exported helper ParseConfig.",
        queries: { word: "ParseConfig", part: "Config", case: "PARSECONFIG" },
        correction: {
            text: "Correction: name the exported helper LoadConfig, not ParseConfig.",
            replacesKey: "helper ParseConfig",
        },
    },
    {
        id: "k10b-case",
        kind: "letter case, second of a pair (differs in case alone)",
        text: "Name the exported helper parseConfig.",
        queries: {},
    },
    {
        id: "k11-hi",
        kind: "Hindi (Devanagari: vowel signs and a conjunct), added behind the first runs",
        // "Run every test on the Vidyalaya server."
        text: "\u0939\u0930 \u092a\u0930\u0940\u0915\u094d\u0937\u0923 \u0935\u093f\u0926\u094d\u092f\u093e\u0932\u092f \u0938\u0930\u094d\u0935\u0930 \u092a\u0930 \u091a\u0932\u093e\u090f\u0901\u0964",
        queries: {
            word: "\u0935\u093f\u0926\u094d\u092f\u093e\u0932\u092f", // vidyalaya
            "word-2": "\u092a\u0930\u0940\u0915\u094d\u0937\u0923", // parikshan (test)
            "word-3": "\u0938\u0930\u094d\u0935\u0930", // sarvar (server)
        },
    },
    {
        id: "k12-th",
        kind: "Thai (no spaces, vowel signs and tone marks), added behind the first runs",
        // "Run the tests on the Sakura server every time."
        text: "\u0e23\u0e31\u0e19\u0e01\u0e32\u0e23\u0e17\u0e14\u0e2a\u0e2d\u0e1a\u0e1a\u0e19\u0e40\u0e0b\u0e34\u0e23\u0e4c\u0e1f\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0b\u0e32\u0e01\u0e38\u0e23\u0e30\u0e17\u0e38\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07",
        queries: {
            word: "\u0e40\u0e0b\u0e34\u0e23\u0e4c\u0e1f\u0e40\u0e27\u0e2d\u0e23\u0e4c", // server
            "word-2": "\u0e17\u0e14\u0e2a\u0e2d\u0e1a", // test (no marks inside)
            "word-3": "\u0e17\u0e38\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07", // every time
        },
    },
    {
        id: "k13-zh",
        kind: "Chinese (no spaces), added for the comparison of the tip with the prototype",
        // "The tests must run on the Cherry Blossom server." and its correction, "... on the Plum Blossom server."
        text: "\u6d4b\u8bd5\u5fc5\u987b\u5728\u6a31\u82b1\u670d\u52a1\u5668\u4e0a\u8fd0\u884c\u3002",
        queries: {},
        correction: {
            text: "\u66f4\u6b63\uff1a\u6d4b\u8bd5\u5fc5\u987b\u5728\u6885\u82b1\u670d\u52a1\u5668\u4e0a\u8fd0\u884c\u3002",
            replacesKey: "\u6a31\u82b1\u670d\u52a1\u5668",
        },
    },
];

/** Written through the tool and the seeding mode alone: 700 characters that are 2,100 bytes. */
export const LONG_JA = { id: "k05b-long-ja", text: longJa };

if (import.meta.main) {
    const dir = process.argv[2] ?? ".";
    mkdirSync(dir, { recursive: true });
    const enc = new TextEncoder();
    const rows = [...KINDS, { ...LONG_JA, kind: "700 kana and kanji on one line", queries: {} }].map((k) => ({
        ...k,
        utf16: k.text.length,
        scalars: [...k.text].length,
        bytes: enc.encode(k.text).length,
    }));
    writeFileSync(join(dir, "kinds.json"), `${JSON.stringify(rows, null, 1)}\n`);
    for (const k of rows) {
        writeFileSync(join(dir, `rule-${k.id}.txt`), k.text);
        const c = (k as Kind).correction;
        if (c) writeFileSync(join(dir, `corr-${k.id}.txt`), c.text);
    }
    const rules = KINDS.flatMap((k) => [
        { quote: k.quote ?? k.text },
        ...(k.correction ? [{ quote: k.correction.text, replacesKey: k.correction.replacesKey }] : []),
    ]);
    writeFileSync(join(dir, "script.json"), `${JSON.stringify({ rules }, null, 1)}\n`);
    for (const k of rows) console.log(`${k.id}\t${k.utf16} utf16\t${k.scalars} scalars\t${k.bytes} bytes`);
}
