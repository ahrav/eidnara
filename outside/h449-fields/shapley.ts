// The outside seat h449's reader of a lattice of arms: every combination of on and off for some of the six switches of
// `arm.sh`, each lived once by the comparison's arm `eidnara` (the outside seat h419's `run.ts` and day). It divides
// what the arm with every switch on has over the arm with every free switch off among the switches, three ways:
//
//   one off     the arm with all on less the arm with this one switch off (what the seats h333 and h419 measured)
//   one on      the arm with this one switch on less the arm with all off
//   share       the Shapley value: the switch's mean gain over every order in which the switches can be turned on;
//               the shares add up to the whole difference, which the two figures above do not
//
// and names the coalitions behind the shares (the dividends of a Moebius transform of the outcome: what a set of
// switches earns together beyond what its parts earn), the smallest sets on which each answer is right, and the arms
// that no other arm beats in right answers and tokens at once. No command of the repository reads it and no ticket
// lands it.
//
//   bun outside/h449-fields/shapley.ts <directory of the runs> <prefix of 3 bytes> <free positions, as 1234>
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { cellsOf } from "../h419-system/table";

export const SWITCHES = [
    { letter: "T", name: "tool access (eidnara_search)" },
    { letter: "W", name: "memory writes (eidnara_memory)" },
    { letter: "C", name: "automatic capture (memory.auto_capture)" },
    { letter: "H", name: "history editing (compaction.enabled)" },
    { letter: "B", name: "the block (memory.auto_inject)" },
    { letter: "N", name: "the search hint (memory.auto_search)" },
];

export interface Arm {
    bits: string;
    /** Whether each task of each age was answered right, by `<age> <task>`. */
    right: Map<string, boolean>;
    tokensTasks: number;
    tokensHistory: number;
    harnessCalls: number;
    searches: number;
    seconds: number;
}

/** The six bits of the arm in which the free switches of `mask` are on and every switch that is not free is on. */
export function bitsOf(free: number[], mask: number): string {
    const bits = ["1", "1", "1", "1", "1", "1"];
    free.forEach((position, i) => {
        bits[position - 1] = (mask >> i) & 1 ? "1" : "0";
    });
    return bits.join("");
}

/** One arm's record, or null where the run left none. */
export function armOf(root: string, prefix: string, bits: string): Arm | null {
    const dir = join(root, `${prefix}-${bits}`);
    const cells = cellsOf(dir).filter(({ means }) => means === "eidnara");
    if (cells.length === 0 || !existsSync(join(dir, "work.json"))) return null;
    const work: { means: string; workTurns: { estimatedInputTokens: number }[] }[] = JSON.parse(
        readFileSync(join(dir, "work.json"), "utf8"),
    );
    const run = JSON.parse(readFileSync(join(dir, "run.json"), "utf8")) as { lived_ms: number };
    return {
        bits,
        right: new Map(cells.map(({ age, task, right }) => [`${age} ${task}`, right])),
        tokensTasks: cells.reduce((sum, { tokensIn }) => sum + tokensIn, 0),
        tokensHistory: work
            .filter(({ means }) => means === "eidnara")
            .flatMap(({ workTurns }) => workTurns)
            .reduce((sum, { estimatedInputTokens }) => sum + estimatedInputTokens, 0),
        harnessCalls: cells.reduce((sum, { harnessCalls }) => sum + harnessCalls, 0),
        searches: cells.reduce((sum, { searches }) => sum + searches, 0),
        seconds: Math.round(run.lived_ms / 1000),
    };
}

/** The dividends of a function on the subsets of `k` players: `d[T]` is the sum over `S` in `T` of (-1)^(|T|-|S|) f[S]. */
export function dividends(f: number[], k: number): number[] {
    const d = [...f];
    for (let i = 0; i < k; i++)
        for (let mask = 0; mask < 1 << k; mask++)
            if (mask & (1 << i)) d[mask] = (d[mask] as number) - (d[mask ^ (1 << i)] as number);
    return d;
}

const size = (mask: number) => {
    let count = 0;
    for (let rest = mask; rest; rest >>= 1) count += rest & 1;
    return count;
};

/** The Shapley value of each of `k` players: a coalition's dividend in equal parts among its members. */
export function shares(f: number[], k: number): number[] {
    const d = dividends(f, k);
    return Array.from({ length: k }, (_, i) => {
        let share = 0;
        for (let mask = 1; mask < 1 << k; mask++)
            if (mask & (1 << i)) share += (d[mask] as number) / size(mask);
        return share;
    });
}

