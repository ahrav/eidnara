import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Glob } from "bun";

const ROOT = join(import.meta.dir, "..");

type Job = {
    strategy?: { matrix: { include: { targets: string }[] } };
    steps: { name?: string; run?: string }[];
};

// The tests run on two compilers, and each run is divided among two jobs.
for (const [compiler, cargo, args, names] of [
    [
        "the pinned compiler",
        "cargo +1.98",
        "nextest run --profile ci --workspace --all-features --locked",
        ["test-shards", "eval-campaign"],
    ],
    [
        "the stable compiler",
        "cargo +${{ needs.changes.outputs.stable }}",
        "test --workspace --all-features --locked",
        ["stable", "stable-tests"],
    ],
] as const) {
    test(`each Rust test target runs in the tests of exactly one job on ${compiler}`, () => {
        const { jobs } = Bun.YAML.parse(readFileSync(join(ROOT, ".github/workflows/ci.yml"), "utf8")) as {
            jobs: Record<string, Job | undefined>;
        };
        const commands = names.flatMap((name) => {
            const job = jobs[name];
            const runs = (job?.steps ?? []).filter((step) => step.name === "Tests").map((step) => step.run ?? "");
            const shards = job?.strategy?.matrix.include;
            if (!shards) return runs;
            return shards.flatMap(({ targets }) => runs.map((run) => run.replace("${{ matrix.targets }}", targets)));
        });
        // One more argument, as `--exclude` or the name of a test, can take tests out of a share, and `--all-targets`
        // runs those of the others again. So each command is this list, and behind it the choice of its targets alone.
        expect(commands).toHaveLength(3);
        for (const command of commands) {
            expect(command).toStartWith(`${cargo} ${args} `);
            expect(command.slice(`${cargo} ${args}`.length).trimEnd()).toMatch(
                /^(?: --(?:lib|bins|examples|benches|test '[^' ]+'))+$/,
            );
            // Cargo negates a set with `!` alone, and Bun with `^` as well.
            expect(command).not.toContain("[^");
        }
        // The steps beside the tests share their build directory, so they call the same compiler.
        const steps = names.flatMap((name) => jobs[name]?.steps ?? []).map((step) => step.run ?? "");
        const calls = steps.flatMap((run) => run.match(/cargo ["']?\+(?:\$\{\{.*?\}\}|\S+)/g) ?? []);
        expect([...new Set(calls)]).toEqual([cargo]);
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
}

test("the native addon job runs both fixture shards and the payload", () => {
    const workflow = Bun.YAML.parse(readFileSync(join(ROOT, ".github/workflows/ci.yml"), "utf8")) as {
        jobs: Record<string, {
            strategy: { matrix: { part: string[] } };
            steps: { if?: string; env?: Record<string, string>; run?: string }[];
        }>;
    };
    const job = workflow.jobs["native-addon"];
    expect(job?.strategy.matrix.part.toSorted()).toEqual(["fixture-1", "fixture-2", "payload"]);
    const steps = job?.steps.filter((step) => step.run?.includes("test:rust --part")) ?? [];
    expect(steps).toHaveLength(2);
    const payload = steps.find((step) => step.if === "matrix.part == 'payload'");
    expect(payload?.run?.split("\n")).toContain("bun run --cwd packages/e2e-tests test:rust --part payload");
    const fixture = steps.find((step) => step.if === "matrix.part != 'payload'");
    expect(fixture?.env?.FIXTURE_PART).toBe("${{ matrix.part }}");
    // Both shards must reach the final command, even though only the first runs the two shared checks.
    expect(fixture?.run?.trimEnd().split("\n").slice(-5)).toEqual([
        'if [ "$FIXTURE_PART" = fixture-1 ]; then',
        "  bun run --cwd packages/e2e-tests test:fixture-contract",
        "  bun run --cwd packages/e2e-tests validate-mode-manifest",
        "fi",
        'bun run --cwd packages/e2e-tests test:rust --part "$FIXTURE_PART"',
    ]);
});

// Every other run passes the test over, so a step that is lost, or that names another test, ends it unseen.
test("the payload's job fetches the tag of the contract's release and runs its client on the build", () => {
    const { jobs } = Bun.YAML.parse(readFileSync(join(ROOT, ".github/workflows/ci.yml"), "utf8")) as {
        jobs: Record<string, Job | undefined>;
    };
    const source = readFileSync(join(ROOT, "crates/daemon/tests/portable_build/filed_client.rs"), "utf8");
    const name = source.match(/#\[ignore = .*\]\nfn (\w+)/)?.[1];
    const runs = jobs["native-addon"]?.steps.map((step) => step.run ?? "") ?? [];
    const step = runs.find((run) => run.includes(`filed_client::${name}\n`));
    expect(step).toContain("tag=refs/tags/contract-release-1\n");
    expect(step).toContain('grep -Fq "test $test ... ok"');
});
