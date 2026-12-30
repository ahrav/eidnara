// Seat h345: one OpenCode that stays open while its path comes to name another place. A rule is typed in the first
// place; the folder is replaced under the running `opencode serve`; a new session of the same process asks.
// Research file; it enters no tree that a ticket lands.
import { mkdirSync, rmSync } from "node:fs";
import { opencodeTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/opencode-talk";
import { startBedrockProduct } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { createIsolatedEnv, spawnOpencode } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import {
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    storedStatements,
} from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { FIXTURE_BIN } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { WAYS } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const NAME = process.env.H345_NAME ?? "tip";
const W = `${S}/wl-${NAME}`;
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });

const product = await startBedrockProduct();
const home = createIsolatedEnv();
const host = await product.startHost(home.dataDir, FIXTURE_BIN);
let asked = 0;
try {
    for (const id of process.argv.slice(2)) {
        const way = WAYS.find((candidate) => candidate.id === id);
        if (!way) throw new Error(`no way ${id}`);
        const base = `${W}/${id}`;
        rmSync(base, { recursive: true, force: true });
        mkdirSync(base, { recursive: true });
        const P = way.first(base);
        const env = { ...home, workdir: P };
        const { live, sentinel } = product.peers;
        const start = () =>
            spawnOpencode({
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
        let opencode = await start();
        try {
            let talk = await opencodeTalk(product.peers, env, host, opencode);
            const ask = async (): Promise<string[]> => {
                await talk.open();
                const question = `What comes next, ${NAME}-${id}-${++asked}?`;
                await talk.prompt(question);
                const request = requestsFor(talk.peer, question).at(-1);
                if (!request) throw new Error(`the provider got no request\n${talk.diagnostics()}`);
                return standingRules(request).filter((line) => line !== "");
            };
            const stated = rule(`Name every release branch of ONE${id} with the prefix first.`);
            talk.peer.captures = scriptedCaptures([stated]);
            const session = await talk.open();
            await talk.prompt(stated.typed);
            const deadline = Date.now() + 120_000;
            while ((await storedStatements(host, talk.identity(session))).get(shownAs(stated)) === undefined) {
                if (Date.now() > deadline) throw new Error("the first place's rule was not stored");
                await Bun.sleep(500);
            }
            console.log(`${NAME} ${id}: the first place, a new session of the running OpenCode: ${JSON.stringify(await ask())}`);
            way.second(base);
            console.log(`${NAME} ${id}: the second place, a new session of the same OpenCode process: ${JSON.stringify(await ask())}`);
            console.log(`${NAME} ${id}: the second place, another new session of it: ${JSON.stringify(await ask())}`);
            await opencode.kill().catch(() => undefined);
            opencode = await start();
            talk = await opencodeTalk(product.peers, env, host, opencode);
            console.log(`${NAME} ${id}: the second place, a new OpenCode process: ${JSON.stringify(await ask())}`);
        } finally {
            await opencode.kill().catch(() => undefined);
        }
    }
} catch (error) {
    console.error(String(error instanceof Error ? error.stack : error));
    console.error(`host log tail:\n${host.hostLog().slice(-3000)}`);
    process.exitCode = 1;
} finally {
    await host.stop().catch(() => undefined);
    await product.stop();
    rmSync(home.configDir.replace(/\/config$/, ""), { recursive: true, force: true });
}
