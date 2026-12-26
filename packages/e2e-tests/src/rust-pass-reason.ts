import { parseRustPassLine, type RustPassLine } from "./rust-harness";

/** What `log` says of why `pass` was not applied: the line of a failed or declined pass stands ahead of the pass's own. */
export function whyNotApplied(log: string, pass: RustPassLine): string {
    const lines = log.split("\n");
    const ahead = lines.slice(0, Math.max(0, lines.lastIndexOf(pass.raw)));
    for (const line of ahead.reverse()) {
        if (parseRustPassLine(line)) break;
        if (/rust transform failed|pass declined: /.test(line)) return line;
    }
    return `the log gives no reason for: ${pass.raw}`;
}
