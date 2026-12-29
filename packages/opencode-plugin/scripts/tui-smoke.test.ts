import { expect, test } from "bun:test";
import { join } from "node:path";

const SMOKE = JSON.stringify(join(import.meta.dir, "tui-smoke.ts"));

/** The exit status of a smoke that loads the helpers, says so, and then runs `rest`. */
function exitOf(rest: string): number | null {
    const script = `const { check, finish } = await import(${SMOKE}); console.log("loaded"); ${rest}`;
    const { exitCode, stdout } = Bun.spawnSync([process.execPath, "-e", script]);
    expect(stdout.toString()).toStartWith("loaded\n");
    return exitCode;
}

test("a smoke passes in `finish` alone, and only without a failed check", () => {
    expect(exitOf(`check("a", true); finish("s");`)).toBe(0);
    expect(exitOf(`check("a", false); finish("s");`)).toBe(1);
    expect(exitOf(`check("a", true);`)).toBe(1);
});
