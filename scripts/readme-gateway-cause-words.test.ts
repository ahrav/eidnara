import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");

// The words that a gateway can write as `cause` on the log line of a Bind refused with `daemon_unreachable`:
// the variants of `Cause` in the gateway crate, which serde writes in snake case.
function causeWords(): string[] {
    const source = readFileSync(join(ROOT, "crates/portable-gateway/src/route.rs"), "utf8");
    const body = /\npub enum Cause \{\n([\s\S]*?)\n\}\n/.exec(source)?.[1];
    if (body === undefined) throw new Error("route.rs holds no `pub enum Cause`");
    const variants = [...body.matchAll(/^ {4}([A-Z][A-Za-z]+),$/gm)].map((match) => match[1] ?? "");
    if (variants.length === 0) throw new Error("`Cause` has no variant that this test reads");
    return variants.map((variant) => variant.replace(/(?<!^)([A-Z])/g, "_$1").toLowerCase());
}

// The words that head a bullet of the README's list behind "`cause` is one word for the step that failed".
function readmeWords(): string[] {
    const lines = readFileSync(join(ROOT, "README.md"), "utf8").split("\n");
    const lead = lines.findIndex((line) => line.includes("`cause` is one word for the step that failed"));
    if (lead < 0) throw new Error("the README has no list of the words of `cause`");
    const first = lines.findIndex((line, at) => at > lead && line.startsWith("  - "));
    const words: string[] = [];
    for (let at = first; at < lines.length; at += 1) {
        const line = lines[at] ?? "";
        if (!line.startsWith("  ")) break;
        const word = /^ {2}- `([a-z_]+)`/.exec(line)?.[1];
        if (word !== undefined) words.push(word);
    }
    return words;
}

// A README whose list leaves out a word sends its reader to the daemon's log, which holds no line of a refused key.
test("the README names each word that a gateway can write as the cause of `daemon_unreachable`", () => {
    const named = readmeWords();
    expect(causeWords().filter((word) => !named.includes(word))).toEqual([]);
});
