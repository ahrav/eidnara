/**
 * Outside seat h271: the share of an own statement's words that each of the forty notes carries, by the prototype's
 * own rule (`carriedWords` and `RESTATED_SHARE` of `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`),
 * once with every word and once without the word "token", which the seat's sentences alone share.
 *
 *   bun outside-h271/shares.ts
 */
import { NOTES, PREFS } from "./lib";

const words = (text: string, drop: string[]): Set<string> =>
    new Set(
        (text.replace(/^(?:User stated|Relayed text): /, "").toLowerCase().match(/[\p{L}\p{N}]+(?:'s)?/gu) ?? [])
            .map((word) => word.replace(/'s$/, "").replace(/s$/, ""))
            .filter((word) => word.length >= 3 && !drop.includes(word)),
    );

function best(note: string, drop: string[]): { share: number; carried: number } {
    let top = { share: 0, carried: 0 };
    for (const pref of PREFS) {
        const statement = words(`User stated: ${pref.text}`, drop);
        const carried = [...statement].filter((word) => words(note, drop).has(word)).length;
        const share = carried / statement.size;
        if (share > top.share) top = { share, carried };
    }
    return top;
}

for (const form of ["verbatim", "close", "loose", "control"] as const) {
    const line = NOTES.filter((note) => note.form === form).map((note) => {
        const all = best(note.text, []);
        const bare = best(note.text, ["token"]);
        return `${note.token} ${all.share.toFixed(2)}/${bare.share.toFixed(2)}(${bare.carried})`;
    });
    console.log(`${form}: ${line.join("  ")}`);
}
