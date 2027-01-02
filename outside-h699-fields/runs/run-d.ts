// run-d.ts: the end of a record by somebody else, and a person's own note under `write`.
// Part 1 (host.sh, workspace ws-h699-c): bob retires the workspace's note that alice put; what each reader is answered.
// Part 2 (host2.sh, the mapped project): mirel and tovik send a `correct` of the note that Pi keeps for mirel alone.
import { Gateway } from "./gw";

const OPS = ["find", "read", "write", "capture", "infer"];
const part = process.argv[2];

if (part === "1") {
    const ws = "ws-h699-c";
    const alice = await Gateway.bind("alice", { versions: [1, 2], workspace: ws, principal: "alice", host_session: "a-2", operations: OPS });
    const bob = await Gateway.bind("bob", { versions: [1, 2], workspace: ws, principal: "bob", host_session: "b-2", operations: OPS });
    const found = await bob.find("zr02");
    const note = (found.results ?? []).find((result: any) => result.provenance?.scope === "workspace");
    await bob.write({ retire: { key: note.key, revision: note.revision } });
    await alice.read(note.key, note.revision);
    await alice.find("zr02");
    await bob.find("zr02");
    await alice.close();
    await bob.close();
} else {
    const mapped = { workspace: "ws-roads", directory: "/data/tsw/tmp/h699.wuYfzp/proj2", existing_project: true };
    const mirel = await Gateway.bind("mirel", { versions: [1, 2], principal: "mirel", host_session: "g-m2", operations: OPS, ...mapped });
    const tovik = await Gateway.bind("tovik", { versions: [1, 2], principal: "tovik", host_session: "g-t2", operations: OPS, ...mapped });
    const own = (await mirel.find("cq02")).results[0];
    const content = { category: "PROJECT_RULES", summary: "Open every report for me in the browser cq02.", rationale: "" };
    await mirel.write({ correct: { key: own.key, revision: own.revision, content } });
    await tovik.write({ correct: { key: own.key, revision: own.revision, content } });
    await tovik.write({ retire: { key: own.key, revision: own.revision } });
    await mirel.write({ retire: { key: own.key, revision: own.revision } });
    await mirel.find("cq02");
    await mirel.close();
    await tovik.close();
}
