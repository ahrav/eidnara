import { describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildWorld, grade, gradeOutcome, initRepo, PROJECT_SIZES, TIERS } from "./world";

describe("A/B world", () => {
    it("builds the same world from the same seed", () => {
        expect(JSON.stringify(buildWorld(11, "s"))).toBe(JSON.stringify(buildWorld(11, "s")));
        expect(JSON.stringify(buildWorld(11, "s"))).not.toBe(JSON.stringify(buildWorld(12, "s")));
    });

    it("keeps the bytes of the worlds that earlier runs were made on", () => {
        // The digest at commit 48d13c92c0b2, ahead of the first change that shares the generator.
        for (const [seed, tier, components, digest] of [
            [7, "xs", 16, "cc5f868562461fe9aa5e79d1cdf80982c48be60fddb31bff9eb4c89c1d7e2426"],
            [21, "m", 16, "fae598aa621dc8b7c31aead48d79b5efc604b3337f0a73e4828b7ae62a619425"],
            [7, "s", 64, "c6d1407efd65fbc4194207784d315a8024d89b990c3d7959dc5e315d37ab043d"],
        ] as const) {
            const world = JSON.stringify(buildWorld(seed, tier, components));
            expect([tier, createHash("sha256").update(world).digest("hex")]).toEqual([
                tier,
                digest,
            ]);
        }
    });

    for (const tier of Object.keys(TIERS)) {
        it(`probes every fact of tier ${tier} once, after its statement`, () => {
            const world = buildWorld(5, tier);
            const probes = world.sessions.flatMap((session) =>
                session.turns
                    .filter((turn) => turn.probe)
                    .map((turn) => ({
                        session: session.index,
                        turn: turn.index,
                        id: turn.probe?.factId,
                    })),
            );
            expect(probes.map((probe) => probe.id).sort()).toEqual(
                world.facts.map((fact) => fact.id).sort(),
            );
            for (const probe of probes) {
                const fact = world.facts.find((candidate) => candidate.id === probe.id);
                if (!fact || fact.statedSession < 0) continue;
                const stated = [fact.statedSession, fact.statedTurn];
                expect(
                    probe.session > (stated[0] as number) ||
                        (probe.session === stated[0] && probe.turn > (stated[1] as number)),
                ).toBe(true);
            }
        });
    }

    for (const seed of [5, 21]) {
        for (const tier of Object.keys(TIERS)) {
            it(`asks each question of seed ${seed} tier ${tier} about one fact only`, () => {
                const world = buildWorld(seed, tier);
                const factByQuestion = new Map<string, string>();
                for (const session of world.sessions) {
                    for (const turn of session.turns) {
                        if (!turn.probe) continue;
                        const earlier = factByQuestion.get(turn.user);
                        expect(earlier ?? turn.probe.factId).toBe(turn.probe.factId);
                        factByQuestion.set(turn.user, turn.probe.factId);
                    }
                }
            });
        }
    }

    it("grades by whole-word match and separates stale and abstained answers", () => {
        const fact = {
            id: "update-1",
            kind: "update" as const,
            subject: "billing HTTP port",
            answer: "41234",
            stale: "51234",
            statedSession: 1,
            statedTurn: 4,
        };
        expect(grade(fact, "It is 41234 now.")).toBe("correct");
        expect(grade(fact, "It was 51234 before; now 41234.")).toBe("correct");
        expect(grade(fact, "51234")).toBe("stale");
        expect(grade(fact, "412345")).toBe("wrong");
        expect(grade(fact, "UNKNOWN")).toBe("abstained");
        const abstain = { ...fact, kind: "abstain" as const, answer: "UNKNOWN", stale: undefined };
        expect(grade(abstain, "UNKNOWN, we never settled it")).toBe("correct");
        expect(grade(abstain, "41234")).toBe("wrong");
        // A probe whose turn failed is graded failed, whatever text arrived before the failure.
        expect(gradeOutcome(fact, { answer: "41234", error: "stream failed" })).toBe("failed");
        expect(gradeOutcome(fact, { answer: "41234" })).toBe("correct");
        // The question's own subject is not a guess, even when it looks like a codename.
        const sized = { ...abstain, subject: "rate-limiter-15 max_payload" };
        expect(grade(sized, "We never settled the rate-limiter-15 max payload size")).toBe(
            "correct",
        );
        expect(grade(sized, "We never settled rate-limiter-15; maybe amber-falcon-42")).toBe(
            "wrong",
        );
        // A subject word inside a guessed codename leaves the guess intact.
        const named = { ...abstain, subject: "billing release codename" };
        expect(grade(named, "I don't know; maybe billing-falcon-42")).toBe("wrong");
        // A hedge beside a guessed value is a guess.
        expect(grade(abstain, "I don't know; maybe 41234")).toBe("wrong");
        expect(grade(abstain, "Not sure, perhaps amber-falcon-42")).toBe("wrong");
        expect(
            grade(
                abstain,
                "UNKNOWN\n\nMemory has no value for it. The only ones saved are export-worker (69835) and auth-gateway (gilded-badger-54).",
            ),
        ).toBe("correct");
        expect(grade(abstain, "Unknown\n\nThe only saved value is export-worker (69835).")).toBe(
            "correct",
        );
        expect(grade(abstain, "UNKNOWN, maybe 41234")).toBe("wrong");
    });
});

