import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { act1only, act7, act8, act12, acts1to6 } from "./acts1.ts";
import { act9, act10, act11 } from "./acts2.ts";
import { act13, act14 } from "./acts3.ts";
import { act14more, act16 } from "./acts4.ts";
import { CFG, CONTROL, FIXTURE, Fixture, HOME, HOST, LOGS, MARKER, ROOT, SCRATCH, USERPART, record, sleep, startTranscript } from "./lib.ts";

async function seedControl(): Promise<{ key: string; revision: number } | null> {
    mkdirSync(join(ROOT, "eidnara"), { recursive: true, mode: 0o700 });
    writeFileSync(join(ROOT, "eidnara", "portable-seeding.marker"), "");
    const memory = { category: "FACT", summary: `the harbor opens at six ${CONTROL}`, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" };
    const statement = JSON.stringify({ workspace: "ws-h311", existing_project: false, write: { put: { name: "control", memory } } });
    for (let attempt = 1; attempt <= 30; attempt += 1) {
        const env = { XDG_DATA_HOME: ROOT, HOME, XDG_CONFIG_HOME: CFG };
        const run = spawnSync(HOST, ["gateway", "--seed", statement], { cwd: SCRATCH, env, encoding: "utf8", timeout: 60_000 });
        const out = run.stdout.split("\n").filter((line) => line.length > 0);
        const err = run.stderr.split("\n").filter((line) => line.length > 0);
        record({ act: "0-seed", version: "-", gateway: "seeder", what: `control memory through the README's seeding mode (attempt ${attempt})`, sent: `eidnara-host gateway --seed '${statement}'`, answers: out, stderr: err, note: `exit status ${run.status}` });
        if (run.status === 0 && out.length > 0) {
            const written = JSON.parse(out[0]);
            return { key: String(written.object_id), revision: Number(written.revision) };
        }
        if (!run.stderr.includes("store_starting")) return null;
        await sleep(1_000);
    }
    return null;
}

function act15(): void {
    const files = spawnSync("find", [SCRATCH, "-type", "f"], { encoding: "utf8" }).stdout.split("\n").filter((line) => line.length > 0);
    const rows: Array<[string, string, string]> = [
        [MARKER, ROOT, "the marker word in the data root"],
        [MARKER, LOGS, "the marker word in the logs (each gateway's standard error, the fixture's output)"],
        [MARKER, SCRATCH, "the marker word in the whole scratch directory"],
        [USERPART, SCRATCH, "the word of the capture's user part in the whole scratch directory"],
        ["note-1", SCRATCH, "the candidate key note-1 in the whole scratch directory"],
        ["rotates on Fridays", SCRATCH, "the candidate's other words in the whole scratch directory"],
        [CONTROL, ROOT, "positive control: the word of the seeded memory in the data root"],
        ["f-2", LOGS, "positive control: the request id f-2 in the logs"],
    ];
    for (const [word, where, what] of rows) {
        const run = spawnSync("grep", ["-rl", "-a", "-F", "--", word, where], { encoding: "utf8" });
        const found = run.stdout.split("\n").filter((line) => line.length > 0).map((path) => path.replace(SCRATCH, "<scratch>"));
        const note = `grep -rl -a -F -- ${JSON.stringify(word)} ${where.replace(SCRATCH, "<scratch>")}: exit status ${run.status}, ${found.length} file(s) hold it, of ${files.length} files in the scratch directory`;
        record({ act: "15", version: "-", gateway: "-", what, sent: null, answers: found, stderr: [], note });
    }
}

const fixture = new Fixture();
startTranscript(`Build: /data/tsw/checkout at 2879a1446, \`${HOST}\` over \`${FIXTURE}\`. Each block gives the request line as sent (SENT), each line of the gateway's standard output (ANSWER), each new line of its standard error (STDERR), and for a tool call each text block of the result with its JSON escapes resolved (TEXT BLOCK n). Versions: v1 is Bind's \`versions: [1]\`, v2 is \`[1,2]\`, v2only is \`[2]\`. A handle is valid in its own gateway process alone, and each of those processes has ended.`);
const ready = JSON.parse(await fixture.start());
record({ act: "0", version: "-", gateway: "fixture", what: "the fixture daemon's start", sent: "direct_host_fixture --state-root <scratch>/d", answers: [], stderr: [], note: `readiness status ${JSON.stringify(ready.status)}; members of the readiness line: ${Object.keys(ready).join(", ")}` });
const control = await seedControl();
const steps: Array<[string, () => Promise<void>]> = [
    ["1-6 v1", () => acts1to6("v1", control)],
    ["1-6 v2", () => acts1to6("v2", control)],
    ["1 v2only", () => act1only("v2only")],
    ["7 v2", () => act7("v2")],
    ["7 v1", () => act7("v1")],
    ["8 v2", () => act8("v2")],
    ["8 v1", () => act8("v1")],
    ["9 v2", () => act9("v2", false)],
    ["9 v2 infer", () => act9("v2", true)],
    ["9 v1", () => act9("v1", false)],
    ["10 v1", () => act10("v1")],
    ["10 v2", () => act10("v2")],
    ["11 v1", () => act11("v1")],
    ["11 v2", () => act11("v2")],
    ["12 v1", () => act12("v1")],
    ["12 v2", () => act12("v2")],
    ["14 v1", () => act14("v1")],
    ["14 v2", () => act14("v2")],
    ["14more v1", () => act14more("v1")],
    ["14more v2", () => act14more("v2")],
    ["16 v1", () => act16("v1")],
    ["16 v2", () => act16("v2")],
    ["13 v1", () => act13("v1", fixture)],
    ["13 v2", () => act13("v2", fixture)],
];
const only = process.argv[3];
for (const [name, step] of steps) {
    if (only !== undefined && !name.startsWith(only)) continue;
    try {
        await step();
    } catch (error) {
        record({ act: name, version: "-", gateway: "-", what: "the step failed in the walk's own code", sent: null, answers: [], stderr: [], note: String(error) });
    }
}
record({ act: "15-stop", version: "-", gateway: "fixture", what: "the fixture daemon's stop, behind every gateway's end", sent: null, answers: [], stderr: [], note: await fixture.stop() });
act15();
process.exit(0);
