// Seat h351: `/eidnara-aug` by an `opencode run` of its own (no terminal), beside a plain prompt as the control.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { startTlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";
import { openCodeChildEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { AUG_1, scriptFor, T1, texts } from "./common";
import { openCodeUser } from "./oc-user";
import { ToolPeer } from "./peer";
import { isolateLogin, StandingInstall } from "./pi-user";

const OUT = "/home/tsw/research/outside/oc-run";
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
const rows: Record<string, unknown>[] = [];
try {
    const first = await user.open();
    await first.prompt("Good morning.");
    await first.prompt(T1);
    await Bun.sleep(10_000);
    await first.close();
    const env = openCodeChildEnv(user.env, { fixtureKey: false, extraEnv: { ...AWS_ENV, ...front.env, EIDNARA_LOG_PATH: join(user.base, "eidnara-run.log") } });
    for (const [label, args] of [
        ["run-plain", [AUG_1]],
        ["run-aug", ["--command", "eidnara-aug", "--", AUG_1]],
        ["run-json-aug", ["--format", "json", "--command", "eidnara-aug", "--", AUG_1]],
    ] as const) {
        const from = peer.raw.length;
        const t0 = Date.now();
        const child = Bun.spawn(["opencode", "run", "-m", MODEL_REF, ...args], { cwd: user.workdir, env, stdout: "pipe", stderr: "pipe", stdin: "ignore" });
        const timer = setTimeout(() => child.kill("SIGKILL"), 180_000);
        const [out, err, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
        clearTimeout(timer);
        await Bun.sleep(3_000);
        const seen = peer.raw.slice(from);
        save(`${label}-stdout.txt`, out);
        save(`${label}-stderr.txt`, err);
        const row = {
            label,
            command: `opencode run -m ${MODEL_REF} ${args.map((arg) => (arg.includes(" ") ? `"${arg}"` : arg)).join(" ")}`,
            exit: code,
            ms: Date.now() - t0,
            stdoutBytes: out.length,
            stderrBytes: err.length,
            researcherRequests: seen.filter((raw) => raw.capture.caller === "context_researcher").length,
            mainModelRequestsWithThePrompt: seen.filter((raw) => raw.capture.caller === "conversation" && !raw.capture.system.includes("title generator") && (raw.body?.messages ?? []).map(texts).join("\n").includes(AUG_1)).length,
            mainModelRequestsWithTheBlock: seen.filter((raw) => raw.capture.caller === "conversation" && JSON.stringify(raw.body?.messages ?? "").includes("context_researcher-augmentation")).length,
            answerPrinted: `${out}${err}`.includes("bedrock peer answer"),
        };
        rows.push(row);
        console.log(JSON.stringify(row));
    }
    save("table.json", rows);
} catch (error) {
    console.log("FAILED", error);
} finally {
    console.log((await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`)).split("\n")[0]);
    await front.stop();
    await peer.stop();
    restore();
    user.remove();
}
