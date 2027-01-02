/** The memory of a folder that was a project by itself until a `.git` came to stand above it, for a session there. */

import { isAbsolute, join } from "node:path";
import { resolveEidnaraUserConfigPath } from "../config/config-paths";
import { shownFilePath } from "../config/schema/eidnara";
import { physicalIdentityPath } from "../features/context/project-identity";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { isAvailable, type KernelClient, type KernelClientResolver } from "./kernel-client";
import { memoryRoots } from "./memory-project";

/** The session's directory, and the root of the checkout that holds it. */
type Folder = { directory: string; projectRoot: string };

/** The real path of the folder; `undefined` for the root itself. */
function below({ directory, projectRoot }: Folder): string | undefined {
    const { session, checkout } = memoryRoots(directory, projectRoot);
    return checkout && session.startsWith(join(checkout, "/")) ? session : undefined;
}

/** Whether `named`, the user's `memory.beside_checkout`, holds the folder with the real path `folder`. */
export const isNamed = (folder: string, named: readonly string[] = []) =>
    named.some((path) => isAbsolute(path) && (physicalIdentityPath(path) ?? path) === folder);

/** The client of the folder's own memory where the user names the folder; `project` is that of the checkout's. */
export function folderClient(
    resolve: KernelClientResolver,
    { sessionId, ...place }: Folder & { sessionId: string },
    project = resolve({ sessionId, projectRoot: place.projectRoot }),
): KernelClient | undefined {
    const projectRoot = below(place);
    const isGiven = projectRoot && isNamed(projectRoot, project.besideCheckout);
    return isGiven ? resolve({ sessionId, projectRoot }) : undefined;
}

/** The client that reaches the memories that `asked` names: the folder's where one of them stands there, and else the project's. */
export async function clientOf(
    resolve: KernelClientResolver,
    place: Folder & { sessionId: string },
    asked: { objectId?: string; objectIds?: readonly string[] },
    signal?: AbortSignal,
): Promise<KernelClient> {
    const objectIds = [asked.objectId ?? [], asked.objectIds ?? []].flat();
    const project = resolve({ sessionId: place.sessionId, projectRoot: place.projectRoot });
    const folder = objectIds.length > 0 ? folderClient(resolve, place, project) : undefined;
    const found = await folder?.chainEnds({ objectIds, signal });
    return folder && found && isAvailable(found) && found.ends.size > 0 ? folder : project;
}

/** What a session is told of its folder's own memories. The daemon is asked for their number alone, on a route apart. */
export async function folderMemoryNotice(
    client: Pick<RustModeModuleClient, "call" | "forgetRoute">,
    place: Folder,
    named?: readonly string[],
): Promise<string | undefined> {
    const [sessionId, projectRoot] = ["folder-memory-notice", below(place)];
    if (projectRoot === undefined) return undefined;
    const method = "kernel.project.show";
    const body = { method, session_id: sessionId, project_root: projectRoot };
    const call = { sessionId, projectRoot, method, body, timeoutMs: 5_000 } as const;
    const answer = (await client.call(call)) as { result?: object };
    await client.forgetRoute?.(sessionId, projectRoot);
    if (!Object(answer.result ?? answer).memories) return undefined;
    if (isNamed(projectRoot, named))
        return "What Eidnara keeps for this folder alone is given beside the checkout's memory.";
    const file = shownFilePath(resolveEidnaraUserConfigPath() ?? "your own settings file");
    return `Eidnara also keeps memories from before for this folder alone, and this session is not given them. To have them back, put an empty .git in this folder, or add the folder to memory.beside_checkout in ${file}.`;
}
