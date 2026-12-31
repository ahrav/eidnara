import { spawnSync } from "node:child_process";
import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/**
 * Puts another build of OpenCode under `directory` as `opencode`: a program, and no launcher script, that says `version` to
 * `--version` and lists `model`. It is for this machine, and the look at an OpenCode is for Linux x64 alone.
 */
export function layAnotherBuild(directory: string, version: string, model: string): void {
    const source = join(directory, "another-build.js");
    const program = join(directory, "opencode");
    writeFileSync(
        source,
        `console.log(process.argv[2] === "models" ? ${JSON.stringify(model)} : ${JSON.stringify(version)});\n`,
    );
    const built = spawnSync(
        process.execPath,
        ["build", "--compile", source, "--outfile", program],
        { encoding: "utf8" },
    );
    rmSync(source);
    if (built.status !== 0) throw new Error(`no program was compiled: ${built.stderr}`);
}
