# data-root-resolves-under-the-managed-directory

## Discovery trigger

At U3 the managed directory leaf was renamed to `eidnara` and the resolver
was split so the two environment values become arguments instead of being
read inside the function. The split was forced by Rust 2024, which makes
`std::env::set_var` unsafe and so made the predecessor's environment-mutating
test unwritable without `unsafe`. The property matters because every path the
host publishes, locks, or stores under derives from this one root: a root
that depends on the working directory scatters state by launch directory,
and a root under an attacker-chosen relative path lets the attacker pick
where the host writes.

## Evidence trail

References into `instance.rs` and `crates/daemon/` are at the change that
refuses a data root the daemon cannot use; all others are at `572315a`.

Entry point. `data_dir_path` (`instance.rs:134-152`) takes an optional
override. A relative override is refused as `Insecure` (`:137-140`) because
the setup socket path derives from it and
`ConnectionInfo::validate` rejects relative socket paths
(`connection_file.rs:70`). An absolute override is taken as it stands
(`instance.rs:141`). With no override, `data_dir_path` reads `XDG_DATA_HOME`
and `HOME` with `std::env::var_os` (`:143-144`) and passes them into
`default_data_root` inside a `DataRootEnv` struct (`:156-159`) whose named
fields prevent the two values being swapped. A root of either source under
which the setup socket's path fits no Unix socket address is refused as
`DataDirTooLong` (`:148-150`). A grep for `var_os` and
`env::var` across `crates/host-runtime/src` finds no other reader of these
two variables; the
ModelExecution backends set `HOME` in child environments (`model_execution/opencode.rs:179`,
`model_execution/pi.rs:322`) but do not read it.

Resolver. `default_data_root` (`instance.rs:164-171`) matches the two values
together. It returns an absolute `XDG_DATA_HOME` (`:166`) and refuses one that
is set and not absolute with `Err(InstanceError::DataHomeNotAbsolute(value))`
(`:167`), whatever `HOME` holds. Only for an absent `XDG_DATA_HOME` does it
return `$HOME/.local/share` for an absolute `HOME` (`:168`), else
`Err(InstanceError::NoDataDir)` (`:169`). An empty string is not absolute,
so an empty and a relative `XDG_DATA_HOME` are refused alike. `NoDataDir`'s
display text at `:78-81` tells the operator to set one of the variables or
an override; the refusal's text at `:82-84` holds the value.

Layout. `MANAGED_DIR_NAME` is `eidnara` (`instance.rs:174`) and
`RUNTIME_DIR_NAME` is `run` (`:178`). `managed_dir_path` joins the first to
the data root (`:191-193`); `runtime_dir_path` joins the second to that
(`:196-198`). The only other consumer of `data_dir_path` in the crate is
`coordination_dir_path` (`lifecycle.rs:55`), which joins
`.eidnara-coordination` beside the managed subtree. The default root reaches
production through the host command, which passes `None` for every
lifecycle command, both gateway modes, `search` and `install-search-admission`
(`crates/daemon/src/bin/eidnara-host.rs`). `InstanceGuard::acquire`
(`instance.rs:251-265`) resolves `runtime_dir_path` at `:265` with
`config.data_dir.as_deref()` from `runtime.rs:565-568`; `HostConfig::data_dir`
defaults to `None` (`config.rs:214`, `:230`), and the shipped daemon sets it
from its startup envelope.

Existing checks, verified. Both unit tests in `instance.rs` run under
`cargo test --workspace --all-targets` (`.github/workflows/ci.yml:118`):

- `explicit_override_resolves_canonical_layout` (`instance.rs:1065-1069`)
  resolves `runtime_dir_path` over a temp root and asserts it equals
  `<root>/eidnara/run` built from string literals (`:1068`).
- `default_root_follows_xdg_then_home` (`instance.rs:1092-1133`) constructs
  `DataRootEnv` directly (`:1093-1101`) and asserts against literal
  `PathBuf`s: `/xdg-root/eidnara/run` when both are absolute (`:1103-1106`)
  and `/home-root/.local/share/eidnara/run` for an absent `XDG_DATA_HOME`
  (`:1121-1124`). For `XDG_DATA_HOME` of `relative/xdg`, `./xdg`, and `""`
  beside an absolute and an absent `HOME` it asserts the refusal and its value
  (`:1108-1119`). It asserts `NoDataDir` for an absent `XDG_DATA_HOME`
  with a relative `HOME` (`:1126-1130`) and for both absent (`:1132`). The
  `resolve` closure appends `MANAGED_DIR_NAME` and `RUNTIME_DIR_NAME` from
  the constants (`:1100`), so the expected side is literal and the actual
  side goes through the constants, which is the direction that detects a
  renamed constant.

