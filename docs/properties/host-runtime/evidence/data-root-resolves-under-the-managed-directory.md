# data-root-resolves-under-the-managed-directory

<!-- line anchors: pinned -->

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
refuses a data root the daemon cannot use; all others are at the change for
issue #1504, which refuses a set `XDG_DATA_HOME` that is not absolute.

Entry point. `data_dir_path` (`instance.rs:134-152`) takes an optional
override. A relative override is refused as `Insecure` (`instance.rs:137-140`)
because the setup socket path derives from it and `ConnectionInfo::validate`
rejects relative socket paths (`crates/host-runtime/src/connection_file.rs:54`).
An absolute override is taken as it stands (`instance.rs:141`). With no override,
`data_dir_path` reads `XDG_DATA_HOME` and `HOME` with `std::env::var_os`
(`instance.rs:143-144`) and passes them into `default_data_root` inside a
`DataRootEnv` struct (`instance.rs:156-159`) whose named fields prevent the
two values being swapped. A root of either source under which the setup
socket's path fits no Unix socket address is refused as `DataDirTooLong`
(`instance.rs:148-150`). A grep for `var_os` and `env::var` across
`crates/host-runtime/src` finds no other reader of these two variables; the
ModelExecution backends set `HOME` in child environments
(`model_execution/opencode.rs:329`, `model_execution/pi.rs:539`) but do not
read it.

Resolver. `default_data_root` (`instance.rs:164-171`) matches the two values
together. It returns an absolute `XDG_DATA_HOME` (`instance.rs:166`) and
refuses one that is set and not absolute with
`Err(InstanceError::DataHomeNotAbsolute(value))` (`instance.rs:167`), whatever
`HOME` holds. Only for an absent `XDG_DATA_HOME` does it return
`$HOME/.local/share` for an absolute `HOME`, else
`Err(InstanceError::NoDataDir)` (`instance.rs:168-169`). An empty string is not
absolute, so an empty and a relative `XDG_DATA_HOME` are refused alike.
`NoDataDir`'s display text (`instance.rs:78-81`) asks for one of the variables
as an absolute path;
the refusal's text (`instance.rs:82-84`) holds the value, quoted and escaped.
What the refusal of a value that is not absolute says of a harness is
`packages/opencode-plugin/src/shared/host-lifecycle/paths.ts#resolveLifecycleDataRoot`,
held by the test "unset, empty, or relative XDG_DATA_HOME falls back to absolute
HOME/.local/share" beside it.

Parent components. Since the change for issue #2281,
`crates/host-runtime/src/instance.rs#default_data_root` returns
`Err(InstanceError::DataRootClimbs { variable, value })` for an absolute
`XDG_DATA_HOME`, or an absolute `HOME` where `XDG_DATA_HOME` is absent, that
holds a `..` component. The walks of the root follow no such component, so
before that change each lifecycle command answered `wedged` with the words of
insecure evidence, also beside a healthy daemon, where the root was within the
length bound, and `data_dir_too_long` past it. The component is not folded
out: behind a link, `<link>/..` is the parent of the link's target. The plugins
refuse the same spelling with `data_dir_insecure` at any length
(`packages/opencode-plugin/src/shared/host-lifecycle/paths.ts#rootSpellingRefusal`),
which is the host's reason within the length bound alone.
The refusal stands behind the length bound, so a value that is too long and
holds `..` gets the bound's, as the contract's section Deployment gives for every
longer root. An override (`Some(dir)`) is not looked at here: one
past the length bound is `DataDirTooLong`, and the walks refuse a `..` in a
shorter one as `Insecure`.

Layout. `MANAGED_DIR_NAME` is `eidnara` (`instance.rs:174`) and
`RUNTIME_DIR_NAME` is `run` (`instance.rs:178`). `managed_dir_path` joins the
first to the data root (`instance.rs:191-193`); `runtime_dir_path` joins the
second to that (`instance.rs:196-198`). The only other consumer of
`data_dir_path` in the crate is `coordination_dir_path`
(`crates/host-runtime/src/lifecycle.rs:48-50`), which joins
`.eidnara-coordination` beside the managed subtree. The default root reaches
production through the host command, which passes `None` for every
lifecycle command, both gateway modes, `search`, each act of `workspace` and
`install-search-admission` (`crates/daemon/src/bin/eidnara-host.rs`). `InstanceGuard::acquire`
(`instance.rs:251-265`) resolves `runtime_dir_path` (`instance.rs:265`) with
`config.data_dir.as_deref()` from `crates/host-runtime/src/runtime.rs:674-677`;
`HostConfig::data_dir` (`crates/host-runtime/src/config.rs:357`) defaults to
`None` (`crates/host-runtime/src/config.rs:376`), and the shipped daemon sets it
from its startup envelope.

Length bound. `MAX_DATA_DIR_LEN` (`instance.rs:185-187`) is the longest data
root, in bytes and without a trailing separator, under which the path of the
setup socket, `<data root>/eidnara/run/setup.sock`, fits a Unix socket address
with its closing NUL: 84 bytes on Linux. `data_dir_path` returns
`Err(InstanceError::DataDirTooLong(root))` for a resolved root that is longer
than the bound, counted without one trailing separator
(`instance.rs:147-150`), and the error's text holds
the root, its length and the bound (`instance.rs:85-89`). The unit test
`the_longest_data_root_is_the_longest_whose_setup_socket_has_an_address`
(`instance.rs:1073-1089`), a third beside the two listed below, takes the
standard library's address of the socket's path as its oracle. It asserts that
the longest root, with and without a trailing separator, is returned as given
and has an address (`instance.rs:1078-1082`), and that a root past the bound,
by a two-byte character in place of a byte or by a second trailing separator,
has no address and is refused with the root in the error
(`instance.rs:1083-1088`).

