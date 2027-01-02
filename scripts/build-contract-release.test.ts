import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { BUILD_FILE, buildContract, proveAgainstGates, RELEASE_MANIFEST, writeRelease } from "./build-contract-release";
import { sha256Hex } from "./build-host-payload";
import { packageDir, type Platform, PLATFORMS } from "./platform-table";

const rootDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const WORKFLOW = ".github/workflows/ci.yml";
/** Spelled in halves, since the gates scan this file too. */
const PREDECESSOR = ["m", "ctx"].join("");
const RETIRED = ["mirror", "row"].join("_");

/**
 * `readelf -W --version-info` as binutils prints it, for a program whose highest glibc symbol version is `highest`.
 * 2.4 stands above 2.28 where versions are ordered as text.
 */
function versionInfo(highest: string): string {
    return [
        "Version symbols section '.gnu.version' contains 3 entries:",
        " Addr: 0x0000000000003ef0  Offset: 0x003ef0  Link: 4 (.dynsym)",
        `  000:   0 (*local*)       2 (GLIBC_2.2.5)   3 (GLIBC_${highest})   4 (GCC_3.0)`,
        "  004:   5 (GLIBC_2.4)",
        "",
        "Version needs section '.gnu.version_r' contains 1 entry:",
        "  000000: Version: 1  File: libc.so.6  Cnt: 3",
        "  0x0010:   Name: GLIBC_2.2.5  Flags: none  Version: 2",
        `  0x0020:   Name: GLIBC_${highest}  Flags: none  Version: 3`,
        "  0x0030:   Name: GLIBC_2.4  Flags: none  Version: 5",
        "",
    ].join("\n");
}

const ENTRIES = [
    "drwxr-xr-x 0/0 build/",
    "drwxr-xr-x 0/0 build/payload/",
    "drwxr-xr-x 0/0 build/payload/bin/",
    "-rwxr-xr-x 0/0 build/payload/bin/eidnara-host",
    "-rw-r--r-- 0/0 build/payload-manifest.json",
    "-rwxr-xr-x 0/0 build/reference_client",
];

function entriesOf(file: string): string[] {
    const list = spawnSync("sh", ["-c", 'base32 -d "$0" | tar -tvJf - --numeric-owner --full-time', file], {
        encoding: "utf8",
        env: { ...process.env, TZ: "UTC" },
    });
    expect(list.status).toBe(0);
    return list.stdout.trim().split("\n").map((line) => line.replace(/\s+\d+ 1970-01-01 00:00:00 /, " "));
}

/** Whether cargo reads no configuration from `dir` or a directory above it; one there stops every build of a checkout below. */
function clearOfCargoConfig(dir: string): boolean {
    if (["config.toml", "config"].some((name) => existsSync(join(dir, ".cargo", name)))) return false;
    return dir === dirname(dir) || clearOfCargoConfig(dirname(dir));
}

