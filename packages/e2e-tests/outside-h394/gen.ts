// Outside seat h394 (explore, system; O5.3). A measurement, not a test of the suite: every text of a small grammar
// through the OpenCode plugin's statement of the rule "which bytes of a user's message are a block that a plugin put
// there" (`removeInjectedBlocks`), written out with the plugin's answer so that the daemon's statement of the same rule
// (`holds_injected_block` and `injected_notice_ranges`, `crates/daemon/src/chunk_text.rs`) can be laid beside it by
// `crates/daemon/src/outside_h394_differential.rs`.
//
//   bun outside-h394/gen.ts <alphabet> <max length> <shard> <shards> <out file>
//   bun outside-h394/gen.ts random <count> <shard> <shards> <out file>
//
// A line of the output is a JSON array: `[text]` where the plugin leaves the text as it stands, `[text, kept]` where it
// takes something out, and `[text, kept or null, tip's kept or null]` where the plugin of the default branch's tip
// (`system-directive.tip.ts`) leaves something else than the plugin of this tree does; a null stands for the text itself.
import { removeInjectedBlocks } from "../../opencode-plugin/src/shared/system-directive";
import { removeInjectedBlocks as tipRemoveInjectedBlocks } from "./system-directive.tip";

const OPEN = "<system-reminder>";
const CLOSE = "</system-reminder>";
const DIRECTIVE = "[SYSTEM DIRECTIVE: X]";
const NOTICE = "[task CALL FAILED]";
const INITIATOR = "<!-- OMO_INTERNAL_INITIATOR -->";

export const ALPHABETS: Record<string, readonly string[]> = {
    // The reminder's pairing against a directive and a notice.
    reminders: [OPEN, CLOSE, DIRECTIVE, NOTICE, "\n", " ", "w"],
    // Where a directive and a notice end: blank lines, list items, a bracket that is not closed, odd white space.
    ends: [DIRECTIVE, "[SYSTEM DIRECTIVE: X", "]", NOTICE, "\n", "\r\n", " ", "-", "w", "\u0085", "\uFEFF"],
    // The six notices and the directive among each other.
    notices: [
        NOTICE,
        "[Category+Skill Reminder]",
        "[EDIT ERROR - IMMEDIATE ACTION REQUIRED]",
        "Unstable background agent appears idle",
        "**THE SUBAGENT JUST CLAIMED THIS TASK IS DONE.",
        DIRECTIVE,
        "\n",
        " ",
        "w",
    ],
    // Everything at once, shorter.
    all: [
        OPEN,
        CLOSE,
        DIRECTIVE,
        NOTICE,
        "[Category+Skill Reminder]",
        INITIATOR,
        "\n",
        "\r\n",
        " ",
        "\t",
        "-",
        "w",
        "```",
        "\u0085",
        "\uFEFF",
        "<SYSTEM-REMINDER>",
        "]",
        "Unstable background agent appears idle",
    ],
    // All six notices and the directive among each other.
    notices6: [
        NOTICE,
        "[Category+Skill Reminder]",
        "[EDIT ERROR - IMMEDIATE ACTION REQUIRED]",
        "[EMERGENCY CONTEXT WINDOW WARNING]",
        "Unstable background agent appears idle",
        "**THE SUBAGENT JUST CLAIMED THIS TASK IS DONE.",
        DIRECTIVE,
        OPEN,
        CLOSE,
        "\n",
        " ",
        "w",
    ],
    // A reminder inside of a directive and its list, and around them.
    lists: [OPEN, CLOSE, DIRECTIVE, NOTICE, "\n", "\n\n", " ", "-", "w", "\r\n"],
    // The tag's case and a letter that only Unicode case takes for an `s`.
    cases: [OPEN, CLOSE, "<SYSTEM-REMINDER>", "</System-Reminder>", "<\u017Fystem-reminder>", DIRECTIVE, "\n", " ", "w"],
    // What a user pastes whole: a code fence and a pair of tag lines, around a marker.
    pastes: ["```", "<log>", "</log>", NOTICE, DIRECTIVE, "\n", "\n\n", "w", " ", OPEN, CLOSE],
};

/**
 * A plain word carries its place in the text, so that each one of a text is another word and the daemon's side can say
 * of each word alone whether the plugin left it to the user.
 */
function word(token: string, place: number): string {
    return token === "w" ? `w${place}` : token;
}

function* enumerate(alphabet: readonly string[], maxLength: number, shard: number, shards: number): Generator<string> {
    const size = alphabet.length;
    let base = 0;
    for (let length = 0; length <= maxLength; length += 1) {
        const total = size ** length;
        // The texts are numbered through all lengths, and a shard takes each number that leaves its own remainder.
        let first = (shard - (base % shards) + shards) % shards;
        for (let index = first; index < total; index += shards) {
            let text = "";
            let rest = index;
            const digits: number[] = [];
            for (let place = 0; place < length; place += 1) {
                digits.push(rest % size);
                rest = Math.floor(rest / size);
            }
            for (let place = length - 1; place >= 0; place -= 1) text += word(alphabet[digits[place] as number] as string, place);
            yield text;
        }
        base += total;
    }
}

/** A generator of 32 bits with a seed, so that a shard's texts are the same in every run. */
function mulberry32(seed: number): () => number {
    let state = seed >>> 0;
    return () => {
        state = (state + 0x6d2b79f5) >>> 0;
        let mixed = state;
        mixed = Math.imul(mixed ^ (mixed >>> 15), mixed | 1);
        mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
        return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
    };
}

function* random(count: number, shard: number, shards: number): Generator<string> {
    const alphabet = ALPHABETS.all as readonly string[];
    const next = mulberry32(0x394 + shard);
    for (let made = shard; made < count; made += shards) {
        const length = 7 + Math.floor(next() * 12);
        let text = "";
        for (let place = 0; place < length; place += 1)
            text += word(alphabet[Math.floor(next() * alphabet.length)] as string, place);
        yield text;
    }
}

if (import.meta.main) {
    const [name = "", bound = "0", shard = "0", shards = "1", out = ""] = process.argv.slice(2);
    const texts =
        name === "random"
            ? random(Number(bound), Number(shard), Number(shards))
            : enumerate(ALPHABETS[name] ?? [], Number(bound), Number(shard), Number(shards));
    const writer = Bun.file(out).writer({ highWaterMark: 1 << 22 });
    let lines = 0;
    let changed = 0;
    for (const text of texts) {
        const kept = removeInjectedBlocks(text);
        const tipKept = tipRemoveInjectedBlocks(text);
        lines += 1;
        if (kept !== text) changed += 1;
        const row: (string | null)[] = [text];
        if (kept !== text || tipKept !== kept) row.push(kept === text ? null : kept);
        if (tipKept !== kept) row.push(tipKept === text ? null : tipKept);
        writer.write(`${JSON.stringify(row)}\n`);
    }
    await writer.end();
    console.log(JSON.stringify({ name, bound: Number(bound), shard: Number(shard), shards: Number(shards), lines, changed }));
}
