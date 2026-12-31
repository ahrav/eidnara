// bigseed.ts: one seeding statement whose memory's summary holds BYTES bytes, sent in parts of at most 120,000 bytes.
// usage: bun bigseed.ts <root> <workspace> <name> <bytes>
const [root, workspace, name, bytesArg] = process.argv.slice(2);
const S = "/data/tsw/tmp/h420-73783g";
const bytes = Number(bytesArg);
const word = "quarry ledger beacon ";
const summary = `${name} holds a long text: ` + word.repeat(Math.ceil(bytes / word.length)).slice(0, bytes);
const statement = JSON.stringify({
    workspace,
    existing_project: false,
    write: { put: { name, memory: { category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
});
const args: string[] = [];
for (let at = 0; at < statement.length; at += 120_000) args.push("--seed", statement.slice(at, at + 120_000));
const child = Bun.spawn([process.env.EID_HOST ?? `${S}/host.sh`, root, "gateway", ...args], { stdout: "pipe", stderr: "pipe" });
const [out, err, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
console.log(JSON.stringify({ name, bytes, statement_bytes: statement.length, exit: code, out: out.trim().slice(0, 200), err: err.trim().slice(0, 300) }));
