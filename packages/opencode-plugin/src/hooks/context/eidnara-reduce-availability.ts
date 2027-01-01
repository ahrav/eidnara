import type { PluginContext } from "../../plugin/types";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { sha256Hex } from "../../shared/kernel-client";
import { sessionLog } from "../../shared/logger";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import { refreshOpenCodeDbPresence, withReadOnlySessionDb } from "./read-session-db";

/**
 *
 * A session's explicit tools map can exclude a globally registered tool.
 * A tools map such as `{"*": false, read: true}` excludes tools not explicitly enabled.
 * Guidance and synthetic calls must not target tools excluded by the session's tools map.
 *
 * The bounded cache retains each tool's first-user-message verdict until eviction.
 * A changing verdict would change provider-visible bytes every turn.
 *
 * The resolver keeps the `eidnara_reduce` verdict frozen when live permissions deny the tool because the verdict gates guidance and the system-prompt hash.
 * Changing the eidnara_reduce verdict mid-session would invalidate the provider prefix even though permission changes do not alter the prompt.
 * Todowrite permission freshness is independent of the frozen tools map.
 *
 * When the tools map is absent, does not deny the wildcard, or the OpenCode DB is unreadable, availability defaults to true.
 * Under a configuration that takes `eidnara_reduce` from every agent, the tool is absent unless the tools map allows it,
 * and that map is read there as OpenCode reads it, wildcards and all. Without a database file the map cannot be read,
 * and the tool stays present there as well; that verdict is kept as final, as it is without the switch.
 *
 * A subagent has another `eidnara_reduce` verdict: OpenCode can leave the tool out by the rules of its agent, which no tools map shows. It stands for the session under that agent, and the rules are read again where OpenCode goes on with the session under another one.
 */

/** The verdict records whether its result is final for the session's lifetime. */
export interface ToolAvailabilityVerdict {
    callable: boolean;
    /** `frozen` is true when the verdict comes from the session's first user message.
     * When `frozen` is false, consumers must not persist state derived from the verdict because a later final verdict can change persisted bytes and bust the prompt cache.
     * */
    frozen: boolean;
}

export type EidnaraReduceAvailabilityVerdict = ToolAvailabilityVerdict;

const EIDNARA_REDUCE_TOOL = "eidnara_reduce";
const TODOWRITE_TOOL = "todowrite";

/**
 * Verdicts are cached independently for each `(tool, session)` pair, and the one of `eidnara_reduce` behind OpenCode's
 * switch apart from the one without it: two instances of a process can ask for one session, each with its own.
 * The 1,000-entry cap supports at most 500 sessions when both `eidnara_reduce` and `todowrite` have entries.
 */
const availabilityBySession = new BoundedSessionMap<boolean>(1000);
/** Whether a subagent has `eidnara_reduce` under the agent of its last request, by the first read of the rules of that one that succeeded. */
const reduceBySubagent = new BoundedSessionMap<{ agent: string; callable: boolean }>(1000);

interface PermissionVerdict {
    denied: boolean | undefined;
    expiresAt: number;
    invalidated: boolean;
    pending: Promise<boolean> | undefined;
}

const PERMISSION_TTL_MS = 30_000;
/** The 2,000-entry LRU bounds digest keys and verdict state; concurrent fills share one promise per entry. */
const permissionDeniedBySession = new BoundedSessionMap<PermissionVerdict>(2000);
const eidnaraReducePermissionDenyLogged = new BoundedSessionMap<boolean>(1000);

type PermissionAction = "ask" | "allow" | "deny";

/* */
export interface PermissionRule {
    permission: string;
    pattern: string;
    action: PermissionAction;
}

function permissionSessionKey(sessionId: string): string {
    return sha256Hex(JSON.stringify(sessionId));
}

function permissionCacheKey(
    toolName: string,
    sessionId: string,
    activeAgent: string | undefined,
): string {
    const identity = JSON.stringify([toolName, activeAgent ?? null]);
    return `${permissionSessionKey(sessionId)}:${sha256Hex(identity)}`;
}

function cacheKey(toolName: string, sessionId: string): string {
    return `${toolName}\u0000${sessionId}`;
}

/** A null result means the tools map carries no signal. */
function verdictFromToolsMap(tools: unknown, toolName: string): boolean | null {
    if (tools === null || typeof tools !== "object" || Array.isArray(tools)) return null;
    const map = tools as Record<string, unknown>;
    if (map[toolName] === true) return true;
    if (map[toolName] === false) return false;
    if (map["*"] === false) return false;
    return null;
}

