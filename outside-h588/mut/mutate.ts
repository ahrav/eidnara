// Plants one wrong build of the prototype in the checkout's working tree. Usage: bun mutate.ts <name>
// The caller runs the three tests and then restores the two files with `git checkout --`.
import { readFileSync, writeFileSync } from "node:fs";
const lib = "/data/tsw/checkout/crates/portable-gateway/src/lib.rs";
const serve = "/data/tsw/checkout/crates/portable-gateway/src/serve.rs";
const swap = (path: string, old: string, neu: string) => {
    const text = readFileSync(path, "utf8");
    if (text.split(old).length - 1 !== 1) throw new Error(`${path}: ${old.slice(0, 60)} stands ${text.split(old).length - 1} times`);
    writeFileSync(path, text.replace(old, neu));
};
const name = process.argv[2];
if (name === "m1-no-end-counts") {
    swap(lib, `        binding.version == CONTRACT_VERSION_2\n            && binding.lists_end`, `        false\n            && binding.version == CONTRACT_VERSION_2\n            && binding.lists_end`);
} else if (name === "m2-counts-by-source-alone") {
    swap(lib, `                binding.is_named(handle) && ended.is_none_or(|ended| ended == source)`, `                (true || binding.is_named(handle)) && ended.is_none_or(|ended| ended == source)`);
    swap(lib, `        binding.version == CONTRACT_VERSION_2\n            && binding.lists_end`, `        (true || (binding.version == CONTRACT_VERSION_2 && binding.lists_end))`);
} else if (name === "m3-sheds-the-whole-line") {
    swap(lib, `            .filter(|source| !is_ending(source))`, `            .filter(|_| !request.sources.iter().any(|it| is_ending(it)))`);
    swap(lib, `                None if is_ending(source) && binding.is_some_and(|it| it.finds(source)) => {`, `                None if request.sources.iter().any(|it| is_ending(it)) && binding.is_some_and(|it| it.finds(source)) => {`);
} else if (name === "m4-first-end-alone") {
    swap(serve, `        (ends.iter()).any(|end| is_one(&end.handle, end.source.as_deref()))`, `        (ends.iter().take(1)).any(|end| is_one(&end.handle, end.source.as_deref()))`);
} else if (name === "m5-read-ahead-is-read") {
    swap(lib, `            Some(_) if is_ending => ReadOutcome::Unavailable,`, `            Some(_) if false && is_ending => ReadOutcome::Unavailable,`);
} else {
    throw new Error(`no mutant ${name}`);
}
console.log("planted", name);
