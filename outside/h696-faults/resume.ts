// Takes up the second half of a `forgotten` or `forgotten_relayed` case whose driver was ended during the real hour.
// usage: bun resume.ts <case name> <marker> <user|assistant|rule> <reword: yes|no>
import { attach, Gateway, morning, scripted, sleep } from "./host.ts";
import * as fs from "node:fs";
const [name, marker, kind, reword] = process.argv.slice(2);
const at = attach(name, "shim");
const word = (answer: any) => (answer === null ? "(no answer)" : (answer.outcome ?? answer.refusal ?? JSON.stringify(answer).slice(0, 80)));
const holds = (work: any) => (work?.prompt && JSON.parse(work.prompt).messages.some((m: any) => m.text.includes(marker)) ? "yes" : "no");
const relayed = (work: { prompt: string }) => JSON.stringify({ version: 1, decisions: JSON.parse(work.prompt).messages.map((m: any) => ({ message_id: m.id, memories: [{ category: "CONFIG_VALUES", content: `It was said: ${m.text}`, quote: m.text, speaker: "other" }] })) });
const reworded = (work: { prompt: string }) => JSON.stringify({ version: 1, decisions: JSON.parse(work.prompt).messages.map((m: any) => ({ message_id: m.id, memories: m.role === "user" ? [{ category: "CONFIG_VALUES", content: `${m.text} (The user holds to it.)`, quote: m.text, speaker: "user" }] : [] })) });
const one = kind === "rule"
    ? { id: "m-1", by: "user", text: `Always call the paper kite a ${marker} in this project.` }
    : { id: "m-1", by: kind, text: `The team calls the paper kite a ${marker} in this project.` };
const earlier = fs.readFileSync(`${at.dir.replace("/c/", "/out/")}.out`, "utf8").split("\n").filter((line) => line.startsWith("[+"));
for (const line of earlier) at.lines.push(`(first half) ${line}`);
const first_half_began = earlier[0]?.match(/worker clock (\S+)/)?.[1];
at.note(`the first half began at ${first_half_began}; its offer ahead of the hour is the line "first reminder" above`);
try {
    const host = new Gateway(at, "host-later");
    await host.bind("session-evening");
    at.queue("queue ahead of the offer behind the hour");
    const q2 = await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
    const w2 = await host.work();
    if (w2?.outcome === "work") await host.result(w2.work_id, scripted(w2));
    at.queue("queue ahead of the first part's second hand-in");
    const again = await host.offer([one]);
    at.queue("queue behind the first part's second hand-in");
    const second = await host.work();
    let back = null;
    if (second?.outcome === "work") back = await host.result(second.work_id, kind === "rule" ? (reword === "yes" ? reworded(second) : scripted(second)) : relayed(second));
    await host.close();
    const held = await morning(at, marker);
    at.note(`RESULT ${name}: (second half, by hand behind the runner's limit) the offer behind the real hour: ${word(q2)}; the first part handed in again unchanged: ${word(again)}; work: ${word(second)} (holds the first part's words: ${holds(second)}); its result: ${word(back)}; records with the marker in a new session: ${held}`);
} catch (error) {
    at.note(`RESULT ${name}: the second half broke off: ${error instanceof Error ? error.stack : error}`);
} finally {
    at.end();
}
process.exit(0);