/** The same value by its definition, the mean gain over every order of the players: a check on `shares`. */
export function sharesByOrders(f: number[], k: number): number[] {
    const total = Array.from({ length: k }, () => 0);
    let orders = 0;
    const walk = (order: number[], mask: number) => {
        if (order.length === k) {
            orders += 1;
            return;
        }
        for (let i = 0; i < k; i++) {
            if (mask & (1 << i)) continue;
            const gain = (f[mask | (1 << i)] as number) - (f[mask] as number);
            const before = orders;
            walk([...order, i], mask | (1 << i));
            total[i] = (total[i] as number) + gain * (orders - before);
        }
    };
    walk([], 0);
    return total.map((sum) => sum / orders);
}

if (import.meta.main) {
    const [root = "", prefix = "", freeText = ""] = process.argv.slice(2);
    const free = [...freeText].map(Number);
    if (!root || prefix.length !== 3 || free.length === 0 || free.some((p) => !(p >= 1 && p <= 6)))
        throw new Error("usage: shapley.ts <runs> <prefix of 3 bytes> <free positions, as 1234>");
    const k = free.length;
    const full = (1 << k) - 1;
    const players = free.map((position) => SWITCHES[position - 1] as (typeof SWITCHES)[number]);
    const letters = (mask: number) =>
        players
            .filter((_, i) => mask & (1 << i))
            .map(({ letter }) => letter)
            .join("") || "none";
    const arms = Array.from({ length: 1 << k }, (_, mask) =>
        armOf(root, prefix, bitsOf(free, mask)),
    );
    const missing = arms.flatMap((arm, mask) => (arm ? [] : [bitsOf(free, mask)]));
    const fixed = SWITCHES.filter((_, i) => !free.includes(i + 1)).map(({ letter }) => letter);
    console.log(
        `Lattice ${prefix}: ${1 << k} arms over ${players.map(({ letter }) => letter).join(", ")}${fixed.length ? `; ${fixed.join(", ")} on in every arm` : ""}. ${missing.length === 0 ? "Every arm left a record." : `No record: ${missing.join(", ")}.`}\n`,
    );
    const keys = [...(arms.find(Boolean)?.right.keys() ?? [])].sort();
    const count = (arm: Arm | null, age?: string) =>
        arm
            ? [...arm.right].filter(([key, right]) => right && (!age || key.startsWith(age))).length
            : NaN;

    console.log(
        "| arm (bits TWCHBN) | on, of the free switches | right, fresh | right, aged | tokens in over the tasks | tokens in over the history turns | harness calls over the tasks | searches over the tasks | seconds |",
    );
    console.log("|---|---|---|---|---|---|---|---|---|");
    arms.forEach((arm, mask) => {
        const bits = bitsOf(free, mask);
        console.log(
            arm
                ? `| ${bits} | ${letters(mask)} | ${count(arm, "fresh")} | ${count(arm, "aged")} | ${arm.tokensTasks} | ${arm.tokensHistory} | ${arm.harnessCalls} | ${arm.searches} | ${arm.seconds} |`
                : `| ${bits} | ${letters(mask)} | no record | | | | | | |`,
        );
    });
    if (missing.length > 0) process.exit(1);
    const all = arms as Arm[];
    const of = (pick: (arm: Arm) => number) => all.map(pick);
    const round = (value: number) => (Number.isInteger(value) ? String(value) : value.toFixed(2));
    const measures: { name: string; f: number[] }[] = [
        { name: "right answers", f: of((arm) => count(arm)) },
        { name: "tokens in over the tasks", f: of((arm) => arm.tokensTasks) },
        { name: "tokens in over the history turns", f: of((arm) => arm.tokensHistory) },
        { name: "tokens in over the day", f: of((arm) => arm.tokensTasks + arm.tokensHistory) },
    ];
    console.log(
        "\n| measure | all free switches off | all on | difference | sum of the figures with one off | sum of the figures with one on | sum of the shares |",
    );
    console.log("|---|---|---|---|---|---|---|");
    for (const { name, f } of measures) {
        const share = shares(f, k);
        const byOrders = sharesByOrders(f, k);
        if (
            share.some(
                (value, i) =>
                    Math.abs(value - (byOrders[i] as number)) > 1e-6 * (1 + Math.abs(value)),
            )
        )
            throw new Error(`the two computations of the shares of ${name} part`);
        const oneOff = players.map((_, i) => (f[full] as number) - (f[full ^ (1 << i)] as number));
        const oneOn = players.map((_, i) => (f[1 << i] as number) - (f[0] as number));
        const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);
        console.log(
            `| ${name} | ${f[0]} | ${f[full]} | ${(f[full] as number) - (f[0] as number)} | ${round(sum(oneOff))} | ${round(sum(oneOn))} | ${round(sum(share))} |`,
        );
    }
    for (const { name, f } of measures) {
        const share = shares(f, k);
        console.log(
            `\n| ${name}: switch | one off (all on less the arm without it) | one on (the arm with it alone less all off) | share |`,
        );
        console.log("|---|---|---|---|");
        players.forEach((player, i) => {
            console.log(
                `| ${player.letter}, ${player.name} | ${(f[full] as number) - (f[full ^ (1 << i)] as number)} | ${(f[1 << i] as number) - (f[0] as number)} | ${round(share[i] as number)} |`,
            );
        });
    }

    // The coalitions behind the shares of right answers: a dividend is what a set earns together beyond its parts.
    const answers = measures[0]?.f as number[];
    const d = dividends(answers, k);
    console.log(
        "\n| coalition | dividend in right answers (what the set earns together beyond what its parts earn) |",
    );
    console.log("|---|---|");
    for (let mask = 1; mask <= full; mask++)
        if (d[mask] !== 0) console.log(`| ${letters(mask)} | ${d[mask]} |`);

    // Each answer by itself: the arms in which it is right, the smallest sets of switches on which it is right, and
    // what one switch off says of it.
    console.log(
        "\n| answer | right with all off | right with all on | arms in which it is right | smallest sets of switches on which it is right | turns with one switch off | right on every larger set |",
    );
    console.log("|---|---|---|---|---|---|---|");
    let added = 0;
    let toOne = 0;
    let toSeveral = 0;
    let toNone = 0;
    let lost = 0;
    for (const key of keys) {
        const v = all.map((arm) => (arm.right.get(key) ? 1 : 0));
        const rightIn = v.reduce((a: number, b) => a + b, 0);
        const minimal: number[] = [];
        for (let mask = 0; mask <= full; mask++) {
            if (!v[mask]) continue;
            let isMinimal = true;
            for (let i = 0; i < k && isMinimal; i++)
                if (mask & (1 << i) && v[mask ^ (1 << i)]) isMinimal = false;
            if (isMinimal) minimal.push(mask);
        }
        let monotone = true;
        for (let mask = 0; mask <= full && monotone; mask++)
            for (let i = 0; i < k; i++)
                if (v[mask] && !(mask & (1 << i)) && !v[mask | (1 << i)]) monotone = false;
        const turned = players.map((_, i) => i).filter((i) => v[full] && !v[full ^ (1 << i)]);
        if (v[full] && !v[0]) {
            added += 1;
            if (turned.length === 1) toOne += 1;
            else if (turned.length === 0) toNone += 1;
            else toSeveral += 1;
        }
        if (!v[full] && v[0]) lost += 1;
        console.log(
            `| ${key} | ${v[0] ? "yes" : "no"} | ${v[full] ? "yes" : "no"} | ${rightIn} of ${1 << k} | ${minimal.map((mask) => `{${letters(mask)}}`).join(", ") || "never right"} | ${turned.map((i) => players[i]?.letter).join(", ") || "none"} | ${monotone ? "yes" : "no"} |`,
        );
    }
    console.log(
        `\nOf the ${keys.length} answers, ${added} are right with all on and wrong with all off${lost ? `, and ${lost} the other way round` : ""}. The arm with one switch off credits ${toOne} of these ${added} to one switch, ${toSeveral} to two or more at once, and ${toNone} to none.`,
    );

    // The arms that no other arm beats: at least as many right answers for at most as many tokens over the day.
    const day = measures[3]?.f as number[];
    const beats = (a: number, b: number) =>
        (answers[a] as number) >= (answers[b] as number) &&
        (day[a] as number) <= (day[b] as number) &&
        ((answers[a] as number) > (answers[b] as number) ||
            (day[a] as number) < (day[b] as number));
    const front = all
        .map((_, mask) => mask)
        .filter((mask) => !all.some((_, other) => beats(other, mask)));
    console.log(
        "\n| arm that no other arm beats (as many right answers for fewer tokens over the day, or more for as many) | on | right | tokens in over the day | against all on |",
    );
    console.log("|---|---|---|---|---|");
    const percent = (now: number, base: number) =>
        `${now >= base ? "+" : ""}${((100 * (now - base)) / base).toFixed(1)}%`;
    for (const mask of front.sort(
        (a, b) =>
            (answers[b] as number) - (answers[a] as number) ||
            (day[a] as number) - (day[b] as number),
    ))
        console.log(
            `| ${bitsOf(free, mask)} | ${letters(mask)} | ${answers[mask]} | ${day[mask]} | ${percent(day[mask] as number, day[full] as number)} |`,
        );
    const over = all.map((_, mask) => mask).filter((mask) => beats(mask, full));
    console.log(
        over.length === 0
            ? "\nNo arm beats the arm with every switch on."
            : `\n${over.length} arms beat the arm with every switch on: ${over.map((mask) => `${bitsOf(free, mask)} (${answers[mask]} right, ${percent(day[mask] as number, day[full] as number)} tokens)`).join("; ")}.`,
    );
}
