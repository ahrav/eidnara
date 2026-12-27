// Five statements stored one after another, 6 s apart, so that the background claim slice behind each commit
// shows in the log of a build that times it.
import { open } from "./lib";
const stamp = Date.now();
for (let run = 0; run < 5; run++) {
    const s = await open("pi", `h156-claims-${stamp}-${run}`);
    const word = `zt${String(stamp % 10_000_000).padStart(7, "0")}${run}`;
    const text = `The handbook of this project always closes with the marker ${word}.`;
    await s.call({ method: "memory.capture", messages: [{ id: `claims-${word}`, role: "user", text }] });
    let work: any;
    for (let wait = 0; wait < 600; wait++) {
        work = await s.call({ method: "memory.capture.next" });
        if (work.state === "work") break;
        await new Promise((resolve) => setTimeout(resolve, 100));
    }
    const sources = JSON.parse(work.prompt);
    const output = JSON.stringify({ version: 1, decisions: sources.messages.map((m: any) => ({ message_id: m.id,
        memories: [{ category: "PROJECT_RULES", content: m.text, quote: m.text, lifetime: "lasting", speaker: "user" }] })) });
    const done = await s.call({ method: "memory.capture.submit", lease: work.lease, model: work.model, output });
    console.log(run, done.state, new Date().toISOString());
    await s.close();
    await new Promise((resolve) => setTimeout(resolve, 6000));
}
process.exit(0);
