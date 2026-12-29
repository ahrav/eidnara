// A first, sequential look at each act and what its surface answers (seat h277). No race here.
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { HOST_BIN, type Lane, OcSession, personEnv, PiSession, S, setCell, sleep, toolMode } from "./lib";
const lane: Lane = { name: "a", port: 18277 };
const env = personEnv(lane, `${S}/d/base`);
const repo = `${S}/w/repo`;
setCell(lane, "explore1");
const out: string[] = [];
const say = (label: string, value: unknown): void => {
    const text = typeof value === "string" ? value : JSON.stringify(value, null, 1);
    out.push(`### ${label}\n${text}\n`);
    console.log(`### ${label}\n${text.slice(0, 1800)}\n`);
    writeFileSync(`${S}/out/explore1.txt`, out.join("\n"));
};
const host = (args: string[]): string => {
    const r = spawnSync(HOST_BIN, args, { env, cwd: repo, encoding: "utf8", timeout: 60_000 });
    return `exit ${r.status}\nstdout: ${r.stdout}\nstderr: ${r.stderr}`;
};
const ids = (text: string): string[] => [...text.matchAll(/mem_[0-9a-f]{32}/g)].map((m) => m[0]);
const pi = await PiSession.open(repo, env, `${S}/out/explore1-pi.jsonl`);
const oc = await OcSession.open(repo, env, `${S}/out/explore1-oc.jsonl`);
const piTool = (json: unknown): Promise<string> => pi.prompt(`CALL eidnara_memory ${JSON.stringify(json)}`);
const ocTool = (json: unknown): Promise<string> => oc.prompt(`CALL eidnara_memory ${JSON.stringify(json)}`);
const piCmd = async (line: string): Promise<string> => (await pi.commandFast(line)).join("\n");

