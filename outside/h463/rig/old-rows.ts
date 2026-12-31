// old-rows.ts: seat h463's probe "words that an old memory holds, said again in a project of 100,000 memories".
//
//   bun old-rows.ts <data root> <project dir>
//
// The project is the one that cost.ts first ran in at 1,000 rows (label `1000`), so it holds the 20 texts that each of
// that run's arms stored in its round 0, behind some 100,000 newer rows. Each arm says its own 20 texts again under new
// tool-call ids:
//   check  the default branch's plugin source behind a read of the project's memories and a comparison in the client
//   proto  the branch's plugin source (an id of the words)
// One JSON line an arm: the answers by their outcome word, and for `check` the rows that its read returned.
const [root, project] = process.argv.slice(2);
const HOME = process.env.HOME as string;
const RIG = `${HOME}/research/outside/rig`;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const conn = `${root}/eidnara/run/connection.json`;

for (const arm of ["check", "proto"] as const) {
    const steps = Array.from({ length: 20 }, (_, at) => ({
        label: "old",
        project,
        session: `ses-old-${arm}`,
        kind: arm === "check" ? "create-checked" : "memory",
        toolCallId: `o${at}`,
        action: "create",
        args: {
            category: "PROJECT_RULES",
            content: `Use the zc${arm}s1000r0n${at}x runner for installs.`,
            reason: "the lockfile names it",
        },
    }));
    const run = Bun.spawnSync(["bun", `${RIG}/tool.ts`, conn, "opencode", "-", JSON.stringify(steps)], {
        env: {
            PATH: "/opt/node/line-24/bin:/usr/bin:/bin",
            HOME: `${S}/home`,
            XDG_CONFIG_HOME: `${S}/cfg`,
            XDG_DATA_HOME: root,
            H463_PLUGIN_SRC:
                arm === "proto"
                    ? "/data/tsw/checkout/packages/opencode-plugin/src"
                    : `${S}/tip/packages/opencode-plugin/src`,
        },
        stdout: "pipe",
        stderr: "pipe",
    });
    const lines = run.stdout
        .toString()
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as { ms: number; answer?: string; threw?: string; rowsRead?: number; truncated?: boolean });
    const byWord = new Map<string, number>();
    for (const line of lines) {
        const word = /"outcome":"([^"]+)"/.exec(line.answer ?? "")?.[1] ?? (line.answer ?? line.threw ?? "").slice(0, 60);
        byWord.set(word, (byWord.get(word) ?? 0) + 1);
    }
    const times = lines.map((line) => line.ms).sort((a, b) => a - b);
    console.log(
        JSON.stringify({
            arm,
            said: lines.length,
            answers: Object.fromEntries(byWord),
            p50_ms: times[Math.floor(times.length / 2)],
            rowsRead: lines.at(-1)?.rowsRead,
            truncated: lines.at(-1)?.truncated,
        }),
    );
}
