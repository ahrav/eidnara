import { describe, expect, it } from "bun:test";
import { EIDNARA_PI_PARENT_ENV, markStartedProcesses, startedInsidePi } from "./pi-parent-mark";

describe("a Pi that another Pi's agent started", () => {
    // A wrong reading would take the mark that a Pi wrote for its children as a mark on itself:
    // then every session of the user's own would count as a subagent's after its first start.
    it("is not the Pi that a person started, also once that one has marked its children", () => {
        const shell: Record<string, string | undefined> = {};
        expect(startedInsidePi(shell, 100)).toBe(false);
        markStartedProcesses(shell, 100);
        expect(shell[EIDNARA_PI_PARENT_ENV]).toBe("100");
        expect(startedInsidePi(shell, 100)).toBe(false);
    });

    it("knows it by the id it inherits, and so does a child of that child", () => {
        const parent: Record<string, string | undefined> = {};
        markStartedProcesses(parent, 100);
        const child = { ...parent };
        expect(startedInsidePi(child, 200)).toBe(true);
        // The child carries Eidnara too and marks its own children: the first id stands.
        markStartedProcesses(child, 200);
        expect(startedInsidePi(child, 200)).toBe(true);
        expect(startedInsidePi({ ...child }, 300)).toBe(true);
    });

    it("takes a value that is no process id for no mark", () => {
        expect(startedInsidePi({ [EIDNARA_PI_PARENT_ENV]: "" }, 100)).toBe(false);
        expect(startedInsidePi({ [EIDNARA_PI_PARENT_ENV]: "yes" }, 100)).toBe(false);
    });
});
