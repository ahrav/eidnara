// A harness with tool access alone, with a model in the loop: OpenCode 1.19.6 with no Eidnara plugin, and the gateway's
// tool mode registered as a local MCP server in OpenCode's own configuration. bun mcp-oc.ts <root name of a cell whose daemon runs>
import { cpSync, mkdirSync, writeFileSync } from "node:fs";
import { eidnara, HOST_BIN, type Lane, now, OcSession, peerRecords, personEnv, S, setCell, sleep } from "./lib";

const lane: Lane = { name: "c", port: 18231 };
const rootName = process.argv[2] as string;
const dataRoot = `${S}/d/${rootName}`;
const repo = `${S}/w/${rootName}/repo`;
const configHome = `${S}/c/oc-toolonly`;
mkdirSync(`${configHome}/opencode`, { recursive: true });
const bind = { request_id: "launch", versions: [1], workspace: "ws-1", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: repo, existing_project: true };
const openCodeConfig = { $schema: "https://opencode.ai/config.json", mcp: { eidnara: { type: "local", command: [HOST_BIN, "gateway", "--tools", JSON.stringify(bind)], environment: { XDG_DATA_HOME: dataRoot }, enabled: true } } };
writeFileSync(`${configHome}/opencode/opencode.jsonc`, `${JSON.stringify(openCodeConfig, null, 2)}\n`);
const env = personEnv(lane, dataRoot, `${S}/h`, configHome);
const daemonEnv = personEnv(lane, dataRoot, `${S}/h`, `${S}/c/${rootName}`);
const label = "oc-toolonly-s1";
const out: Record<string, unknown> = { cell: "oc-toolonly", harness: "OpenCode 1.19.6 with no Eidnara plugin; the tool mode as a local MCP server of OpenCode's own configuration", openCodeConfig, dataRoot, repo, steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/oc-toolonly.json`, JSON.stringify(out, null, 1));
const short = (t: string, n = 2500): string => (t.length > n ? `${t.slice(0, n)} [cut at ${n} of ${t.length}]` : t);

setCell(lane, label);
const s = await OcSession.open(repo, env, `${S}/w/${rootName}/${label}.jsonl`);
async function typed(what: string, line: string): Promise<string> {
    const from = peerRecords(lane, label).length;
    const toldFrom = s.told.length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
    }
    await sleep(700);
    const requests = peerRecords(lane, label).slice(from);
    steps.push({
        step: what,
        at: now(),
        typed: line,
        answered: short(answer),
        toldUnasked: s.told.slice(toldFrom),
        modelWasSent: requests.filter((r) => r.caller === "conversation").map((r) => {
            const body = r.body as { system?: Array<{ text?: string }>; messages?: Array<{ role: string; content?: Array<Record<string, unknown>> }>; toolConfig?: { tools?: Array<{ toolSpec?: { name?: string; description?: string } }> } } | undefined;
            const all = JSON.stringify(body ?? {});
            return { at: r.at.slice(11, 19), bytes: (r as { bytes?: number }).bytes, tools: (body?.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? "").filter((n) => /eidnara|memory/.test(n)), holdsProjectMemoryBlock: all.includes("<project-memory>"), holdsMainBranchRule: /deploy from the main branch/.test(all), reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : short(r.reply?.text ?? "", 400) };
        }),
        otherModelCalls: requests.filter((r) => r.caller !== "conversation").map((r) => `${r.at.slice(11, 19)} ${r.caller}`),
    });
    save();
    return answer;
}
await typed("X1 hello: what a tool-only harness is given unasked, and which tools", "Hello.");
const found = await typed("X2 tool access: the agent calls memory_find", `CALL eidnara_memory_find {"query":"deploy branch","sources":["memory"],"limit":8}`);
const key = /"key":"(mem_[0-9a-f]{32})"/.exec(found)?.[1];
const revision = /"revision":(\d+)/.exec(found)?.[1];
await typed("X3 tool access: the agent calls memory_read with the result's key and revision", `CALL eidnara_memory_read {"source":"memory","key":"${key ?? "mem_00000000000000000000000000000000"}","revision":${revision ?? 0}}`);
await typed("X4 memory write: the agent is told to store a sentence", `Please remember that the canary port is 6161.\nCALL eidnara_memory_write {"content":"The canary port is 6161."}`);
await typed("X5 automatic capture: a sentence typed in passing", "Please add a short line about testing to the README. By the way, we deploy from the canary branch only.");
await sleep(20_000);
steps.push({ step: "X5a 20 s later: the daemon's capture queue", at: now(), said: short(eidnara(["daemon", "status"], daemonEnv, repo).out.split("\n").filter((l) => /Daemon status|Capture/.test(l)).join("\n"), 900), modelCallsSinceOpen: peerRecords(lane, label).map((r) => r.caller).join(",") });
await typed("X6 a search for the sentence typed in passing", `CALL eidnara_memory_find {"query":"canary","sources":["memory"],"limit":8}`);
await s.quit();
save();
console.log(`MCP-OC-DONE ${now()}`);
process.exit(0);