/**
 * What the tools map of a first prompt says of `eidnara_reduce` where OpenCode's configuration takes the tool away, or
 * null where it says nothing. It is read there as OpenCode reads it, since an entry can give the tool back: OpenCode
 * makes a rule of the session of each entry, in their order, an exact `false` takes the tool from the prompt that
 * carries it, and else the last entry whose name matches the tool by wildcard decides.
 */
function reduceVerdictBehindTheSwitch(tools: unknown): boolean | null {
    if (!isRecord(tools)) return null;
    if (tools[EIDNARA_REDUCE_TOOL] === false) return false;
    const matches = ([name, on]: [string, unknown]) =>
        typeof on === "boolean" && wildcardMatches(name, EIDNARA_REDUCE_TOOL);
    const last = Object.entries(tools).filter(matches).pop();
    return last ? last[1] === true : null;
}

/**
 * The resolver reads the OpenCode DB and fails open when it is unavailable or unreadable. `switched` asks for
 * `eidnara_reduce` behind OpenCode's switch: the tool is then absent where the first prompt's tools say nothing of it.
 */
function resolveToolAvailability(
    sessionId: string,
    toolName: string,
    switched = false,
): ToolAvailabilityVerdict {
    const key = cacheKey(switched ? `${toolName}, switched` : toolName, sessionId);
    const cached = availabilityBySession.get(key);
    if (cached !== undefined) return { callable: cached, frozen: true };
    // The resolver freezes the fail-open verdict when no database exists so hash persistence can proceed.
    // Caching the verdict keeps it final: a database that appears later cannot replace a frozen verdict consumers have already persisted.
    if (!refreshOpenCodeDbPresence()) {
        availabilityBySession.set(key, true);
        return { callable: true, frozen: true };
    }
    try {
        const row = withReadOnlySessionDb(
            (db) =>
                db
                    .prepare(
                        `SELECT json_extract(CASE WHEN json_valid(data) THEN data END, '$.tools') AS tools
                          FROM message
                          WHERE session_id = ?
                            AND json_extract(CASE WHEN json_valid(data) THEN data END, '$.role') = 'user'
                          ORDER BY time_created ASC, id ASC LIMIT 1`,
                    )
                    .get(sessionId) as { tools: string | null } | undefined,
        );
        if (!row) return { callable: true, frozen: false }; // session not persisted yet
        const tools = row.tools === null ? null : JSON.parse(row.tools);
        const resolved = switched
            ? (reduceVerdictBehindTheSwitch(tools) ?? false)
            : (verdictFromToolsMap(tools, toolName) ?? true);
        availabilityBySession.set(key, resolved);
        return { callable: resolved, frozen: true };
    } catch (error) {
        sessionLog(sessionId, `${toolName} availability read failed (fail-open):`, error);
        return { callable: true, frozen: false };
    }
}

/** Drop a cached verdict for one tool of one session (test/reset helper). */
function clearToolAvailability(sessionId: string, toolName: string): void {
    availabilityBySession.delete(cacheKey(toolName, sessionId));
    availabilityBySession.delete(cacheKey(`${toolName}, switched`, sessionId));
}

/**
 * `registered` says whether the plugin instance that asks has registered the tool. OpenCode runs one instance for each
 * directory in one process, and their configurations can differ. The verdict of an unregistered tool is final.
 * `takenAway` is that instance's answer of {@link reduceTakenAwayBy}: the tool is then absent from the session's first
 * prompt on, unless the tools of that prompt allow it, since they give it back.
 */
export function resolveEidnaraReduceAvailability(
    sessionId: string,
    registered: boolean,
    takenAway = false,
): EidnaraReduceAvailabilityVerdict {
    if (!registered) return { callable: false, frozen: true };
    return resolveToolAvailability(sessionId, EIDNARA_REDUCE_TOOL, takenAway);
}

/**
 * Whether the configuration that OpenCode builds its agents from takes `eidnara_reduce` from every agent: its
 * `permission`, where OpenCode writes a `tools` entry as well, denies the tool, and no agent's own entry allows it
 * again. An agent that is hidden under a name of `hidden` is Eidnara's own, whose sessions get no tags; one that
 * another plugin puts there in sight counts. OpenCode runs no agent that is disabled.
 * OpenCode reads its configuration once for a directory, so the answer stands for the instance. One agent that
 * allows the tool keeps every session as it was: a session can go on under another agent, and a tool that is offered
 * with no tags is worse than tags with no tool. A configuration that cannot be read takes nothing away.
 */
