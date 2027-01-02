import {
    afterAll,
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    spyOn,
    test,
} from "bun:test";
import { execFile } from "node:child_process";
import * as fsPromises from "node:fs/promises";
import {
    chmod,
    type FileHandle,
    link,
    mkdir,
    mkdtemp,
    open,
    realpath,
    rename,
    rm,
    stat,
    symlink,
    writeFile,
} from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { promisify } from "node:util";
import { lstatConnectionPublication } from "../host-lifecycle/paths";
import {
    ConnectionFileError,
    MAX_CONNECTION_FILE_LEN,
    type ReadConnectionFileOptions,
    readConnectionFile,
    toExactByteArray,
} from "./connection-file";
import { Deadline } from "./deadline";

const execFileAsync = promisify(execFile);

let tmpDir = "";
let fileCounter = 0;

beforeAll(async () => {
    // `os.tmpdir()` is a symlink on macOS (`/var`), and the reader rejects symlinked ancestors.
    tmpDir = await realpath(await mkdtemp(path.join(os.tmpdir(), "eidnara-host-conn-file-")));
});

afterAll(async () => {
    if (tmpDir) await rm(tmpDir, { recursive: true, force: true });
});

function freshPath(name: string): string {
    fileCounter += 1;
    return path.join(tmpDir, `${fileCounter}-${name}`);
}

const KEY = Array.from({ length: 32 }, (_, i) => i);
const DAEMON_ID = Array.from({ length: 16 }, (_, i) => 0x60 + i);

function validJson(overrides: Record<string, unknown> = {}): Record<string, unknown> {
    return {
        setup_socket: "/tmp/eidnara-host.sock",
        key: KEY,
        daemon_id: DAEMON_ID,
        pid: 4_242,
        daemon_ver: "eidnara-host/0.1.0",
        ...overrides,
    };
}

async function writePrivateFile(filePath: string, content: string | Uint8Array): Promise<void> {
    await writeFile(filePath, content, { mode: 0o600 });
}

function options(overrides: Partial<ReadConnectionFileOptions> = {}): ReadConnectionFileOptions {
    return { deadline: Deadline.start(60_000), ...overrides };
}

async function expectFailure(
    filePath: string,
    code: ConnectionFileError["code"],
    overrides: Partial<ReadConnectionFileOptions> = {},
): Promise<void> {
    const attempt = readConnectionFile(filePath, options(overrides));
    const error = await attempt.then(
        () => {
            throw new Error("readConnectionFile unexpectedly succeeded");
        },
        (thrown: unknown) => thrown,
    );
    expect(error).toBeInstanceOf(ConnectionFileError);
    expect((error as ConnectionFileError).code).toBe(code);
}

async function writeInvalid(
    json: Record<string, unknown>,
    code: ConnectionFileError["code"],
): Promise<void> {
    const filePath = freshPath("invalid.json");
    await writePrivateFile(filePath, JSON.stringify(json));
    await expectFailure(filePath, code);
}

