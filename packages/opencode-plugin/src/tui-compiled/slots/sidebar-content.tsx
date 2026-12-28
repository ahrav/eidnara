import { createComponent as _$createComponent } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createTextNode as _$createTextNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { effect as _$effect } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insertNode as _$insertNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { memo as _$memo } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insert as _$insert } from "opentui:runtime-module:%40opentui%2Fsolid";
import { setProp as _$setProp } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createElement as _$createElement } from "opentui:runtime-module:%40opentui%2Fsolid";
/** @jsxImportSource @opentui/solid */

import { createEffect, createMemo, createSignal, on, onCleanup } from "opentui:runtime-module:solid-js";
import packageJson from "../../../package.json";
import { formatThresholdPercent } from "../../shared/format-threshold";
import { formatTailHygiene } from "../../shared/tail-hygiene-status";
import { computeEffectiveOrder, DEFAULT_SLOT_ORDER, PLUGIN_KEY, queueTuiPreferenceUpdate, readTuiPreferencesFile, readTuiPreferencesFileSync, resolveEidnaraPrefs, watchTuiPreferences } from "../../shared/tui-preferences";
import { badgeTextColor } from "../badge-contrast";
import { nativeCompactionContextLabel, nativeContextLimit } from "../compaction-off";
import { loadSidebarSnapshot } from "../data/session-rpc";
import { EVERYTHING_ELSE, EVERYTHING_ELSE_NOTE, memoryRootRows, offRow, sidebarValues, summarizerState } from "../sidebar-values";
const SINGLE_BORDER = {
  type: "single"
};
const REFRESH_DEBOUNCE_MS = 150;
const RUNNING_REFRESH_MS = 5_000;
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
    if (!s) return result;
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

    // What the count of the history leaves of the input. The plugin measures no other part, so the row
    // stands for all of them, and it stays where it is zero.
    result.push({
      tokens: s.conversationTokens,
      color: COLORS.conversation,
      label: EVERYTHING_ELSE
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
  const totalTokens = createMemo(() => props.snapshot?.inputTokens || 1);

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
            var _el$6 = _$createElement("box"),
              _el$7 = _$createElement("text"),
              _el$8 = _$createElement("text"),
              _el$9 = _$createTextNode(` (`),
              _el$0 = _$createTextNode(`%)`);
            _$insertNode(_el$6, _el$7);
            _$insertNode(_el$6, _el$8);
            _$setProp(_el$6, "width", "100%");
            _$setProp(_el$6, "flexDirection", "row");
            _$setProp(_el$6, "justifyContent", "space-between");
            _$insert(_el$7, () => seg.label);
            _$insertNode(_el$8, _el$9);
            _$insertNode(_el$8, _el$0);
            _$insert(_el$8, () => compactTokens(seg.tokens), _el$9);
            _$insert(_el$8, pct, _el$0);
            _$effect(_p$ => {
              var _v$3 = seg.color,
                _v$4 = props.theme.textMuted;
              _v$3 !== _p$.e && (_p$.e = _$setProp(_el$7, "fg", _v$3, _p$.e));
              _v$4 !== _p$.t && (_p$.t = _$setProp(_el$8, "fg", _v$4, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$6;
          })();
        }), _el$5);
        _$insert(_el$5, EVERYTHING_ELSE_NOTE);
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
    var _el$1 = _$createElement("box"),
      _el$10 = _$createElement("text"),
      _el$11 = _$createElement("text"),
      _el$12 = _$createElement("b");
    _$insertNode(_el$1, _el$10);
    _$insertNode(_el$1, _el$11);
    _$setProp(_el$1, "width", "100%");
    _$setProp(_el$1, "flexDirection", "row");
    _$setProp(_el$1, "justifyContent", "space-between");
    _$setProp(_el$1, "gap", 1);
    _$setProp(_el$10, "flexShrink", 0);
    _$insert(_el$10, () => props.label);
    _$insertNode(_el$11, _el$12);
    _$insert(_el$12, () => props.value);
    _$effect(_p$ => {
      var _v$5 = props.theme.textMuted,
        _v$6 = fg();
      _v$5 !== _p$.e && (_p$.e = _$setProp(_el$10, "fg", _v$5, _p$.e));
      _v$6 !== _p$.t && (_p$.t = _$setProp(_el$11, "fg", _v$6, _p$.t));
      return _p$;
    }, {
      e: undefined,
      t: undefined
    });
    return _el$1;
  })();
};
const SectionHeader = props => (() => {
  var _el$13 = _$createElement("box"),
    _el$14 = _$createElement("text"),
    _el$15 = _$createElement("b");
  _$insertNode(_el$13, _el$14);
  _$setProp(_el$13, "width", "100%");
  _$setProp(_el$13, "marginTop", 1);
  _$insertNode(_el$14, _el$15);
  _$insert(_el$15, () => props.title);
  _$effect(_$p => _$setProp(_el$14, "fg", props.theme.text, _$p));
  return _el$13;
})();
const SidebarContent = props => {
  const [answer, setAnswer] = createSignal(null);
  const off = createMemo(() => offRow(answer()));
  const collapsed = props.controller.collapsed;
  const sections = () => props.controller.prefs().sections;
  const headerLabel = () => props.controller.prefs().header.label;
  let refreshTimer;
  let snapshotRequestSequence = 0;
  let summaryWasOpen = false;
  const refresh = () => {
    const sid = props.sessionID();
    if (!sid) return;
    const sequence = ++snapshotRequestSequence;
    const directory = props.api.state.path.directory ?? "";
    void loadSidebarSnapshot(sid, directory).then(data => {
      if (props.sessionID() !== sid || sequence !== snapshotRequestSequence) return;
      // No event tells the end of a summary, which can come long behind the turn, nor that a
      // failed read would succeed by now. So the sidebar asks again behind an answer that leaves
      // it open, and behind none at all. Between a failed model and the next one of the chain the
      // daemon shows no run for a moment, so one more look follows the last open answer. That look
      // can meet another such moment.
      const summaryIsOpen = typeof data === "string" || data?.history_summarizerRunning !== false;
      if ((summaryIsOpen || summaryWasOpen) && !refreshTimer) {
        scheduleRefresh(RUNNING_REFRESH_MS);
      }
      summaryWasOpen = summaryIsOpen;
      // Behind the timer, so that a drawing that throws does not end the looks.
      setAnswer(data ?? null);
      try {
        props.api.renderer.requestRender();
      } catch {}
    }).catch(() => {});
  };
  const scheduleRefresh = (delay = REFRESH_DEBOUNCE_MS) => {
    if (refreshTimer) clearTimeout(refreshTimer);
    refreshTimer = setTimeout(() => {
      refreshTimer = undefined;
      refresh();
    }, delay);
  };
  onCleanup(() => {
    if (refreshTimer) clearTimeout(refreshTimer);
    // An answer still on its way then finds a newer request and draws nothing.
    snapshotRequestSequence += 1;
  });
  createEffect(on(props.sessionID, () => {
    setAnswer(null);
    summaryWasOpen = false;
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
  const s = createMemo(() => {
    const shown = answer();
    return typeof shown === "string" ? null : shown;
  });
  const values = createMemo(() => sidebarValues(s()));
  const rootRows = () => memoryRootRows(s()).map(({
    label,
    root
  }) => _$createComponent(StatRow, {
    get theme() {
      return props.theme;
    },
    label: label,
    value: root,
    dim: true
  }));
  const compactionOff = () => s()?.compaction_enabled === false;
  const summarizerColor = () => {
    const shown = s();
    return shown && summarizerState(shown).warns ? props.theme.warning : props.theme.textMuted;
  };
  const contextSummaryColor = createMemo(() => {
    if (compactionOff()) return props.theme.accent;
    const usage = s()?.usagePercentage ?? 0;
    if (usage >= 80) return props.theme.error;
    if (usage >= 65) return props.theme.warning;
    return props.theme.accent;
  });
  return (() => {
    var _el$16 = _$createElement("box"),
      _el$17 = _$createElement("box"),
      _el$18 = _$createElement("box"),
      _el$19 = _$createElement("text"),
      _el$20 = _$createElement("b"),
      _el$21 = _$createElement("text"),
      _el$22 = _$createTextNode(`v`);
    _$insertNode(_el$16, _el$17);
    _$setProp(_el$16, "width", "100%");
    _$setProp(_el$16, "flexDirection", "column");
    _$setProp(_el$16, "border", SINGLE_BORDER);
    _$setProp(_el$16, "paddingTop", 1);
    _$setProp(_el$16, "paddingBottom", 1);
    _$setProp(_el$16, "paddingLeft", 1);
    _$setProp(_el$16, "paddingRight", 1);
    _$insertNode(_el$17, _el$18);
    _$insertNode(_el$17, _el$21);
    _$setProp(_el$17, "flexDirection", "row");
    _$setProp(_el$17, "justifyContent", "space-between");
    _$setProp(_el$17, "alignItems", "center");
    _$setProp(_el$17, "onMouseDown", () => props.controller.toggleCollapsed());
    _$insertNode(_el$18, _el$19);
    _$setProp(_el$18, "paddingLeft", 1);
    _$setProp(_el$18, "paddingRight", 1);
    _$insertNode(_el$19, _el$20);
    _$insert(_el$20, () => collapsed() ? "▶ " : "▼ ", null);
    _$insert(_el$20, headerLabel, null);
    _$insertNode(_el$21, _el$22);
    _$insert(_el$21, () => packageJson.version, null);
    _$insert(_el$16, (() => {
      var _c$2 = _$memo(() => !!off());
      return () => _c$2() && (() => {
        var _el$23 = _$createElement("box"),
          _el$24 = _$createElement("text"),
          _el$25 = _$createTextNode(`⚠ `);
        _$insertNode(_el$23, _el$24);
        _$setProp(_el$23, "marginTop", 1);
        _$setProp(_el$23, "width", "100%");
        _$insertNode(_el$24, _el$25);
        _$insert(_el$24, off, null);
        _$effect(_$p => _$setProp(_el$24, "fg", props.theme.warning, _$p));
        return _el$23;
      })();
    })(), null);
    _$insert(_el$16, (() => {
      var _c$3 = _$memo(() => !!s()?.lastTransformError);
      return () => _c$3() && (() => {
        var _el$26 = _$createElement("box"),
          _el$27 = _$createElement("text"),
          _el$28 = _$createTextNode(`⚠ `);
        _$insertNode(_el$26, _el$27);
        _$setProp(_el$26, "marginTop", 1);
        _$setProp(_el$26, "width", "100%");
        _$insertNode(_el$27, _el$28);
        _$insert(_el$27, () => s().lastTransformError, null);
        _$effect(_$p => _$setProp(_el$27, "fg", props.theme.error, _$p));
        return _el$26;
      })();
    })(), null);
    _$insert(_el$16, (() => {
      var _c$4 = _$memo(() => !!s()?.fold_authority?.label);
      return () => _c$4() && (() => {
        var _el$29 = _$createElement("box"),
          _el$30 = _$createElement("text"),
          _el$31 = _$createTextNode(`⚠ `);
        _$insertNode(_el$29, _el$30);
        _$setProp(_el$29, "marginTop", 1);
        _$setProp(_el$29, "width", "100%");
        _$insertNode(_el$30, _el$31);
        _$insert(_el$30, () => s().fold_authority.label, null);
        _$effect(_$p => _$setProp(_el$30, "fg", props.theme.warning, _$p));
        return _el$29;
      })();
    })(), null);
    _$insert(_el$16, (() => {
      var _c$5 = _$memo(() => !!s()?.summarizerNotice?.short);
      return () => _c$5() && (() => {
        var _el$32 = _$createElement("box"),
          _el$33 = _$createElement("text"),
          _el$34 = _$createTextNode(`⚠ `),
          _el$35 = _$createTextNode(`. /eidnara-status says what to do.`);
        _$insertNode(_el$32, _el$33);
        _$setProp(_el$32, "marginTop", 1);
        _$setProp(_el$32, "width", "100%");
        _$insertNode(_el$33, _el$34);
        _$insertNode(_el$33, _el$35);
        _$insert(_el$33, () => s().summarizerNotice.short, _el$35);
        _$effect(_$p => _$setProp(_el$33, "fg", props.theme.warning, _$p));
        return _el$32;
      })();
    })(), null);
    _$insert(_el$16, (() => {
      var _c$6 = _$memo(() => !!(s() && s().inputTokens > 0));
      return () => _c$6() && (() => {
        var _el$36 = _$createElement("box");
        _$setProp(_el$36, "flexDirection", "column");
        _$insert(_el$36, (() => {
          var _c$9 = _$memo(() => (s()?.contextLimit ?? 0) > 0);
          return () => _c$9() && (() => {
            var _el$37 = _$createElement("box"),
              _el$38 = _$createElement("text"),
              _el$39 = _$createTextNode(` / `);
            _$insertNode(_el$37, _el$38);
            _$setProp(_el$37, "width", "100%");
            _$setProp(_el$37, "flexDirection", "row");
            _$setProp(_el$37, "justifyContent", "space-between");
            _$insert(_el$37, (() => {
              var _c$1 = _$memo(() => !!compactionOff());
              return () => _c$1() ? (() => {
                var _el$41 = _$createElement("text"),
                  _el$42 = _$createElement("b");
                _$insertNode(_el$41, _el$42);
                _$insert(_el$42, () => nativeCompactionContextLabel(s()));
                _$effect(_$p => _$setProp(_el$41, "fg", contextSummaryColor(), _$p));
                return _el$41;
              })() : (() => {
                var _el$43 = _$createElement("text"),
                  _el$44 = _$createElement("b"),
                  _el$45 = _$createTextNode(`%`),
                  _el$46 = _$createTextNode(` / `),
                  _el$48 = _$createTextNode(`%`);
                _$insertNode(_el$43, _el$44);
                _$insertNode(_el$43, _el$46);
                _$insertNode(_el$43, _el$48);
                _$insertNode(_el$44, _el$45);
                _$insert(_el$44, () => s().usagePercentage.toFixed(1), _el$45);
                _$insert(_el$43, () => formatThresholdPercent(s().executeThreshold), _el$48);
                _$insert(_el$43, () => s().executeThresholdClamped ? "*" : "", null);
                _$effect(_$p => _$setProp(_el$43, "fg", contextSummaryColor(), _$p));
                return _el$43;
              })();
            })(), _el$38);
            _$insertNode(_el$38, _el$39);
            _$insert(_el$38, () => compactTokens(s().inputTokens), _el$39);
            _$insert(_el$38, () => compactTokens(compactionOff() ? nativeContextLimit(s()) : s().contextLimit), null);
            _$effect(_$p => _$setProp(_el$38, "fg", contextSummaryColor(), _$p));
            return _el$37;
          })();
        })(), null);
        _$insert(_el$36, _$createComponent(TokenBreakdown, {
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
        _$insert(_el$36, (() => {
          var _c$0 = _$memo(() => s()?.tailHygiene !== undefined);
          return () => _c$0() && _$createComponent(StatRow, {
            get theme() {
              return props.theme;
            },
            label: "Hygiene",
            get value() {
              return formatTailHygiene(s().tailHygiene);
            },
            get warning() {
              return s()?.tailHygiene?.evaluable === false;
            }
          });
        })(), null);
        _$effect(_$p => _$setProp(_el$36, "marginTop", collapsed() ? 0 : 1, _$p));
        return _el$36;
      })();
    })(), null);
    _$insert(_el$16, (() => {
      var _c$7 = _$memo(() => !!(collapsed() && !off()));
      return () => _c$7() && (() => {
        var _el$49 = _$createElement("box");
        _$setProp(_el$49, "width", "100%");
        _$setProp(_el$49, "flexDirection", "column");
        _$insert(_el$49, (() => {
          var _c$10 = _$memo(() => !!compactionOff());
          return () => _c$10() ? _$createComponent(StatRow, {
            get theme() {
              return props.theme;
            },
            label: "Memories",
            get value() {
              return values().memories;
            },
            accent: true
          }) : [(() => {
            var _el$50 = _$createElement("box"),
              _el$51 = _$createElement("text"),
              _el$53 = _$createElement("text");
            _$insertNode(_el$50, _el$51);
            _$insertNode(_el$50, _el$53);
            _$setProp(_el$50, "width", "100%");
            _$setProp(_el$50, "flexDirection", "row");
            _$setProp(_el$50, "justifyContent", "space-between");
            _$insertNode(_el$51, _$createTextNode(`HistorySummarizer`));
            _$insert(_el$53, () => values().summarizer);
            _$effect(_p$ => {
              var _v$1 = props.theme.textMuted,
                _v$10 = summarizerColor();
              _v$1 !== _p$.e && (_p$.e = _$setProp(_el$51, "fg", _v$1, _p$.e));
              _v$10 !== _p$.t && (_p$.t = _$setProp(_el$53, "fg", _v$10, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$50;
          })(), (() => {
            var _el$54 = _$createElement("box"),
              _el$55 = _$createElement("text"),
              _el$57 = _$createElement("text");
            _$insertNode(_el$54, _el$55);
            _$insertNode(_el$54, _el$57);
            _$setProp(_el$54, "width", "100%");
            _$setProp(_el$54, "flexDirection", "row");
            _$setProp(_el$54, "justifyContent", "space-between");
            _$setProp(_el$54, "gap", 1);
            _$insertNode(_el$55, _$createTextNode(`Memories`));
            _$setProp(_el$55, "flexShrink", 0);
            _$insert(_el$57, () => values().memories);
            _$effect(_p$ => {
              var _v$11 = props.theme.textMuted,
                _v$12 = s() && s()?.memoryState !== "available" ? props.theme.warning : props.theme.textMuted;
              _v$11 !== _p$.e && (_p$.e = _$setProp(_el$55, "fg", _v$11, _p$.e));
              _v$12 !== _p$.t && (_p$.t = _$setProp(_el$57, "fg", _v$12, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$54;
          })(), _$memo(rootRows), (() => {
            var _el$58 = _$createElement("box"),
              _el$59 = _$createElement("text"),
              _el$61 = _$createElement("text");
            _$insertNode(_el$58, _el$59);
            _$insertNode(_el$58, _el$61);
            _$setProp(_el$58, "width", "100%");
            _$setProp(_el$58, "flexDirection", "row");
            _$setProp(_el$58, "justifyContent", "space-between");
            _$insertNode(_el$59, _$createTextNode(`Status`));
            _$insert(_el$61, () => values().status);
            _$effect(_p$ => {
              var _v$13 = props.theme.textMuted,
                _v$14 = props.theme.textMuted;
              _v$13 !== _p$.e && (_p$.e = _$setProp(_el$59, "fg", _v$13, _p$.e));
              _v$14 !== _p$.t && (_p$.t = _$setProp(_el$61, "fg", _v$14, _p$.t));
              return _p$;
            }, {
              e: undefined,
              t: undefined
            });
            return _el$58;
          })()];
        })(), null);
        _$insert(_el$49, (() => {
          var _c$11 = _$memo(() => !!compactionOff());
          return () => _c$11() && rootRows();
        })(), null);
        return _el$49;
      })();
    })(), null);
    _$insert(_el$16, (() => {
      var _c$8 = _$memo(() => !!(!collapsed() && !off()));
      return () => _c$8() && [_$memo(() => _$memo(() => !!(!compactionOff() && sections().history_summarizer))() && [(() => {
        var _el$62 = _$createElement("box"),
          _el$63 = _$createElement("text"),
          _el$64 = _$createElement("b"),
          _el$66 = _$createElement("text");
        _$insertNode(_el$62, _el$63);
        _$insertNode(_el$62, _el$66);
        _$setProp(_el$62, "width", "100%");
        _$setProp(_el$62, "marginTop", 1);
        _$setProp(_el$62, "flexDirection", "row");
        _$setProp(_el$62, "justifyContent", "space-between");
        _$insertNode(_el$63, _el$64);
        _$insertNode(_el$64, _$createTextNode(`HistorySummarizer`));
        _$insert(_el$66, () => values().summarizer);
        _$effect(_p$ => {
          var _v$15 = props.theme.text,
            _v$16 = summarizerColor();
          _v$15 !== _p$.e && (_p$.e = _$setProp(_el$63, "fg", _v$15, _p$.e));
          _v$16 !== _p$.t && (_p$.t = _$setProp(_el$66, "fg", _v$16, _p$.t));
          return _p$;
        }, {
          e: undefined,
          t: undefined
        });
        return _el$62;
      })(), _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "HistorySegments",
        get value() {
          return values().segments;
        }
      })]), _$memo(() => _$memo(() => !!sections().memory)() && [_$createComponent(SectionHeader, {
        get theme() {
          return props.theme;
        },
        title: "Memory"
      }), _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "Memories",
        get value() {
          return values().memories;
        },
        accent: true
      }), _$memo(rootRows)]), _$memo(() => _$memo(() => !!(sections().status && !compactionOff() && (s()?.pendingOpsCount ?? 0) > 0))() && [_$createComponent(SectionHeader, {
        get theme() {
          return props.theme;
        },
        title: "Status"
      }), _$createComponent(StatRow, {
        get theme() {
          return props.theme;
        },
        label: "Queue",
        get value() {
          return `${s().pendingOpsCount} pending`;
        },
        warning: true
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
      _v$7 !== _p$.e && (_p$.e = _$setProp(_el$16, "borderColor", _v$7, _p$.e));
      _v$8 !== _p$.t && (_p$.t = _$setProp(_el$18, "backgroundColor", _v$8, _p$.t));
      _v$9 !== _p$.a && (_p$.a = _$setProp(_el$19, "fg", _v$9, _p$.a));
      _v$0 !== _p$.o && (_p$.o = _$setProp(_el$21, "fg", _v$0, _p$.o));
      return _p$;
    }, {
      e: undefined,
      t: undefined,
      a: undefined,
      o: undefined
    });
    return _el$16;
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