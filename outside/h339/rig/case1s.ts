// Seat h339: case 1, rows 1.19 to 1.22, as a person plays them: nora, who names no person, with source capture turned
// on in her file and in the file of the one who started the daemon, in Pi; the deletion by the README's own steps
// (Pi's file removed, then `/eidnara-forget`), the erase by the operator's command, and a grep of the data root.
import { readFileSync, rmSync } from "node:fs";
import { grepRoot, host, rowsNaming, type World } from "./ctx";
import { captured, checkout, pi, S, sleep } from "./people";

const sessionOf = (label: string): { id: string; file: string } => {
    const line = readFileSync(`${S}/rec/${label}.jsonl`, "utf8").split("\n").find((l) => l.includes('"opened"')) ?? "{}";
    const data = (JSON.parse(line) as { state?: { data?: { sessionId?: string; sessionFile?: string } } }).state?.data;
    return { id: data?.sessionId ?? "", file: data?.sessionFile ?? "" };
};
const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
const kinds = (files: string[]): string => {
    const by: Record<string, number> = {};
    for (const f of files) {
        const kind = f.includes("/artifacts/") || f.includes("/objects/") ? "an object file" : f.endsWith(".sqlite") || f.endsWith(".db") ? f.split("/").at(-1) ?? f : f.endsWith("-wal") ? `${f.split("/").at(-1)}` : f.split("/").slice(0, 3).join("/");
        by[kind] = (by[kind] ?? 0) + 1;
    }
    return JSON.stringify(by);
};

export async function case1Sources(w: World): Promise<void> {
    const t = w.tag;
    const on = { source_capture: { enabled: true } };
    const root = await w.root("x", on);
    const nora = await w.who("c1:nora", null, "x", on);
    const px = checkout(`${S}/w/${t}/c1/tide`, nora.env);
    const py = checkout(`${S}/w/${t}/c1/other`, nora.env);
    const M1 = "The tide table hangs by the door zq1n19.";
    const n1 = await pi(nora, px, `${t}-119-n1`);
    await n1.prompt(M1);
    await n1.prompt("We always check the tide table zq1m22 before a launch.");
    const got = await captured([nora], "zq1m22");
    const s1 = sessionOf(`${t}-119-n1`);
    await n1.quit();
    await sleep(3000);
    await w.row("1.19", "Pi, source capture on, grep", async () => {
        const first = grepRoot(root, "zq1n19");
        const second = grepRoot(root, "zq1m22");
        return { saw: `nora says two messages in Pi (the second a rule, captured: ${got}); files under the data root that hold the first's words as plain bytes: ${first.length} ${kinds(first)}, the second's: ${second.length} ${kinds(second)}; store rows that hold the first: ${JSON.stringify(rowsNaming(root, "zq1n19"))}`, same: first.length > 0 && second.length > 0 };
    });
    const n2 = await pi(nora, px, `${t}-121-n2`);
    await n2.prompt(M1);
    const s2 = sessionOf(`${t}-121-n2`);
    await n2.quit();
    const n3 = await pi(nora, py, `${t}-121-n3`);
    await n3.prompt(M1);
    const s3 = sessionOf(`${t}-121-n3`);
    await n3.quit();
    await sleep(2500);
    const before = [rowsNaming(root, s1.id), rowsNaming(root, s2.id), rowsNaming(root, s3.id)];
    const filesBefore = grepRoot(root, "zq1n19");
    let forgot = "";
    await w.row("1.20", "Pi's own delete, then /eidnara-forget", async () => {
        rmSync(s1.file, { force: true });
        const n4 = await pi(nora, px, `${t}-120-n4`);
        n4.choose = (options) => options.find((o) => o.includes(s1.id.slice(0, 8)) || o.includes(s1.file.split("/").at(-1) ?? "#")) ?? (options[0] as string);
        n4.typed = "yes";
        forgot = (await n4.command("/eidnara-forget", 9000)).join(" | ").slice(0, 600);
        await n4.quit();
        await sleep(35_000);
        const after = rowsNaming(root, s1.id);
        const fewer = Object.values(after).reduce((a, b) => a + b, 0) < Object.values(before[0] as Record<string, number>).reduce((a, b) => a + b, 0);
        return { saw: `nora removes Pi's file of the session and types \`/eidnara-forget\` in another session of the checkout: "${forgot}"; rows that name the session before ${JSON.stringify(before[0])}, 35 s behind it ${JSON.stringify(after)}`, same: fewer };
    });
    await w.row("1.21", "Pi, grep", async () => {
        const stand = same(rowsNaming(root, s2.id), before[1]) && same(rowsNaming(root, s3.id), before[2]);
        const files = grepRoot(root, "zq1n19");
        return { saw: `a second session of the checkout and a session of another checkout had said the first message in the same words: behind the delete their rows stand: ${stand}; files that hold the words before ${filesBefore.length}, after ${files.length} ${kinds(files)}`, same: stand && files.length > 0 };
    });
    await w.row("1.22", "operator's erase-record, grep", async () => {
        const tools = await w.tools(nora, "any", { directory: px, existing_project: true }, "nora");
        const found = await tools.find("launch tide");
        const texts: string[] = [];
        for (const r of found.results ?? []) texts.push(`${r.key}=${JSON.stringify(((await tools.read(r.key, r.revision)) as { content?: { summary?: string } }).content?.summary ?? "").slice(0, 60)}`);
        await tools.close();
        const key = (found.results ?? [])[0]?.key ?? "";
        let erased = { status: null as number | null, out: "" };
        let state = "";
        let sends = 0;
        for (; sends < 10 && state !== "done"; sends += 1) {
            if (sends > 0) await sleep(4000);
            erased = host(w.op("x").env, ["workspace", "erase-record", "--workspace", "any", "--directory", px, "--key", key, "--operator", "h339-op"]);
            state = /"state":"([a-z_]+)"/.exec(erased.out)?.[1] ?? erased.out.slice(0, 200);
        }
        const at0 = grepRoot(root, "zq1m22");
        await sleep(40_000);
        const late = grepRoot(root, "zq1m22");
        return { saw: `the memory that cites the deleted session's second message (${texts.join("; ") || "none found by a mapped launch"}) is erased by the operator: \`${state}\` at send ${sends} (exit ${erased.status}); files that still hold the message's words at once: ${at0.length} ${kinds(at0)}; 40 s later: ${late.length} ${kinds(late)} ${late.slice(0, 4).join(", ")}; store rows that hold them then: ${JSON.stringify(rowsNaming(root, "zq1m22"))}`, same: state === "done" && late.length <= 1 };
    });
}
