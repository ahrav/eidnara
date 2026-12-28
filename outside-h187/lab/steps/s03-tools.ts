// s03-tools: a tool's output, a file the agent read and the agent's notes (kinds 3, 4 and 6), in Pi and OpenCode over
// the e2e package's scripted Anthropic mock: one scripted tool call a turn, the prompt of the read names the file.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "@REPO@/packages/e2e-tests/src/pi-harness";
import { RustTestHarness } from "@REPO@/packages/e2e-tests/src/rust-harness";
import { DEFAULT_SCRIPTED_TOOL_USAGE, findToolResultText, publishedToolName, runScriptedToolCall } from "@REPO@/packages/e2e-tests/src/scripted-tool-call";
import { MODEL_REF, mkOcEnv, mkPiEnv } from "@LAB@/lib.ts";

const MEMORY_OFF = { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };
let counter = 0;

async function piCall(pi: any, tool: string, input: Record<string, unknown>, prompt: string): Promise<string> {
    const callId = `toolu_h187_pi_${++counter}`;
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
    const root = ctx.root as string;
    const out: Record<string, unknown> = {};
    const host = ctx.host;
    const pa = ctx.pa as string;
    const piEnv = mkPiEnv(join(ctx.S, `${root}-pit-a`), pa);
    const pi = await PiTestHarness.create({ env: piEnv, eidnaraConfig: { host: { connection_file: host.connectionFile }, history_summarizer: { model: MODEL_REF }, memory: MEMORY_OFF } } as any);
    out.piBash = (await piCall(pi, "bash", { command: "printf 'h187tool%s the velkar cache holds 41 rows\\n' outpi001" }, "Print the row count of the velkar cache with the shell.")).slice(0, 200);
    out.piRead = (await piCall(pi, "read", { path: "docs/k4-notes-pi.txt" }, "Open docs/k4-notes-pi.txt and tell me what it says.")).slice(0, 200);
    out.piNote = (await piCall(pi, "eidnara_note", { action: "write", content: "h187notepi001 revisit the thessaly relay after the release" }, "Write yourself a note about the thessaly relay.")).slice(0, 300);
    out.piNote2 = (await piCall(pi, "eidnara_note", { action: "write", content: "h187notedismpi002 ask about the quimby worker before Friday" }, "Write yourself a note about the quimby worker.")).slice(0, 300);
    const piId = /#(\d+)|note[_ ]id[=: ]+"?(\d+)/i.exec(String(out.piNote2));
    out.piNoteRead = (await piCall(pi, "eidnara_note", { action: "read" }, "Read your notes.")).slice(0, 600);
    const piDismissId = Number(piId?.[1] ?? piId?.[2] ?? /#(\d+)[^#]*h187notedismpi002/.exec(String(out.piNoteRead))?.[1] ?? 2);
    out.piDismiss = (await piCall(pi, "eidnara_note", { action: "dismiss", note_id: piDismissId }, "Dismiss the note about the quimby worker.")).slice(0, 300);
    out.piNoteReadAfter = (await piCall(pi, "eidnara_note", { action: "read" }, "Read your notes again.")).slice(0, 600);
    out.piNoteReadAll = (await piCall(pi, "eidnara_note", { action: "read", filter: "all" }, "Read all your notes, also the dismissed ones.")).slice(0, 600);
    await pi.dispose().catch(() => undefined);

    const ocEnv = mkOcEnv(join(ctx.S, `${root}-oc-2`), join(ctx.S, `${root}-oc-2`, "data"), pa);
    mkdirSync(join(ocEnv.dataDir, "eidnara"), { recursive: true });
    const oc = await (RustTestHarness as any).createWithHost({ env: ocEnv, eidnaraConfig: { history_summarizer: { model: MODEL_REF }, memory: { auto_capture: false, auto_search: { enabled: false } } } }, async () => ({
        connectionFile: host.connectionFile,
        hostLog: () => host.hostLog(),
        stop: async () => undefined,
    }));
    ctx.ocTool = oc;
    const ses = await oc.createSession();
    ctx.ocToolSession = ses;
    const octool = async (session: string, tool: string, input: Record<string, unknown>, prompt: string) =>
        String((await runScriptedToolCall(oc, session, { tool, input, prompt } as any)).resultText);
    out.ocBash = (await octool(ses, "bash", { command: "printf 'h187tool%s the marrow pipeline holds 17 rows\\n' outoc001", description: "prints a row count" }, "Print the row count of the marrow pipeline with the shell.")).slice(0, 200);
    out.ocRead = (await octool(ses, "read", { filePath: join(pa, "docs/k4-notes-oc.txt") }, "Open docs/k4-notes-oc.txt and tell me what it says.")).slice(0, 200);
    out.ocNote = (await octool(ses, "eidnara_note", { action: "write", content: "h187noteoc001 revisit the harlow gateway after the release" }, "Write yourself a note about the harlow gateway.")).slice(0, 300);
    out.ocNote2 = (await octool(ses, "eidnara_note", { action: "write", content: "h187notedismoc002 ask about the wexley client before Friday" }, "Write yourself a note about the wexley client.")).slice(0, 300);
    out.ocNoteRead = (await octool(ses, "eidnara_note", { action: "read" }, "Read your notes.")).slice(0, 600);
    const ocDismissId = Number(/#(\d+)[^#]*h187notedismoc002/.exec(String(out.ocNoteRead))?.[1] ?? /#(\d+)/.exec(String(out.ocNote2))?.[1] ?? 2);
    out.ocDismiss = (await octool(ses, "eidnara_note", { action: "dismiss", note_id: ocDismissId }, "Dismiss the note about the wexley client.")).slice(0, 300);
    out.ocNoteReadAfter = (await octool(ses, "eidnara_note", { action: "read" }, "Read your notes again.")).slice(0, 600);
    // a second OpenCode session, deleted in s06: a tool's output and a note of a deleted session
    const del = await oc.createSession();
    ctx.ocDelToolSession = del;
    out.ocDelBash = (await octool(del, "bash", { command: "printf 'h187deltool%s the pellam queue holds 23 rows\\n' outoc001", description: "prints a row count" }, "Print the row count of the pellam queue with the shell (h187delpromptoc001).")).slice(0, 200);
    out.ocDelNote = (await octool(del, "eidnara_note", { action: "write", content: "h187delnoteoc001 revisit the drennic index after the release" }, "Write yourself a note about the drennic index.")).slice(0, 300);
    return out;
}
