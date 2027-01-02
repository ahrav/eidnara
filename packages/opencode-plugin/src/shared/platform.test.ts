import { expect, test } from "bun:test";
import type * as Platform from "./platform";

test("a machine that names no glibc has no row of glibc's, and none of its pinned files", async () => {
    const own = Object.getOwnPropertyDescriptor(process, "report");
    const report = { getReport: () => ({ header: {} }) };
    Object.defineProperty(process, "report", { configurable: true, value: report });
    try {
        const path = "./platform.ts?without-glibc";
        const { ownPlatform, lockedPlatform }: typeof Platform = await import(path);
        expect(ownPlatform()).toBeUndefined();
        expect(lockedPlatform()).toBeUndefined();
    } finally {
        if (own === undefined) Reflect.deleteProperty(process, "report");
        else Object.defineProperty(process, "report", own);
    }
});
