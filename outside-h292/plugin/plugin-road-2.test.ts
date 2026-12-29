// h292: the same ten questions through Pi and OpenCode, on a daemon of the built payload, beside a mapped gateway.
// The project's shelf is the Git repository that both sessions run in; the four wider shelves are unmapped
// workspaces of the same store, as in the line-mode run. Research file of an outside seat.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-lifecycle/paths";
import { disposeAll } from "/data/tsw/checkout/packages/e2e-tests/src/harness-primitives";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness";
import { createPiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { PayloadHost } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { runScriptedPiToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-pi-tool-call";
import { runScriptedToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-tool-call";
import { git } from "/data/tsw/checkout/packages/e2e-tests/src/source-corpus/materialize";
import { QUESTIONS, SEED_ORDER, STATEMENTS } from "../world";

const PAYLOAD = "/data/tsw/checkout/packages/host-linux-x64-gnu";
const OUT = "/data/tsw/tmp/h292.ICUZy0/runs";
const TIMEOUT = 900_000;

describe("six shelves through the plugins", () => {
    let oc: RustTestHarness<PayloadHost>;
    let piAda: PiTestHarness;
    let piBen: PiTestHarness;
    const bases: string[] = [];

    beforeAll(async () => {
        oc = await RustTestHarness.createWithHost({ eidnaraConfig: { principal: "ada" } }, async (env) => {
            git(env.workdir, ["init", "-q"]);
            expect(existsSync(join(env.workdir, ".git"))).toBe(true);
            return PayloadHost.start(env.dataDir, PAYLOAD);
        });
        for (const who of ["ada", "ben"]) {
            const piEnv = createPiIsolatedEnv();
            bases.push(piEnv.baseDir);
            const workdir = join(oc.env.workdir, `pi-${who}`);
            mkdirSync(workdir);
            const pi = await PiTestHarness.create({
                env: { ...piEnv, workdir },
                eidnaraConfig: { principal: who, host: { connection_file: oc.host.connectionFile } },
            });
            if (who === "ada") piAda = pi;
            else piBen = pi;
        }
    }, TIMEOUT);

    afterAll(async () => {
        try {
            await disposeAll([piAda, piBen, oc]);
        } finally {
            for (const base of bases) rmSync(base, { recursive: true, force: true });
        }
    }, 120_000);

    it(
        "asks the ten questions through Pi as two people and through OpenCode",
        async () => {
            writeFileSync(join(managedSubtreePath(oc.env.dataDir), "portable-seeding.marker"), "");
            const keys: Record<string, string> = {};
            const seedLog: string[] = [];
            for (const id of SEED_ORDER) {
                const s = STATEMENTS.find((x) => x.id === id);
                if (!s) throw new Error(id);
                const mapped = s.workspace === "lantern";
                const statement: Record<string, unknown> = {
                    workspace: s.workspace,
                    ...(mapped ? { directory: oc.env.workdir, existing_project: true } : { existing_project: false }),
                    write: { put: { name: `h292-${s.id}`, memory: { category: s.category, summary: s.summary, rationale: s.rationale, source_kind: "user", lineage: "eidnara_memory" } } },
                };
                if (s.author) statement.author = s.author;
                if (s.own) statement.own = true;
                let seeded = oc.host.seed(statement);
                for (let attempt = 0; attempt < 50 && seeded.status !== 0; attempt++) {
                    Bun.sleepSync(100);
                    seeded = oc.host.seed(statement);
                }
                seedLog.push(`${id} status ${seeded.status} ${seeded.stdout.trim()} ${seeded.stderr.trim()}`);
                if (seeded.status === 0) keys[id] = JSON.parse(seeded.stdout).object_id;
            }
            const idOf = new Map(Object.entries(keys).map(([id, key]) => [key, id]));
            const idsIn = (text: string) => [...text.matchAll(/mem_[0-9a-f]{32}/g)].map((m) => idOf.get(m[0]) ?? m[0]).filter((id, at, all) => all.indexOf(id) === at);
            const session = await oc.createSession();
            const out: any = { seeded: Object.keys(keys).length, seedLog, rows: [], raw: {} };
            for (const q of QUESTIONS) {
                const input = { query: q.query, sources: ["memory"] };
                const pa = await runScriptedPiToolCall(piAda, "eidnara_search", input);
                const pb = await runScriptedPiToolCall(piBen, "eidnara_search", input);
                const oa = (await runScriptedToolCall(oc, session, { tool: "eidnara_search", input, prompt: "Search project memory." })).resultText;
                out.rows.push({ question: q.id, query: q.query, pi_ada: idsIn(pa), pi_ben: idsIn(pb), opencode_ada: idsIn(oa) });
                out.raw[q.id] = { pi_ada: pa, pi_ben: pb, opencode_ada: oa };
                console.log(`${q.id} pi/ada=[${idsIn(pa).join(" ")}] pi/ben=[${idsIn(pb).join(" ")}] opencode/ada=[${idsIn(oa).join(" ")}]`);
            }
            // What a session is given unasked: the last request each mock provider saw.
            const block = (requests: any[]) => {
                const text = JSON.stringify(requests.map((r) => r.body ?? r));
                const at = text.indexOf("<project-memory>");
                const end = text.indexOf("</project-memory>");
                return at < 0 ? null : text.slice(at, end < 0 ? at + 6000 : end + 17);
            };
            out.block_pi_ada = block(piAda.mock.requests());
            out.block_pi_ben = block(piBen.mock.requests());
            out.block_ids_pi_ada = out.block_pi_ada ? idsIn(out.block_pi_ada) : null;
            out.block_ids_pi_ben = out.block_pi_ben ? idsIn(out.block_pi_ben) : null;
            out.keys = keys;
            out.workdir = oc.env.workdir;
            out.dataDir = oc.env.dataDir;
            writeFileSync(`${OUT}/plugin-road-2.json`, JSON.stringify(out, null, 1));
            writeFileSync(`${OUT}/plugin-road-2-pi-ada-last-request.json`, JSON.stringify(piAda.mock.requests().at(-1) ?? null));
            // The same store through a mapped gateway, as Ada, one Find a question, version 2 and version 1.
            const lines: string[] = [];
            for (const versions of [[1, 2], [1]]) {
                const requests = [
                    { bind: { request_id: "b", versions, workspace: "ws-lantern", principal: "ada", host_session: "h292-plugin", sources: ["memory"], operations: ["find", "read"], directory: oc.env.workdir, existing_project: true } },
                ];
                const child = oc.host.gateway();
                const answers: string[] = [];
                let pending = "";
                child.stdout.on("data", (chunk: Buffer) => {
                    pending += chunk.toString();
                    for (let at = pending.indexOf("\n"); at >= 0; at = pending.indexOf("\n")) {
                        answers.push(pending.slice(0, at));
                        pending = pending.slice(at + 1);
                    }
                });
                const next = async () => {
                    const have = answers.length;
                    for (let n = 0; n < 3000 && answers.length === have; n++) await Bun.sleep(10);
                    return JSON.parse(answers[answers.length - 1]);
                };
                child.stdin.write(`${JSON.stringify(requests[0])}\n`);
                const bound = await next();
                for (const q of QUESTIONS) {
                    child.stdin.write(`${JSON.stringify({ find: { request_id: q.id, handle: bound.handle, query: q.query, sources: ["memory"], limit: 10, deadline_ms: 5000 } })}\n`);
                    const found = await next();
                    lines.push(`gateway v${bound.version} ${q.id} [${found.sources.map((r: any) => r.outcome).join(" ")}] ${found.results.map((r: any) => idOf.get(r.key) ?? r.key).join(" ")}`);
                }
                child.stdin.end();
            }
            console.log(lines.join("\n"));
            writeFileSync(`${OUT}/plugin-road-2-gateway.txt`, `${lines.join("\n")}\n`);
        },
        TIMEOUT,
    );
});
