/**
 * A preload for `loader-cross-run.test.ts`: OpenCode's config module answers through Pi's loader behind this mapping, so
 * OpenCode's own tests judge Pi's loader. A loader of a third plugin gets a mapping of its own here.
 */
import { mock } from "bun:test";

import * as opencode from "@eidnara/opencode/config";
import { loadPiConfigDetailed } from "../index";

function loadPluginConfigDetailed(directory: string): opencode.LoadResultDetailed {
    const {
        config,
        warnings,
        loadedFromPaths: _paths,
        ...rest
    } = loadPiConfigDetailed({ cwd: directory });
    return {
        ...rest,
        config: { ...config, ...(warnings.length > 0 ? { configWarnings: warnings } : {}) },
    };
}

mock.module(Bun.resolveSync("@eidnara/opencode/config", import.meta.dir), () => ({
    ...opencode,
    loadPluginConfigDetailed,
    loadPluginConfig: (directory: string) => loadPluginConfigDetailed(directory).config,
}));
