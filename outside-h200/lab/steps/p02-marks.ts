// p02-marks: what the status says of the rule that the store refused, and what the marks answer: does an answer
// print the memory's text back while it says that the memory is out?
export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const id = (needle: string): string => {
        const line = (ctx.probeStored as string[]).find((row) => row.includes(needle)) ?? "";
        return line.split(" ")[0] as string;
    };
    const pi: Record<string, unknown> = {};
    pi.status = (await ctx.piTalkP.command("/eidnara-status")).said;
    pi.captureStatus = await ctx.host.contextRequest(ctx.piTalkP.identity(ctx.piSessionP), { method: "memory.capture.status", session_id: ctx.piSessionP });
    for (const line of [
        `/eidnara-memory-mark explicit_reject ${id("Mirela in accounting")} --yes`,
        `/eidnara-memory-mark mark_stale ${id("postgres://app")} --yes`,
        `/eidnara-memory-mark quarantine ${id("AKIA·IOSFODNN7EXAMPLE")} --yes`,
        "/eidnara-memory-mark list Mirela",
        "/eidnara-memory-mark list postgres",
    ])
        pi[line] = (await ctx.piTalkP.command(line)).said;
    out.pi = pi;
    ctx.ocTalkA.use(ctx.ocSecond);
    const oc: Record<string, unknown> = {};
    for (const args of [
        `explicit_reject ${id("commit 9fceb02d")}`,
        `explicit_reject ${id("commit 9fceb02d")} --yes`,
        `mark_stale ${id("SHA256SUMS_2026")}`,
        `mark_stale ${id("SHA256SUMS_2026")} --yes`,
        "list SHA256SUMS",
        "list commit",
    ])
        oc[args] = await ctx.ocTalkA.command("eidnara-memory-mark", args);
    oc.status = await ctx.ocTalkA.command("eidnara-status", "");
    out.oc = oc;
    return out;
}
