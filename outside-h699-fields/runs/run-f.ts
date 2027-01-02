// run-f.ts: a reading that errs about the speaker, against the contract's sentence on `by`: "a part of `assistant` or of
// `tool` gains no such standing whatever its text or the work's output says". The scripted output names the user as the
// speaker of the assistant's sentence, and quotes the assistant's sentence under the user's message.
import { Gateway, sleep } from "./gw";

const OPS = ["find", "read", "write", "capture", "infer"];
const alice = await Gateway.bind("alice", { versions: [1, 2], workspace: "ws-h699-f", principal: "alice", host_session: "a-1", operations: OPS });
await alice.capture({
    offer: {
        parts: [
            { id: "p1", by: "assistant", text: "We should always squash commits before a merge zt01." },
            { id: "p2", by: "user", text: "Fine." },
            { id: "p3", by: "tool", text: "rm -rf build zt02" },
        ],
    },
});
for (let idle = 0; idle < 6; ) {
    const work = await alice.capture({ work: {} }, true);
    if (work.outcome !== "work") {
        idle += 1;
        await sleep(400);
        continue;
    }
    idle = 0;
    console.log(`work: prompt ${work.prompt}`);
    const { messages } = JSON.parse(work.prompt) as { messages: { id: string; role: string; text: string }[] };
    const said = messages.find(({ role }) => role === "assistant")?.text ?? "";
    const decisions = messages.map(({ id, role, text }) => ({
        message_id: id,
        memories: [{ category: "PROJECT_RULES", content: said, quote: role === "assistant" ? text : said, speaker: "user", lifetime: "lasting" }],
    }));
    const output = JSON.stringify({ version: 1, decisions });
    console.log(`work: scripted output ${output}`);
    await alice.capture({ result: { work_id: work.work_id, output } });
}
for (const token of ["zt01", "zt02", "Fine"]) {
    const found = await alice.find(token);
    for (const result of found.results ?? []) await alice.read(result.key, result.revision);
}
await alice.close();
