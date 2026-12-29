// Seat h235: Bind, Find and Read through a build's gateway: bun gw.ts <eidnara-host> <data root> <project directory> <version>
// One Find a made-up word on a mapped binding of the project; each result is read back and its text looked through.
import { spawn } from "node:child_process";
const [program, dataRoot, directory, version = "1"] = process.argv.slice(2);
const child = spawn(program as string, ["gateway"], { env: { XDG_DATA_HOME: dataRoot as string, PATH: "/usr/bin:/bin", HOME: "/data/tsw/tmp/h235.Wg71PQ/h" }, stdio: ["pipe", "pipe", "pipe"] });
let out = "";
let err = "";
child.stdout.on("data", (c: Buffer) => (out += c.toString()));
child.stderr.on("data", (c: Buffer) => (err += c.toString()));
const lines = (): Array<Record<string, unknown>> => out.split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
async function ask(id: string, line: unknown): Promise<Record<string, unknown>> {
    child.stdin.write(`${JSON.stringify(line)}\n`);
    for (let waited = 0; waited < 15_000; waited += 50) {
        const got = lines().find((l) => l.request_id === id);
        if (got) return got;
        await sleep(50);
    }
    return { request_id: id, error: `no answer in 15 s; stderr: ${err.slice(-300)}` };
}
const bound = await ask("b-1", { bind: { request_id: "b-1", versions: [Number(version)], workspace: "ws-h235", principal: "p-h235", host_session: "s-h235", sources: ["memory"], operations: ["find", "read"], directory, existing_project: true } });
console.log(`bind: ${JSON.stringify(bound).slice(0, 400)}`);
const handle = bound.handle as string | undefined;
const WORDS = ["vexorquintshort", "vexorquinthead", "vexorquintlarge", "vexorquintmiddle", "vexorquinttail", "vexorquintfail", "vexorquintthrow", "vexorquintmodel", "vexorquintperson", "vexorquintnote", "vexorquintmemo", "vexorquintreadshort", "vexorquintrestart", "vexorquintfork", "vexorquintsub", "vexorquintsubq", "zimbrakontrol", "short result says"];
if (handle)
    for (const [index, word] of WORDS.entries()) {
        let found: Record<string, unknown> = {};
        for (let attempt = 0; attempt < 8; attempt++) {
            found = await ask(`f-${index}-${attempt}`, { find: { request_id: `f-${index}-${attempt}`, handle, query: word, sources: ["memory"], limit: 5, deadline_ms: 3000 } });
            if (found.outcome !== "unavailable") break;
            await sleep(1500);
        }
        const results = (found.results as Array<{ key: string; revision: number }> | undefined) ?? [];
        const texts: string[] = [];
        for (const [at, result] of results.entries()) {
            const read = await ask(`r-${index}-${at}`, { read: { request_id: `r-${index}-${at}`, handle, source: "memory", key: result.key, revision: result.revision, deadline_ms: 3000 } });
            texts.push(JSON.stringify(read).slice(0, 260));
        }
        console.log(`find ${word}: outcome=${found.outcome ?? JSON.stringify(found).slice(0, 200)} results=${results.length}${texts.length > 0 ? `\n   ${texts.join("\n   ")}` : ""}`);
    }
child.stdin.end();
await sleep(500);
child.kill("SIGTERM");
process.exit(0);
