/**
 * Outside seat h539 (explore, fields; O5.3): one conversation in a real `opencode serve` (OpenCode 1.19.6) with the
 * built plugin, the fixture daemon and a scripted provider, after seat h332's `outside-h332/oc-serve.ts` (the same
 * harness of the repository, `RustTestHarness`). The conversation grows until a request shows a new summary; then the
 * daemon stands still (SIGSTOP) for one request, so that the plugin's pass gets no answer in its time, and goes on
 * (SIGCONT), so that the daemon serves the pass whose answer nobody takes. The script prints, for each request that
 * reached the provider, how many summaries it held, and behind each prompt the boundary that the daemon has rendered
 * and the plugin's own line of its pass.
 *
 * The fixture takes its arm from `H539_UNDECLARED_ADVANCE` (`advances`, `declared`, `held`), which this process hands on.
 * Run from packages/e2e-tests: H539_UNDECLARED_ADVANCE=<arm> bun outside-h539/oc-real.ts
 *
 * No part of a tree that lands. The provider is a script; no model is called.
 */
import { RustTestHarness } from "../src/rust-harness";

const arm = process.env.H539_UNDECLARED_ADVANCE ?? "(unset: held)";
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
    ranges: string;
    messages: number;
}
const asked: Asked[] = [];
h.mock.addMatcher(({ system, tools, messages }) => {
    if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
    const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
    const tokens = Math.ceil(bytes / 4);
    const whole = JSON.stringify(messages ?? "");
    const headings = [...whole.matchAll(/## (\d+-\d+) ·/g)].map((match) => match[1] as string);
    const refused = tokens > window;
    asked.push({
        tokens,
        refused,
        summaries: whole.includes("<session-history") ? headings.length : -1,
        ranges: headings.length > 0 ? `${headings[0]}..${headings.at(-1)}` : "-",
        messages: (messages as unknown[]).length,
    });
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

let sessionId = "";
let passesSeen = 0;

/** The boundary that the daemon has rendered: the newest anchor of `transform.boundary`. */
async function rendered(): Promise<string> {
    try {
        const page = (await h.host.contextRequest(
            { project_root: h.env.workdir, harness: "opencode", session: sessionId },
            { method: "transform.boundary", session_id: sessionId },
            4_000,
        )) as { anchors?: { mid: string; sequence: number }[] };
        const newest = page.anchors?.[0];
        const status = (await h.host.contextRequest(
            { project_root: h.env.workdir, harness: "opencode", session: sessionId },
            { method: "session.status", session_id: sessionId, include_history_segments_after_seq: -1 },
            4_000,
        )) as { history_segments?: unknown[] };
        return `${newest ? `seq ${newest.sequence}` : "none"}, stored segments ${status.history_segments?.length ?? "?"}`;
    } catch (error) {
        return `not read: ${String(error).slice(0, 80)}`;
    }
}

async function say(label: string, from: number): Promise<void> {
    const requests =
        asked
            .slice(from)
            .map(
                (each) =>
                    `${each.tokens} tokens, ${each.messages} messages, ${each.summaries < 0 ? "no history block" : `${each.summaries} summaries (${each.ranges})`}${each.refused ? ", REFUSED by the provider" : ""}`,
            )
            .join(" || ") || "no request reached the provider";
    const passes = h.readRustPasses();
    const fresh = passes
        .slice(passesSeen)
        .map(
            (pass) =>
                `decision=${pass.decision} served_from=${pass.servedFrom} applied=${pass.applied} row_version=${pass.rowVersion}`,
        )
        .join(" ; ");
    passesSeen = passes.length;
    console.log(`h539oc arm=${arm} ${label} | provider: ${requests} | plugin: ${fresh || "-"} | daemon rendered: ${await rendered()}`);
}

const prompt = (text: string) =>
    h.sendPrompt(sessionId, text).catch((error) => console.log(`h539oc arm=${arm} the prompt ended in an error: ${String(error).slice(0, 160)}`));

try {
    sessionId = await h.createSession();
    let folded = false;
    // From about turn 20 on the conversation as a whole is longer than the window, so only a fold lets a request fit.
    for (let turn = 1; turn <= 60 && !(folded && turn > 20); turn += 1) {
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const before = asked.length;
        await h.sendPrompt(sessionId, `turn ${turn}: ${h.ballast(2_000)}`);
        await Bun.sleep(300);
        const summaries = asked.at(-1)?.summaries ?? -1;
        const earlier = asked[before - 1]?.summaries ?? 0;
        folded = before > 0 && summaries > Math.max(earlier, 0);
        if (turn >= 17) await say(`turn ${turn}`, before);
    }
    if (!folded) throw new Error("no request showed a new summary");
    // Ordinary turns behind the fold, the daemon up.
    const ordinary = Number(process.env.H539_ORDINARY ?? "4");
    const lost = Number(process.env.H539_LOST ?? "3");
    for (let n = 1; n <= ordinary; n += 1) {
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const before = asked.length;
        await prompt(`ordinary turn ${n}: ${h.ballast(2_000)}`);
        await Bun.sleep(300);
        await say(`ordinary turn ${n}, daemon up`, before);
    }
    // The turns whose passes get no answer: the daemon stands still until the prompt is over, then serves the
    // pass that waited, and answers a caller that has gone.
    for (let n = 1; n <= lost; n += 1) {
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        await h.host.pauseHost();
        const before = asked.length;
        const started = Date.now();
        await prompt(`turn ${n} without an answer: ${h.ballast(2_000)}`);
        const waited = Date.now() - started;
        await h.host.resumeHost();
        await Bun.sleep(3_000);
        await say(`turn ${n} whose pass got no answer (daemon stood still ${waited} ms)`, before);
    }
    // The turns behind the lost answers.
    for (const n of [1, 2, 3]) {
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const before = asked.length;
        await prompt(`turn ${n} behind the lost answers: ${h.ballast(2_000)}`);
        await Bun.sleep(300);
        await say(`turn ${n} behind the lost answers`, before);
    }
} finally {
    await h.dispose();
}
process.exit(0);
