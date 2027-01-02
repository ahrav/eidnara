// One host, one person: the host binds its workspace with no statement and hands a part in; later it binds the same
// workspace id, principal and host session with the statement that the workspace is the existing project at a directory,
// and hands a part in there. Then the reverse order under other names.
import { Gateway, scene, stop } from "./lib";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const rows: Record<string, unknown> = {};
const s = scene("sa");
const part = (id: string, text: string) => [{ id, by: "user", text }];
try {
    const project = join(s.root, "north", "app");
    mkdirSync(join(project, ".git"), { recursive: true });
    const mapped = { directory: project, existing_project: true };
    const plain = new Gateway(s, "plain");
    await plain.bind("ward", "alice", "s-1");
    rows["1_with_no_statement_offer"] = (await plain.offer(part("p-1", "Cut every release from the branch zqn01."))).outcome;
    await plain.end();
    const stated = new Gateway(s, "stated");
    await stated.bind("ward", "alice", "s-1", mapped);
    rows["2_the_same_names_with_the_statement_offer"] = (await stated.offer(part("p-2", "Keep every changelog entry short zqn02."))).outcome;
    rows["2_work"] = (await stated.work()).outcome;
    await stated.end();
    // The reverse, under another host session.
    const first = new Gateway(s, "stated2");
    await first.bind("ward", "alice", "s-2", mapped);
    rows["3_with_the_statement_offer"] = (await first.offer(part("p-3", "Tag every release on a Monday zqn03."))).outcome;
    await first.end();
    const second = new Gateway(s, "plain2");
    await second.bind("ward", "alice", "s-2");
    rows["4_the_same_names_with_no_statement_offer"] = (await second.offer(part("p-4", "Sign every release tag zqn04."))).outcome;
    rows["4_work"] = (await second.work()).outcome;
    await second.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows));
