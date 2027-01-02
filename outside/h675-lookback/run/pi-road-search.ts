// One typed rule on Pi's road, with the repository's own hermetic harness (packages/e2e-tests): a real Pi 1.10.0 with
// the built plugin, the fixture daemon, and the scripted Bedrock peer of the tests in the provider's place. No
// provider is asked.
//   s0 opens before the rule and asks once; s1 types the rule, which is read for memory, and is folded;
//   s2 opens later, is shown the rule in its block and is folded; s3 and s4 open later and ask once;
//   sB is a session of another project on the same daemon; s5 types the correction; s6 opens behind it;
//   the operator erases the record; s7 opens behind the erase; s1 goes on.
// At each of three moments the stores and Pi's session files are copied to <out>/snap-<moment>, and the provider's
// requests are kept with the session that sent each.
// usage (from packages/e2e-tests, TMPDIR set): bun pi-road.ts <out dir>
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, mkdtempSync, readdirSync, writeFileSync } from "node:fs";

const E2E = new URL("../../../packages/e2e-tests/src", import.meta.url).pathname;
const { piTalk } = await import(`${E2E}/bedrock-peer/pi-talk`);
const { startBedrockProduct } = await import(`${E2E}/bedrock-peer/product`);
const { awaitStore } = await import(`${E2E}/pi-runner/rust-fixture`);
const { createPiIsolatedEnv } = await import(`${E2E}/pi-runner/spawn`);
const { buildDirectHostFixture } = await import(`${E2E}/rust-runner/hermetic-host`);
const rules = await import(`${E2E}/standing-rules`);
const { hostBinary, workspaceCommand } = await import(`${E2E}/workspace-command`);
const { waitForSearchAdmitted, waitForSearchCaughtUp } = await import(`${E2E}/rust-runner/payload-host`);
const PAYLOAD_MANIFEST = new URL("../../../packages/host-linux-x64-gnu/payload-manifest.json", import.meta.url).pathname;

const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const out = process.argv[2] ?? `${R}/pi/out`;
mkdirSync(out, { recursive: true });
const log = (line: string) => { console.log(line); appendFileSync(`${out}/run.log`, `${line}\n`); };

const S = "Name every scratch directory of the harbor jobs with the prefix quorvintha.";
const C = "Name every scratch directory of the harbor jobs with the prefix zelmuriq.";
const RULE = { typed: S, quote: S, stated: S };
const CORRECTION = { typed: C, quote: C, stated: C };

const product = await startBedrockProduct();
const dataDir = mkdtempSync(`${R}/pi/d`);
const env = createPiIsolatedEnv();
const envB = createPiIsolatedEnv();
log(`data root ${dataDir}; Pi's own directory ${env.baseDir}; project ${env.workdir}; the other project ${envB.workdir}`);
const host = await product.startHost(dataDir, await buildDirectHostFixture(), { productionSearchManifest: PAYLOAD_MANIFEST });
await awaitStore(host, env.workdir);

// Every session that is begun, and the provider's requests that arrived while each of its prompts ran.
const sessions: { label: string; id: string; project: string }[] = [];
const spans: { session: string; from: number; to: number }[] = [];
let nextLabel = "s0";
function tracked(talk: any, project: string) {
    let current = "";
    return {
        ...talk,
        async open() { const id = await talk.open(); current = id; sessions.push({ label: nextLabel, id, project }); return id; },
        async reopen(id: string) { await talk.reopen(id); current = id; },
        async prompt(text: string) { const from = talk.peer.requests.length; try { await talk.prompt(text); } finally { spans.push({ session: current, from, to: talk.peer.requests.length }); } },
    };
}
const talk = tracked(piTalk(product.peers, env, host), "A");
const talkB = tracked(piTalk(product.peers, envB, host), "B");
const idOf = (label: string) => sessions.find((session) => session.label === label)!.id;

