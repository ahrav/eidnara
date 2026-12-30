/**
 * Outside seat h366 (explore, system; statement O2.5). What Pi shows for a typed line, for the seat's walks; after the
 * helper of the same name on the branch of the outside seat h359. No gate and no lane runs it.
 */

import type { piTalk } from "../src/bedrock-peer/pi-talk";

export type PiTalk = ReturnType<typeof piTalk>;

/** An extension of the walk's Pi that reloads on `/test-reload`, as `/reload` does. */
export const RELOADER = `export default (pi) =>
    pi.registerCommand("test-reload", { description: "Reloads", handler: (_args, ctx) => ctx.reload() });
`;

/** Everything that Pi sends for `line` but the model's stream, until nothing has come for `quietMs`. */
export async function shown(
    talk: PiTalk,
    line: string,
    quietMs = 2_000,
    firstMs = 20_000,
): Promise<string> {
    const got: string[] = [];
    let last = 0;
    const stop = talk.client().onEvent((event) => {
        const kind = String(event.type);
        if (kind === "extension_ui_request") {
            const method = String(event.method);
            if (method === "setWidget" || method === "setTitle") return;
            if (method === "setStatus") {
                got.push(
                    `[setStatus] ${JSON.stringify({ ...event, id: undefined, type: undefined })}`,
                );
                return;
            }
            got.push(`[${method}] ${String(event.message ?? event.title ?? "")}`);
        } else if (kind === "message_end") {
            const message = event.message as
                | { role?: string; customType?: string; content?: unknown }
                | undefined;
            if (message?.role === "assistant" || message?.role === "user") return;
            got.push(
                `[entry ${String(message?.role)} ${String(message?.customType ?? "")}] ${JSON.stringify(message?.content).slice(0, 4_000)}`,
            );
        } else return;
        last = Date.now();
    });
    const began = Date.now();
    void talk
        .client()
        .sendCommand("prompt", { message: line })
        .catch(() => undefined);
    while (Date.now() - began < firstMs) {
        await Bun.sleep(100);
        if (got.length > 0 && Date.now() - last > quietMs) break;
    }
    stop();
    return got.join("\n---\n") || "(nothing was shown)";
}

/** Types `text`, waits for the answer's end, and says what Pi told the person meanwhile. */
export async function typed(talk: PiTalk, text: string): Promise<string> {
    const before = talk.notices.length;
    await talk.prompt(text);
    return talk.notices.slice(before).join("\n---\n") || "(no notice)";
}
