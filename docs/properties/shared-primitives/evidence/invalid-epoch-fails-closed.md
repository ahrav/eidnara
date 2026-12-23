# `invalid-epoch-fails-closed`

- **Discovery:** data-integrity and protocol-format passes.
- **Primary evidence:** `read_epoch` accepts only 1-20 ASCII digits in `u64` range (`crates/lease/src/lib.rs:896-924`).
- **Discriminating fact:** ordinary exclusive acquisition rejects empty state, shared acquisition reads it as epoch zero (`read_epoch_or`), and every acquisition mode rejects nonempty, non-decimal, oversized, or out-of-range state with `InvalidData`; `open_lease_file` publishes only initialized canonical zero, synced before its rename.
- **Existing evidence:** `invalid_epoch_states_fail_closed` exercises ordinary, shared, and floor-based acquisition for parser-invalid states, and shared acquisition of an empty file at epoch zero, and preserves bytes (`crates/lease/src/lib.rs:1145-1201`). `maximum_epoch_is_readable_but_exhausted` separates valid shared reads from exclusive exhaustion (`crates/lease/src/lib.rs:1231-1255`). Floor-based empty-state recovery is separately pinned by `exclusive_epoch_exceeds_resource_floor` at `crates/lease/src/lib.rs:1025-1044`.
- **Failure scenario:** a lease file in any format other than 1-20 ASCII decimal digits fails closed rather than silently issuing epoch 1.
- **Instrumentation:** a corruption-specific public error remains absent; callers see `LeaseError::Io`.
- **Open-question log:** none for the current decimal format.

## U2 audit

- **Classification:** `core`. The accepted byte grammar (1-20 ASCII digits, `u64` range) is a fencing-bytes contract.
- **New evidence:** `invalid_epoch_states_fail_closed` (`crates/lease/src/lib.rs:1145-1201`) gains six bodies: `+1`, `-1`, `U+0020 1`, `1 U+0020`, `0x1f`, `1_0`, where `U+0020` stands for one literal space byte, so the third body is a space followed by the digit one and the fourth is the digit one followed by a space. `str::parse::<u64>` accepts `+1`, and a trimming parser accepts the padded forms, so these cases separate the byte grammar from a lenient rewrite.
- **Discrimination:** a mutant that replaces the digit check with `from_utf8().trim().parse::<u64>()` fails on the new bodies.
- **Verdict:** pass; every body is asserted with exact `LeaseError::Io(InvalidData)`, the path in the message, and unchanged file bytes, through every acquisition mode that accepts the body class.
