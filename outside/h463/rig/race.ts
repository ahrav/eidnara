// race.ts: seat h463's table "the same create from several hands at one instant".
//
//   bun race.ts <data root> <arm: tip|proto|check> <trials> <writers> [ms between two writers' sends]
//
// The daemon runs already on <data root> (env.sh `up`). A trial has a made-up word of its own. Each writer is a process
// of its own (tool.ts), alternately OpenCode's and Pi's actor, with a session of its own: it opens its route with a
// read, waits for the instant that all writers of the trial share, and sends one create of the trial's words.
//   tip    the default branch's plugin source
//   proto  the branch's plugin source (an id of the words)
//   check  the default branch's plugin source behind a read of the project's memories and a comparison in the client
// Effects are counted in the kernel store: live rows of `decisions` whose text holds the trial's word.
// One JSON line a trial, then one line with the counts of trials by rows stored.
const [root, arm, trialsText, writersText, staggerText] = process.argv.slice(2);
// The writers of a trial send `stagger` ms apart, in their order; 0 is one instant for all.
const stagger = Number(staggerText ?? "0");
const trials = Number(trialsText);
const writers = Number(writersText);
const HOME = process.env.HOME as string;
const RIG = `${HOME}/research/outside/rig`;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const conn = `${root}/eidnara/run/connection.json`;
const SRC =
    arm === "store"
        ? `${S}/store/packages/opencode-plugin/src`
        : arm === "proto"
        ? "/data/tsw/checkout/packages/opencode-plugin/src"
        : `${S}/tip/packages/opencode-plugin/src`;
const project = `${S}/p/race-${arm}-${writers}-${stagger}`;
await Bun.$`mkdir -p ${project}`;

function rows(word: string): string {
    const run = Bun.spawnSync(
        ["bash", "-c", `source ${RIG}/env.sh; rows_with ${root} ${word}`],
        { env: { ...process.env, ARM: arm === "check" ? "tip" : arm }, stdout: "pipe", stderr: "pipe" },
    );
    return run.stdout.toString().trim();
}

const byRows = new Map<number, number>();
for (let trial = 0; trial < trials; trial += 1) {
    const word = `zr${arm}w${writers}s${stagger}t${trial}x`;
    const args = { category: "PROJECT_RULES", content: `Use the ${word} runner for installs.`, reason: "the lockfile names it" };
    const at = Date.now() + 1200;
    const runs = Array.from({ length: writers }, (_, writer) => {
        const steps = [
            { label: "open", project, session: `ses-w${writer}`, kind: "memory", toolCallId: "g0", action: "get", args: { objectIds: ["mem_00000000000000000000000000000000"] } },
            { label: "until", kind: "until", at: at + writer * stagger },
            {
                label: "create",
                project,
                session: `ses-w${writer}`,
                kind: arm === "check" ? "create-checked" : "memory",
                toolCallId: `t${trial}`,
                action: "create",
                args,
            },
        ];
        return Bun.spawn(
            ["bun", `${RIG}/tool.ts`, conn, writer % 2 === 0 ? "opencode" : "pi", "-", JSON.stringify(steps)],
            {
                env: {
                    PATH: "/opt/node/line-24/bin:/usr/bin:/bin",
                    HOME: `${S}/home`,
                    XDG_CONFIG_HOME: `${S}/cfg`,
                    XDG_DATA_HOME: root,
                    H463_PLUGIN_SRC: SRC,
                },
                stdout: "pipe",
                stderr: "pipe",
            },
        );
    });
    const outs = await Promise.all(runs.map((run) => new Response(run.stdout).text()));
    const answers = outs.map((out) => {
        const lines = out.trim().split("\n").filter(Boolean);
        const last = lines.at(-1) ?? "{}";
        try {
            const line = JSON.parse(last) as { answer?: string; threw?: string; ms?: number };
            const late = (JSON.parse(lines.at(-2) ?? "{}") as { late?: number }).late;
            const text = line.answer ?? `Error: ${line.threw ?? "no answer"}`;
            return { word: /"outcome":"([^"]+)"/.exec(text)?.[1] ?? text.slice(0, 80), ms: line.ms, late };
        } catch {
            return { word: `unparsed: ${last.slice(0, 80)}`, ms: undefined, late: undefined };
        }
    });
    const counted = rows(word);
    const live = Number(counted.split("|")[1]);
    byRows.set(live, (byRows.get(live) ?? 0) + 1);
    console.log(JSON.stringify({ arm, writers, trial, rows: counted, answers: answers.map((a) => a.word), late: answers.map((a) => a.late) }));
}
console.log(
    JSON.stringify({
        arm,
        writers,
        trials,
        trialsByLiveRows: Object.fromEntries([...byRows].sort(([a], [b]) => a - b)),
    }),
);
