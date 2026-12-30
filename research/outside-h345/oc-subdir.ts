// Seat h345: an OpenCode session whose project is a folder below a checkout's root, across a branch switch that removes
// that folder and makes it again. The place is the same checkout; the folder's inode is new. Research file.
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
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
    type Talk,
} from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { FIXTURE_BIN, sh } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { GIT } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const NAME = process.env.H345_NAME ?? "tip";
const base = `${S}/ws-${NAME}`;
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });

const product = await startBedrockProduct();
const home = createIsolatedEnv();
const host = await product.startHost(home.dataDir, FIXTURE_BIN);
let asked = 0;
try {
    rmSync(base, { recursive: true, force: true });
    const repo = `${base}/r`;
    const P = `${repo}/packages/x`;
    mkdirSync(P, { recursive: true });
    writeFileSync(`${P}/a.txt`, "a\n");
    writeFileSync(`${repo}/README.md`, "top\n");
    sh(`${GIT} init -q && ${GIT} add -A && ${GIT} commit -q -m first && ${GIT} checkout -q -b other && ${GIT} rm -q -r packages/x && ${GIT} commit -q -m 'x goes' && ${GIT} checkout -q main`, repo);
    const env = { ...home, workdir: P };
    const { live, sentinel } = product.peers;
    const within = async <T>(body: (talk: Talk) => Promise<T>): Promise<T> => {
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
            return await body(await opencodeTalk(product.peers, env, host, opencode));
        } finally {
            await opencode.kill().catch(() => undefined);
        }
    };
    const ask = (): Promise<string[]> =>
        within(async (talk) => {
            await talk.open();
            const question = `What comes next, ${NAME}-${++asked}?`;
            await talk.prompt(question);
            const request = requestsFor(talk.peer, question).at(-1);
            if (!request) throw new Error(`the provider got no request\n${talk.diagnostics()}`);
            return standingRules(request).filter((line) => line !== "");
        });
    const stated = rule("Name every release branch of ONES with the prefix first.");
    await within(async (talk) => {
        talk.peer.captures = scriptedCaptures([stated]);
        const session = await talk.open();
        await talk.prompt(stated.typed);
        const deadline = Date.now() + 120_000;
        while ((await storedStatements(host, talk.identity(session))).get(shownAs(stated)) === undefined) {
            if (Date.now() > deadline) throw new Error("the rule was not stored");
            await Bun.sleep(500);
        }
    });
    const place = () => sh(`stat -c 'ino=%i' '${P}'`);
    console.log(`${NAME}: a new session in the folder below the root (${place()}): ${JSON.stringify(await ask())}`);
    // What the harness wrote into the folder for its own start goes, so that git finds the folder empty of other files.
    rmSync(`${P}/.eidnara`, { recursive: true, force: true });
    rmSync(`${P}/.opencode`, { recursive: true, force: true });
    const left = sh(`ls -A '${P}' | tr '\\n' ' '`);
    sh(`${GIT} checkout -q other`, repo);
    const gone = !existsSync(P);
    sh(`${GIT} checkout -q main`, repo);
    console.log(`${NAME}: the folder held [${left.trim()}]; on the branch without it the folder was ${gone ? "gone" : "still there"}; back on the first branch it is ${place()}`);
    console.log(`${NAME}: a new session in the folder behind the branch switch: ${JSON.stringify(await ask())}`);
} catch (error) {
    console.error(String(error instanceof Error ? error.stack : error));
    console.error(`host log tail:\n${host.hostLog().slice(-3000)}`);
    process.exitCode = 1;
} finally {
    await host.stop().catch(() => undefined);
    await product.stop();
    rmSync(home.configDir.replace(/\/config$/, ""), { recursive: true, force: true });
}
