// The outside seat h449's reduction of the defaults, as a compiler's bisection reduces a failing input (delta
// debugging): it looks for a largest set of the thirteen defaults of `defaults.sh` that can be off together while
// every answer that the arm with all of them on gets right stays right, and holds the set that is left to be
// 1-minimal (each default that stays on is needed: with it off as well, an answer turns). All combinations of
// thirteen switches are 8,192 arms; the reduction lives one arm a default, one arm for the set, and one arm a
// default that is left, a round at a time and each round at once.
//
//   bun outside/h449-fields/reduce.ts <scratch> <tag of 2 bytes> [arguments of the outside seat h419's run.ts ...]
//
// A run's name is the tag, the round's digit, a dash and six bytes. No command of the repository reads it and no
// ticket lands it.
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { cellsOf } from "../h419-system/table";

export const DEFAULTS: Record<string, string> = {
    a: "commit_cluster_trigger.enabled",
    b: "system_prompt_injection.enabled",
    c: "temporal_awareness",
    d: "compaction.enabled (with eidnara_reduce)",
    e: "todowrite.enabled",
    f: "todowrite.overlay",
    g: "memory.auto_inject.enabled",
    h: "memory.auto_promote",
    i: "memory.auto_capture",
    j: "memory.auto_search.enabled",
    k: "the tool eidnara_search",
    l: "the tool eidnara_memory",
    m: "the tool eidnara_note",
};

interface Lived {
    name: string;
    off: string;
    status: number;
    right: Set<string>;
    answers: number;
    tokensDay: number;
    seconds: number;
}

if (import.meta.main) {
    const [scratch = "", tag = "", ...rest] = process.argv.slice(2);
    if (!scratch || tag.length !== 2)
        throw new Error("usage: reduce.ts <scratch> <tag of 2 bytes> [arguments of run.ts ...]");
    const kit = resolve(import.meta.dir);
    const lived: Lived[] = [];
    let serial = 0;
    const live = async (round: number, off: string): Promise<Lived> => {
        serial += 1;
        const label =
            off.length <= 6 && off.length > 0
                ? off.padEnd(6, "_")
                : `set${String(serial).padStart(3, "0")}`;
        const name = `${tag}${round}-${label}`;
        const started = Date.now();
        const child = Bun.spawn(
            ["sh", join(kit, "defaults.sh"), scratch, name, off || "-", ...rest],
            {
                stdout: "ignore",
                stderr: "ignore",
            },
        );
        const status = await child.exited;
        const dir = join(scratch, "r", name);
        const cells = cellsOf(dir).filter(({ means }) => means === "eidnara");
        let history = 0;
        try {
            const work: { means: string; workTurns: { estimatedInputTokens: number }[] }[] =
                await Bun.file(join(dir, "work.json")).json();
            history = work
                .filter(({ means }) => means === "eidnara")
                .flatMap(({ workTurns }) => workTurns)
                .reduce((sum, { estimatedInputTokens }) => sum + estimatedInputTokens, 0);
        } catch {
            history = Number.NaN;
        }
        const one: Lived = {
            name,
            off,
            status,
            right: new Set(
                cells.filter(({ right }) => right).map(({ age, task }) => `${age} ${task}`),
            ),
            answers: cells.length,
            tokensDay: cells.reduce((sum, { tokensIn }) => sum + tokensIn, 0) + history,
            seconds: Math.round((Date.now() - started) / 1000),
        };
        lived.push(one);
        return one;
    };
    const letters = Object.keys(DEFAULTS);
    const sorted = (set: string) => [...new Set(set)].sort().join("");

    const control = await live(0, "");
    if (control.status !== 0 || control.answers === 0)
        throw new Error(`the control ${control.name} left no record`);
    const keeps = (one: Lived) =>
        one.status === 0 &&
        one.answers === control.answers &&
        [...control.right].every((key) => one.right.has(key));

    // Round 1: each default off by itself.
    const alone = await Promise.all(letters.map((letter) => live(1, letter)));
    const passing = alone.filter(keeps).map(({ off }) => off);
    // Round 2: every default that could go by itself, off together; where an answer turns, they go one after another,
    // the largest saving first, and one stays on where its going turns an answer.
    let off = sorted(passing.join(""));
    const together = await live(2, off);
    let rounds = 3;
    if (!keeps(together)) {
        const bySaving = alone.filter(keeps).sort((x, y) => x.tokensDay - y.tokensDay);
        off = "";
        for (const { off: letter } of bySaving) {
            const next = await live(2, sorted(off + letter));
            if (keeps(next)) off = sorted(off + letter);
        }
    }
    // Round 3: each default that is left, off beside the set. One that can go after all joins the set, and the round
    // is lived again until none can.
    for (;;) {
        const left = letters.filter((letter) => !off.includes(letter));
        const tried = await Promise.all(left.map((letter) => live(rounds, sorted(off + letter))));
        const more = tried.filter(keeps);
        if (more.length === 0 || rounds >= 8) break;
        off = sorted(off + (more[0] as Lived).off);
        off = sorted(off);
        rounds += 1;
    }
    const last = lived.filter((one) => one.off === off && keeps(one)).at(-1) ?? together;

    const percent = (now: number) =>
        `${now >= control.tokensDay ? "+" : ""}${((100 * (now - control.tokensDay)) / control.tokensDay).toFixed(1)}%`;
    const lines = [
        "| run | defaults off | right | answers of the control that turned | tokens in over the day | against the control | seconds |",
        "|---|---|---|---|---|---|---|",
        ...lived.map((one) => {
            const turned = [...control.right].filter((key) => !one.right.has(key));
            return `| ${one.name} | ${one.off || "none"} | ${one.status === 0 ? `${one.right.size} of ${one.answers}` : "no record"} | ${one.status === 0 ? turned.join(", ") || "none" : ""} | ${one.status === 0 ? one.tokensDay : ""} | ${one.status === 0 ? percent(one.tokensDay) : ""} | ${one.seconds} |`;
        }),
        "",
        `Off together with every answer of the control still right: ${off.length} of ${letters.length} defaults (${[...off].map((letter) => `${letter} ${DEFAULTS[letter]}`).join("; ") || "none"}); ${last.tokensDay} tokens in over the day, ${percent(last.tokensDay)} against the control's ${control.tokensDay}.`,
        `Left on, each needed beside that set: ${
            letters
                .filter((letter) => !off.includes(letter))
                .map((letter) => `${letter} ${DEFAULTS[letter]}`)
                .join("; ") || "none"
        }.`,
        `Arms lived: ${lived.length}, against ${2 ** letters.length} for every combination of ${letters.length} switches.`,
    ];
    console.log(lines.join("\n"));
    writeFileSync(join(scratch, `reduce-${tag}.md`), `${lines.join("\n")}\n`);
}
