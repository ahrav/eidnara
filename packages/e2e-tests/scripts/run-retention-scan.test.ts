import { afterAll, describe, expect, it } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** What a session's data root adds to `TMPDIR`: `/rs-` and 6, `/opencode-e2e-` and 12, `/data`. */
const ADDED = 41;
const OWN = realpathSync(tmpdir());
/** Not below `/tmp`, and short enough for a data root of 82 bytes. */
const OUTSIDE = OWN.length > 30 || `${OWN}/`.startsWith("/tmp/") ? "/var/tmp" : OWN;

describe("the retention scan's refusals", () => {
    /**
     * Runs the script with programs on its path that only leave a mark. `room` names its `TMPDIR`, below a directory of the
     * test's own.
     */
    function start(room?: (own: string) => string, parent = tmpdir(), mode = 0o700) {
        const own = realpathSync(mkdtempSync(join(parent, "r-")));
        try {
            const mark = join(own, "started");
            for (const name of ["cargo", "node", "npm", "opencode"]) {
                writeFileSync(join(own, name), `#!/bin/sh\necho ${name} >> '${mark}'\nexit 1\n`);
                chmodSync(join(own, name), 0o700);
            }
            chmodSync(own, mode);
            const { TMPDIR: _, ...env } = process.env;
            const dir = room?.(own);
            if (dir) mkdirSync(dir, { recursive: true, mode: 0o700 });
            const script = Bun.spawnSync(
                [process.execPath, join(import.meta.dir, "run-retention-scan.ts")],
                { env: { ...env, PATH: own, ...(dir && { TMPDIR: dir }) } },
            );
            return {
                status: script.exitCode,
                said: script.stderr.toString(),
                isStarted: existsSync(mark),
                left: dir ? readdirSync(dir).filter((name) => name.startsWith("rs-")) : [],
            };
        } finally {
            rmSync(own, { recursive: true, force: true });
        }
    }
    const ofLength = (bytes: number) => (own: string) => `${own}/`.padEnd(bytes, "d");
    const target = mkdtempSync("/tmp/retention-scan-");
    afterAll(() => rmSync(target, { recursive: true, force: true }));
    const throughALink = (own: string) => {
        symlinkSync(target, join(own, "link"));
        return join(own, "link");
    };
    const below = (name: string) => (own: string) => {
        writeFileSync(join(own, name), "");
        return join(own, "room");
    };

    it.each<[string, Parameters<typeof start>, string]>([
        ["without TMPDIR", [], "TMPDIR must name a directory of the run's own"],
        ["with TMPDIR below /tmp", [(own) => own, "/tmp"], "does not lie below /tmp"],
        ["with a link to a directory there", [throughALink, OUTSIDE], "does not lie below /tmp"],
        [
            "with a data root of 83 bytes",
            [ofLength(83 - ADDED), OUTSIDE],
            "has 83 bytes, over the 82",
        ],
        [
            "where its group can swap it",
            [(own) => join(own, "room"), OUTSIDE, 0o770],
            "is writable by others",
        ],
        ["below AGENTS.md", [below("AGENTS.md"), OUTSIDE], "TMPDIR lies below"],
        ["below opencode.json", [below("opencode.json"), OUTSIDE], "TMPDIR lies below"],
    ])("end it %s before it starts a program", (_name, args, reason) => {
        const { said, ...rest } = start(...args);
        expect(said).toContain(reason);
        expect(rest).toEqual({ status: 1, isStarted: false, left: [] });
    });

    it("let it go on to its first program with a data root of 82 bytes", () => {
        const { said: _, ...rest } = start(ofLength(82 - ADDED), OUTSIDE);
        expect(rest).toEqual({ status: 1, isStarted: true, left: [] });
    });
});
