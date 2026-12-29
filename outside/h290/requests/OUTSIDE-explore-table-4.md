OUTSIDE explore: table 4 of 4: every key of the configuration schema with its default and whether the product reads it, and the settings that stand outside the schema

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), the default branch's tip `64398ec5b`. This is the list that tables 1 to 3 draw their rows from; what a person observes of each key stands word for word in the schema's own text, which `outside/h290/tables/schema-leaves.tsv` on my branch holds beside each key (`bun outside/h290/rig/schema-leaves.ts`).

**The schema** (`assets/eidnara.schema.json`): 110 keys below its top; 14 on, 13 off, 16 a number, 6 another value, 61 unset; 30 accepted without effect by the product's own list (`packages/opencode-plugin/src/config/keys-without-effect.ts`), which agrees key for key with the schema's text. "Read: yes" below means that the key is not on that list; I did not follow each of the 80 to its reader; my runs set or varied 26 of them. Three keys have a default in code that the schema's `default` member does not state: `protected_tags` (20), `project_docs.files` (`ARCHITECTURE.md`, `STRUCTURE.md`), `history_summarizer.context_limit_tokens` (128,000). One schema serves both plugins and the daemon; `todowrite.*` and `pi.*` act in Pi alone, and the guidance of `system_prompt_injection` in OpenCode alone.

| Key | Default | Read | Whose file |
|---|---|---|---|
| `disabled_hooks` | unset | no: accepted without effect |  |
| `command` | unset | yes |  |
| `enabled` | true | yes |  |
| `allow_home_project` | false | yes | the user's alone |
| `language` | unset | yes | the user's alone |
| `principal` | unset | yes | the user's alone |
| `history_summarizer.model` | unset | yes |  |
| `history_summarizer.temperature` | unset | no: accepted without effect |  |
| `history_summarizer.top_p` | unset | no: accepted without effect |  |
| `history_summarizer.prompt` | unset | no: accepted without effect |  |
| `history_summarizer.tools` | unset | no: accepted without effect |  |
| `history_summarizer.disable` | unset | yes | the user's alone |
| `history_summarizer.description` | unset | no: accepted without effect |  |
| `history_summarizer.mode` | unset | no: accepted without effect |  |
| `history_summarizer.color` | unset | no: accepted without effect |  |
| `history_summarizer.maxSteps` | unset | no: accepted without effect |  |
| `history_summarizer.permission.edit` | unset | no: accepted without effect |  |
| `history_summarizer.permission.bash` | unset | no: accepted without effect |  |
| `history_summarizer.permission.webfetch` | unset | no: accepted without effect |  |
| `history_summarizer.permission.doom_loop` | unset | no: accepted without effect |  |
| `history_summarizer.permission.external_directory` | unset | no: accepted without effect |  |
| `history_summarizer.maxTokens` | unset | no: accepted without effect |  |
| `history_summarizer.variant` | unset | no: accepted without effect |  |
| `history_summarizer.fallback_models` | unset | yes |  |
| `history_summarizer.module_model` | unset | yes | the user's alone |
| `history_summarizer.module_fallback_models` | unset | yes | the user's alone |
| `history_summarizer.context_limit_tokens` | unset | yes | the user's alone |
| `history_summarizer.thinking_level` | unset | no: accepted without effect |  |
| `history_summarizer.disallowed_tools` | [] | no: accepted without effect |  |
| `cache_ttl` | "5m" | yes | the user's alone |
| `prompt_surface.default` | "full" | yes |  |
| `prompt_surface.models` | unset | yes |  |
| `prompt_surface.guidance_override_path` | unset | yes | the user's alone |
| `prompt_surface.tool_descriptions` | unset | yes | the user's alone |
| `output_reserve` | unset | yes | the user's alone |
| `models.window_overlay_path` | unset | yes |  |
| `toast_duration_ms` | 5000 | yes |  |
| `execute_threshold_percentage` | 65 | yes |  |
| `execute_threshold_tokens.default` | unset | yes |  |
| `protected_tags` | unset | yes |  |
| `clear_reasoning_age` | 50 | yes |  |
| `history_budget_percentage` | 0.15 | yes |  |
| `history_summarizer_timeout_ms` | 300000 | no: accepted without effect |  |
| `commit_cluster_trigger.enabled` | true | no: accepted without effect |  |
| `commit_cluster_trigger.min_clusters` | 3 | no: accepted without effect |  |
| `system_prompt_injection.enabled` | true | yes |  |
| `system_prompt_injection.skip_signatures` | ["<!-- eidnara: skip -->"] | yes |  |
| `sqlite.cache_size_mb` | 64 | no: accepted without effect |  |
| `sqlite.mmap_size_mb` | 0 | no: accepted without effect |  |
| `storage.enforce_private_permissions` | true | no: accepted without effect |  |
| `host.connection_file` | unset | yes |  |
| `shadow_embedding.enabled` | false | no: accepted without effect |  |
| `source_capture.enabled` | false | yes | the user's alone |
| `retention.transient_tools` | unset | yes | the user's alone |
| `contradiction_candidates.enabled` | false | yes | the user's alone |
| `verifier.enabled` | false | yes | the user's alone |
| `memory_reviewer.enabled` | false | yes | the user's alone |
| `memory_reviewer.model` | unset | yes | the user's alone |
| `memory_reviewer.stage1_model` | unset | yes | the user's alone |
| `memory_reviewer.apply` | "contest" | yes | the user's alone |
| `memory_reviewer.classifier` | unset | yes | the user's alone |
| `memory_reviewer.review` | "session" | yes | the user's alone |
| `project_docs.files` | unset | yes | the user's alone |
| `temporal_awareness` | true | yes |  |
| `keep_subagents` | false | yes |  |
| `fail_closed_blocking` | true | no: accepted without effect |  |
| `compaction.enabled` | true | yes |  |
| `todowrite.enabled` | true | yes |  |
| `todowrite.overlay` | true | yes |  |
| `pi.subagent_extensions` | unset | yes | the user's alone |
| `smart_drops` | false | yes |  |
| `terse_text_compression.enabled` | false | yes |  |
| `terse_text_compression.min_chars` | 500 | yes |  |
| `memory.enabled` | true | yes |  |
| `memory.injection_budget_tokens` | 4000 | yes | the user's alone |
| `memory.auto_inject.enabled` | true | yes | the user's alone |
| `memory.auto_promote` | true | yes |  |
| `memory.auto_capture` | true | yes |  |
| `memory.pasted_text.enabled` | false | yes | the user's alone |
| `memory.statement_reading.enabled` | false | yes | the user's alone |
| `memory.statement_reading.model` | unset | yes | the user's alone |
| `memory.statement_reading.changes` | false | yes | the user's alone |
| `memory.retrieval_count_promotion_threshold` | 3 | no: accepted without effect |  |
| `memory.auto_search.enabled` | true | yes |  |
| `memory.auto_search.score_threshold` | 0.6 | yes |  |
| `memory.auto_search.min_prompt_chars` | 20 | yes |  |
| `memory.git_commit_indexing.enabled` | false | no: accepted without effect |  |
| `memory.git_commit_indexing.since_days` | 365 | no: accepted without effect |  |
| `memory.git_commit_indexing.max_commits` | 2000 | no: accepted without effect |  |
| `context_researcher.model` | unset | yes |  |
| `context_researcher.temperature` | unset | yes |  |
| `context_researcher.top_p` | unset | yes |  |
| `context_researcher.prompt` | unset | yes |  |
| `context_researcher.tools` | unset | yes |  |
| `context_researcher.disable` | unset | yes |  |
| `context_researcher.description` | unset | yes |  |
| `context_researcher.mode` | unset | yes |  |
| `context_researcher.color` | unset | yes |  |
| `context_researcher.maxSteps` | unset | yes |  |
| `context_researcher.permission.edit` | unset | yes |  |
| `context_researcher.permission.bash` | unset | yes |  |
| `context_researcher.permission.webfetch` | unset | yes |  |
| `context_researcher.permission.doom_loop` | unset | yes |  |
| `context_researcher.permission.external_directory` | unset | yes |  |
| `context_researcher.maxTokens` | unset | yes |  |
| `context_researcher.variant` | unset | yes |  |
| `context_researcher.fallback_models` | unset | yes |  |
| `context_researcher.timeout_ms` | 30000 | yes |  |
| `context_researcher.system_prompt` | unset | yes |  |
| `context_researcher.thinking_level` | unset | yes |  |

