OUTSIDE use: table, part 4 (rows 78 to 81, added behind parts 1 to 3)

## What I need

Nothing. This is an outside seat's result table for the lead, filed in parts ahead of the result note.

## What I have

Seat h300 (use, usability), bet "do what it says": four more rows, in the form of parts 1 to 3 (build `origin/main` at `a611e993f0d3`; outcome letters: C cures; N cannot be followed as written; L costs the person something it does not name; O a second refusal; I names no act; - no sentence of its own). With these the table has 81 rows.

| # | where printed | sentence | what I typed | what I saw | outcome |
|---|---|---|---|---|---|
| 78 | `eidnara daemon restart` from a terminal that has neither the proxy nor the certificate variables of the running daemon | "Daemon restart: running (started) … The daemon had a proxy setting and certificates; this terminal sets none. Stop it with `eidnara daemon stop`, and start it from a terminal or a harness that does." | `eidnara daemon stop` there; Pi opened from the person's usual shell; a rule typed | `eidnara daemon doctor`: "Proxy and certificate settings of the daemon's model calls: HTTPS_PROXY, NODE_EXTRA_CA_CERTS", "AWS credentials: environment ready" (behind the bare restart: "none" and "AWS credentials: none unknown"); list: "block: User stated: From now on always run clippy." | C (the restart had also dropped the AWS keys, which the sentence does not name; the same act brings them back) |
| 79 | Pi terminal, refused user file | "Eidnara is off: Unknown Eidnara configuration key \"memroy\" in …/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file." | removed the key, `/reload` | "Reloaded keybindings, extensions, skills, prompts, themes, and context files"; the list answers | C |
| 80 | `eidnara doctor --harness pi`, a project file with keys that only the user's file may set | "WARN [project config] Ignoring memory.injection_budget_tokens from project config (security: the injection budget bounds input tokens per request and is user-level only; a repository cannot raise it)." (and the like for memory.auto_inject and principal) | — (row 37 set the budget in the user's file) | the Pi session of that project showed no notice of the three ignored keys; the plugin's log has them | I |
| 81 | Pi terminal, status dialog and footer, model name that Pi does not have | footer: "Memory capture: Pi has no model amazon-bedrock/haiku"; notice: "… the model's provider gave no answer … `/eidnara-status` says how many." | `/eidnara-status` | the dialog: "2 messages wait to be read for memory …", "HistorySummarizer: idle"; no word of the model | - (the terminal's view of rows 53 and 54: the footer alone names the cause; finding) |
