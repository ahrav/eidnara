import { personTerm } from "../shared/kernel-client/person-scope";
import { fakeProjectScopeId } from "../shared/kernel-client-testing/fake-kernel";
import type { NamedPerson } from "../shared/named-person";

export const ALICE: NamedPerson = {
    name: "alice",
    file: "/home/alice/.config/eidnara/eidnara.jsonc",
    readAtMs: new Date(2026, 11, 28, 20, 40).getTime(),
};

/** The line of each status for a route that names {@link ALICE}, its blanks as {@link evenBlanks} leaves them. */
export const ALICE_LINE =
    "Name: alice (from /home/alice/.config/eidnara/eidnara.jsonc, read at Dec 28, 2026, 8:40 PM)";

/** What each status of OpenCode says behind the line of the session's name, where its memory commands read under `shown`, or under none. */
export const memoryReadsAs = (shown?: string): string =>
    shown === undefined
        ? "The memory commands of this session read under no name; restart the OpenCode server so that the session has one name."
        : `The memory commands of this session read as "${shown}"; restart the OpenCode server so that the session has one name.`;

/** The time holds a narrow blank ahead of its "PM". */
export const evenBlanks = (text: string): string => text.replaceAll("\u202f", " ");

/** The scope id of a row that the person `name` alone reads, as the daemon keeps one. */
export const personScopeId = (projectRoot: string, name: string): string =>
    `${fakeProjectScopeId(projectRoot)}:${personTerm(name)}`;

/** The scope id of a row that alice alone reads. The `entity` value is that of the worked example in Section 7.2 of `docs/host-wire-protocol.md`. */
export const aliceScopeId = (projectRoot: string): string =>
    `${fakeProjectScopeId(projectRoot)}:principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5`;

/** What stands behind {@link ALICE_REACH} under an applied mark that took the rule out. */
export const ALICE_BACK =
    "This mark does not hold the rule back in a session that names a person: captured there again, it is kept under that session's name, and sessions of another name, or of none, stay without it.";

/** What a mark says of a memory of the project in a session that names {@link ALICE}. */
export const ALICE_REACH =
    'This memory is kept for the project and not under the name "alice": a mark on it holds for every session of this project, whatever name it has.';