export function reduceTakenAwayBy(config: unknown, hidden: readonly string[] = []): boolean {
    try {
        if (!isRecord(config)) return false;
        const own = permissionRules(config.permission);
        const runs = ([name, agent]: [string, unknown]) =>
            isRecord(agent) && !agent.disable && !(agent.hidden && hidden.includes(name));
        const agents = Object.entries(isRecord(config.agent) ? config.agent : {}).filter(runs);
        // The empty entry stands for each agent that has none of its own: the configuration's rules alone hold for it.
        return [{}, ...agents.map(([, agent]) => agent as Record<string, unknown>)].every((agent) =>
            permissionDisabled(
                EIDNARA_REDUCE_TOOL,
                [...own, ...permissionRules(agent.permission)],
                wildcardMatches,
            ),
        );
    } catch {
        return false;
    }
}

/**
 * Whether a pass takes the tool as absent for the session of the user's own, and so shows it no tag: its answer is
 * final and absent, or not final yet, as where the first prompt is not stored or OpenCode's database is not read.
 */
export function reduceAbsent(sessionId: string, takenAway: boolean): boolean {
    const verdict = resolveEidnaraReduceAvailability(sessionId, true, takenAway);
    return !(verdict.frozen && verdict.callable);
}

export function clearEidnaraReduceAvailability(sessionId: string): void {
    clearToolAvailability(sessionId, EIDNARA_REDUCE_TOOL);
}

function isRecord(value: unknown): value is Record<string, unknown> {
    return value !== null && typeof value === "object" && !Array.isArray(value);
}

function responseData(value: unknown): unknown {
    if (isRecord(value) && Object.hasOwn(value, "data")) return value.data;
    return value;
}

