// Baseline: offer, work, result with no fault, on the build named in argv[2] (plain or shim).
import { Case, Gateway, morning, scripted, sleep } from "./host.ts";
const build = (process.argv[2] ?? "plain") as "plain" | "shim";
const at = new Case(`baseline-${build}`, build);
at.start();
const host = new Gateway(at, "host");
const bound = await host.bind("session-evening");
const marker = "quindlewort";
await host.offer([{ id: "m-1", by: "user", text: `Always call the paper kite a ${marker} in this project.` }]);
at.queue();
const work = await host.work();
if (work?.outcome === "work") {
    await host.result(work.work_id, scripted(work));
    at.queue();
    await host.work();
}
await host.close();
const held = await morning(at, marker);
at.note(`RESULT baseline-${build}: records of the one rule: ${held}`);
at.end();
