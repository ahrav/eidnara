import { type NamedPerson, shownPersonName } from "../shared/named-person";
import { readRegularFileSync } from "../shared/regular-file";
import {
    fileUnderOwnHome,
    MAX_CONFIG_TIER_BYTES,
    resolveEidnaraUserConfigPath,
} from "./config-paths";
import { checkNesting } from "./fold-authority";
import type { LoadOutcome } from "./load-outcome";
import { PROJECT_PRINCIPAL_IGNORED } from "./project-security";
import { type ConfigKeySource, parseWrittenConfig, shownFilePath } from "./schema/eidnara";

/** A name that has the form of a token: `${NAME}` or `%NAME%` anywhere in it, `$NAME` at its start, `<name>` as the whole of it, or `{env…}` and `{file…}` in a spelling that no loader replaces. */
const TOKEN_FORM = /^\$|\$\{|%[A-Za-z_][A-Za-z0-9_]*%|^<[^<>@]*>$|\{\s*(?:env|file)\b/i;

/**
 * Whether the file at `path`, of which no setting is taken, holds a `principal` at its top; also `false` where it cannot be read or
 * parsed, or is itself a symbolic link, whose target can be on a disk that does not answer. A link at a directory above it is
 * followed, as on the way to the file that is read.
 */
function writesName(path: string): boolean {
    try {
        const text = readRegularFileSync(path, MAX_CONFIG_TIER_BYTES, { noFollow: true });
        checkNesting(text);
        return parseWrittenConfig(text)?.principal !== undefined;
    } catch {
        return false;
    }
}

/**
 * Puts what a person has to know of a name that stands where Eidnara reads none, or that is in force as a token which
 * nothing replaced, first in `warnings`, a loader's whole list, and gives the same sentences without their prefix. The one on
 * a project's file and the one on the user's pair take the place of the loader's own line, which is found by its whole text.
 * With no name in force at most two more files are read, each up to the bound of a tier. No sentence holds a name out of a
 * file that is not read: the file can be another person's. `user` is the user's file as the loader read it. Where its load
 * failed (`outcome`), for whatever cause, or the file is no JSON object as it is written, so that memory is off, another line
 * says so: no sentence then, since hers would name a wrong cause.
 */
export function takeNameWarnings(
    warnings: string[],
    person: NamedPerson | undefined,
    projectPath: string | undefined,
    user: (ConfigKeySource & { unreadBeside?: string; outcome: LoadOutcome }) | null | undefined,
): string[] {
    const told: string[] = [];
    const tell = (tier: "user" | "project", sentence: string, standing = ""): void => {
        const at = warnings.indexOf(standing);
        if (at >= 0) warnings.splice(at, 1);
        warnings.splice(told.length, 0, `[${tier} config] ${sentence}`);
        told.push(sentence);
    };
    const written = () => user && parseWrittenConfig(user.writtenText);
    if (person !== undefined) {
        if (TOKEN_FORM.test(person.name) && written()?.principal === person.name)
            tell(
                "user",
                `The name in force is "${shownPersonName(person)}", as it is written in ${shownFilePath(person.file)}: nothing in it was replaced. Everyone who writes the same is one person to Eidnara, and each is given what the other states. To read a name from the environment, write {env:NAME}.`,
            );
        return told;
    }
    if (user && (user.outcome.startsWith("project-file-") || !written())) return told;
    const place = user?.path ?? resolveEidnaraUserConfigPath();
    const shownPlace = place ? shownFilePath(place) : "$XDG_CONFIG_HOME/eidnara/eidnara.jsonc";
    const unread = (file: string): string =>
        `${shownFilePath(file)} writes a "principal", and Eidnara does not read a name there. No name is in force: what Eidnara keeps of what you state is kept for the project, and any of its sessions can be given it. Write the name into ${shownPlace}, then start Pi or OpenCode again.`;
    const ignored = `[project config] ${PROJECT_PRINCIPAL_IGNORED}`;
    if (projectPath && warnings.includes(ignored)) tell("project", unread(projectPath), ignored);
    const beside = user?.unreadBeside && user.path.slice(0, -1);
    if (beside && writesName(beside))
        tell("user", unread(beside), `[user config] ${user.unreadBeside}`);
    // A file at the same path is the one that is read. Where the file that is read is a link to this one, or a second name of
    // it, this one is read once more here, and has no name either: one that it had would be in force.
    const own = fileUnderOwnHome();
    if (own && own !== place && writesName(own)) tell("user", unread(own));
    return told;
}
