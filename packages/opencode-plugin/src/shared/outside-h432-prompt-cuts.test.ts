// Outside seat h432, prototype: the pump hands an executor the places at which the daemon says a work's prompt can be
// cut and marked for a prompt cache, and none where the answer's members are no places of that prompt.
import { expect, it } from "bun:test";
import { flushMemoryCapture, type NativeCaptureWork } from "./memory-capture";

const scope = { sessionId: "s", projectRoot: "/project", model: "custom/model" };
// Ten bytes of rows and what follows them; "ä" is two bytes, so a place counts bytes and not characters.
const prompt = "0123ä6789 and the messages";
const work = {
    state: "work",
    lease: "a".repeat(32),
    model: "custom/model",
    system: "Extract facts.",
    prompt,
    max_output_tokens: 8192,
    max_output_bytes: 131072,
    max_duration_ms: 90000,
};

/** What the executor is handed for one work whose answer holds `members` beside the tip's. */
async function handed(members: Record<string, unknown>): Promise<NativeCaptureWork | undefined> {
    let issued = false;
    let seen: NativeCaptureWork | undefined;
    const result = await flushMemoryCapture(
        {
            call: async ({ body }) => {
                if ((body as Record<string, unknown>).method === "memory.capture.submit")
                    return { state: "processed" };
                if (issued) return { state: "ready" };
                issued = true;
                return { ...work, ...members };
            },
        },
        scope,
        async (request) => {
            seen = request;
            return { model: request.model, text: '{"version":1}' };
        },
    );
    expect(result).toBe("ready");
    return seen;
}

it("hands an executor the cuts and the marks of a work, and neither where they are no places of its prompt", async () => {
    const tip = await handed({});
    expect(tip).toEqual({
        model: "custom/model",
        system: "Extract facts.",
        prompt,
        maxOutputTokens: 8192,
        maxOutputBytes: 131072,
        maxDurationMs: 90000,
    });
    expect(await handed({ prompt_cuts: [4, 10], prompt_marks: [10] })).toEqual({
        ...tip,
        promptCuts: [4, 10],
        promptMarks: [10],
    } as NativeCaptureWork);
    // A work may name cuts and no mark: its queue is asked too slowly for a cache to hold its last request.
    expect(await handed({ prompt_cuts: [10], prompt_marks: [] })).toEqual({
        ...tip,
        promptCuts: [10],
        promptMarks: [],
    } as NativeCaptureWork);
    const bytes = Buffer.byteLength(prompt);
    for (const members of [
        { prompt_cuts: [10, 4], prompt_marks: [10] },
        { prompt_cuts: [4, 4], prompt_marks: [4] },
        { prompt_cuts: [0, 10], prompt_marks: [10] },
        { prompt_cuts: [4, bytes], prompt_marks: [4] },
        { prompt_cuts: [4.5], prompt_marks: [] },
        { prompt_cuts: [], prompt_marks: [] },
        { prompt_cuts: [4, 10], prompt_marks: [6] },
        { prompt_cuts: [4, 10] },
        { prompt_marks: [4] },
        { prompt_cuts: "4", prompt_marks: [] },
        { prompt_cuts: Array.from({ length: 65 }, (_, at) => at + 1), prompt_marks: [] },
    ]) {
        // The work still runs, as the tip's does.
        expect(await handed(members)).toEqual(tip as NativeCaptureWork);
    }
});
