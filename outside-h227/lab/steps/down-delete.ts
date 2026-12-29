// down-delete: the victim of the state @1@ is deleted through OpenCode's own API while the daemon is ended (SIGTERM);
// the daemon is started again; then a turn is made in another session of the same OpenCode, at whose end the plugin
// is to send the delete that it could not send.
import { typeAll } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";
import { startAgain } from "/data/tsw/tmp/h227.VVhLF8/lab/lib3.ts";

export default async function (ctx: any) {
    const tag = "@1@";
    const session = ctx.sessions[tag].victim as string;
    const talk = ctx.talkA;
    const out: Record<string, unknown> = { tag, session, liveBefore: await liveOf(ctx, session) };
    await (ctx.host as any).terminateHost();
    const deleted = await talk.client.session.delete({ path: { id: session }, query: { directory: talk.workdir } });
    out.ocDelete = JSON.stringify(deleted.data ?? deleted.error).slice(0, 160);
    await Bun.sleep(1500);
    out.startMs = await startAgain(ctx);
    await Bun.sleep(3000);
    out.liveAfterStart = await liveOf(ctx, session);
    const other = await typeAll(talk, [`h227${tag}other the fenwick mirror was slow on Saturday, I only mention it.`]);
    out.otherSession = other.sessionId;
    await Bun.sleep(3000);
    out.liveAfterLaterTurn = await liveOf(ctx, session);
    const again = await typeAll(talk, [`h227${tag}other2 the dunmore scheduler was slow on Thursday, I only mention it.`]);
    out.otherSession2 = again.sessionId;
    await Bun.sleep(3000);
    out.liveAfterSecondLaterTurn = await liveOf(ctx, session);
    return out;
}
