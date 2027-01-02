// run-e.ts: which records a `write` changes, against the sentences of the contract's item on a `write` of `memory`.
// Part 1 (host2.sh): mirel retires the note that Pi's memory tool keeps for her alone, at its current revision.
// Part 2 (host.sh): a record of the workspace with another lineage than `eidnara_memory`, seeded, then bob's `correct`.
import { Gateway } from "./gw";

const OPS = ["find", "read", "write", "capture", "infer"];
const part = process.argv[2];

if (part === "1") {
    const mapped = { workspace: "ws-roads", directory: "/data/tsw/tmp/h699.wuYfzp/proj2", existing_project: true };
    const mirel = await Gateway.bind("mirel", { versions: [1, 2], principal: "mirel", host_session: "g-m3", operations: OPS, ...mapped });
    const tovik = await Gateway.bind("tovik", { versions: [1, 2], principal: "tovik", host_session: "g-t3", operations: OPS, ...mapped });
    const own = (await mirel.find("cq02")).results[0];
    await mirel.read(own.key, own.revision);
    await tovik.read(own.key, own.revision);
    await mirel.write({ retire: { key: own.key, revision: own.revision } });
    await mirel.find("cq02");
    await mirel.read(own.key, own.revision);
    await mirel.close();
    await tovik.close();
} else {
    const ws = "ws-h699-e";
    const bob = await Gateway.bind("bob", { versions: [1, 2], workspace: ws, principal: "bob", host_session: "b-3", operations: OPS });
    const found = (await bob.find("zs01")).results ?? [];
    for (const { key, revision } of found) {
        await bob.read(key, revision);
        await bob.write({ correct: { key, revision, content: { category: "PROJECT_RULES", summary: "The wiki says releases are cut on Tuesdays zs01.", rationale: "" } } });
        await bob.write({ retire: { key, revision } });
    }
    await bob.find("zs01");
    await bob.close();
}
