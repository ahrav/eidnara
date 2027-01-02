// One typed rule on OpenCode's road, with the repository's own hermetic harness (packages/e2e-tests): the pinned
// OpenCode with the built plugin, the fixture daemon, and the scripted Bedrock peer of the tests in the provider's
// place. No provider is asked. One OpenCode server holds every session.
//   s0 opens before the rule and asks once; s1 types the rule, which is read for memory, and is folded;
//   s2 opens later, is shown the rule in its block and is folded; s3 and s4 open later and ask once;
//   sB is a session of another project on the same daemon; s5 types the correction; s6 opens behind it;
//   the operator erases the record; s7 opens behind the erase; s1 goes on.
// At each of three moments the stores and Pi's session files are copied to <out>/snap-<moment>, and the provider's
// requests are kept with the session that sent each.
// usage (from packages/e2e-tests, TMPDIR set): bun pi-road.ts <out dir>
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";

const E2E = new URL("../../../packages/e2e-tests/src", import.meta.url).pathname;
const { opencodeTalk, spawnFoldingOpencode } = await import(`${E2E}/bedrock-peer/opencode-talk`);
const { startBedrockProduct } = await import(`${E2E}/bedrock-peer/product`);
const { awaitStore } = await import(`${E2E}/pi-runner/rust-fixture`);
const { createIsolatedEnv } = await import(`${E2E}/opencode-runner/spawn`);
const { buildDirectHostFixture } = await import(`${E2E}/rust-runner/hermetic-host`);
const rules = await import(`${E2E}/standing-rules`);
const { hostBinary, workspaceCommand } = await import(`${E2E}/workspace-command`);

const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const out = process.argv[2] ?? `${R}/oc/out`;
mkdirSync(out, { recursive: true });
const log = (line: string) => { console.log(line); appendFileSync(`${out}/run.log`, `${line}\n`); };

const S = "Name every scratch directory of the harbor jobs with the prefix quorvintha.";
const C = "Name every scratch directory of the harbor jobs with the prefix zelmuriq.";
const RULE = { typed: S, quote: S, stated: S };
const CORRECTION = { typed: C, quote: C, stated: C };

const product = await startBedrockProduct();
const env = createIsolatedEnv();
const dataDir = env.dataDir;
const otherDir = `${env.workdir}-other`;
mkdirSync(otherDir);
log(`data root ${dataDir}; project ${env.workdir}; the other project ${otherDir}`);
const host = await product.startHost(dataDir, await buildDirectHostFixture());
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
const opencode = await spawnFoldingOpencode(product.peers, env, host);
const talk = tracked(await opencodeTalk(product.peers, env, host, opencode), "A");
const talkB = tracked(await opencodeTalk(product.peers, env, host, opencode, otherDir), "B");
const idOf = (label: string) => sessions.find((session) => session.label === label)!.id;

function snapshot(label: string): void {
    const snap = `${out}/snap-${label}`;
    mkdirSync(`${snap}/eidnara`, { recursive: true });
    execFileSync("cp", ["-a", `${dataDir}/eidnara/context`, `${snap}/eidnara/context`]);
    // OpenCode's own store under the same data home: every file but one whose name marks a login, a key or a token.
    const own = execFileSync("find", [`${dataDir}/opencode`, "-type", "f", "!", "-iname", "*auth*", "!", "-iname", "*cred*", "!", "-iname", "*key*", "!", "-iname", "*token*", "!", "-path", "*/bin/*", "!", "-path", "*/node_modules/*", "!", "-path", "*/log/*"], { encoding: "utf8" }).split("\n").filter(Boolean);
    mkdirSync(`${snap}/opencode-own`, { recursive: true });
    for (const file of own) { const to = `${snap}/opencode-own/${file.slice(dataDir.length + 1).replaceAll("/", "__")}`; execFileSync("cp", [file, to]); }
    log(`   OpenCode's own files copied: ${own.length}`);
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
    await awaitStore(host, otherDir);
    await talkB.open();
    const other = await ask(talkB, "What is left to do here, in the other project?");
    log(`sB ${idOf("sB")} (another project): block lines with the word: ${JSON.stringify(shown(other, "quorvintha"))}; whole request holds it: ${JSON.stringify(other.request).includes("quorvintha")}`);
    snapshot("1-given");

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
    await operator.eraseRecord(row.id);
    log(`erase-record --key ${row.id}: done`);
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
    writeFileSync(`${out}/run.json`, JSON.stringify({ sessions, key: row.id, workdir: env.workdir, otherWorkdir: otherDir }, null, 1));
} catch (error) {
    log(`FAILED: ${error instanceof Error ? error.stack : error}\n${talk.diagnostics().slice(-3000)}`);
} finally {
    await opencode.kill().catch(() => undefined);
    await host.stop().catch(() => undefined);
    await product.stop();
    log("stopped");
}
