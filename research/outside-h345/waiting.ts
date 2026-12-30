// Seat h345: a message that was typed in the first place and still waits for memory when the second place takes the
// path. The daemon names no model while the first place types, so the message waits; then it names one, and the second
// place types a rule of its own. Research file; it enters no tree that a ticket lands.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/product";
import { createPiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { captureJobs } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/capture-jobs";
import {
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    storedStatements,
} from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { FIXTURE_BIN } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { plain } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const NAME = process.env.H345_NAME ?? "tip";
const DATA = `${S}/dw-${NAME}`;
const base = `${S}/ww-${NAME}`;
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const ONE = rule("Name every release branch of ONEW with the prefix first.");
const TWO = rule("Name every hotfix branch of TWOW with the prefix second.");

mkdirSync(DATA, { recursive: true });
const product = await startBedrockProduct();
const host = await product.startHost(DATA, FIXTURE_BIN);
const configFile = `${DATA}/fixture-config/eidnara/eidnara.jsonc`;
const withModel = readFileSync(configFile, "utf8");
/** The daemon reads its user's file anew at each question; what is typed up to 20 ms behind a change counts as typed ahead of it. */
const configure = async (text: string): Promise<void> => {
    writeFileSync(configFile, text);
    await Bun.sleep(100);
};
const waiting = (word: string): number => captureJobs(DATA).filter((job) => job.text.includes(word)).length;
let asked = 0;
try {
    console.log(`${NAME}: the daemon's user file as the harness wrote it: ${withModel.trim()}`);
    rmSync(base, { recursive: true, force: true });
    const P = `${base}/proj`;
    plain(P, "first");
    const home = createPiIsolatedEnv();
    const talkAt = () => piTalk(product.peers, { ...home, workdir: P }, host);

    await configure(JSON.stringify({ memory: { auto_capture: true } }));
    let talk = talkAt();
    talk.peer.captures = scriptedCaptures([ONE, TWO]);
    let session = await talk.open();
    await talk.prompt(ONE.typed);
    await Bun.sleep(3_000);
    const first = await storedStatements(host, talk.identity(session));
    console.log(`${NAME}: the first place typed its rule while the daemon names no model: stored ${JSON.stringify([...first.keys()])}; rows of the queue that hold its text: ${waiting("ONEW")}`);
    await talk.close();

    rmSync(P, { recursive: true });
    plain(P, "second");
    await configure(withModel);
    talk = talkAt();
    talk.peer.captures = scriptedCaptures([ONE, TWO]);
    session = await talk.open();
    const identity = talk.identity(session);
    await talk.prompt(TWO.typed);
    const deadline = Date.now() + 90_000;
    let stored = new Map<string, unknown>();
    for (;;) {
        stored = await storedStatements(host, identity);
        if (stored.get(shownAs(TWO)) !== undefined && (stored.get(shownAs(ONE)) !== undefined || Date.now() > deadline - 60_000)) break;
        if (Date.now() > deadline) break;
        await Bun.sleep(500);
    }
    // A little longer for the first place's message where it has not come.
    for (let more = 0; more < 40 && stored.get(shownAs(ONE)) === undefined && waiting("ONEW") > 0; more++) {
        await Bun.sleep(500);
        stored = await storedStatements(host, identity);
    }
    console.log(`${NAME}: the folder made again, the daemon names a model, the second place typed its own rule: stored for the second place ${JSON.stringify([...stored.keys()])}; rows of the queue that still hold the first's text: ${waiting("ONEW")}`);
    await talk.close();

    talk = talkAt();
    await talk.open();
    const question = `What comes next, ${NAME}-${++asked}?`;
    await talk.prompt(question);
    const request = requestsFor(talk.peer, question).at(-1);
    console.log(`${NAME}: a new session in the second place, its first request: ${JSON.stringify(request ? standingRules(request).filter((line) => line !== "") : "no request")}`);
    await talk.close();
    rmSync(home.baseDir, { recursive: true, force: true });
} catch (error) {
    console.error(String(error instanceof Error ? error.stack : error));
    console.error(`host log tail:\n${host.hostLog().slice(-3000)}`);
    process.exitCode = 1;
} finally {
    await host.stop().catch(() => undefined);
    await product.stop();
}
