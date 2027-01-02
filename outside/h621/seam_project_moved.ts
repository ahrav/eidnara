// One host, one person, one project that is renamed: the host binds the workspace with the statement that it is the
// existing project at a directory and hands a part in; the directory is renamed; the host binds the same three names
// with the new directory and hands a part in.
import { Gateway, scene, stop } from "./lib";
import { mkdirSync, renameSync } from "node:fs";
import { join } from "node:path";

const rows: Record<string, unknown> = {};
const s = scene("pm");
const part = (id: string, text: string) => [{ id, by: "user", text }];
try {
    const before = join(s.root, "work", "app");
    const after = join(s.root, "work", "app-renamed");
    mkdirSync(join(before, ".git"), { recursive: true });
    const first = new Gateway(s, "first");
    await first.bind("ward", "alice", "s-1", { directory: before, existing_project: true });
    rows["1_offer_at_the_first_path"] = (await first.offer(part("p-1", "Cut every release from the branch zqn01."))).outcome;
    await first.end();
    renameSync(before, after);
    const second = new Gateway(s, "second");
    rows["2_bind_at_the_new_path"] = (await second.bind("ward", "alice", "s-1", { directory: after, existing_project: true })).scope ?? "refused";
    rows["3_offer_at_the_new_path"] = (await second.offer(part("p-2", "Keep every changelog entry short zqn02."))).outcome;
    rows["4_work_at_the_new_path"] = (await second.work()).outcome;
    rows["5_write_at_the_new_path"] = (await second.write("w-1", { put: { content: { category: "FACT", summary: "The app ships on Mondays zqn05.", rationale: "" } } })).outcome;
    await second.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows));
