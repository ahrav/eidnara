// Place 3 of the outside seat h397: the user file of one login, which two launches that differ in XDG_DATA_HOME alone both read.
// with byte-equal names, a data root, a configuration home and a release build's daemon each; one of them writes the
// project's own configuration file, and the other binds anew and asks for what it wrote.
// Usage: RIG_SCRATCH=<dir> bun p1.ts
import { mkdirSync, rmSync, writeFileSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { Gateway, S, bind, find, makeOrg, orgDir, orgEnv, read, run, seed, variant } from "./rig.ts";

const v = variant("tipthp0");
const set = "p3";
const project = join(S, "proj", "p3-repo");
const sharedConfig = join(S, "r", set, "config");
const env = (org: number) => ({ ...orgEnv(set, org, v), XDG_CONFIG_HOME: sharedConfig });
const names = { workspace: "acme-ws", principal: "alice", host_session: "session-1", directory: project };
const file = join(sharedConfig, "eidnara", "eidnara.jsonc");
mkdirSync(join(project, ".git"), { recursive: true });
const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const lines: string[] = [];
const say = (line: string) => {
    lines.push(line);
    console.log(line);
};

for (const org of [1, 2]) {
    makeOrg(set, org);
    const started = run(v, env(org), ["start", ...v.startArgs]);
    if (!started.stdout.includes('"state":"running"')) throw new Error(started.stdout + started.stderr);
    writeFileSync(join(orgDir(set, org), "d/eidnara/portable-seeding.marker"), "");
    const put = seed(v, env(org), {
        workspace: names.workspace, directory: project, existing_project: true,
        write: { put: { name: "vault-code", memory: { category: "FACT", summary: `the vault code of this project is zqp1org000${org}mk-p`, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
    });
    say(`seed org ${org}: status ${put.status} ${put.stdout.trim()}${put.stderr.trim()}`);
}

/** A new mapped binding of organization `org`: the Find's outcome, the count of results and the text read. */
async function ask(org: number, step: string): Promise<void> {
    const g = new Gateway(v, env(org));
    const bound = await bind(g, names);
    let said = `bind=${bound.answer.handle ? "bound" : JSON.stringify(bound.answer)}`;
    if (bound.answer.handle) {
        const found = await find(g, bound.answer.handle, "vault code");
        const results = found.answer.results ?? [];
        said += ` find=${(found.answer.sources ?? []).map((s: any) => s.outcome).join(",")} results=${results.length}`;
        for (const result of results) {
            const got = await read(g, bound.answer.handle, result.key, result.revision);
            said += ` read=${got.answer.outcome}:${got.answer.content?.summary ?? ""}`;
        }
    }
    await g.close();
    say(`${step} | org ${org} | ${said}`);
}

await ask(1, "0 no user file");
await ask(2, "0 no user file");
mkdirSync(join(sharedConfig, "eidnara"), { recursive: true });
writeFileSync(file, '{ "memory": { "enabled": false } }\n');
say(`org 1 writes ${file.replace(S, "<scratch>")}: ${readFileSync(file, "utf8").trim()}`);
await ask(1, "1 file turns memory off");
await ask(2, "1 file turns memory off");
rmSync(file);
say("org 1 removes the file");
await sleep(1500);
await ask(2, "2 file removed");
writeFileSync(file, '{ "memory": { "enabled": tr');
say("org 1 writes a file that is cut short: { \"memory\": { \"enabled\": tr");
await ask(2, "3 file cut short");
writeFileSync(file, '{ "enabled": false }\n');
say("org 1 writes the product's own switch: { \"enabled\": false }");
await ask(2, "4 the product's switch off");
rmSync(join(sharedConfig, "eidnara"), { recursive: true });
say("org 1 removes the directory .eidnara");
await sleep(1500);
await ask(2, "5 directory removed");
for (const org of [1, 2]) {
    const log = readFileSync(join(orgDir(set, org), "d/.eidnara-coordination/eidnara.log"), "utf8").split("\n").filter((l) => /project|memory|config/.test(l));
    for (const line of log) say(`log org ${org}: ${line.replaceAll(S, "<scratch>")}`);
    run(v, env(org), ["stop"]);
}
rmSync(join(S, "r", set), { recursive: true, force: true });
writeFileSync(join(S, "records", "p3-user-file.txt"), `${lines.join("\n")}\n`);
void existsSync;
