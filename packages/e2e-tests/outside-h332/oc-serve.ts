/**
 * Seat h332: one conversation in a real `opencode serve` with the built plugin, the fixture daemon and a scripted
 * provider that refuses a request over its window. It grows past the window until a request shows a new summary, then lets the daemon
 * stand still (SIGSTOP) for one request: the first behind the fold, or the second. It prints what that request held
 * and whether the provider took it.
 *
 * Run from packages/e2e-tests: bun outside-h332/oc-serve.ts first|second
 */
import { RustTestHarness } from "../src/rust-harness";

const mode = process.argv[2] === "second" ? "second" : "first";
const modelContextLimit = 60_000;
/** What the model's context holds beside the answer that OpenCode asks for. */
const window = modelContextLimit - 8_192;
const h = await RustTestHarness.create({
    modelContextLimit,
    eidnaraConfig: {
        execute_threshold_percentage: 65,
        history_summarizer: { model: "fixture/deterministic" },
    },
});
interface Asked {
    tokens: number;
    refused: boolean;
    summaries: number;
    messages: number;
}
const asked: Asked[] = [];
h.mock.addMatcher(({ system, tools, messages }) => {
    if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
    const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
    const tokens = Math.ceil(bytes / 4);
    const first = JSON.stringify((messages as unknown[])[0] ?? "");
    const summaries = first.includes("<session-history>") ? first.split(/## \d+-\d+ ·/).length - 1 : -1;
    const refused = tokens > window;
    asked.push({ tokens, refused, summaries, messages: (messages as unknown[]).length });
    return refused
        ? {
              error: {
                  status: 400,
                  type: "invalid_request_error",
                  message: `This model's maximum context length is ${window} tokens. However, you requested ${tokens} tokens.`,
              },
          }
        : { text: "ok", usage: { input_tokens: tokens, output_tokens: 10 } };
});
const say = (label: string, from: number) =>
    console.log(
        `${label}: ${asked
            .slice(from)
            .map((each) => `${each.tokens} tokens, ${each.messages} messages, ${each.summaries < 0 ? "no history block" : `${each.summaries} summaries`}, ${each.refused ? "REFUSED by the provider" : "taken"}`)
            .join(" | ") || "no request reached the provider"}`,
    );
try {
    const sessionId = await h.createSession();
    let folded = false;
    // From turn 20 on the conversation as a whole is longer than the window, so only a fold lets a request fit.
    for (let turn = 1; turn <= 60 && !(folded && turn > 20); turn += 1) {
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const before = asked.length;
        await h.sendPrompt(sessionId, `turn ${turn}: ${h.ballast(2_000)}`);
        await Bun.sleep(300);
        const summaries = asked.at(-1)?.summaries ?? -1;
        const earlier = asked[before - 1]?.summaries ?? 0;
        folded = before > 0 && summaries > Math.max(earlier, 0);
        say(`turn ${turn}`, before);
    }
    if (!folded) throw new Error("no request showed a new summary");
    if (mode === "second") {
        const before = asked.length;
        await h.sendPrompt(sessionId, "Go on, in short.");
        say("the first request behind the fold, daemon up", before);
    }
    await h.host.pauseHost();
    const before = asked.length;
    const started = Date.now();
    await h.sendPrompt(sessionId, "And what comes next, in short?").catch((error) => console.log(`the prompt ended in an error: ${String(error).slice(0, 200)}`));
    await h.host.resumeHost();
    say(`the ${mode} request behind the fold, daemon standing still (${Date.now() - started} ms)`, before);
    const behind = asked.length;
    await Bun.sleep(500);
    await h.sendPrompt(sessionId, "And once more, in short.").catch((error) => console.log(`the prompt ended in an error: ${String(error).slice(0, 200)}`));
    say("the request behind that, daemon up again", behind);
} finally {
    await h.dispose();
}
process.exit(0);