**Outside the schema.**

| Setting | Default | Where it is read | Named in the README |
|---|---|---|---|
| `EIDNARA_LOG_LEVEL` (environment of the harness) | unset, which is `debug`; `info`, `warn`, `error`, `off` | `packages/opencode-plugin/src/shared/logger.ts`, for both plugins | no |
| `EIDNARA_LOG_PATH` (environment of the harness) | unset: `eidnara.log` of the harness under `eidnara-<user id>` in the temporary directory, 16 MiB and one full file before it | the same file | no; the README names the default place |
| `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME`, `TMPDIR` | the system's | the plugins, the CLI and the daemon, each by its own environment | yes |
| the tool mode's `--tools '<bind>'` | none: the launch states the binding | `eidnara-host gateway` | yes |
| the tool mode's `--deadline-ms` | 5,000, from 1 to 5,000 | `eidnara-host gateway` | yes |
| the gateway's `--scan-bound` | 131,072 records | `eidnara-host gateway` | yes |
| a Find's `limit` | none: the caller gives 1 to 32 | the tool `memory_find` | yes |
| the sorting of statements, the list of changed documents in the block, the numbered block, the user-profile block's budget, Pi's list of named files | on, on, off, 4,000 tokens, on | `crates/daemon/src/config.rs` and the block's renderer; no key sets any of them | the first and the last yes, with no switch |