Two tests in `crates/daemon/tests/lifecycle_cli.rs` run the built host with a
daemon under a home directory's default root:

- `a_gateway_given_a_relative_data_root_binds_no_daemon_under_the_home_directory`
  asserts the Bind answer `daemon_unreachable`, the value in the log's first
  line, and that the seeding mode finds no data directory.
- `a_lifecycle_command_given_no_absolute_data_root_refuses_and_leaves_the_home_daemon_running`
  asserts, for a relative and the empty value, that `status`, `start`,
  `restart` and `stop` answer `unavailable` and `no_data_dir`, that standard
  error holds the value, that nothing is made in the working directory, and
  that a `status` launched with `XDG_DATA_HOME` absent and `HOME` set still
  finds the daemon under the home root, with its identity.

Both fail on the resolver that fell back to `HOME`: the Bind returns a handle,
and `status` answers `healthy`.

## Failure scenario

1. A launcher exports `XDG_DATA_HOME=data` and starts the host from
   `/srv/a`, then a second launcher does the same from `/srv/b`.
2. A resolver that joined the relative value to the working directory would
   open `/srv/a/data/eidnara/run` and `/srv/b/data/eidnara/run`. Neither
   host sees the other's lifetime lock, so both run.
3. A resolver that dropped the value would send both hosts to
   `$HOME/.local/share`, the installed product's root: `stop` would stop that
   product's daemon, and a gateway would bind to it.
4. As written, both launches are refused with the value in the error.

The second impact in the record is the attacker-chosen directory: a process
that can set a relative `HOME` or `XDG_DATA_HOME` for the host could
otherwise steer its runtime directory under any path reachable from the
working directory.

## Timing windows and dependencies

None. The resolver is a pure function of its two arguments. The one
environmental dependency is that `data_dir_path` reads the process
environment at call time; a host that changed its own environment between
calls could see two roots. No production code calls `set_var`, and the test
no longer needs to.

## What a test must construct

The record's check is fully constructed. The combinations the unit test's
table does not include are an absolute `XDG_DATA_HOME` beside a `HOME` that is
absent, relative or empty, a refused `XDG_DATA_HOME` beside a relative or
empty `HOME`, and an empty `HOME` alone; by the code at `instance.rs:166-169`
the first resolves, the second is refused, and the third falls to `NoDataDir`.
An `is_absolute` value that is not a
canonical path, such as `/xdg-root/../other`, is accepted without
normalization; the record does not claim normalization, and no test asserts
either behaviour.

## Investigation log

### Q: Does the test still touch the process environment?

- Sources examined: `instance.rs:134-152`, `:1092-1133`; a grep for
  `set_var` in `crates/host-runtime`.
- Findings: the unit test builds `DataRootEnv` values inline and never calls
  `std::env::set_var` or `var_os`. The only `set_var` calls in the crate
  are in the ModelExecution fixture child at `tests/model_execution_subprocess.rs:277-279`,
  which runs in a separate process. `data_dir_path` is the only reader, and
  it is not under test here; it is exercised indirectly by every
  `InstanceGuard::acquire` call with `None`, which the unit tests avoid by
  always passing `Some(root)`.
- Missing evidence: none. The two tests in `lifecycle_cli.rs` run
  `data_dir_path(None)` in a child process with its own environment.
- Conclusion: resolved. The resolver's branches are covered without
  environment mutation. The child processes cover the glue at
  `instance.rs:143-144`: the refusals read `XDG_DATA_HOME`, and the closing
  `status` reads `HOME`.

### Q: Does the record's signature match the code?

- Sources examined: `instance.rs:156-159`, `:164`; the catalog record's
  `Check` line.
- Findings: the record writes `default_data_root(xdg, home)`. The function
  takes one `DataRootEnv` argument with fields `xdg_data_home` and `home`
  (`instance.rs:156-159`, `:164`). The behaviour is as the record describes;
  the calling shape differs.
- Missing evidence: none.
- Conclusion: resolved with a note. The record's shorthand is accurate about
  the two inputs and their precedence; the actual parameter is a named
  struct, which is the mechanism that prevents swapping them.
