import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Glob } from "bun";

const ROOT = join(import.meta.dir, "..");

test("each Rust test target runs in the tests of exactly one job", () => {
    const { jobs } = Bun.YAML.parse(readFileSync(join(ROOT, ".github/workflows/ci.yml"), "utf8")) as {
        jobs: Record<
            "test-shards" | "eval-campaign",
            {
                strategy?: { matrix: { include: { targets: string }[] } };
                steps: { name?: string; run?: string }[];
            }
        >;
    };
    const tests = (job: "test-shards" | "eval-campaign") =>
        jobs[job].steps.filter((step) => step.name === "Tests").map((step) => step.run ?? "");
    const shards = jobs["test-shards"].strategy?.matrix.include ?? [];
    const commands = [
        ...shards.flatMap(({ targets }) =>
            tests("test-shards").map((run) => run.replace("${{ matrix.targets }}", targets)),
        ),
        ...tests("eval-campaign"),
    ];
    expect(commands).toHaveLength(3);
    for (const command of commands) {
        expect(command).toContain("--workspace");
        expect(command).toContain("--all-features");
        // Cargo negates a set with `!` alone, and Bun with `^` as well.
        expect(command).not.toContain("[^");
    }
    for (const kind of ["--lib", "--bins", "--examples", "--benches"]) {
        expect(commands.filter((command) => command.split(/\s+/).includes(kind))).toHaveLength(1);
    }

    const patterns = commands.map((command) => {
        const named = [...command.matchAll(/--test[ =]['"]?([^\s'"]+)/g)].map((match) => new Glob(match[1] ?? ""));
        return (target: string) => named.some((glob) => glob.match(target));
    });
    const targets = ["crates/*/tests/*.rs", "crates/*/tests/*/main.rs"]
        .flatMap((files) => [...new Glob(files).scanSync(ROOT)])
        .map((file) => file.replace(/^.*\/tests\//, "").replace(/(\/main)?\.rs$/, ""));
    expect(targets).toEqual(expect.arrayContaining(["kernel_proofs", "portable_gateway"]));
    // A target that a later change adds can begin with any of these.
    const later = [..."abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"];
    const lost = [...targets, ...later].filter((name) => patterns.filter((runs) => runs(name)).length !== 1);
    expect(lost).toEqual([]);
});
