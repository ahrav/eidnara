# Outside seat h716 (explore, fields), for the source's statement O4.2

This directory and the branch `eid-outside/eid-1/outside-h716-fields` hold the work of one outside seat of the campaign
`eid-1`, 12:22 to 16:22 UTC on 2 January 2027. Nothing here is meant to land: the branch opens no pull request.

The target: the one thing that a host which lost its list cannot get back from any answer, its own numbering. A reference
is told apart by the host's `order`, a captured part by the host's session name and part id. The seat played four hosts
on real processes of the default branch's tip (`41390cbc65`): one that restarts with no list, one that lost half of it,
one that hands the same record in under two names, and one that never hears an answer.

## What stands where

- `crates/daemon/tests/portable_build/h716_fields.rs`: the made-up host and every run. The runs are ignored tests that
  print rows behind the word `H716`; one test, `a_floor_ends_what_a_pass_did_not_hand_in_and_refuses_the_earlier_incarnation`,
  runs with the suite and holds the prototype's rule.
- `crates/daemon/src/kernel_routes/reference.rs` and `crates/kernel/src/envelope.rs`: the prototype, a floor by `order`
  for one principal of one workspace, carried through the gateway as a `refer` of the reserved key `eidnara.floor`, and
  since `be757b6413` a hand-in of equal fields that owes no truncation of the store's log. A second test that runs with
  the suite, `the_words_of_a_reference_handed_in_again_with_equal_fields_leave_with_its_change_or_its_retire`, holds
  where the words leave.
- `records/`: the rows of every run (`*.tsv`), the logs of the series, and the checks (`gates.log`).
- `requests/`: the seat's requests to the lead as they stood at its end, with the answers that had come.
- `series-m.sh` to `series-m4.sh`, `gates.sh`, `gates2.sh`, `gates-proto3.sh`, `rerun-target.sh`: the scripts that made the
  series and the checks.

## The runs

Each run starts this checkout's `eidnara-host` as daemon and as gateway under a data root of its own, or the program that
`H716_HOST_BIN` names. `H716_ARM` is the word that each row carries for its program.

    CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features \
      --test portable_build h716_ -- --ignored --nocapture --test-threads=1

| Run | What it plays |
| --- | --- |
| `h716_a_` | Host A: no list; its count kept, begun anew, or from its clock |
| `h716_b_` | Host B: half a list |
| `h716_c_` | Host C: every record under a second name |
| `h716_d_` | Host D: answers that were not heard |
| `h716_x_` | A host that goes to the top of the range of orders |
| `h716_e_` | Two programs of one host with two clocks |
| `h716_n_` | A host that takes each order from the record's own stamp |
| `h716_p_` | The prototype's pass with its floor, for A, B and C; late sends; a restart; a second pass |
| `h716_m_` | A pass over `H716_N` records with `H716_DEAD` deleted ones (`H716_DEAD_KEYS`, `H716_DEAD_STEP`) |
| `h716_f_` | The floor in parts across a restart of the daemon, behind a pass through two gateways |
| `h716_s_` | The operator's delete of the workspace's memory, and every record again |
| `h716_k_` | Capture: parts handed in again across the four losses |
| `h716_l_` | Capture: a host that dies with a piece of work in its hands |
| `h716_q_` | Capture: parts that wait under a lost session name, to both bounds |
| `h716_r_` | Capture: what gives room again |
| `h716_g_` | Capture: a `result` handed back behind a gateway that ended |
| `h716_h_` | Capture: work asked again behind a gateway that was ended by force |

The two programs of the measurements stood aside under `~/research/outside/bin/` on the seat's host: the tip's build
(sha256 `470c5607adf39b30e746f81b30235bf6849cb4adc59e8d4a47d8913e15d576f4`) and the prototype's at `46cbfaa6d7`
(`8c829cd6cfe56dbf25827dfc37569a44593a3f695d29d5d50bf2f62cb5380677`), and its third form at `be757b6413`
(`db2a1f12b4fe477bfe9c6aceba4ec141f3b76e2db57b25c69db1999c0e269d8f`), all the release profile with debug assertions.
No run calls a model; the host's model in the capture runs is a few lines of the test.
