// A real Pi process with the installed plugin, against the running daemon, with a scripted provider on loopback:
// N one-shot prompts (`pi -p`), each a session of its own. For each: the wall time, the time from the process's
// start to the provider's request, and the <project-memory> block of that request.
// argv: <runs>
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { MockProvider } from "/data/tsw/checkout/packages/e2e-tests/src/mock-provider/server";

const runs = Number(process.argv[2] ?? 3);
const S = process.env.S as string;
const agentDir = process.env.PI_CODING_AGENT_DIR as string;
const mock = new MockProvider();
const { baseURL } = await mock.start();
mock.setDefault({ text: "Nothing is left of the plan.", usage: { input_tokens: 1200, output_tokens: 12 } } as any);
mkdirSync(agentDir, { recursive: true });
const settingsPath = join(agentDir, "settings.json");
const settings = JSON.parse(readFileSync(settingsPath, "utf8"));
if (process.env.H156_PI_PACKAGE) settings.packages = [process.env.H156_PI_PACKAGE];
Object.assign(settings, { defaultProvider: "anthropic", defaultModel: "claude-haiku-4-5",
    enabledModels: ["anthropic/claude-haiku-4-5"], compaction: { enabled: false }, retry: { enabled: false },
    quietStartup: true, enableInstallTelemetry: false });
writeFileSync(settingsPath, JSON.stringify(settings, null, 2));
writeFileSync(join(agentDir, "models.json"), JSON.stringify({ providers: { anthropic: { baseUrl: baseURL,
    apiKey: "fixture-key-of-seat-h156",
    modelOverrides: { "claude-haiku-4-5": { contextWindow: 200000, maxTokens: 8192, reasoning: false } } } } }, null, 2));
for (let run = 0; run < runs; run++) {
    const before = mock.requests().length;
    const t0 = Date.now();
    const child = spawnSync("pi", ["-p", `Run ${run} at ${t0}: please say what is left of the plan.`], {
        cwd: `${S}/proj`, env: { ...process.env, PI_OFFLINE: "1", PI_SKIP_VERSION_CHECK: "1", EIDNARA_LOG_PATH: `${S}/pi-plugin.log` }, encoding: "utf8", timeout: Number(process.env.H156_PI_TIMEOUT_MS ?? 120_000) });
    const wall = Date.now() - t0;
    const requests = mock.requests().slice(before);
    const first = requests[0];
    const body = JSON.stringify(first?.body ?? {});
    const a = body.indexOf("<project-memory>");
    const b = body.indexOf("</project-memory>");
    console.log(JSON.stringify({ run, exit: child.status, wall_ms: wall, provider_requests: requests.length,
        start_to_provider_request_ms: first ? first.receivedAt - t0 : null,
        block: a >= 0, block_rows: a >= 0 ? (body.slice(a, b).match(/mem_[0-9a-f]{32}: /g) ?? []).length : 0,
        stdout: child.stdout.slice(0, 80), stderr: child.stderr.slice(0, 300) }));
}
await mock.stop();
process.exit(0);
