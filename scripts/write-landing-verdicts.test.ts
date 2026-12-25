import { afterEach, beforeEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const SCRIPT = join(import.meta.dir, "write-landing-verdicts.sh");
const GREEN = { gates: { result: "success" }, stable: { result: "success" } };
const TIMED_OUT = { ...GREEN, stable: { result: "cancelled" } };

// A `gh` that keeps the statuses of each commit in a file, newest first, and refuses to write on REFUSE.
// With FLAKY set, the first try of each call fails as `gh` does: the error's body on stdout, unless --silent.
const GH = `#!/usr/bin/env bash
set -euo pipefail
tried="$STATUSES/../tried-$(printf '%s' "$*" | cksum | cut -d ' ' -f 1)"
if [ -n "\${FLAKY:-}" ] && [ ! -e "$tried" ]; then
  : > "$tried"
  [ "$2" = --silent ] || echo '{"message":"Server Error","status":"502"}'
  echo "gh: Server Error (HTTP 502)" >&2
  exit 1
fi
if [ "$2" = --silent ]; then
  sha=\${5##*/}
  if [ "$sha" = "\${REFUSE:-}" ]; then echo "HTTP 502" >&2; exit 1; fi
  file="$STATUSES/$sha"
  [ -f "$file" ] || echo '[]' > "$file"
  jq '[$ARGS.positional[] | select(contains("=")) | split("=") | {(.[0]): (.[1:] | join("="))}] | add' \\
    -n --args -- "\${@:6}" | jq -s '[.[0]] + .[1]' - "$file" > "$file.new"
  mv "$file.new" "$file"
else
  sha=\${2#repos/o/r/commits/}
  file="$STATUSES/\${sha%/statuses*}"
  if [ -f "$file" ]; then jq -r "$4" "$file"; else echo '[]' | jq -r "$4"; fi
fi
`;

type Status = { state: string; context: string; description: string; target_url: string };

let dir: string;
let repo: string;

function git(...args: string[]): string {
    const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("GIT_")));
    const result = spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], {
        cwd: repo,
        encoding: "utf8",
        env: { ...env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" },
    });
    if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${result.stderr}`);
    return result.stdout.trim();
}

function land(name: string): string {
    git("commit", "-q", "--allow-empty", "-m", name);
    return git("rev-parse", "HEAD");
}

/** Starts the checked-out script as the workflow does: by its path, so its executable bit counts. */
function run(number: number, needs: object, { refuse = "", flaky = false } = {}): number | null {
    return spawnSync("scripts/write-landing-verdicts.sh", [], {
        cwd: repo,
        encoding: "utf8",
        env: {
            ...process.env,
            PATH: `${dir}:${process.env.PATH}`,
            STATUSES: join(dir, "statuses"),
            REFUSE: refuse,
            FLAKY: flaky ? "1" : "",
            NEEDS: JSON.stringify(needs),
            RUN_URL: `https://example.test/run/${number}`,
            GITHUB_REPOSITORY: "o/r",
        },
    }).status;
}

function verdict(sha: string): Status | undefined {
    const file = join(dir, "statuses", sha);
    return existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as Status[])[0] : undefined;
}

beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "landing-verdicts-"));
    repo = join(dir, "repo");
    mkdirSync(join(dir, "statuses"));
    mkdirSync(join(repo, "scripts"), { recursive: true });
    writeFileSync(join(dir, "gh"), GH);
    chmodSync(join(dir, "gh"), 0o755);
    git("init", "-q", "-b", "main");
});

afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
});

function landTheScript(): string {
    cpSync(SCRIPT, join(repo, "scripts/write-landing-verdicts.sh"));
    git("add", "scripts");
    return land("the script lands");
}

test("a run answers for its landing and the ones that waited, and for no other commit", () => {
    const before = land("from before the script");
    const first = landTheScript();
    git("checkout", "-q", "-b", "topic");
    const merged = land("a commit of a pull request");
    git("checkout", "-q", "main");
    git("merge", "-q", "--no-ff", "-m", "land the pull request", "topic");
    const head = git("rev-parse", "HEAD");

    expect(run(1, GREEN)).toBe(0);

    for (const sha of [first, head]) {
        expect(verdict(sha)).toEqual({
            state: "success",
            context: "ci / landing",
            description: `2 landing(s) tested together at ${head.slice(0, 9)}`,
            target_url: "https://example.test/run/1",
        });
    }
    expect([before, merged].map(verdict)).toEqual([undefined, undefined]);
});

test("a landing that met a time limit stays red when the next landing is green", () => {
    const slow = landTheScript();
    expect(run(1, TIMED_OUT)).toBe(0);
    const cured = land("the cure");
    expect(run(2, GREEN)).toBe(0);

    expect(verdict(slow)?.state).toBe("failure");
    expect(verdict(slow)?.description).toEndWith(": stable cancelled");
    expect(verdict(cured)?.state).toBe("success");
});

test("the next run answers for the landings that a failed call left without a verdict", () => {
    const first = landTheScript();
    const second = land("the second");
    const third = land("the third");
    expect(run(1, TIMED_OUT, { refuse: second })).not.toBe(0);
    expect([first, second, third].map((sha) => verdict(sha)?.state)).toEqual(["failure", undefined, undefined]);

    const fourth = land("the fourth");
    expect(run(2, GREEN)).toBe(0);
    expect([first, second, third, fourth].map((sha) => verdict(sha)?.state)).toEqual([
        "failure",
        "success",
        "success",
        "success",
    ]);
}, 20_000);

test("a red landing gets its verdict where the first try of each call fails", () => {
    const first = landTheScript();
    const second = land("the second");
    expect(run(1, TIMED_OUT, { flaky: true })).toBe(0);
    expect([first, second].map((sha) => verdict(sha)?.state)).toEqual(["failure", "failure"]);
}, 20_000);

test("a rerun of an older run leaves the verdict that a newer run wrote", () => {
    const waited = landTheScript();
    const newest = land("the newest");
    expect(run(2, TIMED_OUT)).toBe(0);
    git("checkout", "-q", waited);
    expect(run(1, GREEN)).toBe(0);
    for (const sha of [waited, newest]) {
        expect(verdict(sha)?.state).toBe("failure");
        expect(verdict(sha)?.target_url).toBe("https://example.test/run/2");
    }
});

test("a rerun writes its new result over its own verdicts", () => {
    const first = landTheScript();
    const second = land("the second");
    expect(run(1, TIMED_OUT)).toBe(0);
    expect(run(1, GREEN)).toBe(0);
    expect([first, second].map((sha) => verdict(sha)?.state)).toEqual(["success", "success"]);
});

test("a job that was skipped fails the verdict, and the text stays within GitHub's 140 characters", () => {
    const only = landTheScript();
    const many = Object.fromEntries(Array.from({ length: 20 }, (_, i) => [`job-${i}`, { result: "skipped" }]));
    expect(run(1, many)).toBe(0);
    expect(verdict(only)?.state).toBe("failure");
    expect(verdict(only)?.description).toHaveLength(140);
});