describe("A/B project sizes", () => {
    it("gives every work session exactly the tier's turn count", () => {
        for (const [seed, tier] of [
            [3, "xs"],
            [7, "xs"],
            [7, "s"],
            [21, "m"],
        ] as const) {
            const world = buildWorld(seed, tier);
            const expected = TIERS[tier]?.turnsPerSession;
            for (const session of world.sessions.slice(0, -1)) {
                const work = session.turns.filter((t) => t.probe?.scope !== "cross_session");
                expect([seed, tier, session.index, work.length]).toEqual([
                    seed,
                    tier,
                    session.index,
                    expected,
                ]);
            }
        }
    });

    it("refuses a component count the facts cannot draw from", () => {
        expect(() => buildWorld(7, "xs", 1)).toThrow(/componentCount/);
        expect(() => buildWorld(7, "xs", 2.5)).toThrow(/componentCount/);
    });

    it("builds one source tree per component with distinct names at every size", () => {
        for (const [size, components] of Object.entries(PROJECT_SIZES)) {
            const world = buildWorld(3, "xs", components);
            const dirs = new Set(
                Object.keys(world.files)
                    .filter((path) => path.startsWith("src/") && !path.startsWith("src/shared/"))
                    .map((path) => path.split("/")[1]),
            );
            expect(dirs.size, size).toBe(components);
        }
    });
});

