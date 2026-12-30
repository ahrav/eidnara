// Seat h345: one path, two places, as a person meets it in Pi: a rule typed in the first place (read for memory by the
// daemon's capture, whose model is the repository's scripted peer), then a new session in the second place.
// Research file; it enters no tree that a ticket lands.
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/product";
import {
    childEnv,
    createPiIsolatedEnv,
    PI_CLI,
    type PiIsolatedEnv,
} from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import {
    memoryBlock,
    type Rule,
    requestsFor,
    standingRules,
    storedRows,
} from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { FIXTURE_BIN, type Json } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { scriptedCaptures, shownAs, storedStatements } from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { gitFacts, place, real, WAYS } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const DATA = `${S}/dt`;
const W = `${S}/wt`;
const OUT = process.env.H345_OUT ?? `${S}/ways-talk-pi.json`;

const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const ONE = (id: string) => rule(`Name every release branch of ONE${id} with the prefix first.`);
const TWO = (id: string) => rule(`Name every hotfix branch of TWO${id} with the prefix second.`);

/** One `pi -p` of a command in the project; what it printed. */
async function printed(env: PiIsolatedEnv, command: string): Promise<string> {
    if (PI_CLI === null) throw new Error("Pi is not installed");
    const child = spawn(
        "node",
        [
            PI_CLI, "--no-extensions", "--extension", env.pluginDir, "--no-skills", "--no-prompt-templates",
            "--no-themes", "--model", "anthropic/claude-haiku-4-5", "--api-key", "test-key-not-real", "-p", command,
        ],
        { cwd: env.workdir, env: childEnv(env), stdio: ["ignore", "pipe", "pipe"] },
    );
    let out = "";
    for (const name of ["stdout", "stderr"] as const) child[name].on("data", (chunk) => (out += String(chunk)));
    const closed = new Promise<void>((resolve) => child.once("close", () => resolve()));
    const ended = await Promise.race([closed.then(() => true), Bun.sleep(60_000).then(() => false)]);
    if (!ended) child.kill("SIGKILL");
    await closed;
    return out;
}

const only = process.argv.slice(2);
mkdirSync(DATA, { recursive: true });
const product = await startBedrockProduct();
const host = await product.startHost(DATA, FIXTURE_BIN);
const rows: Json[] = [];
let asked = 0;
try {
    for (const way of WAYS) {
        if (only.length > 0 && !only.includes(way.id)) continue;
        const base = `${W}/${way.id}`;
        rmSync(base, { recursive: true, force: true });
        mkdirSync(base, { recursive: true });
        const home = createPiIsolatedEnv();
        const P = way.first(base);
        const talkAt = (workdir: string) => piTalk(product.peers, { ...home, workdir }, host);
        const env = { ...home, workdir: P };
        const row: Json = { id: way.id, title: way.title, path: P.replace(S, "$S") };

        /** A new session at `workdir` that states nothing: its first request's rules, the notices, and the plugin's own name for the project. */
        const visit = async (workdir: string): Promise<Json> => {
            const talk = talkAt(workdir);
            try {
                const session = await talk.open();
                const question = `What comes next, ${way.id}-${++asked}?`;
                await talk.prompt(question);
                const request = requestsFor(talk.peer, question).at(-1);
                if (!request) throw new Error(`the provider got no request\n${talk.diagnostics()}`);
                const stored = await storedRows(host, talk.identity(session));
                const log = (() => {
                    try {
                        return readFileSync(`${home.baseDir}/eidnara.log`, "utf8");
                    } catch {
                        return "";
                    }
                })();
                return {
                    rules_in_first_request: standingRules(request).filter((line) => line !== ""),
                    block_bytes: memoryBlock(request).length,
                    notices: [...talk.notices],
                    stored: stored.map(({ summary, visibility }) => `${String(visibility)}: ${summary}`).sort(),
                    loaded: (log.split("\n").filter((line) => line.includes("loaded | harness=pi")).at(-1) ?? "")
                        .replace(/^.*loaded \| /, "")
                        .replaceAll(S, "$S"),
                };
            } finally {
                await talk.close();
            }
        };
        /** Types `stated` in a session of its own at `workdir` and waits until memory holds it as the user's own statement. */
        const say = async (workdir: string, stated: Rule): Promise<Json> => {
            const talk = talkAt(workdir);
            try {
                talk.peer.captures = scriptedCaptures([stated]);
                const session = await talk.open();
                const identity = talk.identity(session);
                await talk.prompt(stated.typed);
                const deadline = Date.now() + Number(process.env.H345_WAIT_MS ?? 120_000);
                let status: Json = {};
                for (;;) {
                    status = (await host.contextRequest(identity, {
                        method: "memory.capture.status",
                        session_id: session,
                    })) as Json;
                    const seen = (await storedStatements(host, identity)).get(shownAs(stated));
                    if (seen !== undefined) return { stored_as: String(seen), status, notices: [...talk.notices] };
                    if (Date.now() > deadline)
                        return {
                            stored_as: "NOT STORED within the wait",
                            status,
                            notices: [...talk.notices],
                            host_log: host.hostLog().slice(-2500).replaceAll(S, "$S"),
                        };
                    await Bun.sleep(500);
                }
            } finally {
                await talk.close();
            }
        };

        row.first_place = `${place(real(P))} | ${gitFacts(real(P))}`;
        row.first_typed = await say(P, ONE(way.id));
        row.first_before = await visit(P);
        way.second(base);
        row.second_place = `${place(real(P))} | ${gitFacts(real(P))}`;
        row.second_asked = await visit(P);
        row.second_list = (await printed(env, "/eidnara-memory-mark list")).replaceAll(S, "$S");
        row.second_status = (await printed(env, "/eidnara-status")).replaceAll(S, "$S");
        row.second_typed = await say(P, TWO(way.id));
        row.second_after = await visit(P);
        if (way.firstElsewhere) row.first_at_its_new_path = await visit(way.firstElsewhere(base));
        if (way.back) {
            way.back(base);
            row.first_again = await visit(P);
            if (way.secondElsewhere) row.second_at_its_new_path = await visit(way.secondElsewhere(base));
            // The second place once more at the path.
            way.second(base);
            row.second_again = await visit(P);
        }
        rows.push(row);
        console.log(JSON.stringify(row));
        writeFileSync(OUT, `${JSON.stringify(rows, null, 1)}\n`);
        rmSync(home.baseDir, { recursive: true, force: true });
    }
} catch (error) {
    console.error(String(error instanceof Error ? error.stack : error));
    console.error(`host log tail:\n${host.hostLog().slice(-6000)}`);
    process.exitCode = 1;
} finally {
    await host.stop().catch(() => undefined);
    await product.stop();
}
