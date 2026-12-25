import { z } from "zod";
import { isRecord } from "../../shared/record-type-guard";
import { EidnaraConfigSchema } from "./eidnara";

export interface ShownSettings {
    /**
     * The keys of the schema that a configuration sets, each by its path. `value` is there where the schema gives the
     * key a switch, a number or a choice and the configuration holds one that the schema takes.
     */
    readonly settings: readonly {
        readonly path: string;
        readonly value?: boolean | number | string;
    }[];
    /** How many keys the schema does not know. Whoever wrote the file chose their names. */
    readonly unknown: number;
}

interface SchemaNode {
    readonly type?: string;
    readonly enum?: readonly unknown[];
    readonly minimum?: number;
    readonly maximum?: number;
    readonly exclusiveMinimum?: number;
    readonly properties?: Readonly<Record<string, SchemaNode>>;
    /** `false`, or the schema of the values under names of the user's own. */
    readonly additionalProperties?: unknown;
    readonly anyOf?: readonly SchemaNode[];
}

let root: SchemaNode | undefined;

function schemaRoot(): SchemaNode {
    root ??= z.toJSONSchema(EidnaraConfigSchema, { target: "draft-7", io: "input" }) as SchemaNode;
    return root;
}

/** Above each number that a user has a use for, where the schema has no bound: the milliseconds of a day are fewer. */
const MOST_SHOWN = 100_000_000;

/** Anything can be written into the file as a number, so one that is no setting is not shown. */
function isTaken(node: SchemaNode, value: number): boolean {
    return (
        (node.type === "number" || (node.type === "integer" && Number.isInteger(value))) &&
        value >= (node.minimum ?? 0) &&
        value > (node.exclusiveMinimum ?? Number.NEGATIVE_INFINITY) &&
        value <= Math.min(node.maximum ?? MOST_SHOWN, MOST_SHOWN) &&
        // No setting has a use for more digits behind the point.
        Number(value.toFixed(4)) === value
    );
}

function shownValue(node: SchemaNode, value: unknown): boolean | number | string | undefined {
    switch (typeof value) {
        case "boolean":
            return node.type === "boolean" ? value : undefined;
        case "number":
            return isTaken(node, value) ? value : undefined;
        case "string":
            return node.enum?.includes(value) ? value : undefined;
        default:
            return undefined;
    }
}

/**
 * What can be told of a configuration in public. A text, a list and a table with names of the user's own are told as
 * set and no more, and so is a value of another kind than the schema asks for, or a number out of its range.
 */
export function shownSettings(config: Readonly<Record<string, unknown>>): ShownSettings {
    const settings: ShownSettings["settings"][number][] = [];
    let unknown = 0;
    const visit = (node: SchemaNode, value: unknown, path: string): void => {
        const forms = node.anyOf ?? [node];
        const table = forms.find((form) => form.properties !== undefined);
        if (!isRecord(value) || table?.properties === undefined) {
            const shown = forms
                .map((form) => shownValue(form, value))
                .find((it) => it !== undefined);
            settings.push(shown === undefined ? { path } : { path, value: shown });
            return;
        }
        let hasOwnNames = false;
        for (const [key, member] of Object.entries(value)) {
            if (Object.hasOwn(table.properties, key))
                visit(table.properties[key], member, path === "" ? key : `${path}.${key}`);
            else if (isRecord(table.additionalProperties)) hasOwnNames = true;
            else unknown += 1;
        }
        if (hasOwnNames) settings.push({ path });
    };
    visit(schemaRoot(), config, "");
    return { settings, unknown };
}
