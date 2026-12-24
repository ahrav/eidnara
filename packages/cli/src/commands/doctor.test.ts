import { describe, expect, spyOn, test } from "bun:test";
import { getAdapter } from "../adapters";
import * as harnessSelect from "../lib/harness-select";
import * as prompts from "../lib/prompts";
import type { DaemonStorageObservation } from "./daemon";
import { runDoctor } from "./doctor";
import * as openCodeDoctor from "./doctor-opencode";
import * as piDoctor from "./doctor-pi";

describe("eidnara doctor", () => {
    test("one daemon observation serves every selected harness under --force", async () => {
        let reads = 0;
        const failing = {
            state: "running",
            checks: [
                {
                    id: "readiness.storage",
                    status: "fail",
                    reason: "storage_unavailable",
                    remediation: "inspect_storage",
                },
            ],
        };
        const received: Array<DaemonStorageObservation | undefined> = [];
        const harness = async (options: { daemonStorage?: DaemonStorageObservation }) => {
            received.push(options.daemonStorage);
            const storage = await options.daemonStorage?.();
            return storage?.status === "fail" ? 1 : 0;
        };
        const spies = [
            spyOn(harnessSelect, "resolveAdaptersForCommand").mockResolvedValue([
                getAdapter("opencode"),
                getAdapter("pi"),
            ]),
            spyOn(openCodeDoctor, "runDoctor").mockImplementation(harness),
            spyOn(piDoctor, "runDoctor").mockImplementation(harness),
            spyOn(prompts.log, "step").mockImplementation(() => undefined),
        ];
        try {
            const code = await runDoctor({
                force: true,
                daemonDoctor: async () => {
                    reads += 1;
                    return failing as never;
                },
            });

            expect(code).toBe(1);
            expect(reads).toBe(1);
            expect(received).toHaveLength(2);
            expect(new Set(received).size).toBe(1);
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    });

    test("a harness Eidnara does not know ends the command with the names it knows", async () => {
        await expect(runDoctor({ argv: ["--harness", "omp"] })).rejects.toThrow(
            "Invalid --harness value: omp (expected opencode or pi)",
        );
    });
});
