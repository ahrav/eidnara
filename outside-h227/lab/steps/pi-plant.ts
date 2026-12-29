// pi-plant: one Pi session of workspace pa (Pi over its RPC mode with the built plugin) for the state @1@: a rule that
// the scripted extractor quotes and a plain message; then Pi is closed, as a person closes it.
import { join } from "node:path";
import { mkPiEnv, piTalk, S, setCaptures, typeAll } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf, note, texts } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    const tag = "@1@";
    const t = texts(tag);
    ctx.captures.push({ category: "PROJECT_RULES", quote: t.rule });
    setCaptures(ctx, ctx.captures);
    ctx.piEnv ??= mkPiEnv(join(S, `${ctx.root}-pi`), ctx.pa);
    const talk = piTalk(ctx.product.peers, ctx.piEnv, ctx.host);
    ctx.piTalk = talk;
    const typed = await typeAll(talk, [t.rule, t.plain]);
    note(tag, "rule", t.rule, typed.sessionId, "pa", "kept while cited");
    note(tag, "plain", t.plain, typed.sessionId, "pa", "gone");
    await ctx.host.settledSourceCapture();
    ctx.sessions[tag] = { tag, victim: typed.sessionId, harness: "pi" };
    const live = await ctx.host.liveSourceDescriptors();
    const mine = live.filter((d: any) => d.identity.session_id === typed.sessionId);
    await talk.close();
    return { tag, victim: typed.sessionId, status: typed.status, live: mine.length, classes: mine.map((d: any) => `${d.class}/${d.sourceClass}`), counters: await ctx.host.settledSourceCapture().then((c: any) => ({ decisions_cited: c.decisions_cited, units_published: c.units_published })) };
}
