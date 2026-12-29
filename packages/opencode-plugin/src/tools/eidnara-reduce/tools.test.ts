import { describe, expect, it } from "bun:test";
import {
    type RustToolBackends,
    RustToolSessionDeletedError,
} from "../../plugin/rust-tool-backends";
import { createEidnaraReduceTools } from "./tools";

type ReduceInput = Parameters<NonNullable<RustToolBackends["reduce"]>>[0];

// OpenCode passes the model's tool-call id to plugin tools as `callID`.
const toolContext = (sessionID = "ses-1") =>
    ({ sessionID, directory: "/repo/project", callID: `call-${sessionID}` }) as never;

function recordingReduce(response: unknown = { ok: true, queued: 1 }) {
    const calls: ReduceInput[] = [];
    const reduce: NonNullable<RustToolBackends["reduce"]> = async (input) => {
        calls.push(input);
        return response;
    };
    return { calls, reduce };
}

describe("createEidnaraReduceTools", () => {
    describe("eidnara_reduce", () => {
        it("requires the drop parameter", async () => {
            const { calls, reduce } = recordingReduce();
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute({}, toolContext());

            expect(result).toContain("Error");
            expect(result).toContain("'drop' must be provided");
            expect(calls).toHaveLength(0);
        });

        it("accepts reduced compatibility fields alongside a real drop", async () => {
            const { calls, reduce } = recordingReduce();
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute(
                {
                    drop: "3",
                    reduced: true,
                    summary: JSON.stringify({ drop: "8" }),
                },
                toolContext(),
            );

            expect(result).toBe("Queued: drop §3§. User text is not eligible for a drop.");
            expect(calls).toHaveLength(1);
            expect(calls[0]).toMatchObject({ sessionId: "ses-1", drop: "3" });
        });

        it("uses the raw drop string and stable call id in rust mode", async () => {
            const { calls, reduce } = recordingReduce();
            const rustTools = createEidnaraReduceTools({ rustToolBackends: { reduce } });
            const rustContext = {
                sessionID: "ses-1",
                directory: "/repo/project",
                callID: "call-1",
            } as never;

            const rustResult = await rustTools.eidnara_reduce.execute({ drop: "3-5" }, rustContext);

            expect(rustResult).toBe("Queued: drop 3-5. User text is not eligible for a drop.");
            expect(calls[0]).toMatchObject({ drop: "3-5" });
            expect(calls[0]).not.toHaveProperty("projectRoot");
            expect(calls[0]?.commandId).toBe("oc-ses-1-call-1");

            await rustTools.eidnara_reduce.execute({ drop: "3-5" }, rustContext);
            expect(calls[1]?.commandId).toBe(calls[0]?.commandId);

            await rustTools.eidnara_reduce.execute({ drop: "3-5" }, {
                sessionID: "ses-1",
                directory: "/repo/project",
                callID: "call-2",
            } as never);
            expect(calls[2]?.commandId).not.toBe(calls[0]?.commandId);
        });

        it("returns the existing failure wording when the rust module rejects a drop", async () => {
            const tools = createEidnaraReduceTools({
                rustToolBackends: {
                    reduce: async () => {
                        throw new Error("module unavailable");
                    },
                },
            });

            await expect(
                tools.eidnara_reduce.execute({ drop: "3-5" }, toolContext()),
            ).resolves.toBe("Error: Failed to queue eidnara_reduce operations. module unavailable");
        });

        it("reports a deleted session without claiming the module rejected the drop", async () => {
            const tools = createEidnaraReduceTools({
                rustToolBackends: {
                    reduce: async () => {
                        throw new RustToolSessionDeletedError();
                    },
                },
            });

            await expect(
                tools.eidnara_reduce.execute({ drop: "3-5" }, toolContext()),
            ).resolves.toBe(
                "Error: Session was deleted before eidnara_reduce could run; nothing was queued.",
            );
        });

        it("returns terminal success wording when all requested tags are already queued", async () => {
            const { reduce } = recordingReduce({ ok: true, queued: 0 });
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute({ drop: "10-12" }, toolContext());

            expect(result).toBe(
                "All requested tags were already queued or processed. No new action is needed.",
            );
        });

        it("acknowledges only the tags the daemon accepted when some were unknown", async () => {
            const { reduce } = recordingReduce({
                ok: true,
                queued: 1,
                accepted: [1],
                unknown: [99],
            });
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute({ drop: "1,99" }, toolContext());

            expect(result).toBe(
                "Queued: drop §1§; tags 99 not found. User text is not eligible for a drop.",
            );
            expect(result).not.toContain("§99§");
        });

        it("rebuilds ranges from the accepted tags so unknown members never appear as queued", async () => {
            const { reduce } = recordingReduce({
                ok: true,
                queued: 4,
                accepted: [1, 2, 3, 7],
                unknown: [4, 5, 99],
            });
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute(
                { drop: "1-5, §99§, 7" },
                toolContext(),
            );

            expect(result).toBe(
                "Queued: drop §1§-§3§, §7§; tags 4, 5, 99 not found. User text is not eligible for a drop.",
            );
        });

        it("names already-queued tags separately so only newly queued targets read as queued", async () => {
            const { reduce } = recordingReduce({
                ok: true,
                queued: 1,
                accepted: [1, 2],
                already_queued: [1],
                unknown: [99],
            });
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute({ drop: "1, 2, 99" }, toolContext());

            expect(result).toBe(
                "Queued: drop §2§; tags 1 already queued; tags 99 not found. User text is not eligible for a drop.",
            );
        });

        it("reports unknown tags when every accepted tag was already queued", async () => {
            const { reduce } = recordingReduce({
                ok: true,
                queued: 0,
                accepted: [1],
                unknown: [99],
            });
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute({ drop: "1,99" }, toolContext());

            expect(result).toBe(
                "All known requested tags were already queued or processed. No new action is needed. Tags 99 not found.",
            );
        });

        it("derives the stable command id from every supported tool-call id alias", async () => {
            const { calls, reduce } = recordingReduce();
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });
            const aliases = ["toolUseId", "toolCallId", "tool_use_id", "tool_call_id"] as const;

            for (const alias of aliases) {
                await tools.eidnara_reduce.execute({ drop: "1" }, {
                    sessionID: "ses-1",
                    directory: "/repo/project",
                    [alias]: ` call-${alias} `,
                } as never);
            }

            expect(calls.map((call) => call.commandId)).toEqual(
                aliases.map((alias) => `oc-ses-1-call-${alias}`),
            );
        });

        it("refuses a drop when the host supplies no tool-call id instead of minting one", async () => {
            const { calls, reduce } = recordingReduce();
            const tools = createEidnaraReduceTools({ rustToolBackends: { reduce } });

            const result = await tools.eidnara_reduce.execute({ drop: "1" }, {
                sessionID: "ses-1",
                directory: "/repo/project",
            } as never);

            expect(result).toBe(
                "Error: eidnara_reduce requires a stable tool-call identity from the host; nothing was queued.",
            );
            expect(calls).toHaveLength(0);
        });

        it("returns the unavailable error when no reduce backend is registered", async () => {
            const tools = createEidnaraReduceTools({ rustToolBackends: {} });

            const result = await tools.eidnara_reduce.execute({ drop: "3" }, toolContext());

            expect(result).toBe(
                "Error: Failed to queue eidnara_reduce operations. The daemon backend is unavailable.",
            );
        });
    });
});
