import { readFileSync } from "node:fs";
// How many checkpoint calls an offer of every typed and answered text of a session file makes: 32 messages or 64 KiB a call.
const lines = readFileSync(process.argv[2] as string, "utf8").split("\n").filter(Boolean);
let batch = 0; let bytes = 0; let calls = 0; let messages = 0; let text = 0;
for (const line of lines) {
    let entry: any;
    try { entry = JSON.parse(line); } catch { continue; }
    if (entry.type !== "message") continue;
    const role = entry.message?.role;
    if (role !== "user" && role !== "assistant") continue;
    const content = entry.message.content;
    const body = typeof content === "string" ? content : (content ?? []).filter((b: any) => b.type === "text").map((b: any) => b.text).join("\n");
    if (!body.trim()) continue;
    const size = Buffer.byteLength(body);
    if (batch >= 32 || bytes + size > 64 * 1024) { calls += 1; batch = 0; bytes = 0; }
    batch += 1; bytes += size; messages += 1; text += size;
}
if (batch > 0) calls += 1;
console.log(`messages with text ${messages}, ${(text / 1e6).toFixed(2)} MB, checkpoint calls ${calls}`);