Existing checks, verified. CI's workspace nextest jobs, `test-shards` and
`eval-campaign`, run them with `cargo nextest run --workspace --all-features`
(`.github/workflows/ci.yml`). Two are unit tests in `instance.rs`:

- `explicit_override_resolves_canonical_layout` (`instance.rs:1065-1069`)
  resolves `runtime_dir_path` over a temp root and asserts it equals
  `<root>/eidnara/run` built from string literals (`instance.rs:1068`).
- `default_root_follows_xdg_then_home` (`instance.rs:1092-1132`) constructs
  `DataRootEnv` directly (`instance.rs:1093-1101`) and gives `HOME` an
  absolute, a relative, the empty and no value. It asserts against literal
  `PathBuf`s: `/xdg-root/eidnara/run` for an absolute `XDG_DATA_HOME` beside
  each `HOME` (`instance.rs:1103-1108`) and
  `/home-root/.local/share/eidnara/run` for an absent one beside an absolute
  `HOME` (`instance.rs:1123-1126`). For `XDG_DATA_HOME` of `relative/xdg`,
  `./xdg`, `""`, `"~/xdg"`, and `" /xdg"` it asserts the refusal and its value
  beside each `HOME`
  (`instance.rs:1110-1121`). It asserts `NoDataDir` for an absent
  `XDG_DATA_HOME` beside each `HOME` that is not absolute
  (`instance.rs:1128-1131`). The `resolve` closure appends `MANAGED_DIR_NAME`
  and `RUNTIME_DIR_NAME` from the constants (`instance.rs:1100`), so the
  expected side is literal and the actual side goes through the constants,
  which is the direction that detects a renamed constant.

Two tests in `crates/daemon/tests/lifecycle_cli.rs` run the built host with a
daemon under a home directory's default root:

- `a_gateway_given_a_relative_data_root_binds_no_daemon_under_the_home_directory`
  asserts the Bind answer `daemon_unreachable`, the value in the log's first
  line, and that the seeding mode finds no data directory.
- `a_lifecycle_command_given_no_absolute_data_root_refuses_and_leaves_the_home_daemon_running`
  asserts, for a relative value, the empty one and one that is not UTF-8, that
  `status`, `probe`, `start`, `restart` and `stop` answer `unavailable` and
  `no_data_dir` with the value on standard error, that `search` and
  `install-search-admission` refuse with the same line behind their own prefix,
  that nothing is
  made in the working directory, and that a `status` launched with
  `XDG_DATA_HOME` absent and `HOME` set still finds the daemon under the home
  root, with its identity, and a `stop` launched so ends it.

Both fail on the resolver that fell back to `HOME`: the Bind returns a handle,
and `status` answers `healthy`.

Three more run the built host under a root spelled with `..`:

- `a_data_root_spelled_with_a_parent_component_is_refused_by_its_variable_and_left_as_it_is`
  asserts, for each of the two variables, the answer and the line of the five
  commands over an empty root within the length bound and one past it, which stay
  empty, and beside a healthy daemon, which keeps its identity, its selection and
  its publication, and which a gateway binds by the plain spelling alone.
  `search status` and `install-search-admission` refuse with the same words.
- `the_refusal_of_a_parent_component_takes_that_component_alone` asserts that
  `status` finds the daemon behind a trailing slash, a `.` component and a doubled
  slash, takes a name that begins or ends with `..`, refuses `../share` as a value
  that is not absolute, and escapes a line break in a value that it refuses.
- `a_gateway_under_a_data_root_spelled_with_a_parent_component_says_why_it_is_unreachable`
  asserts, for both such lengths, the first line of a gateway's log and the
  refusals of a seeding and of `workspace erase-record`.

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

The record's check is fully constructed: the unit test's table pairs each
shape of `XDG_DATA_HOME`, but for an absolute one with a `..` component, with
each of four values of `HOME`. An absolute value with a `..` component, such as
`/root/../root`, is refused for the variable that names the root. That the length
comes ahead of this takes one value with both faults: the unit test holds it for
both variables with a root at the bound and one a byte past it, and the tests of
the built host hold the answers. A value with a `.`
component or a doubled slash is accepted as it is spelled.

## Investigation log

### Q: Does the test still touch the process environment?

- Sources examined: `instance.rs:134-152`, `instance.rs:1092-1132`; a grep for
  `set_var` in the resolver's module and its tests.
- Findings: the unit test builds `DataRootEnv` values inline and never calls
  `std::env::set_var` or `var_os`, and nothing in the module sets a variable.
  `data_dir_path` is the only reader, and it is not under test there; it is
  exercised indirectly by every `InstanceGuard::acquire` call with `None`,
  which the unit tests avoid by always passing `Some(root)`.
- Missing evidence: none. The two tests in `lifecycle_cli.rs` run
  `data_dir_path(None)` in a child process with its own environment.
- Conclusion: resolved. The resolver's branches are covered without
  environment mutation. The child processes cover the glue at
  `instance.rs:143-144`: the refusals read `XDG_DATA_HOME`, and the closing
  `status` reads `HOME`.

### Q: Does the record's signature match the code?

- Sources examined: `instance.rs:156-159`, `instance.rs:164`; the catalog record's
  `Check` line.
- Findings: the record writes `default_data_root(xdg, home)`. The function
  takes one `DataRootEnv` argument with fields `xdg_data_home` and `home`
  (`instance.rs:156-159`, `instance.rs:164`). The behaviour is as the record describes;
  the calling shape differs.
- Missing evidence: none.
- Conclusion: resolved with a note. The record's shorthand is accurate about
  the two inputs and their precedence; the actual parameter is a named
  struct, which is the mechanism that prevents swapping them.