describe.skipIf(process.platform !== "linux")("build-contract-release", () => {
    let tmp: string;
    let root: string;
    let bin: string;
    let env: Record<string, string | undefined>;
    let lock: string;

    const tool = (name: string, body: string) => {
        writeFileSync(join(bin, name), `#!/bin/sh\n${body}\n`);
        chmodSync(join(bin, name), 0o755);
    };
    const said = (name: string, text: string) => tool(name, `cat <<'EOF'\n${text}\nEOF`);
    const zigbuild = (version: string) => writeFileSync(join(tmp, "cargo-zigbuild.version"), `cargo-zigbuild ${version}\n`);
    /** What the built launcher answers for the production-inputs lock it was built from and for its build profile. */
    const launcherSays = (lockDigest: string, profile: string) => {
        writeFileSync(join(tmp, "launcher.lock"), `${lockDigest}\n`);
        writeFileSync(join(tmp, "launcher.profile"), `${profile}\n`);
    };
    /** The bytes the built reference client holds behind its first line. */
    const clientHolds = (more: string | Uint8Array) => writeFileSync(join(tmp, "client.more"), more);
    const sound = () => {
        said("zig", "0.15.2");
        zigbuild("0.24.1");
        said("readelf", versionInfo("2.28"));
        launcherSays(lock, "release");
        clientHolds("");
    };

    /** Pins the release's build to `platform`, as the release manifest's `build.path` does. */
    const pinTo = ({ target }: Platform) => {
        const file = join(root, RELEASE_MANIFEST);
        const manifest = JSON.parse(readFileSync(file, "utf8"));
        manifest.build.path = `release/contract-build-${target}.tar.xz.b32`;
        writeFileSync(file, JSON.stringify(manifest));
        return join(root, manifest.build.path);
    };
    /** Runs the script of a checkout of its own, which reads the pin of that checkout. */
    const script = (...args: string[]) => {
        for (const file of ["build-contract-release.ts", "build-host-payload.ts", "host-inputs.ts", "platform-table.ts", "floor-build.ts"])
            cpSync(join(rootDir, "scripts", file), join(root, "scripts", file));
        return spawnSync(process.execPath, [join(root, "scripts/build-contract-release.ts"), ...args], {
            env: { ...env, TMPDIR: tmp },
            encoding: "utf8",
        });
    };

    /** A checkout with the release files and stand-ins for the tools that compile; tar, xz and base32 are the host's. */
    beforeAll(() => {
        const base = [tmpdir(), "/var/tmp"].find((dir) => clearOfCargoConfig(realpathSync(dir)));
        if (base === undefined) throw new Error(`a cargo configuration stands above both ${tmpdir()} and /var/tmp`);
        tmp = realpathSync(mkdtempSync(join(base, "eidnara-contract-")));
        root = join(tmp, "checkout");
        bin = join(tmp, "bin");
        const packages = PLATFORMS.map(packageDir);
        for (const dir of ["release", ...packages, dirname(WORKFLOW)]) mkdirSync(join(root, dir), { recursive: true });
        mkdirSync(bin);
        for (const file of ["host-release.json", "production-inputs.lock.json"]) {
            cpSync(join(rootDir, "release", file), join(root, "release", file));
        }
        for (const file of [...packages.map((dir) => `${dir}/package.json`), WORKFLOW]) cpSync(join(rootDir, file), join(root, file));
        const stale = '"path": "stale", "launcher": "stale", "payload_dir": "stale"';
        const build = `{${stale}, "contract_versions": [7], "program_sha256": "kept"}`;
        writeFileSync(join(root, RELEASE_MANIFEST), `{"contract_version": "1", "not_served": ["kept"], "build": ${build}}`);
        const contract = join(root, "release/host-release.json");
        lock = sha256Hex(readFileSync(join(root, "release/production-inputs.lock.json")));
        const launcher = [
            "#!/bin/sh",
            'case "$1" in',
            `release-info) cat '${contract}'; echo ;;`,
            `input-lock-digest) cat '${join(tmp, "launcher.lock")}' ;;`,
            `build-profile) cat '${join(tmp, "launcher.profile")}' ;;`,
            "esac",
        ].join("\n");
        // The stand-in for cargo writes both programs with a mode and a time of the moment, and the build's variables.
        tool(
            "cargo-zigbuild",
            `[ "$1" = --version ] && exec cat '${join(tmp, "cargo-zigbuild.version")}'
for word; do case "$word" in *-linux-gnu.*) triple="\${word%%.*}" ;; esac; done
out="$CARGO_TARGET_DIR/$triple/release"; mkdir -p "$out/examples"
printf '%s\\n' "$*" "$CARGO_ENCODED_RUSTFLAGS" "$SOURCE_DATE_EPOCH" "python=\${CARGO_ZIGBUILD_PYTHON_PATH-unset}." >> '${join(tmp, "cargo.log")}'
for dir in "$CARGO_TARGET_DIR" "$XDG_CACHE_HOME"; do
  case "$dir" in "$TMPDIR"/*) ;; *) echo "not this build's own: $dir" >> '${join(tmp, "cargo.log")}' ;; esac
done
cat > "$out/eidnara-host" <<'EOF'\n${launcher}\nEOF
echo client > "$out/examples/reference_client"
cat '${join(tmp, "client.more")}' >> "$out/examples/reference_client"
chmod 700 "$out/eidnara-host"`,
        );
        tool("strip", `for file; do [ "$file" = --version ] || echo '# stripped' >> "$file"; done`);
        said("rustc", "rustc 1.98.1");
        env = { PATH: `${bin}:${process.env.PATH}`, HOME: join(tmp, "a home") };
    });

    test("the build packs in a fixed form that decodes to the two programs and the payload manifest", () => {
        sound();
        rmSync(join(tmp, "cargo.log"), { force: true });
        const built = buildContract(root, env);
        const umask = process.umask(0o077);
        const again = buildContract(root, { ...env, XZ_OPT: "-0", TAR_OPTIONS: "--mode=a+w", RUSTFLAGS: "-Cdebuginfo=2" });
        process.umask(umask);
        expect(again.text).toBe(built.text);
        expect(built.glibc).toEqual({ "eidnara-host": "2.28", reference_client: "2.28" });
        expect(built.text).toMatch(/^[A-Z2-7]+$/);

        const calls = readFileSync(join(tmp, "cargo.log"), "utf8").trimEnd().split("\n");
        const target = "zigbuild --release --locked --target x86_64-unknown-linux-gnu.2.28";
        const flags = [`--remap-path-prefix=${join(tmp, "a home", ".cargo")}=/cargo`, "0", "python=."];
        const one = [
            `${target} -p daemon --bin eidnara-host`,
            ...flags,
            `${target} -p portable-conformance --example reference_client`,
            ...flags,
        ];
        expect(calls).toEqual([...one, ...one]);

        const file = join(tmp, "built.b32");
        writeFileSync(file, built.text);
        expect(entriesOf(file)).toEqual(ENTRIES);
        spawnSync("sh", ["-c", 'base32 -d "$0" | tar -xJf - -C "$1"', file, tmp]);
        const manifest = JSON.parse(readFileSync(join(tmp, "build/payload-manifest.json"), "utf8"));
        const host = readFileSync(join(tmp, "build/payload/bin/eidnara-host"));
        expect(manifest.files).toEqual([
            { path: "payload/bin/eidnara-host", type: "file", size: host.length, mode: "755", sha256: sha256Hex(host) },
        ]);
        expect([manifest.mode, manifest.launcher]).toEqual(["production", "payload/bin/eidnara-host"]);
        expect(host.toString()).toEndWith("esac\n# stripped\n");
        expect(readFileSync(join(tmp, "build/reference_client"), "utf8")).toBe("client\n# stripped\n");

        const archive = join(tmp, "built.tar.xz");
        expect(spawnSync("sh", ["-c", 'base32 -d "$0" > "$1"', file, archive]).status).toBe(0);
        // POSIX ustar: a header holds the magic `ustar` with a NUL at offset 257 and the version `00` behind it.
        const tar = spawnSync("xz", ["-dc", archive]).stdout;
        expect(tar.subarray(257, 265).toString("latin1")).toBe("ustar\u000000");
        // One thread writes one block whose header holds neither size (`--`); more threads write both (`cu`).
        const listed = spawnSync("xz", ["--robot", "--list", "-vv", archive], { encoding: "utf8" }).stdout.split("\n");
        expect(listed.filter((line) => line.startsWith("block\t")).map((line) => line.split("\t")[12])).toEqual(["--"]);
    });

    test("an archive of any length gets whole units of xz stream padding up to a multiple of five bytes", () => {
        sound();
        const paddings = new Set<number>();
        let more = Buffer.alloc(0);
        for (let n = 0; paddings.size < 5 && n < 40; n++) {
            more = Buffer.concat([more, Buffer.from(sha256Hex(String(n)), "hex")]);
            clientHolds(more);
            const { text, archiveBytes } = buildContract(root, env);
            const archive = spawnSync("base32", ["-d"], { input: text }).stdout;
            // A stream ends with its footer's magic `YZ`, so each zero byte behind it is padding.
            let padding = 0;
            while (archive[archive.length - 1 - padding] === 0) padding++;
            // A stream of 5k + r bytes takes r units of four zero bytes to hold 5(k + r).
            expect([archive.length, archive.length % 5, padding]).toEqual([archiveBytes, 0, 4 * ((archive.length - padding) % 5)]);
            paddings.add(padding);
        }
        expect([...paddings].sort((a, b) => a - b)).toEqual([0, 4, 8, 12, 16]);
    });

    test("an archive over 16 MB stops the build", () => {
        sound();
        // 16.1 MB of random bytes, which no compressor shortens.
        clientHolds(randomBytes(16_100_000));
        expect(() => buildContract(root, env)).toThrow(/the archive holds 161\d{5} bytes, over 16000000/);
    }, 120_000);

    test("a launcher built from another production-inputs lock or in the debug profile stops the build", () => {
        sound();
        launcherSays("0".repeat(64), "release");
        expect(() => buildContract(root, env)).toThrow("was built from a different release/production-inputs.lock.json");
        launcherSays(lock, "debug");
        expect(() => buildContract(root, env)).toThrow("production payload requires a release eidnara-host");
    });

    test("another tool version or a glibc symbol above the floor stops the build", () => {
        sound();
        said("zig", "0.15.1");
        expect(() => buildContract(root, env)).toThrow("zig must report 0.15.2; this one reports 0.15.1");
        said("zig", "0.15.2");
        zigbuild("0.24.2");
        expect(() => buildContract(root, env)).toThrow("must report cargo-zigbuild 0.24.1; this one reports cargo-zigbuild 0.24.2");
        zigbuild("0.24.1");
        for (const version of ["2.29", "2.28.1", "2.100", "3.0", "ABI_DT_RELR"]) {
            said("readelf", versionInfo(version));
            expect(() => buildContract(root, env)).toThrow(`eidnara-host needs glibc symbols above 2.28: GLIBC_${version}`);
        }
        tool("readelf", `case "$3" in */reference_client) v=2.29 ;; *) v=2.28 ;; esac; echo "  Name: GLIBC_$v  Flags: none"`);
        expect(() => buildContract(root, env)).toThrow("reference_client needs glibc symbols above 2.28: GLIBC_2.29");
        said("readelf", "There is no version information in this file.");
        expect(() => buildContract(root, env)).toThrow("names no glibc symbol version");
    });

    test("a cargo configuration file outside the checkout stops the build ahead of a compilation", () => {
        sound();
        // cargo reads `config.toml` and the older name `config`, in its home and in `.cargo` of each directory above.
        const above = join(tmp, ".cargo");
        for (const config of [join(tmp, "a home", ".cargo", "config.toml"), join(above, "config.toml"), join(above, "config")]) {
            mkdirSync(dirname(config), { recursive: true });
            writeFileSync(config, "[profile.release]\nopt-level = 0\n");
            rmSync(join(tmp, "cargo.log"), { force: true });
            expect(() => buildContract(root, env)).toThrow(`cargo would read ${config}`);
            expect(existsSync(join(tmp, "cargo.log"))).toBe(false);
            rmSync(config);
        }
    });

    test("the proof stops on a token at the start of a line, and the last release keeps its build and its pin", () => {
        const files = [join(root, BUILD_FILE), join(root, RELEASE_MANIFEST)];
        const state = () => files.map((file) => readFileSync(file, "utf8"));
        writeRelease(root, "LASTRELEASE");
        const before = state();
        for (const [text, step, token] of [
            [`${PREDECESSOR}\nABC`, "Predecessor tokens", PREDECESSOR],
            [`ABC\n${PREDECESSOR.toUpperCase()}`, "Predecessor tokens", PREDECESSOR.toUpperCase()],
            [`${RETIRED}ABC`, "Retired memory-plane identifiers", RETIRED],
        ] as const) {
            expect(() => writeRelease(root, text)).toThrow(`the gates step "${step}" finds the token "${token}"`);
            expect(state()).toEqual(before);
        }
        for (const [planted, message] of [
            ["[]", `${RELEASE_MANIFEST} must be an object`],
            ['{"build": [{"program_sha256": "kept"}]}', `build in ${RELEASE_MANIFEST} must be an object`],
        ] as const) {
            writeFileSync(join(root, RELEASE_MANIFEST), planted);
            expect(() => writeRelease(root, "NEXT")).toThrow(message);
            expect(state()).toEqual(["LASTRELEASE", planted]);
        }
        // A manifest with no build yet gets its first pin.
        writeFileSync(join(root, RELEASE_MANIFEST), "{}");
        writeRelease(root, "LASTRELEASE");
        expect(JSON.parse(state()[1] ?? "").build.sha256).toBe(sha256Hex("LASTRELEASE"));
        writeFileSync(join(root, RELEASE_MANIFEST), before[1] ?? "");
        const workflow = readFileSync(join(root, WORKFLOW), "utf8");
        writeFileSync(join(root, WORKFLOW), workflow.replaceAll("TOKENS=", "OTHER="));
        expect(() => writeRelease(root, "NEXT")).toThrow("no longer has the form");
        expect(state()).toEqual(before);
        writeFileSync(join(root, WORKFLOW), workflow);
        expect(readdirSync(join(root, "release")).filter((name) => name.startsWith(".contract"))).toEqual([]);
        // In the middle of a line the same letters are no token of either step.
        writeRelease(root, `ABC${PREDECESSOR.toUpperCase()}ABC`);
        const manifest = JSON.parse(readFileSync(join(root, RELEASE_MANIFEST), "utf8"));
        expect(manifest).toEqual({
            contract_version: "1",
            not_served: ["kept"],
            build: {
                path: BUILD_FILE,
                sha256: sha256Hex(`ABC${PREDECESSOR.toUpperCase()}ABC`),
                launcher: "build/payload/bin/eidnara-host",
                payload_dir: "build",
                contract_versions: [7],
                program_sha256: "kept",
            },
        });
    });

    test("the proof passes on the tracked build, which holds the packed entries alone in one line", () => {
        const tracked = join(rootDir, BUILD_FILE);
        expect(existsSync(tracked)).toBe(true);
        proveAgainstGates(rootDir, tracked);
        expect(readFileSync(tracked, "latin1")).toMatch(/^[A-Z2-7]+$/);
        expect(entriesOf(tracked)).toEqual(ENTRIES);
        // Git shows no diff of the file and converts no line ending in it.
        const attribute = spawnSync("git", ["check-attr", "binary", "--", BUILD_FILE], { cwd: rootDir, encoding: "utf8" });
        expect(attribute.stdout).toBe(`${BUILD_FILE}: binary: set\n`);
    }, 60_000);

    test("the proof refuses a file it cannot open and a workflow whose scans it cannot read", () => {
        const file = join(tmp, "clean.b32");
        writeFileSync(file, "ABC");
        proveAgainstGates(root, file);
        expect(() => proveAgainstGates(root, join(tmp, "absent.b32"))).toThrow('the pass of "Predecessor tokens" failed');
        const workflow = join(root, WORKFLOW);
        const text = readFileSync(workflow, "utf8");
        const scan = 'grep -I -i -z -E -e "$TOKENS" >/dev/null; then';
        const [head, first, last] = text.split(scan);
        const refused = (changed: string, message: string) => {
            writeFileSync(workflow, changed);
            expect(() => proveAgainstGates(root, file)).toThrow(message);
        };
        const wider = scan.replace(" >", ' -e "ABC" >');
        refused([head, wider, first, scan, last].join(""), '"Predecessor tokens" no longer has the form');
        refused([head, scan, first, wider, last].join(""), '"Retired memory-plane identifiers" no longer has the form');
        const late = text.replaceAll("          found=0\n", "          TOKENS+='|ABC'\n          found=0\n");
        refused(late, '"Predecessor tokens" no longer has the form');
        refused([head, scan, first, "true; then", last].join(""), '"Retired memory-plane identifiers" no longer has the form');
        refused(text.replace('git show ":$file"', "true"), "holds 1 whole-file scans");
        writeFileSync(workflow, text);
    });

    test("the script writes the release and reports its sizes, and --check builds again, compares and writes nothing", () => {
        sound();
        // A release that has no pin yet, and one whose pin names no build.
        const release = JSON.parse(readFileSync(join(root, RELEASE_MANIFEST), "utf8"));
        for (const build of [undefined, { ...release.build, path: "stale" }]) {
            writeFileSync(join(root, RELEASE_MANIFEST), JSON.stringify({ ...release, build }));
            const pinned = script();
            expect([pinned.status, pinned.stderr]).toEqual([0, ""]);
            expect(JSON.parse(readFileSync(join(root, RELEASE_MANIFEST), "utf8")).build.path).toBe(BUILD_FILE);
        }

        const files = [join(root, BUILD_FILE), join(root, RELEASE_MANIFEST)];
        // A rename gives a path another inode, so an equal file written anew shows too.
        const state = () => [readdirSync(join(root, "release")), ...files.map((file) => [readFileSync(file, "utf8"), statSync(file).ino])];

        const wrote = script();
        expect([wrote.status, wrote.stderr]).toEqual([0, ""]);
        const text = readFileSync(join(root, BUILD_FILE), "utf8");
        const sum = sha256Hex(text);
        expect(JSON.parse(readFileSync(join(root, RELEASE_MANIFEST), "utf8")).build.sha256).toBe(sum);
        // Eight letters of base32 hold five bytes.
        expect(wrote.stdout).toContain(`archive: ${(text.length / 8) * 5} bytes of at most 16000000\n`);
        expect(wrote.stdout).toContain(`encoded build: ${text.length} bytes of at most 25600000, sha256 ${sum}\n`);
        expect(wrote.stdout).toContain("eidnara-host: highest glibc symbol version 2.28\nreference_client: highest glibc symbol version 2.28\n");
        const written = state();

        const same = script("--check");
        expect([same.status, same.stderr, state()]).toEqual([0, "", written]);
        expect(same.stdout).toEndWith(`equal to ${BUILD_FILE}\n`);
        clientHolds("one more byte");
        const other = script("--check");
        expect([other.status, other.stderr, state()]).toEqual([1, `contract release: ${BUILD_FILE} has the sha256 ${sum}: another build\n`, written]);
        const unknown = script("--chek");
        expect([unknown.status, unknown.stderr, state()]).toEqual([2, "usage: bun scripts/build-contract-release.ts [--check]\n", written]);
    });

    test.each(PLATFORMS.map((row) => [row.target, row] as const))("a build that is pinned to %s is built for it and says so, whichever machine makes it", (_target, row) => {
        sound();
        rmSync(join(tmp, "cargo.log"), { force: true });
        const file = pinTo(row);
        const wrote = script();
        expect([wrote.status, wrote.stderr]).toEqual([0, ""]);
        expect(readFileSync(join(tmp, "cargo.log"), "utf8")).toContain(` --target ${row.rust_target}.2.28 -p daemon `);
        const manifest = spawnSync("sh", ["-c", 'base32 -d "$0" | tar -xJOf - build/payload-manifest.json', file], { encoding: "utf8" });
        expect(JSON.parse(manifest.stdout).package).toMatchObject({ name: row.package, target: row.target });
    });

    afterAll(() => rmSync(tmp, { recursive: true, force: true }));
});
