// v01-reduce: does eidnara_reduce take a tool's output out of the store? One Pi session (scripted Anthropic mock, a
// summarizer model named): a shell call whose output holds h187reducepi001, the agent's eidnara_reduce on its tag, and
// two more turns so that the drop is applied.
import { join } from "node:path";
import { PiTestHarness } from "@REPO@/packages/e2e-tests/src/pi-harness";
import { DEFAULT_SCRIPTED_TOOL_USAGE, findToolResultText, publishedToolName } from "@REPO@/packages/e2e-tests/src/scripted-tool-call";
import { MODEL_REF, mkPiEnv } from "@LAB@/lib.ts";

let counter = 0;
async function piCall(pi: any, tool: string, input: Record<string, unknown>, prompt: string): Promise<string> {
    const callId = `toolu_h187_red_${++counter}`;
    let published = false;
    pi.mock.reset();
    pi.mock.addMatcher((body: any) => {
        if (published) return null;
        const name = publishedToolName(body, tool);
        if (!name) return null;
        published = true;
        return { content: [{ type: "tool_use", id: callId, name, input }], stop_reason: "tool_use" as const, usage: DEFAULT_SCRIPTED_TOOL_USAGE };
    });
    pi.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    const turn = await pi.sendPrompt(prompt);
    if (turn.exitCode !== null || turn.signalCode !== null) throw new Error(`Pi exited during ${tool}: ${turn.stderr}`);
    if (!published) throw new Error(`Pi never published ${tool}`);
    return String(findToolResultText(pi, callId));
}

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const env = mkPiEnv(join(ctx.S, `${ctx.root}-pit-r`), ctx.pa);
    const pi = await PiTestHarness.create({ env, eidnaraConfig: { host: { connection_file: ctx.host.connectionFile }, history_summarizer: { model: MODEL_REF }, memory: { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } } } } as any);
    out.bash = await piCall(pi, "bash", { command: "printf 'h187reduce%s the ostrin mirror holds 77 rows\\n' pi001" }, "Print the row count of the ostrin mirror with the shell.");
    const tag = /§(\d+)§/.exec(String(out.bash))?.[1] ?? "2";
    out.tag = tag;
    out.reduce = await piCall(pi, "eidnara_reduce", { drop: tag }, "Drop the spent output.");
    pi.mock.reset();
    pi.mock.setDefault({ text: "scripted answer", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    await pi.sendPrompt("Thanks. What is next?");
    await pi.sendPrompt("And then?");
    await Bun.sleep(2000);
    await pi.dispose().catch(() => undefined);
    return out;
}
