// h717 run 12: an import that names many persons. The README: "An import that names more persons than the daemon has
// routes free is refused with nothing written." A workspace with N persons, each the author of one memory of the
// workspace and the keeper of one of her own, is exported on a and read in on b with every person named.
import { writeFileSync } from "node:fs";
import { OUT, S, opAsync, say, seed, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";

transcriptTo("run12-transcript.log");
const [A, B] = ["a", "b"];
for (const root of [A, B]) startRoot(root);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const SIZES = (process.env.H717_SIZES ?? "8,16,32,64,128,256").split(",").map(Number);
for (const persons of SIZES) {
    const id = `team-${persons}${process.env.H717_SFX ?? ""}`;
    const names = Array.from({ length: persons }, (_, n) => `person${n}`);
    for (const [n, name] of names.entries()) {
        seed(A, { workspace: id, existing_project: false, author: name, write: { put: { name: `shared-${n}`, memory: { category: "FACT", summary: `teammark shared note ${n} by ${name}`, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
        seed(A, { workspace: id, existing_project: false, author: name, own: true, write: { put: { name: `own-${n}`, memory: { category: "PREFERENCE", summary: `teammark own note ${n} of ${name}`, rationale: "", source_kind: "user", lineage: "memory_capture" } } } });
    }
    ws(A, "archive", id);
    const path = `${S}/files/run12-${id}.jsonl`;
    const exported = ws(A, "export", id, ["--to", path]);
    const people = names.flatMap((name) => ["--principal", `${name}=${name}`]);
    // A neighbour binds while the import runs.
    const importing = opAsync(B, ["workspace", "import", "--workspace", id, "--operator", "op-h717", "--from", path, ...people]);
    const binds: string[] = [];
    for (let n = 0; n < 5; n++) {
        await Bun.sleep(40);
        const session = await Session.open(B, "ws-2", `visitor${n}`, `b-team-${persons}-${n}${process.env.H717_SFX ?? ""}`);
        binds.push(session.bound.handle ? "bound" : JSON.stringify(session.bound).slice(0, 120));
        if (session.bound.handle) await session.close();
    }
    const ran = await importing;
    row(`${persons} persons: export ${exported.out.trim().slice(0, 90)}; import with ${persons} --principal: status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 330)}; show b: ${ws(B, "show", id).out.trim().split("\n")[0]}; a neighbour's 5 Binds meanwhile: ${binds.join(", ")}`);
}
writeFileSync(`${OUT}/run12-table.txt`, rows.join("\n") + "\n");
say("run 12 ended");
