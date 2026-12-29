// Whose names a text holds: B where it holds a name of B alone, A for A alone, AB for both, X where it holds only a
// name that rows of both workspaces hold, G where it holds none. The names are those of tokens.ts, and a name is held
// where it stands anywhere in the text, as a substring: in a page's bytes one column follows another with nothing
// between them. Names are looked up by their first eight characters, so that a page is read once.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const PREFIX = 8;
type Names = { byPrefix: Map<string, string[]>; short: string[] };
function names(file: string): Names {
    const all = readFileSync(file, "utf8").split("\n").filter((text) => text !== "");
    const byPrefix = new Map<string, string[]>();
    for (const name of all.filter((text) => text.length >= PREFIX)) {
        const key = name.slice(0, PREFIX);
        byPrefix.set(key, [...(byPrefix.get(key) ?? []), name]);
    }
    return { byPrefix, short: all.filter((text) => text.length < PREFIX) };
}
export function ownerOf(tokensDir: string): (text: string) => string {
    const sets = [names(join(tokensDir, "tokens-A.txt")), names(join(tokensDir, "tokens-B.txt")), names(join(tokensDir, "tokens-shared.txt"))];
    return (text: string) => {
        const held = sets.map((set) => set.short.some((name) => text.includes(name)));
        for (let at = 0; at + PREFIX <= text.length; at += 1) {
            const key = text.substr(at, PREFIX);
            for (let k = 0; k < 3; k += 1) {
                if (held[k]) continue;
                const candidates = (sets[k] as Names).byPrefix.get(key);
                if (candidates !== undefined && candidates.some((name) => text.startsWith(name, at))) held[k] = true;
            }
            if (held[0] && held[1]) break;
        }
        const [a, b, x] = held;
        return a && b ? "AB" : b ? "B" : a ? "A" : x ? "X" : "G";
    };
}
