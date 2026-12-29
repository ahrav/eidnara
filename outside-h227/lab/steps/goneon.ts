// goneon: the victim of the state @1@ was deleted by the wire while OpenCode still has the session; a further message
// @2@ is typed in it (the harness sends every earlier message again with it), and source capture is let settle.
import { note, liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    const tag = "@1@";
    const session = ctx.sessions[tag].victim as string;
    const text = `h227${tag}@2@ the wexley client was slow on Sunday, I only mention it.`;
    note(tag, "@2@", text, session, "pa", "new message of a deleted session");
    const talk = ctx.talkA;
    talk.use(session);
    const before = await ctx.host.settledSourceCapture();
    const out: Record<string, unknown> = { tag, session, liveBefore: await liveOf(ctx, session) };
    try {
        await talk.prompt(text);
        out.prompt = "answered";
    } catch (error) {
        out.prompt = `failed: ${String(error).slice(0, 300)}`;
    }
    await Bun.sleep(1500);
    const after = await ctx.host.settledSourceCapture();
    out.counters = Object.fromEntries(Object.keys(after).filter((key) => after[key] !== before[key]).map((key) => [key, `${before[key]} -> ${after[key]}`]));
    out.liveAfter = await liveOf(ctx, session);
    out.captureStatus = await ctx.host.contextRequest(talk.identity(session), { method: "memory.capture.status", session_id: session }).catch((error: unknown) => String(error).slice(0, 200));
    return out;
}
