/** OpenCode as the seat h672's runs live it: the tree's harness file under an invented name, and the inputs of a run. */
import { join } from "node:path";
import type { GivenInputs } from "../src/ab-eval/compare";
import { readHarness } from "../src/ab-eval/harness-file";
import { REPO } from "./lab";

const OPENCODE_TOOLS = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [...OPENCODE_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];

export const HARNESS = {
    ...readHarness(join(import.meta.dir, "../harnesses/opencode.json")),
    note: "An invented name for OpenCode.",
    name: "h672-harness",
};

/** The daemon's release fixture, built from the checkout. */
export const FIXTURE = join(REPO, "target/release/examples/direct_host_fixture");

export const INPUTS: GivenInputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            [HARNESS.name]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
                eidnara: EIDNARA_TOOLS,
                eidnara_off: EIDNARA_TOOLS.filter((tool) => tool !== "eidnara_memory"),
            },
        },
    },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180_000,
    },
};

/** Keeps a proxy of the environment from being asked for the loopback too. */
export function loopbackUnproxied(): void {
    for (const proxy of ["NO_PROXY", "no_proxy"])
        process.env[proxy] = [process.env[proxy], "127.0.0.1", "localhost"].filter(Boolean).join();
}
