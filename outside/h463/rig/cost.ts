// cost.ts: seat h463's timing "one create, first and said again, by the size of the project's memory". A timing of one
// operation: it stays with the seat's records.
//
//   bun cost.ts <data root> <project dir> <size label> <rounds>
//
// The daemon runs already on <data root> and the project holds its rows (tool.ts `fill`). In each round four processes
// run one after the other: tip-a, proto, check, tip-b, the order turned by one each round. `tip-a` and `tip-b` are the same build, so their difference is
// the spread of this host. A process opens its route with a read, then sends 20 creates of words that the store has
// not seen (first), then the same 20 texts under new tool-call ids (again).
//   tip    the default branch's plugin source: `again` stores a second memory
//   proto  the branch's plugin source: `again` is answered `already stored`
//   check  the default branch's plugin source behind a read of the project's memories and a comparison in the client
// One JSON line a process with the median and the 90th percentile of each kind in ms, then one line an arm.
const [root, project, size, roundsText] = process.argv.slice(2);
const rounds = Number(roundsText);
const HOME = process.env.HOME as string;
const RIG = `${HOME}/research/outside/rig`;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const conn = `${root}/eidnara/run/connection.json`;
const TIP = `${S}/tip/packages/opencode-plugin/src`;
const PROTO = "/data/tsw/checkout/packages/opencode-plugin/src";
const PER = 20;

function quantile(sorted: number[], q: number): number {
    return sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))] as number;
}
const round3 = (value: number) => Math.round(value * 1000) / 1000;

// H463_ARMS names other arms, as `store` alone against the daemon that holds the seat's patch.
const ARMS = (process.env.H463_ARMS ?? "tip-a,proto,check,tip-b").split(",");
const STORE = `${S}/store/packages/opencode-plugin/src`;
const all = new Map<string, { first: number[]; again: number[]; rowsRead?: number; truncated?: boolean; words: Set<string> }>();
for (let round = 0; round < rounds; round += 1) {
    // The order turns by one each round, so that no arm always follows the same one.
    for (const arm of ARMS.map((_, at) => ARMS[(at + round) % ARMS.length] as string)) {
        const kind = arm === "check" ? "create-checked" : "memory";
        const text = (at: number) => ({
            category: "PROJECT_RULES",
            content: `Use the zc${arm.replace("-", "")}s${size}r${round}n${at}x runner for installs.`,
            reason: "the lockfile names it",
        });
        const steps = [
            { label: "open", project, session: `ses-${size}-${arm}-${round}`, kind: "memory", toolCallId: "g0", action: "get", args: { objectIds: ["mem_00000000000000000000000000000000"] } },
            ...Array.from({ length: PER }, (_, at) => ({ label: "first", project, session: `ses-${size}-${arm}-${round}`, kind, toolCallId: `f${at}`, action: "create", args: text(at) })),
            ...Array.from({ length: PER }, (_, at) => ({ label: "again", project, session: `ses-${size}-${arm}-${round}`, kind, toolCallId: `s${at}`, action: "create", args: text(at) })),
        ];
        const run = Bun.spawnSync(["bun", `${RIG}/tool.ts`, conn, "opencode", "-", JSON.stringify(steps)], {
            env: {
                PATH: "/opt/node/line-24/bin:/usr/bin:/bin",
                HOME: `${S}/home`,
                XDG_CONFIG_HOME: `${S}/cfg`,
                XDG_DATA_HOME: root,
                H463_PLUGIN_SRC: arm === "proto" ? PROTO : arm === "store" ? STORE : TIP,
            },
            stdout: "pipe",
            stderr: "pipe",
        });
        const lines = run.stdout
            .toString()
            .trim()
            .split("\n")
            .filter(Boolean)
            .map((line) => JSON.parse(line) as { label: string; ms: number; answer?: string; threw?: string; rowsRead?: number; truncated?: boolean });
        const kept = all.get(arm) ?? { first: [], again: [], words: new Set<string>() };
        all.set(arm, kept);
        const of = (label: string) => lines.filter((line) => line.label === label);
        for (const label of ["first", "again"] as const) {
            const times = of(label).map((line) => line.ms).sort((a, b) => a - b);
            kept[label].push(...times);
            for (const line of of(label))
                kept.words.add(`${label}:${/"outcome":"([^"]+)"/.exec(line.answer ?? "")?.[1] ?? (line.answer ?? line.threw ?? "").slice(0, 60)}`);
        }
        const last = of("again").at(-1);
        if (last?.rowsRead !== undefined) {
            kept.rowsRead = last.rowsRead;
            kept.truncated = last.truncated;
        }
        const firsts = of("first").map((line) => line.ms).sort((a, b) => a - b);
        const agains = of("again").map((line) => line.ms).sort((a, b) => a - b);
        console.log(
            JSON.stringify({
                size,
                round,
                arm,
                n: firsts.length,
                first_p50: round3(quantile(firsts, 0.5)),
                first_p90: round3(quantile(firsts, 0.9)),
                again_p50: round3(quantile(agains, 0.5)),
                again_p90: round3(quantile(agains, 0.9)),
                ...(last?.rowsRead !== undefined ? { rowsRead: last.rowsRead, truncated: last.truncated } : {}),
                stderr: run.stderr.toString().trim().slice(-200) || undefined,
            }),
        );
    }
}
for (const [arm, kept] of all) {
    const first = kept.first.sort((a, b) => a - b);
    const again = kept.again.sort((a, b) => a - b);
    console.log(
        JSON.stringify({
            size,
            arm,
            samples: first.length,
            first_p50: round3(quantile(first, 0.5)),
            first_p90: round3(quantile(first, 0.9)),
            again_p50: round3(quantile(again, 0.5)),
            again_p90: round3(quantile(again, 0.9)),
            rowsRead: kept.rowsRead,
            truncated: kept.truncated,
            answers: [...kept.words].sort(),
        }),
    );
}
