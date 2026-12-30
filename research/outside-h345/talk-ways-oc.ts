// Seat h345: one path, two places, as a person meets it in OpenCode: a rule typed in the first place (read for memory
// by the daemon's capture, whose model is the repository's scripted peer), then a new OpenCode in the second place.
// Research file; it enters no tree that a ticket lands.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { opencodeTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/opencode-talk";
import { startBedrockProduct } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import {
    createIsolatedEnv,
    type SpawnedOpencode,
    spawnOpencode,
} from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import {
    memoryBlock,
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    storedRows,
    storedStatements,
    type Talk,
} from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { FIXTURE_BIN, type Json } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { gitFacts, place, real, WAYS } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const W = `${S}/wo`;
const OUT = process.env.H345_OUT ?? `${S}/ways-talk-opencode.json`;

const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const ONE = (id: string) => rule(`Name every release branch of ONE${id} with the prefix first.`);
const TWO = (id: string) => rule(`Name every hotfix branch of TWO${id} with the prefix second.`);

const only = process.argv.slice(2);
const product = await startBedrockProduct();
const home = createIsolatedEnv();
const host = await product.startHost(home.dataDir, FIXTURE_BIN);
const rows: Json[] = [];
let asked = 0;
try {
    for (const way of WAYS) {
        if (only.length > 0 && !only.includes(way.id)) continue;
        const base = `${W}/${way.id}`;
        rmSync(base, { recursive: true, force: true });
        mkdirSync(base, { recursive: true });
        const P = way.first(base);
        const row: Json = { id: way.id, title: way.title, path: P.replace(S, "$S") };

        /** A new OpenCode at `workdir`, as a person starts it there, and the talk with it. */
        const within = async <T>(workdir: string, body: (talk: Talk, opencode: SpawnedOpencode) => Promise<T>): Promise<T> => {
            const env = { ...home, workdir };
            const { live, sentinel } = product.peers;
            const opencode = await spawnOpencode({
                mockProviderURL: sentinel.http1Url,
                existingEnv: env,
                userHostConnectionFile: host.connectionFile,
                modelContextLimit: 30_000,
                bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
                eidnaraConfig: {
                    execute_threshold_percentage: 25,
                    protected_tags: 1,
                    history_summarizer: { model: MODEL_REF },
                    memory: { auto_capture: true, auto_search: { enabled: false } },
                },
                extraEnv: AWS_ENV,
            });
            try {
                return await body(await opencodeTalk(product.peers, env, host, opencode), opencode);
            } finally {
                await opencode.kill().catch(() => undefined);
            }
        };
        const visit = (workdir: string): Promise<Json> =>
            within(workdir, async (talk) => {
                const session = await talk.open();
                const question = `What comes next, ${way.id}-${++asked}?`;
                await talk.prompt(question);
                const request = requestsFor(talk.peer, question).at(-1);
                if (!request) throw new Error(`the provider got no request\n${talk.diagnostics()}`);
                const stored = await storedRows(host, talk.identity(session));
                return {
                    rules_in_first_request: standingRules(request).filter((line) => line !== ""),
                    block_bytes: memoryBlock(request).length,
                    stored: stored.map(({ summary, visibility }) => `${String(visibility)}: ${summary}`).sort(),
                };
            });
        const say = (workdir: string, stated: Rule): Promise<Json> =>
            within(workdir, async (talk) => {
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
                    if (seen !== undefined) return { stored_as: String(seen), status };
                    if (Date.now() > deadline)
                        return {
                            stored_as: "NOT STORED within the wait",
                            status,
                            host_log: host.hostLog().slice(-2500).replaceAll(S, "$S"),
                        };
                    await Bun.sleep(500);
                }
            });

        row.first_place = `${place(real(P))} | ${gitFacts(real(P))}`;
        row.first_typed = await say(P, ONE(way.id));
        row.first_before = await visit(P);
        way.second(base);
        row.second_place = `${place(real(P))} | ${gitFacts(real(P))}`;
        row.second_asked = await visit(P);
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
    }
} catch (error) {
    console.error(String(error instanceof Error ? error.stack : error));
    console.error(`host log tail:\n${host.hostLog().slice(-6000)}`);
    process.exitCode = 1;
} finally {
    await host.stop().catch(() => undefined);
    await product.stop();
    rmSync(home.configDir.replace(/\/config$/, ""), { recursive: true, force: true });
}
