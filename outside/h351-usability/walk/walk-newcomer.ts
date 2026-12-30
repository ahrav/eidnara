// Seat h351: the newcomer's first augmented turn at Pi's terminal, with the files that the README's steps and
// `eidnara setup --harness pi` wrote (records/newcomer/) and nothing of the test runner's settings.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CREDENTIALS, MODEL } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { AUG_1, scriptFor, T1, texts } from "./common";
import { ToolPeer } from "./peer";

const P = "/data/tsw/tmp/h351-m5DNhH/p";
const OUT = "/home/tsw/research/outside/newcomer";
mkdirSync(OUT, { recursive: true });
const save = (name: string, data: unknown) =>
    writeFileSync(join(OUT, name), typeof data === "string" ? data : JSON.stringify(data, null, 1));
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
peer.script = scriptFor(`${P}/proj`);
const env: Record<string, string> = {
    HOME: `${P}/home`,
    XDG_DATA_HOME: `${P}/d`,
    PATH: `${P}/bin:/data/tsw/tmp/h351-m5DNhH/install/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin`,
    AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
    AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
    AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
    AWS_REGION: CREDENTIALS.region,
    AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url,
    TERM: "xterm-256color",
};
let output = "";
const decoder = new TextDecoder();
const child = Bun.spawn([`${P}/bin/pi`, "--model", `amazon-bedrock/${MODEL}`], {
    cwd: `${P}/proj`,
    env,
    terminal: { cols: 150, rows: 50, data: (_t, bytes) => { output += decoder.decode(bytes, { stream: true }); } },
});
const text = () => Bun.stripANSI(output);
let from = 0;
const screens: string[] = [];
async function until(word: string, ms = 90_000): Promise<boolean> {
    for (const end = Date.now() + ms; Date.now() < end; await Bun.sleep(150)) if (text().slice(from).includes(word)) return true;
    return false;
}
async function say(line: string): Promise<void> {
    screens.push(`---- before "${line}" ----\n${text().slice(from)}`);
    from = text().length;
    child.terminal?.write(line);
    await Bun.sleep(300);
    child.terminal?.write("\r");
}
const ok: Record<string, boolean> = {};
ok.started = await until(MODEL);
await Bun.sleep(2_000);
await say("Good morning.");
ok.greeted = await until("bedrock peer answer");
await Bun.sleep(1_500);
await say(T1);
ok.ruleAnswered = await until("bedrock peer answer");
await Bun.sleep(15_000);
await say(`/eidnara-aug ${AUG_1}`);
ok.augAnswered = await until("bedrock peer answer");
await Bun.sleep(3_000);
await say("/eidnara-status");
await Bun.sleep(6_000);
screens.push(`---- behind /eidnara-status ----\n${text().slice(from)}`);
from = text().length;
child.terminal?.write("\u001b");
await Bun.sleep(500);
child.terminal?.write("\u0003");
await Bun.sleep(150);
child.terminal?.write("\u0003");
await Promise.race([child.exited, Bun.sleep(10_000)]);
if (child.exitCode === null) child.kill("SIGKILL");
child.terminal?.close();
screens.push(`---- at the end ----\n${text().slice(from)}`);
save("first-turn-screens.txt", screens.join("\n"));
const sent = peer.raw.findLast((raw) => raw.capture.caller === "conversation" && (raw.body?.messages ?? []).map(texts).join("\n").includes(AUG_1));
save("first-turn-main-request-last-message.json", sent?.body?.messages?.at(-1) ?? null);
save("first-turn-requests.json", peer.raw.map((raw) => ({ caller: raw.capture.caller, model: raw.capture.modelId, status: raw.capture.status, tool: raw.said?.tool?.name, last: raw.capture.lastUser.slice(0, 120) })));
console.log(JSON.stringify(ok), "requests:", peer.raw.map((raw) => raw.capture.caller).join(","));
const stop = Bun.spawnSync(["eidnara", "daemon", "stop"], { env, cwd: `${P}/proj` });
console.log(stop.stdout.toString().split("\n")[0]);
await peer.stop();
