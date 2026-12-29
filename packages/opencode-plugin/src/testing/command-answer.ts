/**
 * Readers of how an Eidnara command ended its request in OpenCode: a hook that resolves is a failure.
 * They assert through Node, since `bun:test` belongs to the `*.test.ts` files alone.
 */

import assert from "node:assert/strict";

async function thrownBy(promise: Promise<unknown>): Promise<Record<string, unknown>> {
    const ended = await promise.then(
        () => ({ resolved: true }),
        (error: unknown) => ({ resolved: false, error }),
    );
    assert.equal(ended.resolved, false, "OpenCode sends the command to the model");
    const { error } = ended as { error: Record<string, unknown> };
    assert.equal(error["~effect/http/HttpServerResponse"], "~effect/http/HttpServerResponse");
    assert.equal(error["~effect/ErrorReporter/ignore"], true);
    return error;
}

/** The text a command answered its request with: a 400 of plain text that OpenCode sends as it is. */
export async function answerOf(promise: Promise<unknown>): Promise<string> {
    const error = await thrownBy(promise);
    assert.equal(error.status, 400);
    assert.deepEqual(error.headers, { "content-type": "text/plain; charset=utf-8" });
    const { _tag, body } = (error.body ?? {}) as { _tag: string; body: Uint8Array };
    assert.equal(_tag, "Uint8Array");
    return new TextDecoder().decode(body);
}

export function sentinelFor(command: string): string {
    return `__CONTEXT_MANAGEMENT_${command.toUpperCase()}_HANDLED__`;
}

/** The empty 204 of a command that has nothing to say, as for a session that is gone. */
export async function expectSentinel(promise: Promise<unknown>, command: string): Promise<void> {
    const error = await thrownBy(promise);
    assert.equal(error.message, sentinelFor(command));
    assert.equal(error.status, 204);
    assert.equal((error.body as { _tag?: unknown })._tag, "Empty");
    assert.deepEqual((error.cookies as { cookies?: unknown }).cookies, {});
}
