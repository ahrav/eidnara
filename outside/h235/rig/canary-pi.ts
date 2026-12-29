// Seat h235: a Pi extension with one tool, canary_say, whose result is the content of a file of the seat's own.
// The call's arguments hold the kind alone, so the made-up word stands in the result and nowhere in the call.
import { readFileSync } from "node:fs";

const DIR = "/data/tsw/tmp/h235.Wg71PQ/canary";

export default function (pi: { registerTool(tool: unknown): void; registerCommand(name: string, command: unknown): void }): void {
    // The seat's stand-in for /tree with a summary: back to the first answer of the session, the branch that is left summarized by Pi.
    pi.registerCommand("h235-tree", {
        description: "Go back to the first answer and have Pi summarize the branch that is left.",
        handler: async (_args: string, ctx: { waitForIdle(): Promise<void>; sessionManager: { getBranch(): Array<{ id: string; type: string; message?: { role?: string } }> }; navigateTree(id: string, options: { summarize: boolean }): Promise<unknown>; ui: { notify(text: string, level: string): void } }) => {
            await ctx.waitForIdle();
            const target = ctx.sessionManager.getBranch().find((entry) => entry.type === "message" && entry.message?.role === "assistant");
            if (!target) return ctx.ui.notify("h235-tree: no answer to go back to", "warning");
            const result = await ctx.navigateTree(target.id, { summarize: true });
            ctx.ui.notify(`h235-tree: went back to ${target.id}: ${JSON.stringify(result)}`, "info");
        },
    });
    pi.registerTool({
        name: "canary_say",
        label: "Canary",
        description: "Answers with the text that the kind names.",
        parameters: { type: "object", properties: { kind: { type: "string", description: "which text" } }, required: ["kind"] },
        async execute(_toolCallId: string, params: { kind: string }) {
            const text = readFileSync(`${DIR}/${params.kind}.txt`, "utf8");
            if (params.kind === "fail" || params.kind === "throw") throw new Error(text);
            return { content: [{ type: "text", text }], details: {} };
        },
    });
}
