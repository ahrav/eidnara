/** What OpenCode 1.19.6 records of a researcher that searched the memory, and then answered with `text`. */
export function researched(text: string | undefined, created = Date.now()) {
    const info = { role: "assistant", agent: "context-researcher" };
    const state = { status: "completed", output: "[1] [memory] id=mem_1 Use Bun." };
    return [
        {
            info: { ...info, time: { created: created - 1 }, finish: "tool-calls" },
            parts: [{ type: "tool", tool: "eidnara_search", state }],
        },
        { info: { ...info, time: { created }, finish: "stop" }, parts: [{ type: "text", text }] },
    ];
}
