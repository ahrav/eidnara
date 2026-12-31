/**
 * The registration of a comparison of record: what its runs are held to, fixed in the tree ahead of the first one.
 * It holds commitments and no value, so the tree states neither a threshold nor a label, nor which harness and
 * workflow are held out. The opening, which holds the salt, stands where the labels stand.
 */
import { createHash, randomBytes } from "node:crypto";
import { readFileSync } from "node:fs";

/** Where a checkout tracks its one registration, below its root. */
export const REGISTRATION_PATH = "packages/e2e-tests/registration.json";

const SCHEMA = "eval-compare-registration/v1";
const OPENING_SCHEMA = "eval-compare-opening/v1";
const PARTS = ["thresholds", "harness", "workflow", "labels"] as const;
const HEX = /^[0-9a-f]{64}$/;

export type Part = (typeof PARTS)[number];

/** A commitment for each part: that of the thresholds of every run of record, and those of the one held-out pair. */
export interface Registration {
    schema: typeof SCHEMA;
    thresholds: string;
    held_out: { harness: string; workflow: string; labels: string };
}

export interface Opening {
    schema: typeof OPENING_SCHEMA;
    salt: string;
}

const sha256 = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");

/** What the registration holds of the file at `path` as its `part`: nothing of the file to one who lacks the salt. */
export const commitment = (salt: string, part: Part, path: string): string =>
    sha256(`eval-compare-commitment/v1\n${part}\n${salt}\n${sha256(readFileSync(path))}\n`);

/** Throws unless `value` is an object of exactly `names`, each a digest. */
function digests(value: unknown, names: readonly string[], where: string): Record<string, string> {
    const held = value && typeof value === "object" ? (value as Record<string, unknown>) : {};
    const unknown = Object.keys(held).find((name) => !names.includes(name));
    if (unknown) throw new Error(`${where}${unknown} is no member of the form`);
    for (const name of names)
        if (typeof held[name] !== "string" || !HEX.test(held[name]))
            throw new Error(`${where}${name} is not 64 lower-hex digits`);
    return held as Record<string, string>;
}

export function parseRegistration(text: string): Registration {
    const { schema, thresholds, held_out, ...more } = JSON.parse(text);
    if (schema !== SCHEMA) throw new Error(`schema is not ${SCHEMA}`);
    const [unknown] = Object.keys(more);
    if (unknown) throw new Error(`${unknown} is no member of the form`);
    digests({ thresholds }, ["thresholds"], "");
    const { harness, workflow, labels } = digests(held_out, PARTS.slice(1), "held_out.");
    return { schema, thresholds, held_out: { harness, workflow, labels } } as Registration;
}

export function parseOpening(text: string): Opening {
    const { schema, ...salt } = JSON.parse(text);
    if (schema !== OPENING_SCHEMA) throw new Error(`schema is not ${OPENING_SCHEMA}`);
    return { schema, salt: digests(salt, ["salt"], "").salt as string };
}

/** A registration of the four files at `paths` under a salt of its own, with the opening that holds the salt. */
export function registered(paths: Record<Part, string>): {
    registration: Registration;
    opening: Opening;
} {
    const salt = randomBytes(32).toString("hex");
    const of = (part: Part) => commitment(salt, part, paths[part]);
    return {
        registration: {
            schema: SCHEMA,
            thresholds: of("thresholds"),
            held_out: { harness: of("harness"), workflow: of("workflow"), labels: of("labels") },
        },
        opening: { schema: OPENING_SCHEMA, salt },
    };
}

/** The parts of `registration` that the file at `path` opens under `salt`. */
export function opened(registration: Registration, salt: string, path: string): Part[] {
    const held = { thresholds: registration.thresholds, ...registration.held_out };
    return PARTS.filter((part) => held[part] === commitment(salt, part, path));
}
