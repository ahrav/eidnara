// Seat h351: OpenCode with no `context_researcher` key in the user's file: does `/eidnara-aug` run, and on which model?
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CREDENTIALS, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { startTlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";
import { AUG_1, scriptFor, texts } from "./common";
import { openCodeUser } from "./oc-user";
import { ToolPeer } from "./peer";
import { isolateLogin, StandingInstall } from "./pi-user";

const OUT = "/home/tsw/research/outside/oc-nokey";
mkdirSync(OUT, { recursive: true });
const say = (...words: unknown[]) => console.log(new Date().toISOString().slice(11, 19), ...words);
const save = (name: string, data: unknown) =>
    writeFileSync(join(OUT, name), typeof data === "string" ? data : JSON.stringify(data, null, 1));
const restore = isolateLogin();
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
const front = await startTlsFront(peer);
const install = new StandingInstall();
const user = openCodeUser(install, front, {
    history_summarizer: { model: MODEL_REF },
    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
});
peer.script = scriptFor(user.workdir);
try {
    const first = await user.open();
    await first.close();
    for (const [label, researcher] of [["no-key", undefined], ["empty-object", {}], ["disable-false", { disable: false }]] as const) {
        const file = JSON.parse(readFileSync(user.configFile, "utf8"));
        delete file.context_researcher;
        if (researcher !== undefined) file.context_researcher = researcher;
        writeFileSync(user.configFile, JSON.stringify(file, null, 2));
        save(`${label}-user-file.jsonc`, readFileSync(user.configFile, "utf8"));
        const from = peer.raw.length;
        const sitting = await user.open(undefined, true);
        await sitting.prompt("Good morning.");
        const answer = await sitting.command("eidnara-aug", AUG_1);
        for (const end = Date.now() + 40_000; Date.now() < end; await Bun.sleep(1_000))
            if (peer.raw.slice(from).some((raw) => raw.capture.caller === "conversation" && (raw.body?.messages ?? []).map(texts).join("\n").includes(AUG_1))) break;
        await Bun.sleep(4_000);
        save(`${label}-command-answer.txt`, answer);
        save(`${label}-told.json`, sitting.told);
        save(`${label}-requests.json`, peer.raw.slice(from).map((raw) => ({ caller: raw.capture.caller, model: raw.capture.modelId, status: raw.capture.status, tool: raw.said?.tool?.name, lastUser: raw.capture.lastUser.slice(0, 300) })));
        say(label, "answer:", answer.slice(0, 200).replace(/\n/g, " | "), "researcher calls:", peer.raw.slice(from).filter((raw) => raw.capture.caller === "context_researcher").length);
        await sitting.close();
    }
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
} finally {
    say(await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`));
    await front.stop();
    await peer.stop();
    restore();
    user.remove();
}
