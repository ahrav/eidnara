import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { $, Glob } from "bun";

const ROOT = join(import.meta.dir, "..");
// `include_str!("../../docs/a.md")`, and `env!("CARGO_MANIFEST_DIR")` with `"../../docs/a.md"` joined or appended.
const READ =
    /(?:(include_(?:str|bytes)!\()|env!\("CARGO_MANIFEST_DIR"\)[\s),]*(?:\.join\()?)\s*r?#*"\/?((?:\.\.\/)+[^"\n]+)"/g;

test("a change to a file that a Rust source reads outside its crate starts the Rust tests", async () => {
    const { jobs } = Bun.YAML.parse(readFileSync(join(ROOT, ".github/workflows/ci.yml"), "utf8")) as {
        jobs: { changes: { steps: { with: { filters: string } }[] } };
    };
    const filters = Bun.YAML.parse(jobs.changes.steps[0]?.with.filters ?? "") as { test: string[][] };
    const starts = filters.test.flat(Number.POSITIVE_INFINITY).map((pattern) => new Glob(String(pattern)));
    const tracked = (await $`git ls-files`.cwd(ROOT).text()).split("\n");
    const read = new Set<string>();
    for (const source of tracked.filter((path) => /^crates\/.*\.rs$/.test(path))) {
        const crate = source.split("/", 2).join("/");
        const code = readFileSync(join(ROOT, source), "utf8").replace(/^\s*\/\/.*$/gm, "");
        for (const [, embeds, path = ""] of code.matchAll(READ)) {
            read.add(join(embeds ? dirname(source) : crate, path));
        }
    }
    const files = tracked.filter((path) => read.has(path));
    expect(files).toContain("docs/portable-contract.md");
    expect(files.filter((path) => !starts.some((glob) => glob.match(path)))).toEqual([]);
});
