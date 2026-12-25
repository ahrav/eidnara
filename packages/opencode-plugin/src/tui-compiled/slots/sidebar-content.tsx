import { createComponent as _$createComponent } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createTextNode as _$createTextNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { effect as _$effect } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insertNode as _$insertNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { memo as _$memo } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insert as _$insert } from "opentui:runtime-module:%40opentui%2Fsolid";
import { setProp as _$setProp } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createElement as _$createElement } from "opentui:runtime-module:%40opentui%2Fsolid";
/** @jsxImportSource @opentui/solid */

import { createEffect, createMemo, createSignal, For, on, onCleanup, Show } from "opentui:runtime-module:solid-js";
import packageJson from "../../../package.json";
import { formatThresholdPercent } from "../../shared/format-threshold";
import { formatMemoryCount, formatMemoryStatus } from "../../shared/rpc-types";
import { formatTailHygiene } from "../../shared/tail-hygiene-status";
import { computeEffectiveOrder, DEFAULT_SLOT_ORDER, PLUGIN_KEY, queueTuiPreferenceUpdate, readTuiPreferencesFile, readTuiPreferencesFileSync, resolveEidnaraPrefs, watchTuiPreferences } from "../../shared/tui-preferences";
import { badgeTextColor } from "../badge-contrast";
import { compactionOffSidebarRows, nativeCompactionContextLabel, nativeContextLimit } from "../compaction-off";
import { loadSidebarSnapshot } from "../data/session-rpc";
const SINGLE_BORDER = {
  type: "single"
};
const REFRESH_DEBOUNCE_MS = 150;
// The TUI may unmount and remount sidebar_content when the user switches views
// (main -> subagent -> main). A remount re-runs the component body, so a signal
// created inside the component would reset to its seed. The controller lives in
// the slot-factory closure (plugin/process lifetime) and owns the durable
// prefs/collapse signals plus the single shared file watcher, so collapse state
// and live pref reloads survive remounts. No Solid effects or memos here: they need
// an owner, and the component is one.
function createSidebarController(initialPrefs) {
  const [prefs, setPrefs] = createSignal(initialPrefs);
  const seedCollapsed = initialPrefs.rememberCollapsed && initialPrefs.collapsed != null ? initialPrefs.collapsed : initialPrefs.startCollapsed;
  const [collapsed, setCollapsed] = createSignal(seedCollapsed);
  let lastPersistedCollapsed = initialPrefs.collapsed;
  let lastApplied = JSON.stringify(initialPrefs);

  // The watcher applies `next.collapsed` only when it differs from `lastPersistedCollapsed`, so unrelated preference reloads cannot overwrite an unpersisted click.
  const stopWatchingPreferences = watchTuiPreferences(() => {
    void (async () => {
      const next = resolveEidnaraPrefs(await readTuiPreferencesFile());
      const serialized = JSON.stringify(next);
      if (serialized === lastApplied) return;
      lastApplied = serialized;
      setPrefs(next);
      if (next.rememberCollapsed && next.collapsed != null && next.collapsed !== lastPersistedCollapsed) {
        lastPersistedCollapsed = next.collapsed;
        setCollapsed(next.collapsed);
      }
    })();
  });
  function toggleCollapsed() {
    const next = !collapsed();
    setCollapsed(next);
    if (prefs().rememberCollapsed) {
      void queueTuiPreferenceUpdate(PLUGIN_KEY, ["collapsed"], next).then(() => {
        lastPersistedCollapsed = next;
      });
    }
  }
  return {
    prefs,
    collapsed,
    toggleCollapsed,
    dispose: stopWatchingPreferences
  };
}
function compactTokens(value) {
  if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1)}M`;
  if (value >= 1_000) return `${(value / 1_000).toFixed(0)}K`;
  return String(value);
}
function relativeTime(ms) {
  const diff = Date.now() - ms;
  if (diff < 60_000) return "just now";
  if (diff < 3_600_000) return `${Math.floor(diff / 60_000)}m ago`;
  if (diff < 86_400_000) return `${Math.floor(diff / 3_600_000)}h ago`;
  return `${Math.floor(diff / 86_400_000)}d ago`;
}
const COLORS = {
  // Plugin-injected structured traffic occupies `message[0]`.
  system: "#c084fc",
  // Purple
  docs: "#22d3ee",
  // Cyan — <project-docs>
  history_segments: "#60a5fa",
  // Blue
  facts: "#fbbf24",
  // Yellow/orange
  memories: "#34d399",
  // Green
  profile: "#a3e635",
  // Lime — <user-profile>
  conversation: "#f87171",
  // Red
  toolCalls: "#fb923c",
  // Orange
  toolDefs: "#f472b6" // Pink
};
const TokenBreakdown = props => {
  // OpenTUI uses `flexGrow` with `flexBasis={0}` to fill the sidebar proportionally.
  const segments = createMemo(() => {
    const s = props.snapshot;
    const result = [];
    if (s.systemPromptTokens > 0) {
      result.push({
        tokens: s.systemPromptTokens,
        color: COLORS.system,
        label: "System"
      });
    }

    // Docs represents the injected `<project-docs>` block.
    if (s.docsTokens > 0) {
      result.push({
        tokens: s.docsTokens,
        color: COLORS.docs,
        label: "Docs"
      });
    }

    // HistorySegments (blue)
    if (s.compaction_enabled !== false && s.history_segmentTokens > 0) {
      result.push({
        tokens: s.history_segmentTokens,
        color: COLORS.history_segments,
        label: "HistorySegments"
      });
    }

    // Facts (yellow/orange)
    if (s.factTokens > 0) {
      result.push({
        tokens: s.factTokens,
        color: COLORS.facts,
        label: "Facts"
      });
    }

    // Memories (green)
    if (s.memoryTokens > 0) {
      result.push({
        tokens: s.memoryTokens,
        color: COLORS.memories,
        label: "Memories"
      });
    }

    // The injected `<user-profile>` block contains promoted user memories.
    if (s.profileTokens > 0) {
      result.push({
        tokens: s.profileTokens,
        color: COLORS.profile,
        label: "User Profile"
      });
    }

    // `Conversation` contains user and assistant text, reasoning, and images.
    // `Conversation` excludes injected session history and tool-call I/O.
    //
    // The `Conversation` row remains visible when its token count is zero.
    result.push({
      tokens: s.conversationTokens,
      color: COLORS.conversation,
      label: "Conversation*"
    });

    // `Tool Calls` includes `tool_use`, `tool_result`, `tool`, and `tool-invocation` message parts.
    if (s.toolCallTokens > 0) {
      result.push({
        tokens: s.toolCallTokens,
        color: COLORS.toolCalls,
        label: "Tool Calls"
      });
    }

    // `Tool Definitions` measures tool descriptions and JSON-schema parameters.
    // OpenCode sends each tool in the `tools` request parameter.
    // The `tool.definition` plugin hook records definitions by `{provider, model, agent}`.
    // `toolDefinitionTokens` remains zero until the first turn measures the active agent's tool set.
    if (s.toolDefinitionTokens > 0) {
      result.push({
        tokens: s.toolDefinitionTokens,
        color: COLORS.toolDefs,
        label: "Tool Defs"
      });
    }
    return result;
  });
  const totalTokens = createMemo(() => props.snapshot.inputTokens || 1);

  // The legend retains zero-token segments to keep its rows stable.
  const barSegments = createMemo(() => segments().filter(seg => seg.tokens > 0));
  return (() => {
    var _el$ = _$createElement("box"),
      _el$2 = _$createElement("box");
    _$insertNode(_el$, _el$2);
    _$setProp(_el$, "width", "100%");
    _$setProp(_el$, "flexDirection", "column");
    _$setProp(_el$2, "width", "100%");
    _$setProp(_el$2, "flexDirection", "row");
    _$setProp(_el$2, "height", 1);
    _$insert(_el$2, () => barSegments().map(seg => (() => {
      var _el$3 = _$createElement("box");
      _$setProp(_el$3, "flexBasis", 0);
      _$setProp(_el$3, "height", 1);
      _$effect(_p$ => {
        var _v$ = Math.max(1, seg.tokens),
          _v$2 = seg.color;
        _v$ !== _p$.e && (_p$.e = _$setProp(_el$3, "flexGrow", _v$, _p$.e));
        _v$2 !== _p$.t && (_p$.t = _$setProp(_el$3, "backgroundColor", _v$2, _p$.t));
        return _p$;
      }, {
        e: undefined,
        t: undefined
      });
      return _el$3;
    })()));
    _$insert(_el$, (() => {
      var _c$ = _$memo(() => !!!props.collapsed);
      return () => _c$() && (() => {
        var _el$4 = _$createElement("box"),
          _el$5 = _$createElement("text");
        _$insertNode(_el$4, _el$5);
        _$setProp(_el$4, "flexDirection", "column");
        _$setProp(_el$4, "marginTop", 0);
        _$insert(_el$4, () => segments().map(seg => {
          const pct = (seg.tokens / totalTokens() * 100).toFixed(0);
          return (() => {
            var _el$7 = _$createElement("box"),
              _el$8 = _$createElement("text"),
              _el$9 = _$createElement("text"),
              _el$0 = _$createTextNode(` (`),
              _el$1 = _$createTextNode(`%)`);
            _$insertNode(_el$7, _el$8);
            _$insertNode(_el$7, _el$9);
            _$setProp(_el$7, "width", "100%");
            _$setProp(_el$7, "flexDirection", "row");
            _$setProp(_el$7, "justifyContent", "space-between");
            _$insert(_el$8, () => seg.label);
            _$insertNode(_el$9, _el$0);
            _$insertNode(_el$9, _el$1);
            _$insert(_el$9, () => compactTokens(seg.tokens), _el$0);
            _$insert(_el$9, pct, _el$1);
            _$effect(_p$ => {
              var _v$3 = seg.color,
                _v$4 = props.theme.textMuted;
              _v$3 !== _p$.e && (_p$.e = _$setProp(_el$8, "fg", _v$3, _p$.e));
              _v$4 !== _p$.t && (_p$.t = _$setProp(_el$9, "fg", _v$4, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$7;
          })();
        }), _el$5);
        _$insertNode(_el$5, _$createTextNode(`* includes Reasoning; hygiene excludes it`));
        _$effect(_$p => _$setProp(_el$5, "fg", props.theme.textMuted, _$p));
        return _el$4;
      })();
    })(), null);
    return _el$;
  })();
};
const StatRow = props => {
  const fg = createMemo(() => {
    if (props.warning) return props.theme.warning;
    if (props.accent) return props.theme.accent;
    if (props.dim) return props.theme.textMuted;
    return props.theme.text;
  });
  return (() => {
    var _el$10 = _$createElement("box"),
      _el$11 = _$createElement("text"),
      _el$12 = _$createElement("text"),
      _el$13 = _$createElement("b");
    _$insertNode(_el$10, _el$11);
    _$insertNode(_el$10, _el$12);
    _$setProp(_el$10, "width", "100%");
    _$setProp(_el$10, "flexDirection", "row");
    _$setProp(_el$10, "justifyContent", "space-between");
    _$insert(_el$11, () => props.label);
    _$insertNode(_el$12, _el$13);
    _$insert(_el$13, () => props.value);
    _$effect(_p$ => {
      var _v$5 = props.theme.textMuted,
        _v$6 = fg();
      _v$5 !== _p$.e && (_p$.e = _$setProp(_el$11, "fg", _v$5, _p$.e));
      _v$6 !== _p$.t && (_p$.t = _$setProp(_el$12, "fg", _v$6, _p$.t));
      return _p$;
    }, {
      e: undefined,
      t: undefined
    });
    return _el$10;
  })();
};
const SectionHeader = props => (() => {
  var _el$14 = _$createElement("box"),
    _el$15 = _$createElement("text"),
    _el$16 = _$createElement("b");
  _$insertNode(_el$14, _el$15);
  _$setProp(_el$14, "width", "100%");
  _$setProp(_el$14, "marginTop", 1);
  _$insertNode(_el$15, _el$16);
  _$insert(_el$16, () => props.title);
  _$effect(_$p => _$setProp(_el$15, "fg", props.theme.text, _$p));
  return _el$14;
})();
const SidebarContent = props => {
  const [snapshot, setSnapshot] = createSignal(null);
  const collapsed = props.controller.collapsed;
  const sections = () => props.controller.prefs().sections;
  const headerLabel = () => props.controller.prefs().header.label;
  let refreshTimer;
  let snapshotRequestSequence = 0;
  const refresh = () => {
    const sid = props.sessionID();
    if (!sid) return;
    const sequence = ++snapshotRequestSequence;
    const directory = props.api.state.path.directory ?? "";
    void loadSidebarSnapshot(sid, directory).then(data => {
      if (props.sessionID() !== sid || sequence !== snapshotRequestSequence) return;
      setSnapshot(data);
      try {
        props.api.renderer.requestRender();
      } catch {}
    }).catch(() => {});
  };
  const scheduleRefresh = () => {
    if (refreshTimer) clearTimeout(refreshTimer);
    refreshTimer = setTimeout(() => {
      refreshTimer = undefined;
      refresh();
    }, REFRESH_DEBOUNCE_MS);
  };
  onCleanup(() => {
    if (refreshTimer) clearTimeout(refreshTimer);
    // An answer still on its way then finds a newer request and draws nothing.
    snapshotRequestSequence += 1;
  });
  createEffect(on(props.sessionID, () => {
    setSnapshot(null);
    refresh();
  }));
  createEffect(on(props.sessionID, sessionID => {
    const unsubs = [props.api.event.on("message.updated", event => {
      if (event.properties.info.sessionID !== sessionID) return;
      scheduleRefresh();
    }), props.api.event.on("session.updated", event => {
      if (event.properties.info.id !== sessionID) return;
      scheduleRefresh();
    }), props.api.event.on("message.removed", event => {
      if (event.properties.sessionID !== sessionID) return;
      scheduleRefresh();
    }),
    // Compaction drops the server's live usage and sticky snapshot; without a re-poll the pre-compaction counts stay on screen.
    props.api.event.on("session.compacted", event => {
      if (event.properties.sessionID !== sessionID) return;
      scheduleRefresh();
    })];
    onCleanup(() => {
      for (const unsub of unsubs) unsub();
    });
  }, {
    defer: false
  }));
  const s = createMemo(() => snapshot());
  const compactionOff = () => s()?.compaction_enabled === false;
  const contextSummaryColor = createMemo(() => {
    if (compactionOff()) return props.theme.accent;
    const usage = s()?.usagePercentage ?? 0;
    if (usage >= 80) return props.theme.error;
    if (usage >= 65) return props.theme.warning;
    return props.theme.accent;
  });
  return (() => {
    var _el$17 = _$createElement("box"),
      _el$18 = _$createElement("box"),
      _el$19 = _$createElement("box"),
      _el$20 = _$createElement("text"),
      _el$21 = _$createElement("b"),
      _el$22 = _$createElement("text"),
      _el$23 = _$createTextNode(`v`);
    _$insertNode(_el$17, _el$18);
    _$setProp(_el$17, "width", "100%");
    _$setProp(_el$17, "flexDirection", "column");
    _$setProp(_el$17, "border", SINGLE_BORDER);
    _$setProp(_el$17, "paddingTop", 1);
    _$setProp(_el$17, "paddingBottom", 1);
    _$setProp(_el$17, "paddingLeft", 1);
    _$setProp(_el$17, "paddingRight", 1);
    _$insertNode(_el$18, _el$19);
    _$insertNode(_el$18, _el$22);
    _$setProp(_el$18, "flexDirection", "row");
    _$setProp(_el$18, "justifyContent", "space-between");
    _$setProp(_el$18, "alignItems", "center");
    _$setProp(_el$18, "onMouseDown", () => props.controller.toggleCollapsed());
    _$insertNode(_el$19, _el$20);
    _$setProp(_el$19, "paddingLeft", 1);
    _$setProp(_el$19, "paddingRight", 1);
    _$insertNode(_el$20, _el$21);
    _$insert(_el$21, () => collapsed() ? "▶ " : "▼ ", null);
    _$insert(_el$21, headerLabel, null);
    _$insertNode(_el$22, _el$23);
    _$insert(_el$22, () => packageJson.version, null);
    _$insert(_el$17, (() => {
      var _c$2 = _$memo(() => !!s()?.lastTransformError);
      return () => _c$2() && (() => {
        var _el$24 = _$createElement("box"),
          _el$25 = _$createElement("text"),
          _el$26 = _$createTextNode(`⚠ `);
        _$insertNode(_el$24, _el$25);
        _$setProp(_el$24, "marginTop", 1);
        _$setProp(_el$24, "width", "100%");
        _$insertNode(_el$25, _el$26);
        _$insert(_el$25, () => s().lastTransformError, null);
        _$effect(_$p => _$setProp(_el$25, "fg", props.theme.error, _$p));
        return _el$24;
      })();
    })(), null);
    _$insert(_el$17, (() => {
      var _c$3 = _$memo(() => !!s()?.fold_authority?.label);
      return () => _c$3() && (() => {
        var _el$27 = _$createElement("box"),
          _el$28 = _$createElement("text"),
          _el$29 = _$createTextNode(`⚠ `);
        _$insertNode(_el$27, _el$28);
        _$setProp(_el$27, "marginTop", 1);
        _$setProp(_el$27, "width", "100%");
        _$insertNode(_el$28, _el$29);
        _$insert(_el$28, () => s().fold_authority.label, null);
        _$effect(_$p => _$setProp(_el$28, "fg", props.theme.warning, _$p));
        return _el$27;
      })();
    })(), null);
    _$insert(_el$17, (() => {
      var _c$4 = _$memo(() => !!s()?.memory_classifierProgress);
      return () => _c$4() && (() => {
        var _el$30 = _$createElement("box"),
          _el$31 = _$createElement("text"),
          _el$32 = _$createTextNode(`MemoryClassifier `),
          _el$33 = _$createTextNode(`: `),
          _el$35 = _$createTextNode(`/`),
          _el$36 = _$createTextNode(` processed`);
        _$insertNode(_el$30, _el$31);
        _$setProp(_el$30, "marginTop", 1);
        _$setProp(_el$30, "width", "100%");
        _$insertNode(_el$31, _el$32);
        _$insertNode(_el$31, _el$33);
        _$insertNode(_el$31, _el$35);
        _$insertNode(_el$31, _el$36);
        _$insert(_el$31, () => s().memory_classifierProgress.task, _el$33);
        _$insert(_el$31, () => s().memory_classifierProgress.processed, _el$35);
        _$insert(_el$31, () => s().memory_classifierProgress.total, _el$36);
        _$effect(_$p => _$setProp(_el$31, "fg", props.theme.warning, _$p));
        return _el$30;
      })();
    })(), null);
    _$insert(_el$17, (() => {
      var _c$5 = _$memo(() => !!(s() && s().inputTokens > 0));
      return () => _c$5() && (() => {
        var _el$37 = _$createElement("box");
        _$setProp(_el$37, "flexDirection", "column");
        _$insert(_el$37, (() => {
          var _c$8 = _$memo(() => (s()?.contextLimit ?? 0) > 0);
          return () => _c$8() && (() => {
            var _el$38 = _$createElement("box"),
              _el$39 = _$createElement("text"),
              _el$40 = _$createTextNode(` / `);
            _$insertNode(_el$38, _el$39);
            _$setProp(_el$38, "width", "100%");
            _$setProp(_el$38, "flexDirection", "row");
            _$setProp(_el$38, "justifyContent", "space-between");
            _$insert(_el$38, (() => {
              var _c$1 = _$memo(() => !!compactionOff());
              return () => _c$1() ? (() => {
                var _el$42 = _$createElement("text"),
                  _el$43 = _$createElement("b");
                _$insertNode(_el$42, _el$43);
                _$insert(_el$43, () => nativeCompactionContextLabel(s()));
                _$effect(_$p => _$setProp(_el$42, "fg", contextSummaryColor(), _$p));
                return _el$42;
              })() : (() => {
                var _el$44 = _$createElement("text"),
                  _el$45 = _$createElement("b"),
                  _el$46 = _$createTextNode(`%`),
                  _el$47 = _$createTextNode(` / `),
                  _el$49 = _$createTextNode(`%`);
                _$insertNode(_el$44, _el$45);
                _$insertNode(_el$44, _el$47);
                _$insertNode(_el$44, _el$49);
                _$insertNode(_el$45, _el$46);
                _$insert(_el$45, () => s().usagePercentage.toFixed(1), _el$46);
                _$insert(_el$44, () => formatThresholdPercent(s().executeThreshold), _el$49);
                _$insert(_el$44, () => s().executeThresholdClamped ? "*" : "", null);
                _$effect(_$p => _$setProp(_el$44, "fg", contextSummaryColor(), _$p));
                return _el$44;
              })();
            })(), _el$39);
            _$insertNode(_el$39, _el$40);
            _$insert(_el$39, () => compactTokens(s().inputTokens), _el$40);
            _$insert(_el$39, () => compactTokens(compactionOff() ? nativeContextLimit(s()) : s().contextLimit), null);
            _$effect(_$p => _$setProp(_el$39, "fg", contextSummaryColor(), _$p));
            return _el$38;
          })();
        })(), null);
        _$insert(_el$37, _$createComponent(TokenBreakdown, {
          get theme() {
            return props.theme;
          },
          get snapshot() {
            return s();
          },
          get collapsed() {
            return collapsed();
          }
        }), null);
        _$insert(_el$37, (() => {
          var _c$9 = _$memo(() => !!!collapsed());
          return () => _c$9() && (() => {
            var _el$50 = _$createElement("text");
            _$insertNode(_el$50, _$createTextNode(`Conversation includes reasoning estimates; hygiene excludes reasoning.`));
            _$effect(_$p => _$setProp(_el$50, "fg", props.theme.textMuted, _$p));
            return _el$50;
          })();
        })(), null);
        _$insert(_el$37, (() => {
          var _c$0 = _$memo(() => s().tailHygiene !== undefined);
          return () => _c$0() && _$createComponent(StatRow, {
            get theme() {
              return props.theme;
            },
            label: "Hygiene",
            get value() {
              return formatTailHygiene(s().tailHygiene);
            },
            get warning() {
              return !s().tailHygiene.evaluable;
            }
          });
        })(), null);
        _$effect(_$p => _$setProp(_el$37, "marginTop", collapsed() ? 0 : 1, _$p));
        return _el$37;
      })();
    })(), null);
    _$insert(_el$17, (() => {
      var _c$6 = _$memo(() => !!collapsed());
      return () => _c$6() && (() => {
        var _el$52 = _$createElement("box");
        _$setProp(_el$52, "width", "100%");
        _$setProp(_el$52, "flexDirection", "column");
        _$insert(_el$52, (() => {
          var _c$10 = _$memo(() => !!compactionOff());
          return () => _c$10() ? compactionOffSidebarRows(s()).map(row => _$createComponent(StatRow, {
            get theme() {
              return props.theme;
            },
            get label() {
              return row.label;
            },
            get value() {
              return row.value;
            },
            get accent() {
              return row.label === "Memories";
            },
            get dim() {
              return row.label !== "Memories";
            }
          })) : [(() => {
            var _el$53 = _$createElement("box"),
              _el$54 = _$createElement("text");
            _$insertNode(_el$53, _el$54);
            _$setProp(_el$53, "width", "100%");
            _$setProp(_el$53, "flexDirection", "row");
            _$setProp(_el$53, "justifyContent", "space-between");
            _$insertNode(_el$54, _$createTextNode(`HistorySummarizer`));
            _$insert(_el$53, (() => {
              var _c$11 = _$memo(() => !!s()?.history_summarizerRunning);
              return () => _c$11() ? (() => {
                var _el$66 = _$createElement("text");
                _$insertNode(_el$66, _$createTextNode(`comparting ⟳`));
                _$effect(_$p => _$setProp(_el$66, "fg", props.theme.warning, _$p));
                return _el$66;
              })() : (() => {
                var _el$68 = _$createElement("text");
                _$insertNode(_el$68, _$createTextNode(`idle`));
                _$effect(_$p => _$setProp(_el$68, "fg", props.theme.textMuted, _$p));
                return _el$68;
              })();
            })(), null);
            _$effect(_$p => _$setProp(_el$54, "fg", props.theme.textMuted, _$p));
            return _el$53;
          })(), _$createComponent(Show, {
            get when() {
              return s()?.memory_classifierProgress;
            },
            children: progress => (() => {
              var _el$70 = _$createElement("box"),
                _el$71 = _$createElement("text"),
                _el$73 = _$createElement("text"),
                _el$74 = _$createTextNode(` `),
                _el$75 = _$createTextNode(`/`);
              _$insertNode(_el$70, _el$71);
              _$insertNode(_el$70, _el$73);
              _$setProp(_el$70, "width", "100%");
              _$setProp(_el$70, "flexDirection", "row");
              _$setProp(_el$70, "justifyContent", "space-between");
              _$insertNode(_el$71, _$createTextNode(`MemoryClassifier`));
              _$insertNode(_el$73, _el$74);
              _$insertNode(_el$73, _el$75);
              _$insert(_el$73, () => progress().task, _el$74);
              _$insert(_el$73, () => progress().processed, _el$75);
              _$insert(_el$73, () => progress().total, null);
              _$effect(_p$ => {
                var _v$13 = props.theme.textMuted,
                  _v$14 = props.theme.warning;
                _v$13 !== _p$.e && (_p$.e = _$setProp(_el$71, "fg", _v$13, _p$.e));
                _v$14 !== _p$.t && (_p$.t = _$setProp(_el$73, "fg", _v$14, _p$.t));
                return _p$;
              }, {
                e: undefined,
                t: undefined
              });
              return _el$70;
            })()
          }), (() => {
            var _el$56 = _$createElement("box"),
              _el$57 = _$createElement("text"),
              _el$59 = _$createElement("text");
            _$insertNode(_el$56, _el$57);
            _$insertNode(_el$56, _el$59);
            _$setProp(_el$56, "width", "100%");
            _$setProp(_el$56, "flexDirection", "row");
            _$setProp(_el$56, "justifyContent", "space-between");
            _$insertNode(_el$57, _$createTextNode(`Memories`));
            _$insert(_el$59, (() => {
              var _c$12 = _$memo(() => !!(s()?.memoryState && s()?.memoryState !== "available"));
              return () => _c$12() ? formatMemoryStatus(s()) : formatMemoryCount(s() ?? {
                memoryCount: 0
              });
            })());
            _$effect(_p$ => {
              var _v$1 = props.theme.textMuted,
                _v$10 = s()?.memoryState && s()?.memoryState !== "available" ? props.theme.warning : props.theme.textMuted;
              _v$1 !== _p$.e && (_p$.e = _$setProp(_el$57, "fg", _v$1, _p$.e));
              _v$10 !== _p$.t && (_p$.t = _$setProp(_el$59, "fg", _v$10, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$56;
          })(), (() => {
            var _el$60 = _$createElement("box"),
              _el$61 = _$createElement("text"),
              _el$63 = _$createElement("text"),
              _el$64 = _$createTextNode(`C:`),
              _el$65 = _$createTextNode(` Q:`);
            _$insertNode(_el$60, _el$61);
            _$insertNode(_el$60, _el$63);
            _$setProp(_el$60, "width", "100%");
            _$setProp(_el$60, "flexDirection", "row");
            _$setProp(_el$60, "justifyContent", "space-between");
            _$insertNode(_el$61, _$createTextNode(`Status`));
            _$insertNode(_el$63, _el$64);
            _$insertNode(_el$63, _el$65);
            _$insert(_el$63, () => s()?.history_segmentCount ?? 0, _el$65);
            _$insert(_el$63, () => s()?.pendingOpsCount ?? 0, null);
            _$insert(_el$63, (() => {
              var _c$13 = _$memo(() => (s()?.sessionNoteCount ?? 0) > 0);
              return () => _c$13() ? ` N:${s().sessionNoteCount}` : "";
            })(), null);
            _$effect(_p$ => {
              var _v$11 = props.theme.textMuted,
                _v$12 = props.theme.textMuted;
              _v$11 !== _p$.e && (_p$.e = _$setProp(_el$61, "fg", _v$11, _p$.e));
              _v$12 !== _p$.t && (_p$.t = _$setProp(_el$63, "fg", _v$12, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$60;
          })()];
        })());
        return _el$52;
      })();
    })(), null);
    _$insert(_el$17, (() => {
      var _c$7 = _$memo(() => !!!collapsed());
      return () => _c$7() && [_$memo(() => _$memo(() => !!(!compactionOff() && sections().history_summarizer))() && [(() => {
        var _el$76 = _$createElement("box"),
          _el$77 = _$createElement("text"),
          _el$78 = _$createElement("b");
        _$insertNode(_el$76, _el$77);
        _$setProp(_el$76, "width", "100%");
        _$setProp(_el$76, "marginTop", 1);
        _$setProp(_el$76, "flexDirection", "row");
        _$setProp(_el$76, "justifyContent", "space-between");
        _$insertNode(_el$77, _el$78);
        _$insertNode(_el$78, _$createTextNode(`HistorySummarizer`));
        _$insert(_el$76, (() => {
          var _c$14 = _$memo(() => !!s()?.history_summarizerRunning);
          return () => _c$14() ? (() => {
            var _el$80 = _$createElement("text");
            _$insertNode(_el$80, _$createTextNode(`comparting ⟳`));
            _$effect(_$p => _$setProp(_el$80, "fg", props.theme.warning, _$p));
            return _el$80;
          })() : (() => {
            var _el$82 = _$createElement("text");
            _$insertNode(_el$82, _$createTextNode(`idle`));
            _$effect(_$p => _$setProp(_el$82, "fg", props.theme.textMuted, _$p));
            return _el$82;
          })();
        })(), null);
        _$effect(_$p => _$setProp(_el$77, "fg", props.theme.text, _$p));
        return _el$76;
      })(), _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "HistorySegments",
        get value() {
          return String(s()?.history_segmentCount ?? 0);
        }
      })]), _$memo(() => _$memo(() => !!sections().memory)() && [_$createComponent(SectionHeader, {
        get theme() {
          return props.theme;
        },
        title: "Memory"
      }), _$memo(() => _$memo(() => !!compactionOff())() ? compactionOffSidebarRows(s()).filter(row => row.label === "Memories").map(row => _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        get label() {
          return row.label;
        },
        get value() {
          return row.value;
        },
        accent: true
      })) : _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "Memories",
        get value() {
          return formatMemoryStatus(s() ?? {
            memoryCount: 0,
            memoryState: null
          });
        },
        accent: true
      }))]), _$memo(() => _$memo(() => !!(sections().status && (compactionOff() ? compactionOffSidebarRows(s()).some(row => row.label !== "Memories") : (s()?.pendingOpsCount ?? 0) > 0 || (s()?.sessionNoteCount ?? 0) > 0 || (s()?.readyConditionalNoteCount ?? 0) > 0)))() && [_$createComponent(SectionHeader, {
        get theme() {
          return props.theme;
        },
        title: "Status"
      }), _$memo(() => _$memo(() => !!compactionOff())() ? compactionOffSidebarRows(s()).filter(row => row.label !== "Memories").map(row => _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        get label() {
          return row.label;
        },
        get value() {
          return row.value;
        },
        dim: true
      })) : [_$memo(() => _$memo(() => (s()?.pendingOpsCount ?? 0) > 0)() && _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "Queue",
        get value() {
          return `${s().pendingOpsCount} pending`;
        },
        warning: true
      })), _$memo(() => _$memo(() => (s()?.sessionNoteCount ?? 0) > 0)() && _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "Notes",
        get value() {
          return String(s().sessionNoteCount);
        }
      })), _$memo(() => _$memo(() => (s()?.readyConditionalNoteCount ?? 0) > 0)() && _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "Conditional Notes",
        get value() {
          return `${s().readyConditionalNoteCount} ready`;
        },
        accent: true
      }))])]), _$memo(() => _$memo(() => !!(sections().memory_classifier && (s()?.lastMemoryClassifierRunAt || s()?.memory_classifierProgress)))() && [_$createComponent(SectionHeader, {
        get theme() {
          return props.theme;
        },
        title: "MemoryClassifier"
      }), _$createComponent(Show, {
        get when() {
          return s()?.memory_classifierProgress;
        },
        children: progress => _$createComponent(StatRow, {
          get theme() {
            return props.theme;
          },
          label: "Current",
          get value() {
            return `${progress().task} ${progress().processed}/${progress().total}`;
          },
          warning: true
        })
      }), _$createComponent(Show, {
        get when() {
          return s()?.lastMemoryClassifierRunAt;
        },
        children: lastRunAt => _$createComponent(StatRow, {
          get theme() {
            return props.theme;
          },
          label: "Last run",
          get value() {
            return relativeTime(lastRunAt());
          },
          dim: true
        })
      }), _$createComponent(For, {
        get each() {
          return Object.entries(s()?.memory_classifierBacklog ?? {});
        },
        children: ([task, backlog]) => _$createComponent(StatRow, {
          get theme() {
            return props.theme;
          },
          label: task,
          get value() {
            return `${backlog.pending}/${backlog.total}`;
          },
          dim: true
        })
      })]), _$memo(() => _$memo(() => !!(sections().stats && s()?.totalInputTokens != null))() && [_$createComponent(SectionHeader, {
        get theme() {
          return props.theme;
        },
        title: "Stats"
      }), _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "Total tokens",
        get value() {
          return compactTokens(s().totalInputTokens ?? 0);
        },
        dim: true
      })])];
    })(), null);
    _$effect(_p$ => {
      var _v$7 = props.theme.borderActive,
        _v$8 = props.theme.accent,
        _v$9 = badgeTextColor(props.theme.accent, props.theme.background),
        _v$0 = props.theme.textMuted;
      _v$7 !== _p$.e && (_p$.e = _$setProp(_el$17, "borderColor", _v$7, _p$.e));
      _v$8 !== _p$.t && (_p$.t = _$setProp(_el$19, "backgroundColor", _v$8, _p$.t));
      _v$9 !== _p$.a && (_p$.a = _$setProp(_el$20, "fg", _v$9, _p$.a));
      _v$0 !== _p$.o && (_p$.o = _$setProp(_el$22, "fg", _v$0, _p$.o));
      return _p$;
    }, {
      e: undefined,
      t: undefined,
      a: undefined,
      o: undefined
    });
    return _el$17;
  })();
};
export function createSidebarContentSlot(api) {
  const seedRoot = readTuiPreferencesFileSync();
  const controller = createSidebarController(resolveEidnaraPrefs(seedRoot));
  const effectiveOrder = computeEffectiveOrder(seedRoot, PLUGIN_KEY, DEFAULT_SLOT_ORDER);
  return {
    order: effectiveOrder,
    dispose: controller.dispose,
    slots: {
      sidebar_content: (ctx, value) => {
        const theme = createMemo(() => ctx.theme.current);
        return _$createComponent(SidebarContent, {
          api: api,
          sessionID: () => value.session_id,
          get theme() {
            return theme();
          },
          controller: controller
        });
      }
    }
  };
}