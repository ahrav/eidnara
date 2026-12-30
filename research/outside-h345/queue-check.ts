// Seat h345: where a sentence typed in the second place stands under the data root, tip against prototype (Pi, way A).
// Research file.
import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync } from "node:fs";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/product";
import { createPiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { captureJobs } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/capture-jobs";
import { type Rule, scriptedCaptures, shownAs, storedStatements } from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { FIXTURE_BIN } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { plain } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const NAME = process.env.H345_NAME ?? "tip";
const DATA = `${S}/dq-${NAME}`;
const base = `${S}/wq-${NAME}`;
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const ONE = rule("Name every release branch of ONEQ with the prefix first.");
const TWO = rule("Name every hotfix branch of TWOQ with the prefix second.");

mkdirSync(DATA, { recursive: true });
const product = await startBedrockProduct();
const host = await product.startHost(DATA, FIXTURE_BIN);
try {
    rmSync(base, { recursive: true, force: true });
    const P = `${base}/proj`;
    plain(P, "first");
    const home = createPiIsolatedEnv();
    const say = async (stated: Rule, waitMs: number): Promise<string> => {
        const talk = piTalk(product.peers, { ...home, workdir: P }, host);
        try {
            talk.peer.captures = scriptedCaptures([stated]);
            const session = await talk.open();
            await talk.prompt(stated.typed);
            const deadline = Date.now() + waitMs;
            for (;;) {
                const seen = (await storedStatements(host, talk.identity(session))).get(shownAs(stated));
                if (seen !== undefined) return `stored as ${String(seen)}`;
                if (Date.now() > deadline) return "not stored within the wait";
                await Bun.sleep(500);
            }
        } finally {
            await talk.close();
        }
    };
    console.log(`${NAME}: first place typed: ${await say(ONE, 120_000)}`);
    rmSync(P, { recursive: true });
    plain(P, "second");
    console.log(`${NAME}: second place typed: ${await say(TWO, 20_000)}`);
    const jobs = captureJobs(DATA);
    console.log(`${NAME}: rows of the capture queue: ${jobs.length}; with text: ${jobs.filter((job) => job.text !== "").length}; that hold TWOQ: ${jobs.filter((job) => job.text.includes("TWOQ")).length}; that hold ONEQ: ${jobs.filter((job) => job.text.includes("ONEQ")).length}`);
    // Every file under the data root that holds the second place's word, as grep finds its bytes.
    const found = spawnSync("grep", ["-rla", "TWOQ", DATA], { encoding: "utf8" });
    const files = found.stdout.split("\n").filter((line) => line !== "").map((line) => line.replace(DATA, "<data root>"));
    console.log(`${NAME}: files under the data root that hold the bytes TWOQ: ${files.length}`);
    for (const file of files) console.log(`  ${file}`);
    rmSync(home.baseDir, { recursive: true, force: true });
} finally {
    await host.stop().catch(() => undefined);
    await product.stop();
}
