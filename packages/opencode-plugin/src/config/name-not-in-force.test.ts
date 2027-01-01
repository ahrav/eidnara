import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { loadPluginConfigDetailed } from "./index";

const originalHome = process.env.XDG_CONFIG_HOME;
let root = "";

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-name-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
});

afterEach(() => {
    rmSync(root, { recursive: true, force: true });
    process.env.XDG_CONFIG_HOME = originalHome;
});

/** The name in force and the warnings of a load under a user's file that writes `principal`. */
function loadNamed(principal: string) {
    const file = join(root, "config", "eidnara", "eidnara.jsonc");
    writeFileSync(file, JSON.stringify({ principal }));
    const { person, config } = loadPluginConfigDetailed(root);
    return { file, name: person?.name, warnings: config.configWarnings ?? [] };
}

test.each([
    "{ENV:NAME}",
    "{env.NAME}",
    "${NAME}",
    "$NAME",
    "%NAME%",
    "<your name>",
    "{ file:x }",
    "acme-${USER}",
    "%USERNAME%-acme",
])("a_name_not_in_force_as_it_was_meant_stays_the_name_and_is_told: %s", (written) => {
    const { file, name, warnings } = loadNamed(written);
    expect(name).toBe(written);
    expect(warnings).toEqual([
        `[user config] The name in force is "${written}", as it is written in ${file}: nothing in it was replaced. Everyone who writes the same is one person to Eidnara, and each is given what the other states. To read a name from the environment, write {env:NAME}.`,
    ]);
});

test("a_name_not_in_force_is_not_said_of_a_name_that_stands", () => {
    process.env.EIDNARA_TEST_NAME = "$x";
    const names = [
        "a$b",
        "50%",
        "50% ops 50% dev",
        "a<b>",
        "{mirel}",
        "{environment}",
        "<alice@example.com>",
        "José",
    ];
    const loads = [...names, "{env:EIDNARA_TEST_NAME}"].map(loadNamed);
    delete process.env.EIDNARA_TEST_NAME;
    expect(loads.map(({ name }) => name)).toEqual([...names, "$x"]);
    expect(loads.flatMap(({ warnings }) => warnings)).toEqual([]);
});
