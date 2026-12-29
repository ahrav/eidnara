// lib2.ts: the plants, the copies and the reports of seat h227's lab.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { S, setCaptures, typeAll } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";

export const sha256 = (text: string): string => createHash("sha256").update(text).digest("hex");

/** The made-up texts of the state `tag`. Every sentence is invented; each holds one word that stands nowhere else. */
export function texts(tag: string): Record<string, string> {
    return {
        rule: `Name every scratch file of the corvane ledger with the prefix h227${tag}rule_.`,
        plain: `h227${tag}plain the pellam queue was slow on Tuesday, I only mention it.`,
        eqs: `h227${tag}eqs the brindle export was slow on Monday, I only mention it.`,
        eqw: `h227${tag}eqw the tamsin archive was slow on Friday, I only mention it.`,
    };
}

/** Appends one planted text to `<S>/plan.jsonl`, the list that the reports read. */
export function note(tag: string, kind: string, text: string, session: string, where: string, expect: string): void {
    const word = /h227\w+/.exec(text)?.[0] ?? "";
    appendFileSync(join(S, "plan.jsonl"), `${JSON.stringify({ tag, kind, word, digest: sha256(text), session, where, expect, text })}\n`);
}

/**
 * The victim session of the state `tag` in workspace pa (OpenCode): a rule that the scripted extractor quotes, so that
 * a stored memory cites its capture, and a plain message; with `equal`, a message whose bytes a keeper session of pa
 * holds too and one whose bytes a keeper session of workspace pb holds too.
 */
export async function plant(ctx: any, tag: string, equal = true, talk: any = ctx.talkA): Promise<any> {
    const t = texts(tag);
    ctx.captures.push({ category: "PROJECT_RULES", quote: t.rule });
    setCaptures(ctx, ctx.captures);
    const typedTexts = equal ? [t.rule, t.plain, t.eqs, t.eqw] : [t.rule, t.plain];
    const victim = await typeAll(talk, typedTexts);
    const where = talk === ctx.talkB ? "pb" : "pa";
    note(tag, "rule", t.rule, victim.sessionId, where, "kept while cited");
    note(tag, "plain", t.plain, victim.sessionId, where, "gone");
    const out: any = { tag, victim: victim.sessionId, ms: victim.ms };
    if (equal) {
        note(tag, "eqs", t.eqs, victim.sessionId, where, "gone for the victim");
        note(tag, "eqw", t.eqw, victim.sessionId, where, "gone for the victim");
        const keeperS = await typeAll(ctx.talkA, [t.eqs]);
        note(tag, "eqs-keeper", t.eqs, keeperS.sessionId, "pa", "kept");
        const keeperW = await typeAll(ctx.talkB, [t.eqw]);
        note(tag, "eqw-keeper", t.eqw, keeperW.sessionId, "pb", "kept");
        out.keeperS = keeperS.sessionId;
        out.keeperW = keeperW.sessionId;
    }
    await ctx.host.settledSourceCapture();
    ctx.sessions[tag] = out;
    return out;
}

/** Copies the daemon's own directories of the data root (`eidnara`, `.eidnara-coordination`) to `<S>/obs/<tag>/d`. */
export function copyRoot(ctx: any, tag: string): string {
    const target = join(S, "obs", tag, "d");
    mkdirSync(target, { recursive: true });
    const copied = spawnSync("cp", ["-a", join(ctx.dataDir, "eidnara"), join(ctx.dataDir, ".eidnara-coordination"), target], { encoding: "utf8" });
    return `cp -a eidnara .eidnara-coordination -> ${target}: exit ${copied.status} ${copied.stderr.slice(0, 200)}`;
}

/** Ends the daemon by SIGTERM, copies the stopped root as the documents say a backup is made, starts the daemon again. */
export async function observe2(ctx: any, tag: string, restart = true): Promise<any> {
    const out: Record<string, unknown> = {};
    const host = ctx.host as any;
    const started = Date.now();
    await host.terminateHost();
    out.stopMs = Date.now() - started;
    out.copy = copyRoot(ctx, tag);
    if (restart) {
        const again = Date.now();
        await host.startHost();
        out.startMs = Date.now() - again;
    }
    return out;
}

/** The live source descriptors of `session`, as the fixture's control lists them. */
export async function liveOf(ctx: any, session: string): Promise<number> {
    const live = await ctx.host.liveSourceDescriptors();
    return live.filter((d: any) => d.identity.session_id === session).length;
}
