import { describe, expect, it } from "bun:test";
import { toolOutputNotice, toolOutputSwitch } from "./tool-output-switch";

const on = { source_capture: { enabled: true } };
const review = { memory_reviewer: { enabled: true, model: "fixture/made" } };

describe("whether an agent can look up what tools printed", () => {
    it("goes by the user's own switch, and a review that stores results is none", () => {
        for (const [config, is] of [
            [on, "on"],
            [{ ...on, ...review }, "on"],
            [{}, "off"],
            [{ source_capture: { enabled: false } }, "off"],
            [{ source_capture: { enabled: false }, ...review }, undefined],
            [review, undefined],
            [{ ...on, enabled: false }, undefined],
            // So does the load of a file that could not be read.
            [{ ...on, memory: { enabled: false } }, undefined],
            [{ memory: { enabled: false } }, undefined],
            [{ ...on, principal: "ana" }, undefined],
            [{ principal: "ana" }, undefined],
        ] as [Parameters<typeof toolOutputSwitch>[0], "on" | "off" | undefined][]) {
            expect(toolOutputSwitch(config), JSON.stringify(config)).toBe(is);
            expect(toolOutputNotice(config) !== undefined, JSON.stringify(config)).toBe(
                is === "on",
            );
        }
    });

    it("is told with where a find can go and the lines that end it", () => {
        const notice = toolOutputNotice(on);
        expect(notice).toContain("what tools printed in this project in the last 30 days");
        expect(notice).toContain(
            "can be another one than that of the session in which the tool ran",
        );
        expect(notice).toContain("set `source_capture.enabled` to false");
        expect(notice).toContain("name that tool in `retention.transient_tools`");
    });
});
