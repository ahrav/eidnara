import { expect, test } from "bun:test";
import type * as Platform from "./platform";

/** Runs `body` on a fresh load of the module, in a process whose report is what `getReport` gives. */
async function withReport(
    name: string,
    getReport: () => unknown,
    body: (platform: typeof Platform) => void,
): Promise<void> {
    const own = Object.getOwnPropertyDescriptor(process, "report");
    Object.defineProperty(process, "report", { configurable: true, value: { getReport } });
    try {
        body(await import(`./platform.ts?${name}`));
    } finally {
        if (own === undefined) Reflect.deleteProperty(process, "report");
        else Object.defineProperty(process, "report", own);
    }
}

test("a machine that names no glibc has no row of glibc's, and none of its pinned files", () =>
    withReport(
        "without-glibc",
        () => ({ header: {} }),
        ({ ownPlatform, lockedPlatform }) => {
            expect(ownPlatform()).toBeUndefined();
            expect(lockedPlatform()).toBeUndefined();
        },
    ));

test("glibc is asked again behind a look that failed, and not behind one that answered", () => {
    let looks = 0;
    const getReport = () => {
        looks += 1;
        if (looks === 1) throw new Error("no report at this moment");
        return { header: { glibcVersionRuntime: "2.34" } };
    };
    return withReport("failed-once", getReport, ({ glibcVersion }) => {
        expect([glibcVersion(), glibcVersion(), glibcVersion()]).toEqual([null, "2.34", "2.34"]);
        expect(looks).toBe(2);
    });
});