function escapeRegExpLiteral(value: string): string {
    return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function permissionNameMatches(rulePermission: string, toolName: string): boolean {
    if (rulePermission === "*" || rulePermission === toolName) return true;
    if (!rulePermission.includes("*")) return false;
    const pattern = rulePermission.split(/\*+/).map(escapeRegExpLiteral).join(".*");
    return new RegExp(`^${pattern}$`).test(toolName);
}

/** The wildcards of OpenCode's `Wildcard.match`: `*`, `?`, and a ` *` at the end that takes nothing as well. */
function wildcardMatches(rulePermission: string, toolName: string): boolean {
    const pattern = rulePermission
        .replace(/[.+^${}()|[\]\\]/g, "\\$&")
        .replaceAll("*", ".*")
        .replaceAll("?", ".")
        .replace(/ \.\*$/, "( .*)?");
    // A run of stars takes what one star takes, and each star more is a split more to try.
    return new RegExp(`^${pattern.replace(/(\.\*)+/g, ".*")}$`, "s").test(toolName);
}

/**
 * The last matching `Permission.disabled` rule wins; only a deny of the whole permission pattern disables it.
 */
export function permissionDisabled(
    toolName: string,
    rules: readonly PermissionRule[],
    matches = permissionNameMatches,
): boolean {
    let finalRule: PermissionRule | undefined;
    for (let index = rules.length - 1; index >= 0; index -= 1) {
        const rule = rules[index];
        if (rule && matches(rule.permission, toolName)) {
            finalRule = rule;
            break;
        }
    }
    return finalRule?.action === "deny" && finalRule.pattern === "*";
}

function actionOf(value: unknown): PermissionAction | null {
    return value === "ask" || value === "allow" || value === "deny" ? value : null;
}

function appendPermissionRule(
    target: PermissionRule[],
    permission: unknown,
    pattern: unknown,
    action: unknown,
): void {
    if (typeof permission !== "string" || permission.length === 0) {
        throw new Error("OpenCode permission name is malformed");
    }
    const normalizedAction = actionOf(action);
    if (!normalizedAction) throw new Error("OpenCode permission action is malformed");
    const patterns = Array.isArray(pattern) ? pattern : [pattern === undefined ? "*" : pattern];
    for (const candidate of patterns) {
        if (typeof candidate !== "string") {
            throw new Error("OpenCode permission pattern is malformed");
        }
        target.push({ permission, pattern: candidate, action: normalizedAction });
    }
}

/** The normalizer accepts both OpenCode's object shorthand and its already-expanded rules. */
function permissionRules(value: unknown): PermissionRule[] {
    if (value === undefined) return [];
    if (Array.isArray(value)) {
        const result: PermissionRule[] = [];
        for (const item of value) {
            if (!isRecord(item)) throw new Error("OpenCode permission rule is malformed");
            appendPermissionRule(
                result,
                item.permission ?? item.tool ?? item.name,
                item.pattern,
                item.action ?? item.value,
            );
        }
        return result;
    }
    if (!isRecord(value)) throw new Error("OpenCode permission payload is malformed");

    const result: PermissionRule[] = [];
    // The SDK wraps expanded rules in a list under `rules`. In a configuration `rules` is a permission's name.
    if (Array.isArray(value.rules)) {
        result.push(...permissionRules(value.rules));
    }
    for (const [permission, configured] of Object.entries(value)) {
        if (permission === "rules" && Array.isArray(configured)) continue;
        const simpleAction = actionOf(configured);
        if (simpleAction) {
            // OpenCode interprets a simple string permission as a whole-tool rule.
            appendPermissionRule(result, permission, "*", simpleAction);
            continue;
        }
        if (!isRecord(configured)) {
            throw new Error("OpenCode permission configuration is malformed");
        }
        for (const [pattern, action] of Object.entries(configured)) {
            appendPermissionRule(result, permission, pattern, action);
        }
    }
    return result;
}

/**
 * Session rules follow agent rules, so later session rules override agent rules.
 *
 * The caller supplies the active agent for agent-rule lookup; the SDK `Session` payload carries no agent field.
 * An `undefined` agent skips the agent-list API and evaluates session rules alone.
 */
export async function resolveToolPermissionDenied(
    client: PluginContext["client"] | undefined,
    sessionId: string,
    toolName: string,
    activeAgent: string | undefined,
): Promise<boolean> {
    if (!client?.session?.get || (activeAgent !== undefined && !client.app?.agents)) {
        sessionLog(sessionId, `${toolName} permission APIs are unavailable (fail-closed)`);
        return true;
    }
    const key = permissionCacheKey(toolName, sessionId, activeAgent);
    const cached = permissionDeniedBySession.get(key);
    const startedAt = performance.now();
    if (!cached?.invalidated && cached?.denied !== undefined && startedAt < cached.expiresAt) {
        return cached.denied;
    }

    let entry = cached;
    if (!entry?.pending || entry.invalidated) {
        // Replacement fences invalidated or evicted fills without a separate generation map.
        entry = { denied: cached?.denied, expiresAt: 0, invalidated: false, pending: undefined };
        permissionDeniedBySession.set(key, entry);
        const filling = entry;
        const expiresAt = startedAt + PERMISSION_TTL_MS;
        filling.pending = (async () => {
            try {
                const denied = await withTimeout(
                    readToolPermissionDenied(client, sessionId, toolName, activeAgent),
                    HOST_SDK_READ_TIMEOUT_MS,
                    `${toolName} permission read timed out`,
                );
                if (
                    permissionDeniedBySession.peek(key) !== filling ||
                    filling.invalidated ||
                    performance.now() >= expiresAt
                ) {
                    return true;
                }
                filling.denied = denied;
                // Read-start expiry also rejects results delayed by an event-loop stall.
                filling.expiresAt = expiresAt;
                return denied;
            } catch (error) {
                sessionLog(sessionId, `${toolName} permission read failed (fail-closed):`, error);
                return true;
            } finally {
                filling.pending = undefined;
            }
        })();
    }
    const denied = await entry.pending;
    return permissionDeniedBySession.peek(key) === entry &&
        !entry.invalidated &&
        performance.now() < entry.expiresAt
        ? (denied ?? true)
        : true;
}

async function readToolPermissionDenied(
    client: PluginContext["client"],
    sessionId: string,
    toolName: string,
    activeAgent: string | undefined,
    matches = permissionNameMatches,
): Promise<boolean> {
    const [agentsResponse, sessionResponse] = await Promise.all([
        activeAgent === undefined ? undefined : client.app.agents(),
        client.session.get({ path: { id: sessionId } }),
    ]);
    const session = responseData(sessionResponse);
    if (!isRecord(session) || (isRecord(sessionResponse) && sessionResponse.error != null)) {
        throw new Error("OpenCode permission response is unavailable");
    }
    let agentRules: PermissionRule[] = [];
    if (activeAgent !== undefined) {
        const agents = responseData(agentsResponse);
        if (!Array.isArray(agents) || (isRecord(agentsResponse) && agentsResponse.error != null)) {
            throw new Error("OpenCode agent permission response is unavailable");
        }
        const agent = agents.find(
            (candidate) => isRecord(candidate) && candidate.name === activeAgent,
        );
        if (!isRecord(agent)) {
            throw new Error("OpenCode active agent permission evidence is unavailable");
        }
        agentRules = permissionRules(agent.permission);
    }
    const sessionRules = permissionRules(
        session.permission === undefined ? session.permissions : session.permission,
    );
    return permissionDisabled(toolName, [...agentRules, ...sessionRules], matches);
}

/**
 * The answer of {@link readSubagentReduceAvailability}, and no word of the tool before there is one. OpenCode runs the
 * messages hook of a request ahead of the system prompt hook, which knows no agent and takes what that one settled.
 */
export function subagentReduceAvailability(
    sessionId: string,
    registered: boolean,
): ToolAvailabilityVerdict {
    const callable = registered ? reduceBySubagent.get(sessionId)?.callable : false;
    return { callable: callable ?? false, frozen: callable !== undefined };
}

/**
 * Reads the rules of a subagent once for each agent that it goes on under, that agent's and then its session's. Where
 * that fails, its next request reads. A request that names no agent keeps the answer that there is.
 * `assertCurrent` throws where the pass that asked has ended during the read, as with a deleted session, and nothing is
 * kept then.
 */
export async function readSubagentReduceAvailability(
    sessionId: string,
    registered: boolean,
    client: PluginContext["client"] | undefined,
    agent: string | undefined | null,
    assertCurrent: () => void,
): Promise<ToolAvailabilityVerdict> {
    // Ahead of the read: the system prompt hook knows no agent, and would take the answer for the one before.
    if (agent && reduceBySubagent.peek(sessionId)?.agent !== agent)
        reduceBySubagent.delete(sessionId);
    if (client && agent && !subagentReduceAvailability(sessionId, registered).frozen) {
        let denied: boolean | undefined;
        try {
            const read = readToolPermissionDenied(
                client,
                sessionId,
                EIDNARA_REDUCE_TOOL,
                agent,
                wildcardMatches,
            );
            const what = `the rules of a subagent for ${EIDNARA_REDUCE_TOOL}`;
            denied = await withTimeout(read, HOST_SDK_READ_TIMEOUT_MS, `${what} timed out`);
        } catch (error) {
            sessionLog(
                sessionId,
                `a subagent's rules for ${EIDNARA_REDUCE_TOOL} were not read:`,
                error,
            );
        }
        assertCurrent();
        if (denied !== undefined) reduceBySubagent.set(sessionId, { agent, callable: !denied });
    }
    return subagentReduceAvailability(sessionId, registered);
}

export function todowritePermissionDenied(
    client: PluginContext["client"] | undefined,
    sessionId: string,
    activeAgent: string | undefined,
): Promise<boolean> {
    return resolveToolPermissionDenied(client, sessionId, TODOWRITE_TOOL, activeAgent);
}

/** Returns the last successful verdict, including stale entries, without claiming freshness. */
export function peekToolPermissionDeniedForTest(
    sessionId: string,
    toolName: string,
    activeAgent: string | undefined,
): boolean | undefined {
    return permissionDeniedBySession.peek(permissionCacheKey(toolName, sessionId, activeAgent))
        ?.denied;
}

/** Marks one session's cached verdicts stale so the next read fills again instead of serving them. */
export function invalidateToolPermissionDenied(sessionId: string): void {
    const prefix = `${permissionSessionKey(sessionId)}:`;
    for (const [key, entry] of permissionDeniedBySession.entries()) {
        if (key.startsWith(prefix)) entry.invalidated = true;
    }
}

export function clearToolPermissionDenied(sessionId: string): void {
    const prefix = `${permissionSessionKey(sessionId)}:`;
    for (const [key] of permissionDeniedBySession.entries()) {
        if (key.startsWith(prefix)) permissionDeniedBySession.delete(key);
    }
    eidnaraReducePermissionDenyLogged.delete(sessionId);
    reduceBySubagent.delete(sessionId);
}

export function hasLoggedEidnaraReducePermissionDeny(sessionId: string): boolean {
    return eidnaraReducePermissionDenyLogged.get(sessionId) === true;
}

export function markEidnaraReducePermissionDenyLogged(sessionId: string): void {
    eidnaraReducePermissionDenyLogged.set(sessionId, true);
}

export function resolveTodowriteAvailability(sessionId: string): ToolAvailabilityVerdict {
    return resolveToolAvailability(sessionId, TODOWRITE_TOOL);
}

export function clearTodowriteAvailability(sessionId: string): void {
    clearToolAvailability(sessionId, TODOWRITE_TOOL);
}
