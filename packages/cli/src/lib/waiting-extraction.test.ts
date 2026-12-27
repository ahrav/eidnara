import { describe, expect, it } from "bun:test";
import { loadUserTierConfigText } from "@eidnara/opencode/config";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "@eidnara/opencode/shared/memory-capture";
import { waitingExtractionWarning } from "./waiting-extraction";

const load = (config: unknown) => loadUserTierConfigText("/eidnara.jsonc", JSON.stringify(config));

describe("doctor's warning of messages that wait for a summarizer", () => {
    it("stands where messages are queued and no model is named", () => {
        for (const config of [{}, { history_summarizer: {} }]) {
            expect(waitingExtractionWarning(load(config))).toBe(
                `By the files that doctor reads: ${MEMORY_EXTRACTION_WAITS_NOTICE}`,
            );
        }
        // A daemon that the user started elsewhere can have a model by a file that doctor does not see.
        expect(
            waitingExtractionWarning(load({ host: { connection_file: "/run/connection.json" } })),
        ).toBe(
            `By the files that doctor reads, and the daemon of your host.connection_file can go by others: ${MEMORY_EXTRACTION_WAITS_NOTICE}`,
        );
    });

    it("is absent with a model, and where nothing new is queued or doctor cannot tell", () => {
        for (const config of [
            { history_summarizer: { model: "anthropic/claude-haiku-4-5" } },
            { history_summarizer: { model: "anthropic/claude-haiku-4-5", disable: true } },
            { enabled: false },
            { memory: { enabled: false } },
            { memory: { auto_capture: false } },
            { compaction: { enabled: "false" } },
        ]) {
            expect([config, waitingExtractionWarning(load(config))]).toEqual([config, undefined]);
        }
        expect(waitingExtractionWarning(undefined)).toBeUndefined();
        expect(waitingExtractionWarning(load({}), "nothing loads Eidnara")).toBeUndefined();
    });
});