function snapshot(label: string): void {
    const snap = `${out}/snap-${label}`;
    mkdirSync(`${snap}/eidnara`, { recursive: true });
    for (const name of readdirSync(`${dataDir}/eidnara`)) if (!["run", "lifecycle", "harness-closures"].includes(name)) execFileSync("cp", ["-a", `${dataDir}/eidnara/${name}`, `${snap}/eidnara/${name}`]);
    for (const name of readdirSync(dataDir)) if (name.startsWith("search-")) execFileSync("cp", ["-a", `${dataDir}/${name}`, `${snap}/${name}`]);
    execFileSync("cp", ["-a", `${env.baseDir}/.pi/agent/sessions`, `${snap}/pi-sessions`]);
    execFileSync("cp", ["-a", `${envB.baseDir}/.pi/agent/sessions`, `${snap}/pi-sessions-other-project`]);
    writeFileSync(`${snap}/requests.jsonl`, talk.peer.requests.map((captured: any, index: number) => {
        const text = JSON.stringify(captured.request ?? {});
        const span = spans.find((each) => index >= each.from && index < each.to);
        return JSON.stringify({ index, caller: captured.caller, session: captured.caller === "conversation" ? span?.session : undefined, old: text.includes("quorvintha"), corrected: text.includes("zelmuriq"), old_in_block: rules.memoryBlock(captured).includes("quorvintha"), key_in_block: /mem_[0-9a-f]{32}: User stated: Name every scratch directory of the harbor jobs with the prefix quorvintha/.test(rules.memoryBlock(captured)), last_user: String(captured.lastUser).slice(0, 60) });
    }).join("\n"));
    writeFileSync(`${snap}/sessions.json`, JSON.stringify(sessions, null, 1));
    log(`--- snapshot ${label}: ${talk.peer.requests.length} requests so far`);
}

async function ask(with_: any, text: string) {
    const earlier = rules.requestsFor(with_.peer, text).length;
    await with_.prompt(text);
    const request = rules.requestsFor(with_.peer, text).slice(earlier).at(-1);
    if (!request) throw new Error(`the provider got no request for ${text}`);
    return request;
}
const shown = (request: any, word: string) => rules.memoryBlock(request).split("\n").filter((line: string) => line.includes(word));

