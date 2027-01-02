import type { SessionDirectoryResolver } from "../../hooks/context/session-directory";
import type { KernelClientResolver } from "../eidnara-memory/types";
import type { ImitatedReducedArgs } from "../unwrap-imitated-reduced-args";
import type { SEARCH_SOURCES, TOOL_OUTPUT_SOURCE } from "./constants";
import type { SummarySearch } from "./session-summaries";

export type EidnaraSearchSource = (typeof SEARCH_SOURCES)[number] | typeof TOOL_OUTPUT_SOURCE;

export interface EidnaraSearchArgs extends ImitatedReducedArgs {
    query?: string;
    /** Of all results. The memories come first. */
    limit?: number;
    /** Restrict search to specific sources. Omit to search all; [] searches none. */
    sources?: EidnaraSearchSource[];
}

export interface EidnaraSearchToolDeps {
    kernelClient: KernelClientResolver;
    /**
     * Resolve the project identity for the session's directory at call time.
     * OpenCode's top-level `ctx.directory` reflects the launch directory, not the session's working directory.
     */
    resolveProjectPath: (directory: string) => string | undefined;
    /** Pins the same route root used by every daemon call for one session. */
    resolveSessionDirectory?: SessionDirectoryResolver;
    /** Searches the summaries of the session. Absent where Eidnara folds none, so that source finds nothing there. */
    summaries?: SummarySearch;
    /** Whether results of any tool are kept nowhere, as the load of the project at `projectRoot` read the user's file. Asked at each search, since a session of Pi can move to another project. A search that finds nothing says so. */
    withholdsResults?: (projectRoot: string) => boolean;
    /** Whether the search looks through what tools printed: `on` by the user's own `source_capture.enabled`, `off` where that switch alone keeps it from it, and `withheld` where the caller is offered the source and is given none of it. None of these where a name or memory that is off keeps it from it, or where a review stores results without the switch. Asked at each search, as `withholdsResults` is. */
    toolOutput?: (projectRoot: string) => "on" | "off" | "withheld" | undefined;
    /** Whether the caller is offered `eidnara_memory`, whose `get` a cut text names. The context researcher is not. Pi asks its registry at each search and not the active tools, so a session in which the tool is registered and switched off is still named the read, as the host wire protocol says (section 7.9). True where it is left out. */
    hasGet?: () => boolean;
}
