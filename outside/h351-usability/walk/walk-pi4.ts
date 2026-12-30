// Seat h351: Pi with `context_researcher.model` written by hand in forms that the README does not rule out.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ensurePiInstall, piClosureEntrypoint } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { AUG_1, scriptFor, texts } from "./common";
import { ToolPeer } from "./peer";
import { isolateLogin, piUser, StandingInstall } from "./pi-user";

const OUT = "/home/tsw/research/outside/pi4";
mkdirSync(OUT, { recursive: true });
const save = (name: string, data: unknown) =>
    writeFileSync(join(OUT, name), typeof data === "string" ? data : JSON.stringify(data, null, 1));
const pi = piClosureEntrypoint(ensurePiInstall());
const restore = isolateLogin();
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
const install = new StandingInstall();
for (const [label, model] of [["bare-id", MODEL], ["short-name", "claude-haiku-4-5"], ["no-such-provider", "nosuch/claude-haiku-4-5"]] as const) {
    const user = piUser(install, peer, pi, {
        history_summarizer: { model: MODEL_REF },
        context_researcher: { model },
        memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    });
    peer.script = scriptFor(user.workdir);
    const from = peer.raw.length;
    const sitting = await user.open();
    try {
        await sitting.prompt("Good morning.");
        const t0 = Date.now();
        await sitting.prompt(`/eidnara-aug ${AUG_1}`).catch((error) => sitting.told.push(`[no turn] ${String(error).slice(0, 200)}`));
        const took = Date.now() - t0;
        await Bun.sleep(2_000);
        const seen = peer.raw.slice(from).map((raw) => ({ caller: raw.capture.caller, model: raw.capture.modelId, status: raw.capture.status, last: raw.capture.lastUser.slice(0, 160) }));
        const sent = peer.raw.slice(from).findLast((raw) => raw.capture.caller === "conversation" && (raw.body?.messages ?? []).map(texts).join("\n").includes(AUG_1));
        save(`${label}.json`, { model, tookMs: took, told: sitting.told, requests: seen, sentLastMessage: sent?.body?.messages?.at(-1) ?? null });
        console.log(label, "took", took, "ms; told:", JSON.stringify(sitting.told).slice(0, 700), "; researcher calls:", seen.filter((row) => row.caller === "context_researcher").length, "; prompt reached the main model:", sent !== undefined);
    } finally {
        await sitting.quit().catch(() => undefined);
        console.log(await install.stopDaemon(user.dataDir).then((said) => said.split("\n")[0]).catch((error) => `stop: ${error}`));
        user.remove();
    }
}
await peer.stop();
restore();
