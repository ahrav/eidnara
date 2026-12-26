import { createHash } from "node:crypto";
import { sanitizePublicText } from "@eidnara/opencode/shared/public-text";
import { redactSecretText } from "@eidnara/opencode/shared/redaction";
import { plain } from "@eidnara/opencode/testing/plain";

/** The mask of a text that a user typed, and that of the log. */
const MASKS = { typed: sanitizePublicText, log: redactSecretText };

const rows = Array.from({ length: 3_000 }, (_, index) => ({ name: `value ${index}` }));
const json = JSON.stringify(JSON.stringify(rows)).slice(1, -1);
const run = Array.from({ length: 2_500 }, (_, index) =>
    createHash("sha512").update(String(index)).digest("base64url"),
).join("");
const long = "Ab3".repeat(700_000);

const LINES = {
    // Each value stays, so the search goes on to the next name, a hundred thousand times.
    "names of switches": plain(`{${'"auth¦": false, '.repeat(100_000)}"x": null}`),
    "names of counts": plain('"a_tokens¦":1,'.repeat(100_000)),
    "lists in lists": plain(`${'{"tokens¦":'.repeat(3_000)}1${"}".repeat(3_000)}`),
    "names with no value between them": plain(`x ${"auth¦=".repeat(100_000)}`),
    "commands of curl": "curl a ".repeat(50_000),
    "a command far ahead of its option": `mysql${" ".repeat(50_000)}x -p`,
    "an option with blanks behind it": `x --password${" ".repeat(50_000)}`,
    "JSON inside a string": `sent ${json} end`,
    "a run of the characters of a key": run,
    ...Object.fromEntries(
        ['"', "'", "`", ""].flatMap((quote) => [
            [`a value in ${quote || "no quotes"}`, plain(`password¦=${quote}${long}${quote}`)],
            [`a text in ${quote || "no quotes"}`, `sent ${quote}${long}${quote} ok`],
        ]),
    ),
};

/** Signs that a pattern could read anew from each one of a row to its end. */
const SIGNS = [
    ...[
        "%22",
        "%2",
        "x://",
        "x://a?",
        "//a:",
        "a@",
        "a.",
        "a:",
        "a-",
        "-",
        "\\",
        '"',
        "'",
        "`",
        '\\"',
    ],
    ...[
        "(",
        "[",
        " ",
        "\n",
        "key-",
        "eyJa-",
        "--key-key",
        " --key",
        "password ",
        "curl -u",
        "Bearer ",
    ],
    ...[
        "Authorization ",
        "&quot;",
        plain("-----BEGIN ¦PRIVATE KEY"),
        "the password is ",
        "```\n",
        "<REDACTED ",
    ],
];
/** As much of each as a report can hold. */
const ROWS = Object.fromEntries(
    [
        ...SIGNS.map((sign) => ["", sign]),
        // A pattern can read a row anew from the word ahead of it as well.
        ...["key", "Bearer token", "the password is wrong"].flatMap((word) =>
            ["\\", '"', ")", "."].map((sign) => [word, sign]),
        ),
    ].map(([word = "", sign = ""]) => [
        `${word && `${word} and `}a row of ${sign}`,
        `${word}${sign.repeat(60_000 / sign.length)}`,
    ]),
);

/** What each mask leaves of a long line and of the secret in the next one, on the engine that loads this. */
export const maskLongLines = () =>
    Object.entries({ ...LINES, ...ROWS }).flatMap(([name, line]) =>
        Object.entries(MASKS).map(([mask, hide]) => {
            const text = plain(`${line}\npassword¦="hunter2x"`);
            const started = performance.now();
            const shown = hide(text);
            const ms = performance.now() - started;
            const isValue = name.startsWith("a value");
            return {
                name: `${mask}: ${name}`,
                isRow: name in ROWS,
                ms,
                hides: !shown.includes("hunter2x") && !(isValue && shown.includes(long)),
            };
        }),
    );

// The test loads this under Bun, and starts it as a program under Node.
if (process.versions.bun === undefined) console.log(JSON.stringify(maskLongLines()));