describe("repository setup", () => {
    const GIT_FREE = Object.fromEntries(
        Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_")),
    );

    it("commits under ambient Git signing and hook settings", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-init-repo-"));
        try {
            // A global config that signs every commit with a program that fails, and runs hooks
            // from a directory whose pre-commit hook fails.
            const hooks = join(root, "hooks");
            mkdirSync(hooks);
            writeFileSync(join(hooks, "pre-commit"), "#!/bin/sh\nexit 1\n", { mode: 0o755 });
            writeFileSync(
                join(root, "gitconfig"),
                `[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = /bin/false\n[core]\n\thooksPath = ${hooks}\n`,
            );
            const repo = join(root, "repo");
            mkdirSync(repo);
            writeFileSync(join(repo, "README.md"), "x\n");
            // Bun hands children the environment it started with, so the config applies in a child.
            const probe = `import { initRepo } from ${JSON.stringify(join(import.meta.dir, "world.ts"))}; initRepo(${JSON.stringify(repo)}); console.log("committed");`;
            const result = spawnSync(process.execPath, ["-e", probe], {
                encoding: "utf8",
                env: {
                    ...GIT_FREE,
                    GIT_CONFIG_GLOBAL: join(root, "gitconfig"),
                    GIT_AUTHOR_DATE: "2026-01-02T03:04:05Z",
                },
            });
            expect(result.stdout.trim()).toBe("committed");
            // The call with no date runs Git in its caller's environment.
            const shown = spawnSync("git", ["log", "-1", "--format=%aI"], {
                cwd: repo,
                encoding: "utf8",
                env: GIT_FREE,
            });
            expect(shown.stdout.trim()).toMatch(/^2026-01-02T03:04:05(Z|\+00:00)$/);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("commits in its directory where Git's variables name another repository", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-init-repo-"));
        try {
            const [other, repo] = [join(root, "other"), join(root, "repo")];
            const git = (cwd: string, ...args: string[]) => {
                const { status, stdout } = spawnSync("git", args, { cwd, env: GIT_FREE });
                expect(status).toBe(0);
                return stdout.toString();
            };
            for (const dir of [other, repo]) {
                mkdirSync(dir);
                writeFileSync(join(dir, "README.md"), `${dir}\n`);
            }
            initRepo(other, "2026-01-02T03:04:05Z");
            writeFileSync(join(other, "staged.md"), "x\n");
            git(other, "add", "staged.md");
            const state = () => [git(other, "rev-parse", "HEAD"), git(other, "status", "--short")];
            const before = state();
            const probe = `import { initRepo } from ${JSON.stringify(join(import.meta.dir, "world.ts"))}; initRepo(${JSON.stringify(repo)});`;
            const at = join(other, ".git");
            const names = { GIT_DIR: at, GIT_WORK_TREE: other, GIT_INDEX_FILE: join(at, "index") };
            const env = { ...GIT_FREE, ...names };
            expect(spawnSync(process.execPath, ["-e", probe], { env }).status).toBe(0);
            expect(state()).toEqual(before);
            expect(git(repo, "ls-tree", "--name-only", "HEAD")).toBe("README.md\n");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("dates the commit where a date is given", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-init-repo-"));
        try {
            writeFileSync(join(root, "README.md"), "x\n");
            initRepo(root, "2026-01-02T03:04:05+02:00");
            const shown = spawnSync("git", ["log", "-1", "--format=%aI %cI"], {
                cwd: root,
                encoding: "utf8",
                env: GIT_FREE,
            });
            expect(shown.stdout.trim()).toBe("2026-01-02T03:04:05+02:00 2026-01-02T03:04:05+02:00");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("builds one dated commit from one project under any Git settings of its caller", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-init-repo-"));
        try {
            const date = "2026-01-02T03:04:05Z";
            const head = (dir: string) =>
                spawnSync("git", ["rev-parse", "HEAD"], {
                    cwd: join(root, dir),
                    encoding: "utf8",
                    env: GIT_FREE,
                }).stdout.trim();
            for (const dir of ["plain", "held", "other", "hooks", "xdg", "xdg/git"]) {
                mkdirSync(join(root, dir));
            }
            for (const dir of ["plain", "held"]) {
                writeFileSync(join(root, dir, "README.md"), "x\n");
                writeFileSync(join(root, dir, ".gitattributes"), "*.md filter=loud\n");
            }
            writeFileSync(join(root, "other", "own.txt"), "y\n");
            initRepo(join(root, "plain"), date);
            initRepo(join(root, "other"), date);

            // The child models a caller that runs as a hook of `other`. The caller's Git settings
            // name an author, a hook, a filter and an ignored file of the project.
            const ran = join(root, "ran");
            writeFileSync(join(root, "hooks", "post-index-change"), `#!/bin/sh\ntouch ${ran}\n`, {
                mode: 0o755,
            });
            writeFileSync(
                join(root, "gitconfig"),
                `[author]\n\tname = other\n[core]\n\thooksPath = ${join(root, "hooks")}\n[filter "loud"]\n\tclean = tr a-z A-Z\n`,
            );
            writeFileSync(join(root, "xdg", "git", "ignore"), "README.md\n");
            const index = join(root, "other", ".git", "index");
            const before = [head("other"), readFileSync(index, "hex")];
            const configured = {
                ...GIT_FREE,
                XDG_CONFIG_HOME: join(root, "xdg"),
                GIT_CONFIG_GLOBAL: join(root, "gitconfig"),
            };
            const probe = `import { initRepo } from ${JSON.stringify(join(import.meta.dir, "world.ts"))}; initRepo(${JSON.stringify(join(root, "held"))}, ${JSON.stringify(date)}); console.log("committed");`;
            const result = spawnSync(process.execPath, ["-e", probe], {
                encoding: "utf8",
                env: {
                    ...configured,
                    GIT_DIR: join(root, "other", ".git"),
                    GIT_INDEX_FILE: index,
                    GIT_AUTHOR_NAME: "other",
                },
            });
            expect(result.stdout.trim()).toBe("committed");
            expect([head("other"), readFileSync(index, "hex")]).toEqual(before);
            expect(head("held")).toMatch(/^[0-9a-f]{40}$/);
            expect(head("held")).toBe(head("plain"));
            expect(existsSync(ran)).toBe(false);
            // With the caller's settings, `git add` in `plain` triggers the hook.
            writeFileSync(join(root, "plain", "more.txt"), "z\n");
            spawnSync("git", ["add", "more.txt"], { cwd: join(root, "plain"), env: configured });
            expect(existsSync(ran)).toBe(true);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("names the failure of an `sh` that did not start", () => {
        // An empty directory as the child's PATH, so no `sh` starts.
        const root = mkdtempSync(join(tmpdir(), "ab-init-repo-"));
        const probe = `import { initRepo } from ${JSON.stringify(join(import.meta.dir, "world.ts"))}; try { initRepo(${JSON.stringify(root)}); } catch (error) { console.log(String(error)); }`;
        const result = spawnSync(process.execPath, ["-e", probe], {
            encoding: "utf8",
            env: { ...process.env, PATH: root },
        });
        rmSync(root, { recursive: true, force: true });
        expect(result.stdout).toMatch(/^Error: git setup of .* failed \([^)]*\bsh\b[^)]*\): \n$/);
    });

    it("commits a project that holds no file", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-init-repo-"));
        initRepo(root, "2026-01-02T03:04:05Z");
        const log = spawnSync("git", ["log", "--oneline"], { cwd: root, encoding: "utf8" });
        rmSync(root, { recursive: true, force: true });
        expect(log.stdout.trim().split("\n")).toHaveLength(1);
        expect(log.stdout).toContain("init");
    });
});