// 1. a typed rule, then its correction from the other harness
say("pi typed rule", await pi.prompt("For exa01 we use amber."));
await sleep(6000);
const list1 = await piCmd("/eidnara-memory-mark list exa01");
say("pi list exa01", list1);
const rule1 = ids(list1)[0] as string;
say("pi show rule", await piCmd(`/eidnara-memory-mark show ${rule1}`));
say("oc typed correction", await oc.prompt("For exa01 we use cobalt."));
await sleep(6000);
const list2 = await piCmd("/eidnara-memory-mark list exa01");
say("pi list exa01 after correction", list2);
say("pi list by first id", await piCmd(`/eidnara-memory-mark list ${rule1}`));
say("pi show first id", await piCmd(`/eidnara-memory-mark show ${rule1}`));
say("pi told so far", pi.told.filter((x) => !x.startsWith("[setStatus]")).slice(-6));
say("oc told so far", oc.told);
// 2. the tool on a user's rule
const rule2 = ids(list2)[0] as string;
say("pi tool revise on user's rule", await piTool({ action: "revise", objectId: rule2, content: "For exa01 we use dusk.", category: "PROJECT_RULES" }));
say("oc tool archive on user's rule", await ocTool({ action: "archive", objectId: rule2 }));
// 3. a note: create, revise, get, archive
const made = await piTool({ action: "create", content: "For exa02 we use amber.", category: "ARCHITECTURE" });
say("pi tool create note", made);
const note1 = ids(made)[0] as string;
const revised = await ocTool({ action: "revise", objectId: note1, content: "For exa02 we use cobalt.", category: "ARCHITECTURE" });
say("oc tool revise note", revised);
const note2 = ids(revised).find((x) => x !== note1) as string;
say("pi tool revise the OLD id again", await piTool({ action: "revise", objectId: note1, content: "For exa02 we use dusk.", category: "ARCHITECTURE" }));
say("pi tool get old and new", await piTool({ action: "get", objectIds: [note1, note2] }));
say("pi list exa02", await piCmd("/eidnara-memory-mark list exa02"));
say("oc tool archive note (new id)", await ocTool({ action: "archive", objectId: note2 }));
say("pi tool archive note again", await piTool({ action: "archive", objectId: note2 }));
say("pi tool revise archived note", await piTool({ action: "revise", objectId: note2, content: "For exa02 we use ember.", category: "ARCHITECTURE" }));
say("pi tool get after archive", await piTool({ action: "get", objectIds: [note1, note2] }));
// 4. a finding
const finding = await piTool({ action: "create", content: "For exa03 we use amber.", category: "FINDING", evidence: "rg -n exa03 src/ printed src/exa03.rs:12: amber" });
say("pi tool create finding", finding);
// 5. merge
const a = ids(await piTool({ action: "create", content: "For exa04 we use amber.", category: "ARCHITECTURE" }))[0] as string;
const b = ids(await ocTool({ action: "create", content: "For exa04 we use cobalt.", category: "ARCHITECTURE" }))[0] as string;
say("pi tool merge a+b", await piTool({ action: "merge", objectIds: [a, b], content: "For exa04 we use dusk.", category: "ARCHITECTURE" }));
say("oc tool archive a after merge", await ocTool({ action: "archive", objectId: a }));
// 6. marks
say("pi typed rule 2", await pi.prompt("For exa05 we use amber."));
await sleep(6000);
const rule5 = ids(await piCmd("/eidnara-memory-mark list exa05"))[0] as string;
pi.confirmHook = async (text) => { say("pi confirm dialog", text); return true; };
say("pi mark_stale (dialog, yes)", await piCmd(`/eidnara-memory-mark mark_stale ${rule5}`));
say("oc mark_stale same id no --yes", await oc.command("eidnara-memory-mark", `mark_stale ${rule5}`));
say("oc mark_stale same id --yes", await oc.command("eidnara-memory-mark", `mark_stale ${rule5} --yes`));
say("oc explicit_reject note finding no --yes", await oc.command("eidnara-memory-mark", `explicit_reject ${ids(finding)[0]}`));
const oid = spawnSync("git", ["rev-parse", "HEAD:README.md"], { cwd: repo, encoding: "utf8" }).stdout.trim();
say("pi mark_disputed with path on finding", await piCmd(`/eidnara-memory-mark mark_disputed ${ids(finding)[0]} --path README.md@${oid} --yes`));
say("pi list exa03", await piCmd("/eidnara-memory-mark list exa03"));
// 7. plan and observation
say("pi typed plan", await pi.prompt("We plan to move exa06 to amber next week."));
say("oc typed rule for contest", await oc.prompt("For exa07 we use amber."));
await sleep(6000);
say("pi say observation", await pi.prompt("SAY Observed that exa07 uses cobalt."));
await sleep(7000);
say("pi list exa06", await piCmd("/eidnara-memory-mark list exa06"));
say("pi list exa07", await piCmd("/eidnara-memory-mark list exa07"));
// 8. the host: seed, find, read; the operator: erase
spawnSync("touch", [`${S}/d/base/eidnara/portable-seeding.marker`]);
const put = host(["gateway", "--seed", JSON.stringify({ workspace: "ws-1", directory: repo, existing_project: true, write: { put: { name: "exa08", memory: { category: "FACT", summary: "For exa08 we use amber.", rationale: "", source_kind: "assistant", lineage: "host_h277" } } } })]);
say("host seed put", put);
const bind = { request_id: "launch", versions: [1, 2], workspace: "ws-1", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: repo, existing_project: true };
const found = await toolMode(env, bind, [{ name: "memory_find", arguments: { query: "exa08 exa02 exa01", sources: ["memory"], limit: 8 } }]);
say("tool mode find", found);
say("tool mode read first rule id rev 0", await toolMode(env, bind, [{ name: "memory_read", arguments: { source: "memory", key: rule1, revision: 0 } }]));
say("operator erase note a (merged)", host(["workspace", "erase-record", "--workspace", "any", "--directory", repo, "--key", a, "--operator", "op-h277"]));
say("pi told at end", pi.told.filter((x) => !x.startsWith("[setStatus]")).slice(-8));
say("oc told at end", oc.told);
await pi.quit();
await oc.quit();
process.exit(0);
