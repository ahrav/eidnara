/** The reverse of `opencode-through-pi.ts`: Pi's config module answers through OpenCode's loader. */
import { mock } from "bun:test";

import * as opencode from "@eidnara/opencode/config";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
} from "@eidnara/opencode/config/config-paths";
import { findTierFile } from "@eidnara/opencode/config/fold-authority";
import type { LoadPiConfigOptions, LoadPiConfigResultDetailed } from "../index";
import * as pi from "../index";

function loadPiConfigDetailed({
    cwd = process.cwd(),
}: LoadPiConfigOptions = {}): LoadPiConfigResultDetailed {
    const { config: loaded, ...rest } = opencode.loadPluginConfigDetailed(cwd);
    const { configWarnings: warnings = [], ...config } = loaded;
    const userBase = eidnaraUserConfigBasePath();
    return {
        ...rest,
        config,
        warnings,
        nameWarnings: [],
        loadedFromPaths: [eidnaraProjectConfigBasePath(cwd), userBase]
            .map((base) => (base === undefined ? undefined : findTierFile(base)))
            .filter((path) => path !== undefined),
    };
}

mock.module(Bun.resolveSync("../index", import.meta.dir), () => ({
    ...pi,
    loadPiConfigDetailed,
    loadPiConfig: loadPiConfigDetailed,
}));