try {
    nextLabel = "s0";
    await talk.open();
    const before = await ask(talk, "What is left to do here, before any rule?");
    log(`s0 ${idOf("s0")}: block lines with the word: ${JSON.stringify(shown(before, "quorvintha"))}`);

    nextLabel = "s1";
    talk.peer.captures = rules.scriptedCaptures([RULE]);
    await talk.open();
    await talk.prompt(S);
    await rules.readForMemory(talk, idOf("s1"), 1);
    const stored = await rules.storedRows(host, talk.identity(idOf("s1")));
    const row = stored.find((each: any) => each.summary.includes("quorvintha"));
    log(`s1 ${idOf("s1")}: stored rows ${JSON.stringify(stored)}`);
    if (!row) throw new Error("the rule was not stored");
    await waitForSearchAdmitted(host, env.workdir, idOf("s1"), 300_000);
    log(`search admitted; caught up: ${JSON.stringify(await waitForSearchCaughtUp(host, env.workdir, idOf("s1"), 300_000))}`);
    const folded = await rules.foldSession(talk, idOf("s1"));
    await rules.readForMemory(talk, idOf("s1"), 0);
    log(`s1 folded: heading ${JSON.stringify(rules.foldHeading(folded[0]))}; the requests behind the fold hold the word: ${folded.map((request: any) => JSON.stringify(request.request).includes("quorvintha")).join(", ")}; in their block: ${folded.map((request: any) => shown(request, "quorvintha").length).join(", ")}`);

    nextLabel = "s2";
    const later = await rules.laterSession(talk);
    log(`s2 ${idOf("s2")}: first request's block: ${JSON.stringify(shown(later.first, "quorvintha"))}; behind its fold: ${later.behindFold.map((request: any) => shown(request, "quorvintha").length).join(", ")} lines`);
    for (const name of ["s3", "s4"]) {
        nextLabel = name;
        await talk.open();
        const request = await ask(talk, `What is left to do here, in session ${name}?`);
        log(`${name} ${idOf(name)}: block lines with the word: ${JSON.stringify(shown(request, "quorvintha"))}`);
    }
    nextLabel = "sB";
    await awaitStore(host, envB.workdir);
    await talkB.open();
    const other = await ask(talkB, "What is left to do here, in the other project?");
    log(`sB ${idOf("sB")} (another project): block lines with the word: ${JSON.stringify(shown(other, "quorvintha"))}; whole request holds it: ${JSON.stringify(other.request).includes("quorvintha")}`);
    await talkB.close();
    snapshot("1-given");
    const sample = talk.peer.requests.filter((captured: any) => captured.caller === "memory_capture" && JSON.stringify(captured.request ?? {}).includes("quorvintha")).at(-1);
    writeFileSync(`${out}/capture-sample.txt`, String(sample?.lastUser ?? "none").slice(0, 2500));

    nextLabel = "s5";
    talk.peer.captures = [{ ...rules.scriptedCaptures([CORRECTION])[0], replaces: S }];
    await talk.open();
    await talk.prompt(C);
    await rules.readForMemory(talk, idOf("s5"), 1);
    log(`s5 ${idOf("s5")}: stored rows ${JSON.stringify(await rules.storedRows(host, talk.identity(idOf("s5"))))}`);
    nextLabel = "s6";
    await talk.open();
    const afterCorrection = await ask(talk, "What is left to do here, behind the correction?");
    log(`s6 ${idOf("s6")}: block lines: old word ${JSON.stringify(shown(afterCorrection, "quorvintha"))}; new word ${JSON.stringify(shown(afterCorrection, "zelmuriq"))}`);
    snapshot("2-corrected");

    const operator = workspaceCommand(await hostBinary(), dataDir, env.workdir);
    const bin = await hostBinary();
    const cli = (...args: string[]) => { try { return execFileSync(bin, args, { env: { XDG_DATA_HOME: dataDir, PATH: process.env.PATH ?? "" }, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }); } catch (error: any) { return `exit ${error.status}: ${error.stdout}${error.stderr}`; } };
    log(`search status ahead of the erase: ${cli("search", "status").trim()}`);
    const first = cli("workspace", "erase-record", "--workspace", "any", "--directory", env.workdir, "--key", row.id, "--operator", "harbour");
    log(`erase-record, first call: ${first.trim()}`);
    for (let round = 1; round <= 12 && !/"state":"done"/.test(cli("workspace", "erase-record", "--workspace", "any", "--directory", env.workdir, "--key", row.id, "--operator", "harbour")); round += 1) {
        if (round === 1) log(`search rebuild: ${cli("search", "rebuild").trim()}`);
        log(`   round ${round}: search status: ${cli("search", "status").trim().slice(0, 400)}`);
        await Bun.sleep(5000);
    }
    log(`erase-record, last call: ${cli("workspace", "erase-record", "--workspace", "any", "--directory", env.workdir, "--key", row.id, "--operator", "harbour").trim()}`);
    log(`search status behind the erase: ${cli("search", "status").trim()}`);
    log(`stored rows behind the erase: ${JSON.stringify(await rules.storedRows(host, talk.identity(idOf("s5"))))}`);
    nextLabel = "s7";
    await talk.open();
    const fresh = await ask(talk, "What is left to do here, behind the erase?");
    log(`s7 ${idOf("s7")}: block lines: old word ${JSON.stringify(shown(fresh, "quorvintha"))}; new word ${JSON.stringify(shown(fresh, "zelmuriq"))}; whole request holds old word: ${JSON.stringify(fresh.request).includes("quorvintha")}`);
    await talk.reopen(idOf("s1"));
    const again = await ask(talk, "Go on with the scratch directories.");
    log(`s1 again: block lines with the old word: ${JSON.stringify(shown(again, "quorvintha"))}; whole request holds the old word: ${JSON.stringify(again.request).includes("quorvintha")}; the new word: ${JSON.stringify(again.request).includes("zelmuriq")}`);
    await talk.reopen(idOf("s3"));
    const third = await ask(talk, "Go on, session s3.");
    log(`s3 again: block lines with the old word: ${JSON.stringify(shown(third, "quorvintha"))}; whole request holds the old word: ${JSON.stringify(third.request).includes("quorvintha")}`);
    snapshot("3-erased");
    writeFileSync(`${out}/run.json`, JSON.stringify({ sessions, key: row.id, workdir: env.workdir, otherWorkdir: envB.workdir }, null, 1));
} catch (error) {
    log(`FAILED: ${error instanceof Error ? error.stack : error}\n${talk.diagnostics().slice(-3000)}`);
} finally {
    await talk.close().catch(() => undefined);
    await talkB.close().catch(() => undefined);
    await host.stop().catch(() => undefined);
    await product.stop();
    log("stopped");
}