describe("direct-file snapshot", () => {
    test("accepts a valid owner-only file and returns an immutable snapshot", async () => {
        const filePath = freshPath("valid.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        const snapshot = await readConnectionFile(filePath, options());
        expect(snapshot.setupSocket).toBe("/tmp/eidnara-host.sock");
        expect(Array.from(snapshot.key)).toEqual(KEY);
        expect(Array.from(snapshot.daemonId)).toEqual(DAEMON_ID);
        expect(snapshot.pid).toBe(4_242);
        expect(snapshot.daemonVer).toBe("eidnara-host/0.1.0");
        expect(Object.isFrozen(snapshot)).toBe(true);
    });

    test("ignores fields outside the shape so a stale daemon's file is refused by its proofs", async () => {
        const filePath = freshPath("extra-fields.json");
        await writePrivateFile(filePath, JSON.stringify(validJson({ schema: 2, former_field: 4 })));
        const snapshot = await readConnectionFile(filePath, options());
        expect(snapshot.setupSocket).toBe("/tmp/eidnara-host.sock");
        expect(Array.from(snapshot.key)).toEqual(KEY);
        expect(snapshot.daemonVer).toBe("eidnara-host/0.1.0");
    });

    test("accepts a whitespace-padded file of exactly 65,536 bytes and rejects 65,537 as oversize", async () => {
        const padded = freshPath("padded.json");
        const body = JSON.stringify(validJson()).padEnd(MAX_CONNECTION_FILE_LEN, " ");
        expect(body.length).toBe(65_536);
        await writePrivateFile(padded, body);
        const snapshot = await readConnectionFile(padded, options());
        expect(snapshot.setupSocket).toBe("/tmp/eidnara-host.sock");

        // One byte over is classified as oversize, not as a JSON failure.
        const oversize = freshPath("oversize.json");
        await writePrivateFile(oversize, `${body} `);
        await expectFailure(oversize, "oversize");
    });

    test("rejects a directory", async () => {
        const dirPath = freshPath("a-directory");
        await mkdir(dirPath, { mode: 0o700 });
        await expectFailure(dirPath, "not_regular_file");
    });

    test("rejects a FIFO without hanging", async () => {
        const fifoPath = freshPath("a-fifo");
        const created = await execFileAsync("mkfifo", ["-m", "600", fifoPath]).then(
            () => true,
            () => false,
        );
        if (!created) return;
        await expectFailure(fifoPath, "not_regular_file");
    });

    test("rejects a symlink at the connection-file path", async () => {
        const target = freshPath("link-target.json");
        await writePrivateFile(target, JSON.stringify(validJson()));
        const linkPath = freshPath("untrusted-link.json");
        await symlink(target, linkPath);
        await expectFailure(linkPath, "not_regular_file");
    });

    test("rejects any group or other permission bit", async () => {
        for (const mode of [0o644, 0o640, 0o604, 0o601]) {
            const filePath = freshPath(`mode-${mode.toString(8)}.json`);
            await writeFile(filePath, JSON.stringify(validJson()), { mode });
            await expectFailure(filePath, "insecure_permissions");
        }
    });

    test("rejects a parent directory with any group or other permission bit", async () => {
        // A directory another user can write lets that user rename over the canonical name.
        for (const mode of [0o770, 0o750, 0o705, 0o701]) {
            const dirPath = freshPath(`dir-mode-${mode.toString(8)}`);
            await mkdir(dirPath, { mode: 0o700 });
            await chmod(dirPath, mode);
            const filePath = path.join(dirPath, "connection.json");
            await writePrivateFile(filePath, JSON.stringify(validJson()));
            await expectFailure(filePath, "insecure_permissions");
        }
    });

    test("rejects a symlink as the parent directory", async () => {
        const realDir = freshPath("real-run-dir");
        await mkdir(realDir, { mode: 0o700 });
        await writePrivateFile(path.join(realDir, "connection.json"), JSON.stringify(validJson()));
        const linkDir = freshPath("linked-run-dir");
        await symlink(realDir, linkDir);
        await expectFailure(path.join(linkDir, "connection.json"), "not_directory");
    });

    test("rejects a group- or other-writable ancestor above the parent", async () => {
        // An ancestor writable by another user lets that user rename a whole subtree into place.
        for (const mode of [0o777, 0o757, 0o722, 0o702]) {
            const grandparent = freshPath(`loose-ancestor-${mode.toString(8)}`);
            const dirPath = path.join(grandparent, "run");
            await mkdir(dirPath, { recursive: true, mode: 0o700 });
            const filePath = path.join(dirPath, "connection.json");
            await writePrivateFile(filePath, JSON.stringify(validJson()));
            await chmod(grandparent, mode);
            await expectFailure(filePath, "insecure_permissions");
        }
    });

    test("accepts a group-writable directory above the file in the user's private group alone, and none that the product makes", async () => {
        const dataRoot = freshPath("group-writable-root");
        const made = path.join(dataRoot, "eidnara");
        await mkdir(path.join(made, "run"), { recursive: true, mode: 0o700 });
        const filePath = path.join(made, "run", "connection.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        const elsewhere = path.join(dataRoot, "elsewhere");
        await mkdir(elsewhere, { mode: 0o700 });
        const otherFile = path.join(elsewhere, "connection.json");
        await writePrivateFile(otherFile, JSON.stringify(validJson()));
        await chmod(dataRoot, 0o775);
        // The ids of the account that runs the test decide which answer is right.
        const uid = process.geteuid?.();
        const { gid } = await stat(dataRoot);
        const privateGroup =
            uid !== 0 && uid !== 65_534 && uid === gid && uid === process.getegid?.();
        for (const file of [filePath, otherFile]) {
            if (privateGroup) expect((await readConnectionFile(file, options())).pid).toBe(4_242);
            else await expectFailure(file, "insecure_permissions");
        }
        await chmod(dataRoot, 0o700);
        await chmod(made, 0o775);
        await expectFailure(filePath, "insecure_permissions");
        await chmod(elsewhere, 0o770);
        await expectFailure(otherFile, "insecure_permissions");
    });

    test("accepts a world-writable sticky ancestor and a group-readable ancestor", async () => {
        // A sticky directory restricts renames to the entry owner, directory owner, or root, so it cannot be used to swap the subtree.
        // Read or search bits for others on an ancestor grant no rename ability.
        for (const mode of ["1777", "755", "750", "705"]) {
            const grandparent = freshPath(`safe-ancestor-${mode}`);
            const dirPath = path.join(grandparent, "run");
            await mkdir(dirPath, { recursive: true, mode: 0o700 });
            const filePath = path.join(dirPath, "connection.json");
            await writePrivateFile(filePath, JSON.stringify(validJson()));
            // Bun's `fs.chmod` masks the mode to `0o777` and drops the sticky bit; chmod(1) sets it.
            await execFileAsync("chmod", [mode, grandparent]);
            const snapshot = await readConnectionFile(filePath, options());
            expect(snapshot.pid).toBe(4_242);
        }
    });

    test("rejects a symlinked ancestor above the parent", async () => {
        const realGrandparent = freshPath("real-ancestor");
        const realDir = path.join(realGrandparent, "run");
        await mkdir(realDir, { recursive: true, mode: 0o700 });
        await writePrivateFile(path.join(realDir, "connection.json"), JSON.stringify(validJson()));
        const linkGrandparent = freshPath("linked-ancestor");
        await symlink(realGrandparent, linkGrandparent);
        await expectFailure(path.join(linkGrandparent, "run", "connection.json"), "not_directory");
    });

    test("rejects an ancestor owned by neither the current user nor root", async () => {
        // Only the temp-dir chain is user-owned; root-owned ancestors such as `/` remain acceptable under the injected uid.
        const dirPath = freshPath("foreign-ancestor");
        await mkdir(path.join(dirPath, "run"), { recursive: true, mode: 0o700 });
        const filePath = path.join(dirPath, "run", "connection.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        const uid = (process.getuid?.() ?? 0) + 1;
        await expectFailure(filePath, "foreign_owner", { uid });
    });

    describe("the door of a daemon under another user", () => {
        // The reader is another user than the one who owns what the test makes. What a machine of two users has above
        // the door is laid over what `lstat` finds there.
        const daemon = process.getuid?.() ?? 0;
        const reader = { uid: daemon + 1 };
        const zeros = Array.from({ length: 32 }, () => 0);
        const S_IFDIR = 0o40000;
        let above: string;
        let door: string;
        let filePath: string;
        let owners: Map<string, { uid: number; mode: number }>;
        let spy: { mockRestore(): void };
        beforeEach(async () => {
            above = freshPath("run");
            door = path.join(above, "door");
            filePath = path.join(door, "connection.json");
            await mkdir(door, { recursive: true });
            await chmod(door, 0o755);
            await writeFile(filePath, JSON.stringify({ ...validJson(), key: zeros }));
            await chmod(filePath, 0o644);
            owners = new Map();
            for (let at = above; ; at = path.dirname(at)) {
                owners.set(at, { uid: 0, mode: 0o755 });
                if (at === path.dirname(at)) break;
            }
            const lstat = fsPromises.lstat;
            spy = spyOn(fsPromises, "lstat").mockImplementation((async (
                name: string,
                how: { bigint: true },
            ) => {
                const stat = await lstat(name, how);
                const owner = owners.get(name);
                if (owner) {
                    stat.uid = BigInt(owner.uid);
                    stat.gid = BigInt(owner.uid);
                    stat.mode = BigInt(S_IFDIR | owner.mode);
                }
                return stat;
            }) as unknown as typeof fsPromises.lstat);
        });
        afterEach(() => spy.mockRestore());

        test("is read where it holds no key, with the user who has to serve its socket", async () => {
            const snapshot = await readConnectionFile(filePath, options(reader));
            expect([...snapshot.key]).toEqual(zeros);
            expect(snapshot.hostUid).toBe(daemon);
        });

        test("is refused with a key that everyone can read", async () => {
            const key = zeros.with(31, 1);
            await writeFile(filePath, JSON.stringify({ ...validJson(), key }));
            await expectFailure(filePath, "invalid_key", reader);
        });

        test("is refused where others can change the file or the directory", async () => {
            for (const mode of [0o664, 0o646]) {
                await chmod(filePath, mode);
                await expectFailure(filePath, "insecure_permissions", reader);
            }
            await chmod(filePath, 0o644);
            for (const mode of [0o775, 0o757]) {
                await chmod(door, mode);
                await expectFailure(filePath, "foreign_owner", reader);
            }
        });

        test("is refused where the file is of a third user", async () => {
            owners.set(door, { uid: daemon + 2, mode: 0o755 });
            await expectFailure(filePath, "foreign_owner", reader);
        });

        test("is refused where its user is one whom the namespace does not map", async () => {
            owners.set(door, { uid: 65_534, mode: 0o755 });
            // The file is refused as well, so the words tell that the directory was.
            const read = readConnectionFile(filePath, options(reader));
            await expect(read).rejects.toThrow("no door of a daemon");
        });

        test("is refused below a directory where others can make or change a name", async () => {
            // In the sticky one, as `/tmp` is, nobody can change the door, and anybody can have made it.
            for (const owner of [
                { uid: 0, mode: 0o1777 },
                { uid: 0, mode: 0o775 },
                { uid: daemon + 2, mode: 0o755 },
            ]) {
                owners.set(above, owner);
                const code = owner.mode === 0o775 ? "insecure_permissions" : "foreign_owner";
                await expectFailure(filePath, code, reader);
            }
            owners.set(above, { uid: 0, mode: 0o755 });
            await readConnectionFile(filePath, options(reader));
        });

        test("is refused to the user who owns it, whose own file is private", async () => {
            await expectFailure(filePath, "insecure_permissions");
        });
    });

    test("an absolute connection pathname has no parent component", async () => {
        const dir = freshPath("parent-spelling-\uFFFD");
        await mkdir(path.join(dir, "inside"), { recursive: true, mode: 0o700 });
        const file = path.join(dir, "connection.json");
        await writePrivateFile(file, JSON.stringify(validJson()));
        let opens = 0;
        const afterOpen = () => {
            opens++;
        };
        await expectFailure(`${dir}/inside/../connection.json`, "data_dir_insecure", { afterOpen });
        expect(opens).toBe(0);
        expect((await readConnectionFile(file, options({ afterOpen }))).pid).toBe(4_242);
        expect(opens).toBe(1);
    });

    test("a relative connection path rejects a parent component before discovery", async () => {
        const dir = await mkdtemp(path.join(process.cwd(), "eidnara-relative-run-"));
        try {
            const file = path.join(dir, "connection.json");
            await writePrivateFile(file, JSON.stringify(validJson()));
            await symlink(dir, path.join(dir, "link"));
            const relative = path.relative(process.cwd(), dir);
            const input = `${relative}/link/../connection.json`;
            let opens = 0;
            const afterOpen = () => {
                opens++;
            };
            expect(lstatConnectionPublication(input)).toBeNull();
            await expectFailure(input, "data_dir_insecure", { afterOpen });
            expect(opens).toBe(0);

            const admitted = path.relative(process.cwd(), file);
            expect(lstatConnectionPublication(admitted)?.isFile()).toBe(true);
            const snapshot = await readConnectionFile(admitted, options({ afterOpen }));
            expect(snapshot.pid).toBe(4_242);
            expect(opens).toBe(1);
        } finally {
            await rm(dir, { recursive: true, force: true });
        }
    });

    test("fails closed without a restart when the mode is relaxed after the read", async () => {
        // A mode of 0644 after the read means the key bytes were exposed while the snapshot held them.
        const filePath = freshPath("relaxed-after-read.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        let attempts = 0;
        const afterRead = async (): Promise<void> => {
            attempts += 1;
            await chmod(filePath, 0o644);
        };
        await expectFailure(filePath, "insecure_permissions", { afterRead });
        expect(attempts).toBe(1);
    });

    test("restarts once after an in-place rewrite during the read and returns the rewritten content", async () => {
        // An in-place rewrite keeps the inode, so identity alone would accept a torn or superseded snapshot.
        // The post-read descriptor stat must see the same size, mtime, and ctime as the pre-read stat.
        const filePath = freshPath("rewritten-in-place.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        let attempts = 0;
        const afterRead = async (): Promise<void> => {
            attempts += 1;
            if (attempts > 1) return;
            await writePrivateFile(
                filePath,
                JSON.stringify(validJson({ setup_socket: "/tmp/eidnara-host-rewritten.sock" })),
            );
        };
        const snapshot = await readConnectionFile(filePath, options({ afterRead }));
        expect(attempts).toBe(2);
        expect(snapshot.setupSocket).toBe("/tmp/eidnara-host-rewritten.sock");
    });

    test("fails closed on a second in-place rewrite", async () => {
        const filePath = freshPath("rewritten-twice.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        let attempts = 0;
        const afterRead = async (): Promise<void> => {
            attempts += 1;
            // Each rewrite changes the byte length so the size comparison detects it even within one timestamp tick.
            await writePrivateFile(
                filePath,
                JSON.stringify(
                    validJson({ setup_socket: `/tmp/eidnara-host-${"x".repeat(attempts)}.sock` }),
                ),
            );
        };
        await expectFailure(filePath, "replaced_during_read", { afterRead });
        expect(attempts).toBe(2);
    });

    test("fails closed when the directory entry is renamed over after the read", async () => {
        // The descriptor still names the original inode, so only the entry `lstat` can detect the swap.
        const filePath = freshPath("swapped-after-read.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        const afterRead = async (): Promise<void> => {
            const replacement = freshPath("replacement-after-read.json");
            await writePrivateFile(replacement, JSON.stringify(validJson()));
            await rename(replacement, filePath);
        };
        await expectFailure(filePath, "replaced_during_read", { afterRead });
    });

    test("rejects a connection file that has a second hard link", async () => {
        // `nlink` detects aliases that `dev` and `ino` cannot.
        const filePath = freshPath("linked.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        await link(filePath, freshPath("linked-alias.json"));
        await expectFailure(filePath, "multiply_linked");
    });

    test("fails closed without a restart when a hard link appears after the read", async () => {
        const filePath = freshPath("linked-after-read.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        let attempts = 0;
        const afterRead = async (): Promise<void> => {
            attempts += 1;
            await link(filePath, freshPath("linked-after-read-alias.json"));
        };
        await expectFailure(filePath, "multiply_linked", { afterRead });
        expect(attempts).toBe(1);
    });

    test("permits exactly one restart after an atomic replacement", async () => {
        const filePath = freshPath("replaced-once.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        let attempts = 0;
        const afterOpen = async (): Promise<void> => {
            attempts += 1;
            if (attempts > 1) return;
            const replacement = freshPath("replacement.json");
            await writePrivateFile(
                replacement,
                JSON.stringify(validJson({ setup_socket: "/tmp/eidnara-host-replacement.sock" })),
            );
            await rename(replacement, filePath);
        };
        const snapshot = await readConnectionFile(filePath, options({ afterOpen }));
        expect(attempts).toBe(2);
        expect(snapshot.setupSocket).toBe("/tmp/eidnara-host-replacement.sock");
    });

    test("fails closed on a second replacement", async () => {
        const filePath = freshPath("replaced-twice.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        const afterOpen = async (): Promise<void> => {
            const replacement = freshPath("replacement.json");
            await writePrivateFile(replacement, JSON.stringify(validJson()));
            await rename(replacement, filePath);
        };
        await expectFailure(filePath, "replaced_during_read", { afterOpen });
    });

    test("classifies a missing file as not_found discovery churn", async () => {
        // ENOENT must map to a retryable `ConnectionFileError` so recovery continues during republication.
        // The retry allowlist must include ENOENT so recovery does not stop during republication.
        // The daemon can unlink its published file before the replacement lands.
        await expectFailure(freshPath("absent.json"), "not_found");
    });

    test("classifies a regular file as the parent or an ancestor as not_directory, not churn", async () => {
        const filePath = freshPath("not-a-dir.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        // `not_directory` is permanent and stops recovery instead of retrying until the deadline.
        await expectFailure(path.join(filePath, "child.json"), "not_directory");
        await expectFailure(path.join(filePath, "sub", "child.json"), "not_directory");
    });

    test("classifies a permanent stat failure as stat_failed, not churn", async () => {
        // When `process.getuid?.() === 0`, root bypasses directory search permission, so this test cannot exercise EACCES.
        if (process.getuid?.() === 0) return;
        const dirPath = freshPath("unsearchable-run-dir");
        await mkdir(dirPath, { mode: 0o700 });
        const filePath = path.join(dirPath, "connection.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        // The parent passes the owner-only check, then the file `lstat` fails with EACCES.
        // EACCES is permanent and stops recovery instead of retrying until the deadline.
        await chmod(dirPath, 0o600);
        try {
            await expectFailure(filePath, "stat_failed");
        } finally {
            await chmod(dirPath, 0o700);
        }
    });

    test("classifies a permanent open failure as open_failed, not churn", async () => {
        // When `process.getuid?.() === 0`, root can open mode-000 files, so this test cannot exercise EACCES.
        if (process.getuid?.() === 0) return;
        const filePath = freshPath("unreadable.json");
        await writeFile(filePath, JSON.stringify(validJson()), { mode: 0o000 });
        // The pre-open `lstat` succeeds, then `open(2)` fails with EACCES.
        // EACCES is permanent evidence outside the retryable churn classes.
        await expectFailure(filePath, "open_failed");
    });

    test("classifies an unlink during the snapshot as discovery churn", async () => {
        const filePath = freshPath("unlinked-mid-read.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        const afterOpen = async (): Promise<void> => {
            await rm(filePath, { force: true });
        };
        // After removal, the post-read `stat` reports `replaced_during_read`.
        // The one-restart rule retries `replaced_during_read`.
        // The restart's initial `stat` reports `not_found` while the file remains absent.
        // `replaced_during_read` and `not_found` are retryable churn codes.
        await expectFailure(filePath, "not_found", { afterOpen });
    });

    test("fails closed on win32 before any filesystem work", async () => {
        await expectFailure(path.join(tmpDir, "never-touched.json"), "unsupported_platform", {
            platform: "win32",
        });
    });

    test("fails closed on an already-expired deadline", async () => {
        const filePath = freshPath("deadline.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        await expectFailure(filePath, "deadline_expired", {
            deadline: Deadline.start(0, () => 0),
        });
    });

    test("does not accept bytes when the deadline expires after the read completes", async () => {
        // The bytes are fully read and valid; only the clock has moved past the deadline.
        const filePath = freshPath("deadline-after-read.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        let now = 0;
        let attempts = 0;
        const afterRead = (): void => {
            attempts += 1;
            now = 10_000;
        };
        await expectFailure(filePath, "deadline_expired", {
            deadline: Deadline.start(1_000, () => now),
            afterRead,
        });
        expect(attempts).toBe(1);
    });

    test("rechecks the deadline before every ancestor lstat", async () => {
        // A clock that advances one unit per read expires the deadline partway through the ancestor walk.
        // Without a check per component the walk would `lstat` all eight ancestors and the file before the next check.
        const dirPath = freshPath("deep-a/deep-b/deep-c/deep-d/run");
        await mkdir(dirPath, { recursive: true, mode: 0o700 });
        const filePath = path.join(dirPath, "connection.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        let ticks = 0;
        const clock = (): number => ticks++;
        // `Deadline.start` consumes tick 0; the third `isExpired` read returns 3 and expires the deadline.
        const deadline = Deadline.start(3, clock);
        const lstatSpy = spyOn(fsPromises, "lstat");
        let opened = false;
        let lstatCalls = -1;
        try {
            await expectFailure(filePath, "deadline_expired", {
                deadline,
                afterOpen: () => {
                    opened = true;
                },
            });
            lstatCalls = lstatSpy.mock.calls.length;
        } finally {
            lstatSpy.mockRestore();
        }
        expect(opened).toBe(false);
        // Two ancestors (`/` and `/tmp`-equivalent) pass their check before the third check expires.
        expect(lstatCalls).toBe(2);
    });

    test("translates descriptor read and stat failures into read_failed and stat_failed", async () => {
        const filePath = freshPath("descriptor-eio.json");
        await writePrivateFile(filePath, JSON.stringify(validJson()));
        const probe = await open(filePath, "r");
        const proto = Object.getPrototypeOf(probe) as {
            read: FileHandle["read"];
            stat: () => Promise<unknown>;
        };
        await probe.close();

        const failures = [
            { method: "read", code: "read_failed" },
            { method: "stat", code: "stat_failed" },
        ] as const;
        for (const { method, code } of failures) {
            const eio = Object.assign(new Error(`EIO: i/o error, ${method}`), { code: "EIO" });
            const spy = spyOn(proto, method).mockImplementationOnce(() => Promise.reject(eio));
            try {
                const error = await readConnectionFile(filePath, options()).then(
                    () => {
                        throw new Error("readConnectionFile unexpectedly succeeded");
                    },
                    (thrown: unknown) => thrown as ConnectionFileError,
                );
                expect(error).toBeInstanceOf(ConnectionFileError);
                expect(error.code).toBe(code);
                expect(error.cause).toBe(eio);
            } finally {
                spy.mockRestore();
            }
        }
    });
});

describe("snapshot JSON validation", () => {
    test("rejects invalid UTF-8 bytes", async () => {
        const filePath = freshPath("bad-utf8.json");
        await writePrivateFile(filePath, Uint8Array.from([0x7b, 0xff, 0xfe, 0x7d]));
        await expectFailure(filePath, "invalid_utf8");
    });

    test("rejects malformed JSON and non-object roots", async () => {
        const badJson = freshPath("not-json.json");
        await writePrivateFile(badJson, "{nope");
        await expectFailure(badJson, "invalid_json");
        const arrayRoot = freshPath("array-root.json");
        await writePrivateFile(arrayRoot, "[1,2,3]");
        await expectFailure(arrayRoot, "invalid_json");
    });

    test("an invalid_json failure retains no parse error that could quote key bytes", async () => {
        // V8's SyntaxError message quotes the source text around the fault, so a malformed
        // publication with an intact key array would carry key bytes through `cause`.
        const filePath = freshPath("malformed-with-key.json");
        const malformed = JSON.stringify(validJson()).replace('],"daemon_id"', ',],"daemon_id"');
        await writePrivateFile(filePath, malformed);
        const error = await readConnectionFile(filePath, options()).then(
            () => {
                throw new Error("readConnectionFile unexpectedly succeeded");
            },
            (thrown: unknown) => thrown as ConnectionFileError,
        );
        expect(error).toBeInstanceOf(ConnectionFileError);
        expect(error.code).toBe("invalid_json");
        expect(error.cause).toBeUndefined();
        expect(error.message).not.toContain(String(KEY[KEY.length - 1]));
    });

    test("rejects missing, relative, and non-string setup socket paths", async () => {
        const absent = validJson();
        delete absent.setup_socket;
        await writeInvalid(absent, "invalid_setup_socket");
        await writeInvalid(validJson({ setup_socket: "relative.sock" }), "invalid_setup_socket");
        await writeInvalid(validJson({ setup_socket: "" }), "invalid_setup_socket");
        await writeInvalid(validJson({ setup_socket: 43123 }), "invalid_setup_socket");
    });

    test("rejects key and daemon_id byte-array violations", async () => {
        await writeInvalid(validJson({ key: KEY.slice(0, 31) }), "invalid_key");
        await writeInvalid(validJson({ key: [...KEY, 0] }), "invalid_key");
        await writeInvalid(validJson({ key: [1.5, ...KEY.slice(1)] }), "invalid_key");
        await writeInvalid(validJson({ key: [-1, ...KEY.slice(1)] }), "invalid_key");
        await writeInvalid(validJson({ key: [256, ...KEY.slice(1)] }), "invalid_key");
        await writeInvalid(validJson({ key: [null, ...KEY.slice(1)] }), "invalid_key");
        await writeInvalid(validJson({ key: "not-an-array" }), "invalid_key");
        await writeInvalid(validJson({ daemon_id: DAEMON_ID.slice(0, 15) }), "invalid_daemon_id");
        await writeInvalid(
            validJson({ daemon_id: [256, ...DAEMON_ID.slice(1)] }),
            "invalid_daemon_id",
        );
    });

    test("rejects an unsafe or missing pid", async () => {
        await writeInvalid(validJson({ pid: 2 ** 53 }), "invalid_pid");
        await writeInvalid(validJson({ pid: "4242" }), "invalid_pid");
        await writeInvalid(validJson({ pid: 0 }), "invalid_pid");
        await writeInvalid(validJson({ pid: -1 }), "invalid_pid");
        const noPid = validJson();
        delete noPid.pid;
        await writeInvalid(noPid, "invalid_pid");
    });

    test("rejects an empty or missing daemon_ver", async () => {
        await writeInvalid(validJson({ daemon_ver: "" }), "invalid_daemon_ver");
        await writeInvalid(validJson({ daemon_ver: 7 }), "invalid_daemon_ver");
    });
});

describe("toExactByteArray", () => {
    test("accepts an exact-length dense integer array", () => {
        const bytes = toExactByteArray([0, 128, 255], 3);
        expect(bytes).not.toBeNull();
        expect(Array.from(bytes as Uint8Array)).toEqual([0, 128, 255]);
    });

    test("rejects sparse arrays, wrong lengths, and non-byte elements", () => {
        const sparse = new Array(3);
        sparse[0] = 1;
        sparse[2] = 2;
        expect(toExactByteArray(sparse, 3)).toBeNull();
        expect(toExactByteArray(new Array(32), 32)).toBeNull();
        expect(toExactByteArray([1, 2], 3)).toBeNull();
        expect(toExactByteArray([1, 2, 3, 4], 3)).toBeNull();
        expect(toExactByteArray([1.5, 0, 0], 3)).toBeNull();
        expect(toExactByteArray([-1, 0, 0], 3)).toBeNull();
        expect(toExactByteArray([256, 0, 0], 3)).toBeNull();
        expect(toExactByteArray([null, 0, 0], 3)).toBeNull();
        expect(toExactByteArray(["1", 0, 0], 3)).toBeNull();
        expect(toExactByteArray("123", 3)).toBeNull();
    });
});
