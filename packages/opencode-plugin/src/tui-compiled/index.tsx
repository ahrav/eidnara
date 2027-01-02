import { mergeProps as _$mergeProps } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createTextNode as _$createTextNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insertNode as _$insertNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { memo as _$memo } from "opentui:runtime-module:%40opentui%2Fsolid";
import { setProp as _$setProp } from "opentui:runtime-module:%40opentui%2Fsolid";
import { effect as _$effect } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insert as _$insert } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createElement as _$createElement } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createComponent as _$createComponent } from "opentui:runtime-module:%40opentui%2Fsolid";
/** @jsxImportSource @opentui/solid */

import { isAbsolute } from "node:path";
import { useTerminalDimensions } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createMemo } from "opentui:runtime-module:solid-js";
import packageJson from "../../package.json";
import { loadSessionConfigDetailed } from "../config";
import { compactionOffCause, isCompactionEnabled } from "../config/agent-disable";
import { RefusedConfigError, shownPlainText } from "../config/schema/eidnara";
import { openCodeConfigFileNotice } from "../shared/config-refusal-notice";
import { detectConflicts, resolveCompactionForBoot } from "../shared/conflict-detector";
import { fixConflicts, placeOfPlugin } from "../shared/conflict-fixer";
import { formatThresholdPercent } from "../shared/format-threshold";
import { formatMemoryStatus } from "../shared/rpc-types";
import { formatTailHygiene } from "../shared/tail-hygiene-status";
import { formatWindowDerivationLine, noWindowLine } from "../shared/window-geometry";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../shared/with-timeout";
import { nativeCompactionContextLabel } from "./compaction-off";
import { startNotificationSocket, stopNotificationSocket } from "./data/notification-socket";
import { cancelAugmentation, closeRpc, hasLiveEndpoint, initRpcClient, loadStatusDetail, loadToastDurationMs } from "./data/session-rpc";
import { ResultDialog, ScrollingDialog, WaitDialog } from "./result-dialog";
import { EVERYTHING_ELSE, EVERYTHING_ELSE_NOTE, memoryRootRows, summarizerState } from "./sidebar-values";
import { createSidebarContentSlot } from "./slots/sidebar-content";
const DEFAULT_TOAST_DURATION_MS = 5000;
let unifiedToastDurationMs = DEFAULT_TOAST_DURATION_MS;
async function refreshToastDurationMs() {
  try {
    const resolved = await loadToastDurationMs();
    if (typeof resolved === "number" && Number.isFinite(resolved)) {
      unifiedToastDurationMs = resolved;
    }
  } catch {
    // The catch preserves the current value so later refreshes can retry.
  }
}
function getToastDurationMs() {
  return unifiedToastDurationMs;
}
const MAX_SHOWN_CONFIG_WARNINGS = 5;
const MAX_SHOWN_CONFIG_WARNING_CHARS = 512;

/** The remedy and any shown/total summary appear above the warning list, so both stay above wrapped warning text. */
function configWarningToastMessage(warnings) {
  const listed = warnings.slice(0, MAX_SHOWN_CONFIG_WARNINGS).map(warning => `- ${shownPlainText(warning, MAX_SHOWN_CONFIG_WARNING_CHARS)}`);
  return ["Eidnara config warning:", "Run `eidnara doctor --harness opencode` from this project to find its config files and the plugin log, then fix the settings and restart OpenCode.", ...(listed.length < warnings.length ? [`Showing ${listed.length} of ${warnings.length} warnings.`] : []), ...listed].join("\n");
}
function showConfigWarningsOnMount(api, warnings, toastDurationMs) {
  const message = configWarningToastMessage(warnings);
  // Startup config warnings use `DEFAULT_TOAST_DURATION_MS` when `toast_duration_ms` is 0 so the diagnostic stays visible.
  const durationOverrideMs = typeof toastDurationMs === "number" && toastDurationMs > 0 ? toastDurationMs : DEFAULT_TOAST_DURATION_MS;
  let shown = false;
  api.slots.register({
    slots: {
      app() {
        if (!shown) {
          shown = true;
          queueMicrotask(() => {
            if (api.lifecycle.signal.aborted) return;
            showToast(api, {
              message,
              variant: "warning",
              durationOverrideMs
            });
          });
        }
        return null;
      }
    }
  });
}

/** Answers `false` for a toast that is muted. */
function showToast(api, input) {
  const duration = typeof input.durationOverrideMs === "number" && Number.isFinite(input.durationOverrideMs) ? input.durationOverrideMs : getToastDurationMs();
  // A positive per-call override still shows a toast when toast_duration_ms is 0.
  if (!(duration > 0)) {
    return false;
  }
  api.ui.toast({
    message: input.message,
    variant: input.variant,
    duration
  });
  return true;
}
const REFUSED = "Eidnara's configuration is refused, and OpenCode's compaction is as it was";

/** What a look for conflicts goes by beside OpenCode's files. */
function conflictMode(loaded) {
  return {
    compactionEnabled: isCompactionEnabled(loaded?.config ?? {}),
    offCause: compactionOffCause(loaded?.config ?? {}),
    // As doctor does, the repair leaves OpenCode's compaction as found while the file is refused.
    authorityUnknown: loaded?.admission.status !== "admitted"
  };
}

/**
 * An answer sooner than this behind the dialog's coming is one to something else: whoever opens a session again can type
 * yes to the agent's last question at once, and nobody has read the findings by then.
 */
const CONFLICT_UNREAD_MS = 2_000;
/** It stands ahead of the findings, since a small terminal cuts the end of a dialog. */
const CONFLICT_QUESTION = "Type yes to fix these, and any other conflict found then. That edits OpenCode's settings and those of the plugins " + "named below. Enter alone changes nothing.";

