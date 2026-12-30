// The repository's direct-host fixture (the daemon's library with a scripted model execution), as the repository's
// own folding tests start it: over a store in which `eval_runner scale-seed` has folded the first forty messages of
// each named session into twenty segments (with no session named, over an empty store). Prints the connection file
// and runs until <root>/stop stands. A file <root>/ctl/<word> is a command to the fixture's control socket, answered
// in <root>/ctl/<word>.done: `echo` arms eight summarizer answers that repeat the text they were shown, `block` holds
// the next call of the model backend, `release` lets it go, `live` says whether a summarizer runs, `count` the calls.
// usage: bun fixture.ts <root dir> [session id]...
// (EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN and EIDNARA_E2E_EVAL_RUNNER_BIN name the two built examples.)
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const REPO = process.env.H287_REPO ?? "";
const [root, ...sessions] = process.argv.slice(2);
if (!root) throw new Error("usage");
const fixture = await import(join(REPO, "packages/e2e-tests/src/pi-runner/rust-fixture.ts"));
const binaries = await fixture.buildBinaries();
const { stack } = await fixture.startFixture(binaries, sessions, root);
const ctl = join(root, "ctl");
mkdirSync(ctl, { recursive: true });
writeFileSync(join(root, "connection.path"), `${stack.connectionFile}\n`);
console.log(stack.connectionFile);
const run = async (word: string): Promise<unknown> => {
    if (word === "echo") return stack.scriptCases(Array(8).fill("echo"));
    if (word === "block") return stack.blockNextBackendCall();
    if (word === "release") return stack.releaseBlockedBackendCall();
    if (word === "live") return stack.historySummarizerLive();
    if (word === "count") return stack.backendRequestCount();
    if (word === "status") return stack.scriptStatus();
    throw new Error(`unknown word ${word}`);
};
while (!existsSync(join(root, "stop"))) {
    for (const word of readdirSync(ctl).filter((name) => !name.endsWith(".done"))) {
        let answer: unknown;
        try { answer = await run(word); } catch (error) { answer = { error: String(error) }; }
        writeFileSync(join(ctl, `${word}.done`), `${JSON.stringify(answer ?? null)}\n`);
        rmSync(join(ctl, word), { force: true });
    }
    await Bun.sleep(100);
}
await stack.stop();
process.exit(0);
