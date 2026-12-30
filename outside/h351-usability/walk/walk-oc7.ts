// Seat h351: what OpenCode's terminal shows of an augmented message, and what `/undo` puts back into the input.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { AWS_ENV, CREDENTIALS, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { startTlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";
import { openCodeChildEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { AUG_1, scriptFor, T1, texts } from "./common";
import { openCodeUser } from "./oc-user";
import { ToolPeer } from "./peer";
import { isolateLogin, StandingInstall } from "./pi-user";

const OUT = "/home/tsw/research/outside/oc-screen";
mkdirSync(OUT, { recursive: true });
const save = (name: string, data: unknown) =>
    writeFileSync(join(OUT, name), typeof data === "string" ? data : JSON.stringify(data, null, 1));
const restore = isolateLogin();
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
const front = await startTlsFront(peer);
const install = new StandingInstall();
const user = openCodeUser(install, front, {
    history_summarizer: { model: MODEL_REF },
    context_researcher: { model: MODEL_REF },
    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
});
peer.script = scriptFor(user.workdir);
try {
    const first = await user.open();
    await first.prompt("Good morning.");
    await first.prompt(T1);
    await Bun.sleep(10_000);
    await first.command("eidnara-aug", AUG_1);
    for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(1_000))
        if (peer.raw.some((raw) => raw.capture.caller === "conversation" && JSON.stringify(raw.body?.messages ?? "").includes("context_researcher-augmentation"))) break;
    await Bun.sleep(5_000);
    save("session-messages.json", await first.messages());
    const url = first.url;
    console.log("server:", url);
    const env = openCodeChildEnv(user.env, { fixtureKey: false, extraEnv: { ...AWS_ENV, ...front.env } });
    let output = "";
    const decoder = new TextDecoder();
    const child = Bun.spawn(["opencode", "attach", url ?? "", "--dir", user.workdir, "-s", first.sessionId], {
        cwd: user.workdir,
        env: { ...env, TERM: "xterm-256color" },
        terminal: { cols: 170, rows: 60, data: (_t, bytes) => { output += decoder.decode(bytes, { stream: true }); } },
    });
    const text = () => Bun.stripANSI(output);
    await Bun.sleep(12_000);
    const shown = text();
    save("screen-session.txt", shown);
    const row = {
        screenBytes: shown.length,
        showsTypedPrompt: shown.includes("How do I commit, migrate, deploy and release here?"),
        showsTheTag: shown.includes("context_researcher-augmentation"),
        showsTheBlocksWords: shown.includes("Relevant project memories"),
        showsTheRuleInTheBlock: (shown.match(/quokka-7141/g) ?? []).length,
    };
    console.log(JSON.stringify(row));
    // `/undo`, as the person types it.
    const before = text().length;
    child.terminal?.write("/undo");
    await Bun.sleep(1_500);
    child.terminal?.write("\r");
    await Bun.sleep(8_000);
    const undone = text().slice(before);
    save("screen-after-undo.txt", undone);
    const back = {
        afterUndoBytes: undone.length,
        inputShowsTypedPrompt: undone.includes("How do I commit, migrate, deploy and release here?"),
        inputShowsTheTag: undone.includes("context_researcher-augmentation"),
        inputShowsTheBlocksWords: undone.includes("Relevant project memories"),
    };
    console.log(JSON.stringify(back));
    save("table.json", { ...row, ...back });
    child.kill("SIGKILL");
    child.terminal?.close();
    await first.close();
} catch (error) {
    console.log("FAILED", error);
} finally {
    console.log((await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`)).split("\n")[0]);
    await front.stop();
    await peer.stop();
    restore();
    user.remove();
}