/** `files` is OpenCode's compaction by its files at the start, where `result` can go by the running OpenCode's word. */
function showConflictDialog(api, directory, result, files) {
  const disabled = result.disposition === "disable";
  const findings = [...result.reasons, ...result.unresolved].join("\n");
  const stillWord = disabled ? "Disabled" : "Warning";
  const leave = () => {
    showToast(api, {
      message: disabled ? "Eidnara remains disabled. Run: eidnara doctor" : "The configuration warning remains. Run: eidnara doctor",
      variant: "warning"
    });
  };
  // The dialog opens by itself and can edit another plugin's settings. In OpenCode's own question Enter is a yes, also
  // one that was meant for the prompt, so the yes is a word that nobody types by accident.
  const openedAt = performance.now();
  api.ui.dialog.replace(() => _$createComponent(api.ui.DialogPrompt, {
    title: disabled ? "⚠️ Eidnara Disabled" : "⚠️ Eidnara Warning",
    description: () => (() => {
      var _el$ = _$createElement("text");
      _$insert(_el$, `${CONFLICT_QUESTION}\n\n${findings}`);
      _$effect(_$p => _$setProp(_el$, "fg", api.theme.current.textMuted, _$p));
      return _el$;
    })(),
    placeholder: "yes",
    onConfirm: answer => {
      // DialogPrompt leaves its dialog open.
      api.ui.dialog.clear();
      const isUnread = performance.now() - openedAt < CONFLICT_UNREAD_MS;
      if (isUnread || answer.trim().toLowerCase() !== "yes") {
        leave();
        return;
      }
      // `fixConflicts` edits only existing files and lets `writeFileSync` errors escape, so both
      // an empty action list and a thrown error mean the conflict stands.
      let actions = [];
      let failure = null;
      let current = [findings];
      // The files can have changed since the dialog opened, so the one write and the dialog behind it go
      // by a look of their own.
      let loaded;
      try {
        loaded = loadSessionConfigDetailed(directory);
      } catch {
        // As at the start, a file that is refused leaves the mode unknown and the other repairs possible.
      }
      const mode = conflictMode(loaded);
      // The repair goes by the files, as the server plugin does at its next start. The running host is not asked
      // again: its word of the start tells what stands beside them, for a key whose value in them is as it was.
      const look = () => {
        const found = detectConflicts(directory, mode);
        const {
          nativeCompaction: now
        } = found;
        const {
          nativeCompaction: said
        } = result;
        const resolvedCompaction = {
          auto: now.auto === files.auto ? said.auto : now.auto,
          prune: now.prune === files.prune ? said.prune : now.prune
        };
        const beside = detectConflicts(directory, {
          ...mode,
          resolvedCompaction
        });
        const told = [found, beside].flatMap(by => [...by.reasons, ...by.unresolved]);
        const standing = new Set(told.map(t => t.replace(" (resolved config)", "")));
        if (mode.authorityUnknown) standing.add(REFUSED);
        return {
          found,
          standing: [...standing]
        };
      };
      try {
        const {
          found,
          standing
        } = look();
        current = loaded?.config.enabled === false ? [] : standing;
        const place = placeOfPlugin(directory);
        if (current.length > 0 && (place || found.disposition !== "disable")) actions = fixConflicts(directory, found, place?.projectFile);
      } catch (error) {
        failure = error instanceof Error ? error.message : String(error);
      }
      const written = actions.length > 0 || failure !== null;
      if (written) current = look().standing;
      // Behind the end of this dialog, whichever of the two ends it.
      setTimeout(() => {
        if (!written && current.length === 0) {
          showConfigFileDialog(api, "Nothing left to repair. Restart OpenCode.");
          return;
        }
        if (failure !== null || actions.length === 0) {
          const outcome = failure !== null ? `Editing the configuration failed: ${failure}\nEdits made before the failure were kept.` : "No configuration file could be edited, so nothing changed.";
          api.ui.dialog.replace(() => _$createComponent(api.ui.DialogAlert, {
            title: `⚠️ Eidnara Still ${stillWord}`,
            get message() {
              return `${outcome}\n\n${current.join("\n")}\n\nResolve these by hand, then restart OpenCode. Run \`eidnara doctor\` for the settings each conflict needs.`;
            },
            onConfirm: () => {
              showToast(api, {
                message: disabled ? "Eidnara remains disabled. Run: eidnara doctor" : "The configuration warning remains. Run: eidnara doctor",
                variant: "warning"
              });
            }
          }));
          return;
        }
        const actionSummary = actions.map(a => `• ${a}`).join("\n");
        api.ui.dialog.replace(() => _$createComponent(api.ui.DialogAlert, {
          get title() {
            return current.length === 0 ? "✅ Configuration Fixed" : "⚠️ Configuration Partly Fixed";
          },
          get message() {
            return `${actionSummary}${current.length > 0 ? `\n\nStill unresolved:\n${current.map(f => `• ${f}`).join("\n")}` : ""}\n\nPlease restart OpenCode for changes to take effect.`;
          },
          onConfirm: () => {
            showToast(api, {
              message: disabled ? "Restart OpenCode to enable Eidnara" : "Restart OpenCode to apply the fix",
              variant: "warning",
              durationOverrideMs: 10_000
            });
          }
        }));
      }, 50);
    },
    onCancel: leave
  }));
}
function fmt(n) {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${Math.round(n / 1_000)}K`;
  return String(n);
}
function getSessionId(api) {
  try {
    const route = api.route.current;
    if (route?.name === "session" && route.params?.sessionID) {
      return String(route.params.sessionID);
    }
  } catch {
    // ignore
  }
  return null;
}
const R = props => (() => {
  var _el$2 = _$createElement("box"),
    _el$3 = _$createElement("text"),
    _el$4 = _$createElement("text");
  _$insertNode(_el$2, _el$3);
  _$insertNode(_el$2, _el$4);
  _$setProp(_el$2, "width", "100%");
  _$setProp(_el$2, "flexDirection", "row");
  _$setProp(_el$2, "justifyContent", "space-between");
  _$setProp(_el$2, "gap", 1);
  _$setProp(_el$3, "flexShrink", 0);
  _$insert(_el$3, () => props.l);
  _$insert(_el$4, () => props.v);
  _$effect(_p$ => {
    var _v$ = props.t.textMuted,
      _v$2 = props.fg ?? props.t.text;
    _v$ !== _p$.e && (_p$.e = _$setProp(_el$3, "fg", _v$, _p$.e));
    _v$2 !== _p$.t && (_p$.t = _$setProp(_el$4, "fg", _v$2, _p$.t));
    return _p$;
  }, {
    e: undefined,
    t: undefined
  });
  return _el$2;
})();

/** From this width on OpenCode gives a dialog its full 60 columns, and two sections fit beside each other. */
const TWO_SECTIONS_MIN_WIDTH = 62;

/** What needs the user stands first, since a small terminal shows the top of the dialog until it is scrolled. */
export const StatusDialog = props => {
  const theme = createMemo(() => props.api.theme.current);
  const t = () => theme();
  const s = () => props.s;
  const compactionOff = () => s().compaction_enabled === false;
  const terminal = useTerminalDimensions();
  const stacked = () => terminal().width < TWO_SECTIONS_MIN_WIDTH;
  // In a column the basis is a height, and one of 0 would lay the sections over one another.
  const sectionBasis = () => stacked() ? "auto" : 0;
  const contextLimit = () => s().contextLimit > 0 ? s().contextLimit : s().usagePercentage > 0 ? Math.round(s().inputTokens / (s().usagePercentage / 100)) : 0;
  const elapsed = () => s().lastResponseTime > 0 ? Date.now() - s().lastResponseTime : 0;
  const COLORS = {
    system: "#c084fc",
    docs: "#22d3ee",
    history_segments: "#60a5fa",
    facts: "#fbbf24",
    memories: "#34d399",
    profile: "#a3e635",
    conversation: "#f87171",
    toolCalls: "#fb923c",
    toolDefs: "#f472b6"
  };
  const breakdownSegments = () => {
    const d = s();
    const total = d.inputTokens || 1;
    const segs = [];
    if (d.systemPromptTokens > 0) segs.push({
      label: "System",
      tokens: d.systemPromptTokens,
      color: COLORS.system
    });
    if (d.docsTokens > 0) segs.push({
      label: "Docs",
      tokens: d.docsTokens,
      color: COLORS.docs
    });
    if (!compactionOff() && d.history_segmentTokens > 0) segs.push({
      label: "HistorySegments",
      tokens: d.history_segmentTokens,
      color: COLORS.history_segments,
      detail: `(${d.history_segmentCount})`
    });
    if (d.factTokens > 0) segs.push({
      label: "Facts",
      tokens: d.factTokens,
      color: COLORS.facts
    });
    if (d.memoryTokens > 0) segs.push({
      label: "Memories",
      tokens: d.memoryTokens,
      color: COLORS.memories
    });
    if (d.profileTokens > 0) segs.push({
      label: "User Profile",
      tokens: d.profileTokens,
      color: COLORS.profile
    });
    if (d.conversationTokens > 0) segs.push({
      label: EVERYTHING_ELSE,
      tokens: d.conversationTokens,
      color: COLORS.conversation
    });
    if (d.toolCallTokens > 0) segs.push({
      label: "Tool Calls",
      tokens: d.toolCallTokens,
      color: COLORS.toolCalls
    });
    if (d.toolDefinitionTokens > 0) segs.push({
      label: "Tool Defs",
      tokens: d.toolDefinitionTokens,
      color: COLORS.toolDefs
    });
    return {
      segs,
      total
    };
  };
  const barSegments = () => breakdownSegments().segs.filter(seg => seg.tokens > 0);
  const rootRows = () => memoryRootRows(s()).map(({
    label,
    root
  }) => _$createComponent(R, {
    get t() {
      return t();
    },
    l: label,
    v: root,
    get fg() {
      return t().textMuted;
    }
  }));
  const authorityLines = () => s().foldAuthorityLines?.slice(1) ?? [];
  const isWarning = line => line.startsWith("- ⚠");
  const attention = () => [...(s().lastTransformError ? [{
    text: `⚠ ${s().lastTransformError}`,
    fg: t().error
  }] : []), ...(s().summarizerNotice ? [{
    text: `⚠ ${s().summarizerNotice.text}`,
    fg: t().warning
  }] : []), ...authorityLines().filter(isWarning).map(line => ({
    text: line.replace(/^- /, ""),
    fg: t().warning
  })), ...(s().captureStatus ? [{
    text: s().captureStatus,
    fg: t().text
  }] : []), ...(s().memoryNotice ? [{
    text: s().memoryNotice,
    fg: t().warning
  }] : [])];
  return _$createComponent(ScrollingDialog, {
    get api() {
      return props.api;
    },
    get title() {
      return `⚡ Eidnara Status v${packageJson.version}`;
    },
    get children() {
      return [_$memo(() => _$memo(() => attention().length > 0)() && (() => {
        var _el$19 = _$createElement("box");
        _$setProp(_el$19, "marginBottom", 1);
        _$setProp(_el$19, "width", "100%");
        _$setProp(_el$19, "flexDirection", "column");
        _$insert(_el$19, () => attention().map(({
          text,
          fg
        }) => (() => {
          var _el$20 = _$createElement("text");
          _$setProp(_el$20, "fg", fg);
          _$insert(_el$20, text);
          return _el$20;
        })()));
        return _el$19;
      })()), (() => {
        var _el$5 = _$createElement("box"),
          _el$6 = _$createElement("text"),
          _el$7 = _$createTextNode(` / `),
          _el$8 = _$createTextNode(` tokens`);
        _$insertNode(_el$5, _el$6);
        _$setProp(_el$5, "flexDirection", "row");
        _$setProp(_el$5, "justifyContent", "space-between");
        _$setProp(_el$5, "width", "100%");
        _$insert(_el$5, (() => {
          var _c$ = _$memo(() => !!compactionOff());
          return () => _c$() ? (() => {
            var _el$21 = _$createElement("text"),
              _el$22 = _$createElement("b");
            _$insertNode(_el$21, _el$22);
            _$insert(_el$22, () => nativeCompactionContextLabel(s()));
            _$effect(_$p => _$setProp(_el$21, "fg", t().accent, _$p));
            return _el$21;
          })() : (() => {
            var _el$23 = _$createElement("text"),
              _el$24 = _$createElement("b"),
              _el$25 = _$createTextNode(`%`),
              _el$26 = _$createTextNode(` / `),
              _el$28 = _$createTextNode(`%`);
            _$insertNode(_el$23, _el$24);
            _$insertNode(_el$23, _el$26);
            _$insertNode(_el$23, _el$28);
            _$insertNode(_el$24, _el$25);
            _$insert(_el$24, () => s().usagePercentage.toFixed(1), _el$25);
            _$insert(_el$23, () => formatThresholdPercent(s().executeThreshold), _el$28);
            _$insert(_el$23, () => s().executeThresholdClamped ? "*" : "", null);
            _$effect(_$p => _$setProp(_el$23, "fg", s().usagePercentage >= 80 ? t().error : s().usagePercentage >= 65 ? t().warning : t().accent, _$p));
            return _el$23;
          })();
        })(), _el$6);
        _$insertNode(_el$6, _el$7);
        _$insertNode(_el$6, _el$8);
        _$insert(_el$6, () => fmt(s().inputTokens), _el$7);
        _$insert(_el$6, (() => {
          var _c$2 = _$memo(() => contextLimit() > 0);
          return () => _c$2() ? fmt(contextLimit()) : "?";
        })(), _el$8);
        _$effect(_$p => _$setProp(_el$6, "fg", compactionOff() ? t().accent : s().usagePercentage >= 80 ? t().error : s().usagePercentage >= 65 ? t().warning : t().accent, _$p));
        return _el$5;
      })(), _$memo(() => _$memo(() => !!s().windowGeometry)() && (() => {
        var _el$29 = _$createElement("text");
        _$insert(_el$29, () => formatWindowDerivationLine(s().inputTokens, s().windowGeometry));
        _$effect(_$p => _$setProp(_el$29, "fg", t().textMuted, _$p));
        return _el$29;
      })()), _$memo(() => _$memo(() => s().windowUnderFloor !== undefined)() && (() => {
        var _el$30 = _$createElement("text");
        _$insert(_el$30, () => noWindowLine(s().windowUnderFloor));
        _$effect(_$p => _$setProp(_el$30, "fg", t().textMuted, _$p));
        return _el$30;
      })()), (() => {
        var _el$9 = _$createElement("box");
        _$setProp(_el$9, "width", "100%");
        _$setProp(_el$9, "flexDirection", "row");
        _$setProp(_el$9, "height", 1);
        _$insert(_el$9, () => barSegments().map(seg => (() => {
          var _el$31 = _$createElement("box");
          _$setProp(_el$31, "flexBasis", 0);
          _$setProp(_el$31, "height", 1);
          _$effect(_p$ => {
            var _v$5 = Math.max(1, seg.tokens),
              _v$6 = seg.color;
            _v$5 !== _p$.e && (_p$.e = _$setProp(_el$31, "flexGrow", _v$5, _p$.e));
            _v$6 !== _p$.t && (_p$.t = _$setProp(_el$31, "backgroundColor", _v$6, _p$.t));
            return _p$;
          }, {
            e: undefined,
            t: undefined
          });
          return _el$31;
        })()));
        return _el$9;
      })(), (() => {
        var _el$0 = _$createElement("box"),
          _el$1 = _$createElement("text");
        _$insertNode(_el$0, _el$1);
        _$setProp(_el$0, "flexDirection", "column");
        _$insert(_el$0, () => breakdownSegments().segs.map(seg => {
          const pct = (seg.tokens / breakdownSegments().total * 100).toFixed(1);
          return (() => {
            var _el$32 = _$createElement("box"),
              _el$33 = _$createElement("text"),
              _el$34 = _$createTextNode(` `),
              _el$35 = _$createElement("text"),
              _el$36 = _$createTextNode(` (`),
              _el$37 = _$createTextNode(`%)`);
            _$insertNode(_el$32, _el$33);
            _$insertNode(_el$32, _el$35);
            _$setProp(_el$32, "width", "100%");
            _$setProp(_el$32, "flexDirection", "row");
            _$setProp(_el$32, "justifyContent", "space-between");
            _$insertNode(_el$33, _el$34);
            _$insert(_el$33, () => seg.label, _el$34);
            _$insert(_el$33, () => seg.detail ?? "", null);
            _$insertNode(_el$35, _el$36);
            _$insertNode(_el$35, _el$37);
            _$insert(_el$35, () => fmt(seg.tokens), _el$36);
            _$insert(_el$35, pct, _el$37);
            _$effect(_p$ => {
              var _v$7 = seg.color,
                _v$8 = t().textMuted;
              _v$7 !== _p$.e && (_p$.e = _$setProp(_el$33, "fg", _v$7, _p$.e));
              _v$8 !== _p$.t && (_p$.t = _$setProp(_el$35, "fg", _v$8, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$32;
          })();
        }), _el$1);
        _$insert(_el$1, EVERYTHING_ELSE_NOTE);
        _$insert(_el$0, (() => {
          var _c$3 = _$memo(() => s().tailHygiene !== undefined);
          return () => _c$3() && _$createComponent(R, {
            get t() {
              return t();
            },
            l: "Hygiene",
            get v() {
              return formatTailHygiene(s().tailHygiene);
            },
            get fg() {
              return _$memo(() => !!s().tailHygiene.evaluable)() ? t().accent : t().warning;
            }
          });
        })(), null);
        _$insert(_el$0, (() => {
          var _c$4 = _$memo(() => !!!compactionOff());
          return () => _c$4() && _$createComponent(R, {
            get t() {
              return t();
            },
            l: "HistorySummarizer",
            get v() {
              return summarizerState(s()).label;
            },
            get fg() {
              return _$memo(() => !!summarizerState(s()).warns)() ? t().warning : t().textMuted;
            }
          });
        })(), null);
        _$effect(_$p => _$setProp(_el$1, "fg", t().textMuted, _$p));
        return _el$0;
      })(), (() => {
        var _el$10 = _$createElement("box");
        _$setProp(_el$10, "width", "100%");
        _$setProp(_el$10, "marginTop", 1);
        _$insert(_el$10, (() => {
          var _c$5 = _$memo(() => !!compactionOff());
          return () => _c$5() ? (() => {
            var _el$38 = _$createElement("box"),
              _el$39 = _$createElement("text"),
              _el$40 = _$createElement("b");
            _$insertNode(_el$38, _el$39);
            _$setProp(_el$38, "flexDirection", "column");
            _$setProp(_el$38, "flexGrow", 1);
            _$insertNode(_el$39, _el$40);
            _$insertNode(_el$40, _$createTextNode(`Knowledge`));
            _$insert(_el$38, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Memories",
              get v() {
                return formatMemoryStatus(s());
              },
              get fg() {
                return t().accent;
              }
            }), null);
            _$insert(_el$38, rootRows, null);
            _$effect(_p$ => {
              var _v$9 = sectionBasis(),
                _v$0 = t().text;
              _v$9 !== _p$.e && (_p$.e = _$setProp(_el$38, "flexBasis", _v$9, _p$.e));
              _v$0 !== _p$.t && (_p$.t = _$setProp(_el$39, "fg", _v$0, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$38;
          })() : [(() => {
            var _el$42 = _$createElement("box"),
              _el$43 = _$createElement("text"),
              _el$44 = _$createElement("b"),
              _el$46 = _$createElement("box"),
              _el$47 = _$createElement("text"),
              _el$48 = _$createElement("b"),
              _el$50 = _$createElement("box"),
              _el$51 = _$createElement("text"),
              _el$52 = _$createElement("b"),
              _el$54 = _$createElement("box"),
              _el$55 = _$createElement("text"),
              _el$56 = _$createElement("b");
            _$insertNode(_el$42, _el$43);
            _$insertNode(_el$42, _el$46);
            _$insertNode(_el$42, _el$50);
            _$insertNode(_el$42, _el$54);
            _$setProp(_el$42, "flexDirection", "column");
            _$setProp(_el$42, "flexGrow", 1);
            _$insertNode(_el$43, _el$44);
            _$insertNode(_el$44, _$createTextNode(`Tags`));
            _$insert(_el$42, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Total",
              get v() {
                return String(s().totalTags);
              },
              get fg() {
                return t().textMuted;
              }
            }), _el$46);
            _$insertNode(_el$46, _el$47);
            _$setProp(_el$46, "marginTop", 1);
            _$insertNode(_el$47, _el$48);
            _$insertNode(_el$48, _$createTextNode(`Pending Queue`));
            _$insert(_el$42, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Drops",
              get v() {
                return String(s().pendingOpsCount);
              },
              get fg() {
                return _$memo(() => s().pendingOpsCount > 0)() ? t().warning : t().textMuted;
              }
            }), _el$50);
            _$insertNode(_el$50, _el$51);
            _$setProp(_el$50, "marginTop", 1);
            _$insertNode(_el$51, _el$52);
            _$insertNode(_el$52, _$createTextNode(`Cache TTL`));
            _$insert(_el$42, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Configured",
              get v() {
                return s().cacheTtl;
              }
            }), _el$54);
            _$insert(_el$42, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Last response",
              get v() {
                return _$memo(() => s().lastResponseTime > 0)() ? `${Math.round(elapsed() / 1000)}s ago` : "never";
              }
            }), _el$54);
            _$insert(_el$42, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Remaining",
              get v() {
                return _$memo(() => !!s().cacheExpired)() ? "expired" : _$memo(() => !!s().cacheNeverExpires)() ? "never expires (always-warm lane)" : `${Math.round(s().cacheRemainingMs / 1000)}s`;
              },
              get fg() {
                return _$memo(() => !!s().cacheExpired)() ? t().warning : t().textMuted;
              }
            }), _el$54);
            _$insert(_el$42, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Auto-execute",
              get v() {
                return _$memo(() => !!s().cacheExpired)() ? "yes (expired)" : _$memo(() => !!s().cacheNeverExpires)() ? `at ≥${formatThresholdPercent(s().executeThreshold)}%` : `at TTL or ≥${formatThresholdPercent(s().executeThreshold)}%`;
              },
              get fg() {
                return t().textMuted;
              }
            }), _el$54);
            _$insertNode(_el$54, _el$55);
            _$setProp(_el$54, "marginTop", 1);
            _$insertNode(_el$55, _el$56);
            _$insertNode(_el$56, _$createTextNode(`Memory`));
            _$insert(_el$42, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Memories",
              get v() {
                return formatMemoryStatus(s());
              },
              get fg() {
                return _$memo(() => s().memoryState === "available")() ? t().accent : t().warning;
              }
            }), null);
            _$insert(_el$42, rootRows, null);
            _$effect(_p$ => {
              var _v$1 = sectionBasis(),
                _v$10 = t().text,
                _v$11 = t().text,
                _v$12 = t().text,
                _v$13 = t().text;
              _v$1 !== _p$.e && (_p$.e = _$setProp(_el$42, "flexBasis", _v$1, _p$.e));
              _v$10 !== _p$.t && (_p$.t = _$setProp(_el$43, "fg", _v$10, _p$.t));
              _v$11 !== _p$.a && (_p$.a = _$setProp(_el$47, "fg", _v$11, _p$.a));
              _v$12 !== _p$.o && (_p$.o = _$setProp(_el$51, "fg", _v$12, _p$.o));
              _v$13 !== _p$.i && (_p$.i = _$setProp(_el$55, "fg", _v$13, _p$.i));
              return _p$;
            }, {
              e: undefined,
              t: undefined,
              a: undefined,
              o: undefined,
              i: undefined
            });
            return _el$42;
          })(), (() => {
            var _el$58 = _$createElement("box"),
              _el$59 = _$createElement("text"),
              _el$60 = _$createElement("b"),
              _el$62 = _$createElement("box"),
              _el$63 = _$createElement("text"),
              _el$64 = _$createElement("b"),
              _el$66 = _$createElement("box"),
              _el$67 = _$createElement("text"),
              _el$68 = _$createElement("b");
            _$insertNode(_el$58, _el$59);
            _$insertNode(_el$58, _el$62);
            _$insertNode(_el$58, _el$66);
            _$setProp(_el$58, "flexDirection", "column");
            _$setProp(_el$58, "flexGrow", 1);
            _$insertNode(_el$59, _el$60);
            _$insertNode(_el$60, _$createTextNode(`Reductions`));
            _$insert(_el$58, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Execute threshold",
              get v() {
                return `${formatThresholdPercent(s().executeThreshold)}%${s().executeThresholdClamped ? "*" : ""}`;
              }
            }), _el$62);
            _$insertNode(_el$62, _el$63);
            _$setProp(_el$62, "marginTop", 1);
            _$insertNode(_el$63, _el$64);
            _$insertNode(_el$64, _$createTextNode(`Context Details`));
            _$insert(_el$58, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Protected tags",
              get v() {
                return String(s().protectedTagCount);
              },
              get fg() {
                return t().textMuted;
              }
            }), _el$66);
            _$insert(_el$58, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "Subagent",
              get v() {
                return s().isSubagent ? "yes" : "no";
              },
              get fg() {
                return t().textMuted;
              }
            }), _el$66);
            _$insertNode(_el$66, _el$67);
            _$setProp(_el$66, "marginTop", 1);
            _$insertNode(_el$67, _el$68);
            _$insertNode(_el$68, _$createTextNode(`History Compression`));
            _$insert(_el$58, (() => {
              var _c$9 = _$memo(() => typeof s().boundaryPresent === "boolean");
              return () => _c$9() && _$createComponent(R, {
                get t() {
                  return t();
                },
                l: "Boundary",
                get v() {
                  return s().boundaryPresent ? "present" : "absent";
                }
              });
            })(), null);
            _$insert(_el$58, (() => {
              var _c$0 = _$memo(() => s().coverageOrdinal !== undefined);
              return () => _c$0() && _$createComponent(R, {
                get t() {
                  return t();
                },
                l: "Coverage ordinal",
                get v() {
                  return _$memo(() => s().coverageOrdinal == null)() ? "none" : String(s().coverageOrdinal);
                }
              });
            })(), null);
            _$insert(_el$58, (() => {
              var _c$1 = _$memo(() => typeof s().boundaryPresent === "boolean");
              return () => _c$1() && _$createComponent(R, {
                get t() {
                  return t();
                },
                l: "HistorySegments",
                get v() {
                  return String(s().history_segmentCount);
                }
              });
            })(), null);
            _$insert(_el$58, _$createComponent(R, {
              get t() {
                return t();
              },
              l: "History block",
              get v() {
                return `~${fmt(s().historyBlockTokens)} tok`;
              }
            }), null);
            _$insert(_el$58, (() => {
              var _c$10 = _$memo(() => s().compressionBudget != null);
              return () => _c$10() && _$createComponent(R, {
                get t() {
                  return t();
                },
                l: "Budget",
                get v() {
                  return `~${fmt(s().compressionBudget)} tok (${s().compressionUsage} used)`;
                }
              });
            })(), null);
            _$effect(_p$ => {
              var _v$14 = sectionBasis(),
                _v$15 = t().text,
                _v$16 = t().text,
                _v$17 = t().text;
              _v$14 !== _p$.e && (_p$.e = _$setProp(_el$58, "flexBasis", _v$14, _p$.e));
              _v$15 !== _p$.t && (_p$.t = _$setProp(_el$59, "fg", _v$15, _p$.t));
              _v$16 !== _p$.a && (_p$.a = _$setProp(_el$63, "fg", _v$16, _p$.a));
              _v$17 !== _p$.o && (_p$.o = _$setProp(_el$67, "fg", _v$17, _p$.o));
              return _p$;
            }, {
              e: undefined,
              t: undefined,
              a: undefined,
              o: undefined
            });
            return _el$58;
          })()];
        })());
        _$effect(_p$ => {
          var _v$3 = stacked() ? "column" : "row",
            _v$4 = stacked() ? 1 : 4;
          _v$3 !== _p$.e && (_p$.e = _$setProp(_el$10, "flexDirection", _v$3, _p$.e));
          _v$4 !== _p$.t && (_p$.t = _$setProp(_el$10, "gap", _v$4, _p$.t));
          return _p$;
        }, {
          e: undefined,
          t: undefined
        });
        return _el$10;
      })(), _$memo(() => _$memo(() => !!s().personLine)() && (() => {
        var _el$70 = _$createElement("box"),
          _el$71 = _$createElement("text");
        _$insertNode(_el$70, _el$71);
        _$setProp(_el$70, "marginTop", 1);
        _$setProp(_el$70, "width", "100%");
        _$insert(_el$71, () => s().personLine);
        _$effect(_$p => _$setProp(_el$71, "fg", t().textMuted, _$p));
        return _el$70;
      })()), _$memo(() => _$memo(() => !!s().checkoutNotice)() && (() => {
        var _el$72 = _$createElement("box"),
          _el$73 = _$createElement("text");
        _$insertNode(_el$72, _el$73);
        _$setProp(_el$72, "marginTop", 1);
        _$setProp(_el$72, "width", "100%");
        _$insert(_el$73, () => s().checkoutNotice);
        _$effect(_$p => _$setProp(_el$73, "fg", t().textMuted, _$p));
        return _el$72;
      })()), _$memo(() => _$memo(() => (s().compactionTiming?.length ?? 0) > 0)() && (() => {
        var _el$74 = _$createElement("box"),
          _el$75 = _$createElement("text"),
          _el$76 = _$createElement("b");
        _$insertNode(_el$74, _el$75);
        _$setProp(_el$74, "marginTop", 1);
        _$setProp(_el$74, "width", "100%");
        _$setProp(_el$74, "flexDirection", "column");
        _$insertNode(_el$75, _el$76);
        _$insertNode(_el$76, _$createTextNode(`Compaction Timing`));
        _$insert(_el$74, () => s().compactionTiming?.slice(1).map(line => (() => {
          var _el$78 = _$createElement("text");
          _$insert(_el$78, () => line.replace(/^- /, ""));
          _$effect(_$p => _$setProp(_el$78, "fg", t().textMuted, _$p));
          return _el$78;
        })()), null);
        _$effect(_$p => _$setProp(_el$75, "fg", t().text, _$p));
        return _el$74;
      })()), _$memo(() => _$memo(() => (s().modelUsage?.length ?? 0) > 0)() && (() => {
        var _el$79 = _$createElement("box"),
          _el$80 = _$createElement("text"),
          _el$81 = _$createElement("b");
        _$insertNode(_el$79, _el$80);
        _$setProp(_el$79, "marginTop", 1);
        _$setProp(_el$79, "width", "100%");
        _$setProp(_el$79, "flexDirection", "column");
        _$insertNode(_el$80, _el$81);
        _$insert(_el$81, () => s().modelUsage?.[0]?.replace(/^#+ /, ""));
        _$insert(_el$79, () => s().modelUsage?.slice(1).map(line => (() => {
          var _el$82 = _$createElement("text");
          _$insert(_el$82, () => line.replace(/^( *)- /, "$1"));
          _$effect(_$p => _$setProp(_el$82, "fg", t().textMuted, _$p));
          return _el$82;
        })()), null);
        _$effect(_$p => _$setProp(_el$80, "fg", t().text, _$p));
        return _el$79;
      })()), _$memo(() => _$memo(() => authorityLines().length > 0)() && (() => {
        var _el$83 = _$createElement("box"),
          _el$84 = _$createElement("text"),
          _el$85 = _$createElement("b");
        _$insertNode(_el$83, _el$84);
        _$setProp(_el$83, "marginTop", 1);
        _$setProp(_el$83, "width", "100%");
        _$setProp(_el$83, "flexDirection", "column");
        _$insertNode(_el$84, _el$85);
        _$insertNode(_el$85, _$createTextNode(`Fold Authority`));
        _$insert(_el$83, () => authorityLines().filter(line => !isWarning(line)).map(line => (() => {
          var _el$87 = _$createElement("text");
          _$insert(_el$87, () => line.replace(/^- /, ""));
          _$effect(_$p => _$setProp(_el$87, "fg", t().textMuted, _$p));
          return _el$87;
        })()), null);
        _$effect(_$p => _$setProp(_el$84, "fg", t().text, _$p));
        return _el$83;
      })()), (() => {
        var _el$11 = _$createElement("box"),
          _el$12 = _$createElement("text"),
          _el$13 = _$createElement("b");
        _$insertNode(_el$11, _el$12);
        _$setProp(_el$11, "marginTop", 1);
        _$setProp(_el$11, "width", "100%");
        _$insertNode(_el$12, _el$13);
        _$insertNode(_el$13, _$createTextNode(`Model Execution`));
        _$insert(_el$11, _$createComponent(R, {
          get t() {
            return t();
          },
          l: "AWS credentials",
          get v() {
            return s().awsCredentials;
          },
          get fg() {
            return t().textMuted;
          }
        }), null);
        _$insert(_el$11, (() => {
          var _c$6 = _$memo(() => !!s().searchAdmission);
          return () => _c$6() && _$createComponent(R, {
            get t() {
              return t();
            },
            l: "Search admission",
            get v() {
              return s().searchAdmission ?? "";
            },
            get fg() {
              return t().textMuted;
            }
          });
        })(), null);
        _$effect(_$p => _$setProp(_el$12, "fg", t().text, _$p));
        return _el$11;
      })(), (() => {
        var _el$15 = _$createElement("box"),
          _el$16 = _$createElement("text"),
          _el$17 = _$createElement("b");
        _$insertNode(_el$15, _el$16);
        _$setProp(_el$15, "marginTop", 1);
        _$setProp(_el$15, "width", "100%");
        _$insertNode(_el$16, _el$17);
        _$insertNode(_el$17, _$createTextNode(`Logger`));
        _$insert(_el$15, _$createComponent(R, {
          get t() {
            return t();
          },
          l: "Swallowed writes",
          get v() {
            return String(s().loggerDiagnostics?.swallowedWriteCount ?? 0);
          },
          get fg() {
            return _$memo(() => (s().loggerDiagnostics?.swallowedWriteCount ?? 0) > 0)() ? t().error : t().textMuted;
          }
        }), null);
        _$insert(_el$15, (() => {
          var _c$7 = _$memo(() => !!s().loggerDiagnostics?.lastErrorMessage);
          return () => _c$7() && _$createComponent(R, {
            get t() {
              return t();
            },
            l: "Last error",
            get v() {
              return s().loggerDiagnostics?.lastErrorMessage ?? "";
            },
            get fg() {
              return t().error;
            }
          });
        })(), null);
        _$insert(_el$15, (() => {
          var _c$8 = _$memo(() => !!s().loggerDiagnostics?.lastErrorTime);
          return () => _c$8() && _$createComponent(R, {
            get t() {
              return t();
            },
            l: "Last error time",
            get v() {
              return s().loggerDiagnostics?.lastErrorTime ?? "";
            },
            get fg() {
              return t().textMuted;
            }
          });
        })(), null);
        _$effect(_$p => _$setProp(_el$16, "fg", t().text, _$p));
        return _el$15;
      })()];
    }
  });
};
function getModelKeyFromMessages(api, sessionId) {
  try {
    const msgs = api.state.session.messages(sessionId);
    for (let i = msgs.length - 1; i >= 0; i--) {
      const msg = msgs[i];
      if (msg.role === "assistant" && msg.providerID && msg.modelID) {
        return `${msg.providerID}/${msg.modelID}`;
      }
      if (msg.role === "user") {
        const model = msg.model;
        if (model?.providerID && model?.modelID) {
          return `${model.providerID}/${model.modelID}`;
        }
      }
    }
  } catch {
    // `getModelKeyFromMessages` treats host message state as optional.
  }
  return undefined;
}

/**
 * Opens the status dialog. Where the read of what it shows fails, a dialog with a text opens instead: that
 * of the `answer`, which is the status as the command read it. An answer leaves an open dialog as it is,
 * since nobody waits at it.
 */
async function showStatusDialog(api, targetSessionId = getSessionId(api), answer) {
  const sessionId = targetSessionId;
  if (!sessionId) {
    showToast(api, {
      message: "No active session",
      variant: "warning"
    });
    return false;
  }
  const directory = api.state.path.directory ?? "";
  const modelKey = getModelKeyFromMessages(api, sessionId);
  const detail = await loadStatusDetail(sessionId, directory, modelKey);
  if (getSessionId(api) !== sessionId) return false;
  if (answer && api.ui.dialog.open) return false;
  if (typeof detail === "object") {
    api.ui.dialog.replace(() => _$createComponent(StatusDialog, {
      api: api,
      s: detail
    }));
  } else {
    const unread = {
      title: "Eidnara Status: Unavailable",
      message: detail
    };
    const {
      title,
      message
    } = answer ?? unread;
    showResultDialog(api, title, message);
  }
  return true;
}
function showResultDialog(api, title, message) {
  api.ui.dialog.replace(() => _$createComponent(ResultDialog, {
    api: api,
    title: title,
    message: message
  }));
}
function probeErrorMessage(error) {
  const message = error instanceof Error ? error.message : String(error);
  return message.replace(/\s+/g, " ").trim() || "unknown error";
}
function probeVersion(api) {
  try {
    const version = api.app?.version;
    return typeof version === "string" && version.length > 0 ? version : "unavailable";
  } catch {
    return "unavailable";
  }
}
function renderTuiProbeHostArm(api, result) {
  try {
    api.ui.dialog.replace(() => {
      try {
        const element = _$createComponent(api.ui.DialogAlert, {
          title: "Eidnara TUI probe: host arm",
          message: "Host-owned dialog probe is rendering. It will be replaced after 500ms.",
          onConfirm: () => {}
        });
        result.hostConstructed = true;
        return element;
      } catch (error) {
        result.hostThrew = probeErrorMessage(error);
        return null;
      }
    });
  } catch (error) {
    result.hostThrew ??= probeErrorMessage(error);
  }
}
function renderTuiProbeCustomArm(api, result) {
  try {
    api.ui.dialog.replace(() => {
      try {
        return (() => {
          var _el$88 = _$createElement("box"),
            _el$89 = _$createElement("text");
          _$insertNode(_el$88, _el$89);
          _$insertNode(_el$89, _$createTextNode(`probe`));
          return _el$88;
        })();
      } catch (error) {
        result.customThrew = probeErrorMessage(error);
        return null;
      }
    });
  } catch (error) {
    result.customThrew ??= probeErrorMessage(error);
  }
}
async function waitForTuiProbeHostPaint(api, result) {
  if (result.hostThrew !== null) {
    result.hostPainted = false;
    result.hostPaint = "not_reached_host_threw";
    return;
  }
  let renderer;
  try {
    // SAFETY: the probe reads only `once` and `removeListener`, and checks `once` before use.
    renderer = api.renderer;
  } catch {
    // The probe treats the host renderer as optional.
  }
  if (!renderer || typeof renderer.once !== "function") {
    await new Promise(resolve => setTimeout(resolve, 500));
    result.hostPainted = null;
    result.hostPaint = "no_frame_signal_after_500ms_visual_confirmation_required";
    return;
  }
  await new Promise(resolve => {
    let settled = false;
    const onFrame = () => {
      if (settled) return;
      settled = true;
      if (timer) clearTimeout(timer);
      renderer.removeListener?.("frame", onFrame);
      result.hostPainted = true;
      result.hostPaint = "observed_renderer_frame";
      resolve();
    };
    const timer = setTimeout(() => {
      if (settled) return;
      settled = true;
      renderer?.removeListener?.("frame", onFrame);
      result.hostPainted = null;
      result.hostPaint = "no_frame_after_500ms_visual_confirmation_required";
      resolve();
    }, 500);
    try {
      renderer.once?.("frame", onFrame);
    } catch (error) {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      renderer.removeListener?.("frame", onFrame);
      result.hostPainted = null;
      result.hostPaint = `frame_signal_error_${probeErrorMessage(error)}`;
      resolve();
    }
  });
}
function tuiProbeSummary(result) {
  return [`host_constructed=${String(result.hostConstructed)}`, `host_threw=${result.hostThrew ?? "false"}`, `custom_threw=${result.customThrew ?? "false"}`, `opencode_version=${result.opencodeVersion}`, `host_painted=${result.hostPainted === null ? "unknown" : String(result.hostPainted)}`, `host_paint=${result.hostPaint}`];
}
function reportTuiProbe(api, result) {
  const lines = tuiProbeSummary(result);
  for (const line of lines) {
    console.error(`[eidnara-probe] ${line}`);
  }
  const summary = lines.join("\n");
  if (result.customThrew === null) {
    try {
      api.ui.dialog.replace(() => (() => {
        var _el$91 = _$createElement("box"),
          _el$92 = _$createElement("text");
        _$insertNode(_el$91, _el$92);
        _$insert(_el$92, summary);
        return _el$91;
      })());
      return;
    } catch (error) {
      console.error(`[eidnara-probe] summary_custom_threw=${probeErrorMessage(error)}`);
    }
  }
  if (result.hostThrew === null) {
    try {
      api.ui.dialog.replace(() => _$createComponent(api.ui.DialogAlert, {
        title: "Eidnara TUI probe",
        message: summary,
        onConfirm: () => {}
      }));
      return;
    } catch (error) {
      console.error(`[eidnara-probe] summary_host_threw=${probeErrorMessage(error)}`);
    }
  }
  console.error("[eidnara-probe] summary_rendered=console_only");
}
async function runTuiProbe(api) {
  const result = {
    hostConstructed: false,
    hostThrew: null,
    customThrew: null,
    opencodeVersion: probeVersion(api),
    hostPainted: null,
    hostPaint: "not_checked"
  };
  renderTuiProbeHostArm(api, result);
  await waitForTuiProbeHostPaint(api, result);
  renderTuiProbeCustomArm(api, result);
  reportTuiProbe(api, result);
}

/**
 * Registers the palette entries through `api.keymap.registerLayer` and falls
 * back to `api.command.register` on hosts without a keymap layer API. Hosts
 * with neither get no palette entries; the server-registered `/ctx-*` slash
 * commands still reach the same dialogs through notifications.
 */
function registerCommandPaletteEntries(api) {
  // SAFETY: every entry passed through `ApiAny` sets the required fields of its host entry type:
  // `TuiCommand` for `command.register` and the keymap layer command for `registerLayer`.
  const apiAny = api;
  if (typeof apiAny.keymap?.registerLayer === "function") {
    try {
      apiAny.keymap.registerLayer({
        commands: [{
          namespace: "palette",
          name: "eidnara.status",
          title: "Eidnara: Status",
          category: "Eidnara",
          run() {
            showStatusDialog(api);
          }
        }, {
          namespace: "palette",
          name: "ctx-tui-probe",
          title: "Eidnara: TUI Probe",
          category: "Eidnara",
          run() {
            void runTuiProbe(api);
          }
        }],
        bindings: []
      });
      return;
    } catch (err) {
      console.debug("[eidnara-tui] keymap.registerLayer threw; falling back to command.register", err);
    }
  }
  if (typeof apiAny.command?.register === "function") {
    apiAny.command.register(() => [{
      title: "Eidnara: Status",
      value: "eidnara.status",
      category: "Eidnara",
      onSelect() {
        showStatusDialog(api);
      }
    }, {
      title: "Eidnara: TUI Probe",
      value: "ctx-tui-probe",
      category: "Eidnara",
      onSelect() {
        void runTuiProbe(api);
      }
    }]);
    return;
  }
}
async function resolveInstanceDirectory(api) {
  const known = api.state.path.directory;
  if (typeof known === "string" && isAbsolute(known)) return known;
  const abort = new AbortController();
  try {
    const reply = await withTimeout(api.client.path.get(undefined, {
      signal: abort.signal
    }), HOST_SDK_READ_TIMEOUT_MS, "OpenCode instance path lookup timed out");
    const resolved = reply.data?.directory;
    return typeof resolved === "string" && isAbsolute(resolved) ? resolved : undefined;
  } catch {
    abort.abort();
    return undefined;
  }
}
function showConfigFileDialog(api, message) {
  api.ui.dialog.replace(() => _$createComponent(api.ui.DialogAlert, {
    title: "Eidnara configuration",
    message: message,
    onConfirm: () => {}
  }));
}
const tui = async (api, _options, _meta) => {
  const directory = await resolveInstanceDirectory(api);
  if (directory === undefined) return;
  // The TUI gates RPC discovery and socket startup so disabled installations perform no idle work.
  // `isCompactionEnabled` receives the loaded config to avoid deriving compaction mode from `directory` alone.
  let loaded;
  try {
    loaded = loadSessionConfigDetailed(directory);
  } catch (error) {
    if (error instanceof RefusedConfigError) {
      showConfigFileDialog(api, openCodeConfigFileNotice(error));
      if (!(await hasLiveEndpoint(directory))) return;
    }
  }
  const pluginConfig = loaded?.config;
  // Only the user's own file turns the plugin off, and its warnings then concern nothing that runs.
  // The plugin log and `eidnara doctor` still give them.
  if (pluginConfig?.enabled === false) return;
  if (pluginConfig?.configWarnings?.length) {
    showConfigWarningsOnMount(api, pluginConfig.configWarnings, pluginConfig.toast_duration_ms);
  }
  // `resolveCompactionForBoot` uses host-resolved config because the scanner treats missing config as enabled.
  const resolvedCompaction = await resolveCompactionForBoot(api.client);
  const conflictResult = detectConflicts(directory, {
    ...conflictMode(loaded),
    resolvedCompaction: resolvedCompaction ?? undefined
  });
  // The sidebar stands in the user's own file, so this runs also in a project where OpenCode loads no Eidnara to fold.
  const isHere = conflictResult.disposition !== "disable" || placeOfPlugin(directory);
  if (conflictResult.disposition !== "none" && isHere) {
    const {
      nativeCompaction
    } = detectConflicts(directory, conflictMode(loaded));
    showConflictDialog(api, directory, conflictResult, nativeCompaction);
  }
  if (conflictResult.disposition === "disable") return;
  initRpcClient(directory);
  const sidebarSlot = createSidebarContentSlot(api);
  api.slots.register(sidebarSlot);

  // The server registers the `/ctx-*` slash commands and pushes dialog
  // requests over the notification socket; the palette entries below are the
  // TUI-side shortcuts to the same dialogs.
  registerCommandPaletteEntries(api);

  /** The wait of a `/eidnara-aug` whose dialog is open here. */
  let shownWait;
  /**
   * Escape and Ctrl+C take the prompt back. OpenCode closes a dialog for a page key, a click beside it, another dialog and
   * a plugin's own `clear` as well, and gives no cause: behind such a close the call goes on, and the prompt goes out.
   */
  const showWait = ({
    payload: wait,
    instanceId
  }) => {
    const id = String(wait.id);
    const words = {
      title: String(wait.title),
      message: String(wait.message)
    };
    const cancel = () => cancelAugmentation(directory, id, instanceId);
    // Also where toasts are muted: the prompt can still go out, against what the user was told.
    const duration = DEFAULT_TOAST_DURATION_MS;
    const message = "Eidnara could not take the prompt back; it may still be sent.";
    const run = () => {
      // As OpenCode has it: the key is for the text, and the dialog stays.
      if (api.renderer.getSelection()?.getSelectedText()) return false;
      cancel().catch(cancel).catch(() => api.ui.toast({
        message,
        variant: "warning",
        duration
      }));
      // OpenCode's own key comes behind this one and closes the dialog.
      return false;
    };
    const forgetKeys = api.keymap?.registerLayer?.({
      // Ahead of OpenCode's own keys, whose Escape closes the dialog and hands the key on to nobody.
      priority: 100_000,
      commands: [{
        name: "eidnara.take-back",
        run
      }],
      bindings: ["escape", "ctrl+c"].map(key => ({
        key,
        cmd: "eidnara.take-back"
      }))
    });
    // Without key layers no key can be heard, so the server's notice names none.
    if (!forgetKeys) return false;
    shownWait = id;
    api.ui.dialog.replace(() => _$createComponent(WaitDialog, _$mergeProps({
      api: api
    }, words)), () => {
      forgetKeys();
      if (shownWait === id) shownWait = undefined;
    });
    return true;
  };

  // The server pushes queued notifications over one persistent WebSocket.
  // A persistent WebSocket avoids the idle CPU cost of a 500 ms HTTP poll.
  // The socket includes the active session in its hello so the server scopes delivery.
  // The notification handler rechecks the active session because it can change between queueing and delivery.
  const handleNotification = async n => {
    const requestedSessionId = getSessionId(api);
    // The notification handler returns `false` for another session so the notification remains unacknowledged.
    // gets it.
    if (n.sessionId !== undefined && n.sessionId !== requestedSessionId) {
      return false;
    }
    if (n.type === "toast") {
      const p = n.payload;
      const message = String(p.message ?? "");
      const shown = showToast(api, {
        message,
        variant: p.variant ?? "info",
        durationOverrideMs: typeof p.duration === "number" && Number.isFinite(p.duration) ? p.duration : undefined
      });
      // Muted progress is over by the time anybody could look. An answer that nobody sees would
      // count as shown, so it opens as a dialog, whose title is the heading of its text.
      if (!shown && p.answer === true) {
        showResultDialog(api, String(p.title), message.replace(/^## .*\n+/, ""));
      }
      return true;
    }
    if (n.type !== "action") return false;
    const action = n.payload?.action;
    if (action === "show-wait-dialog") {
      return showWait(n);
    }
    if (action === "close-wait-dialog") {
      if (shownWait !== undefined && shownWait === n.payload.id) api.ui.dialog.clear();
      return true;
    }
    if (action !== "show-status-dialog" && action !== "show-result-dialog") return false;
    const title = String(n.payload.title ?? "Eidnara");
    const message = String(n.payload.message ?? "");
    if (action === "show-status-dialog") {
      return showStatusDialog(api, requestedSessionId, {
        title,
        message
      });
    }
    showResultDialog(api, title, message);
    return true;
  };
  startNotificationSocket({
    getSessionId: () => getSessionId(api),
    onNotification: handleNotification,
    isDialogOpen: () => api.ui.dialog.open,
    getShownWait: () => shownWait,
    // The socket opens only once the server is reachable, so the configured duration loads then and
    // again after each reconnect; the socket holds that connection's backlog until the load settles.
    onConnected: refreshToastDurationMs
  });
  api.lifecycle.onDispose(() => {
    sidebarSlot.dispose();
    stopNotificationSocket();
    closeRpc();
  });
};
const id = "eidnara-opencode";
export default {
  id,
  tui
};