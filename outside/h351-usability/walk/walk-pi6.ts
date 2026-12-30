// Seat h351: `/eidnara-aug` where Pi has no interface (`pi -p`, `pi --mode json`), beside a plain prompt as the control.
import { mkdirSync, readFileSync, existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ensurePiInstall, piClosureEntrypoint } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { AUG_1, scriptFor, T1, texts } from "./common";
import { ToolPeer } from "./peer";
import { isolateLogin, piUser, StandingInstall } from "./pi-user";

const OUT = "/home/tsw/research/outside/pi6";
mkdirSync(OUT, { recursive: true });
const save = (name: string, data: unknown) =>
    writeFileSync(join(OUT, name), typeof data === "string" ? data : JSON.stringify(data, null, 1));
const pi = piClosureEntrypoint(ensurePiInstall());
const restore = isolateLogin();
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
const install = new StandingInstall();
const user = piUser(install, peer, pi, {
    history_summarizer: { model: MODEL_REF },
    context_researcher: { model: MODEL_REF },
    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
});
peer.script = scriptFor(user.workdir);
const rows: Record<string, unknown>[] = [];
try {
    // A session with an interface first: it starts the daemon and states one rule.
    const sitting = await user.open();
    await sitting.prompt("Good morning.");
    await sitting.prompt(T1);
    await Bun.sleep(8_000);
    await sitting.quit();
    for (const [label, flags, prompt] of [
        ["print-plain", ["-p"], AUG_1],
        ["print-aug", ["-p"], `/eidnara-aug ${AUG_1}`],
        ["json-plain", ["--mode", "json"], AUG_1],
        ["json-aug", ["--mode", "json"], `/eidnara-aug ${AUG_1}`],
    ] as const) {
        const from = peer.raw.length;
        const t0 = Date.now();
        const child = Bun.spawn(
            ["node", pi, ...flags, "--no-skills", "--no-prompt-templates", "--no-themes", "--model", `amazon-bedrock/${MODEL}`, prompt],
            { cwd: user.workdir, env: user.childEnv(), stdout: "pipe", stderr: "pipe", stdin: "ignore" },
        );
        const timer = setTimeout(() => child.kill("SIGKILL"), 150_000);
        const [out, err, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
        clearTimeout(timer);
        await Bun.sleep(2_000);
        const seen = peer.raw.slice(from);
        save(`${label}-stdout.txt`, out);
        save(`${label}-stderr.txt`, err);
        const row = {
            label,
            command: `pi ${flags.join(" ")} "${prompt}"`,
            exit: code,
            ms: Date.now() - t0,
            stdoutBytes: out.length,
            stderrBytes: err.length,
            researcherRequests: seen.filter((raw) => raw.capture.caller === "context_researcher").length,
            mainModelRequestsWithThePrompt: seen.filter((raw) => raw.capture.caller === "conversation" && (raw.body?.messages ?? []).map(texts).join("\n").includes(AUG_1)).length,
            answerOnStdout: out.includes("bedrock peer answer"),
        };
        rows.push(row);
        console.log(JSON.stringify(row));
    }
    save("table.json", rows);
} finally {
    console.log((await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`)).split("\n")[0]);
    await peer.stop();
    if (existsSync(user.logFile)) save("eidnara-log-tail.txt", readFileSync(user.logFile, "utf8").slice(-30_000));
    restore();
    user.remove();
}
