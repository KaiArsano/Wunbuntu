# Fenestra formal models — verification and code mapping

Requirements: WUN-FORMAL-001..009. Toolchain (pinned in `image/manifest.toml`):
Dafny 4.10.0 on .NET SDK 8.0, Z3 4.12.1.

Run:

```sh
export DOTNET_ROOT=$HOME/opt/dotnet PATH=$HOME/opt/z3/z3-4.12.1-x64-glibc-2.35/bin:$DOTNET_ROOT:$HOME/.dotnet/tools:$PATH
for f in formal/*.dfy; do dafny verify --cores:1 "$f"; done
```

| Model | Verified | Supports | Rust implementation | Mapping |
|---|---|---|---|---|
| `ApprovalStateMachine.dfy` | 16 obligations, 0 errors | WUN-ARCH-003, WUN-SEC-005, WUN-AI-014/015/021, WUN-COMP-098 | `crates/fcl-broker/src/lib.rs` (`Approvals::consume`, `Broker::decide`, `State`) | `Approval` ↔ `ApprovalRecord`; `Consume` ↔ `Approvals::consume`; `Decide` ↔ `Broker::decide`; `Next` ↔ the state transitions in `fenestra-cli/src/broker_main.rs::Engine::execute` |
| `CapabilityPolicy.dfy` | 6 obligations, 0 errors | WUN-ARCH-004, WUN-SEC-007, WUN-COMP-100 | `crates/fcl-broker/src/lib.rs` (`Grant`, `active`, `Broker::decide/revoke`) | `Capability` ↔ `Grant` (scope + expiry); `Authorized` ↔ the scope loop in `decide`; `RevocationRemovesAccess` ↔ `Broker::revoke` |
| `MemoryLifecycle.dfy` | 15 obligations, 0 errors | WUN-SEC-009, WUN-STOR-004/013, WUN-COMP-099 | `crates/fcl-ai/src/lib.rs` (`Memory`, `looks_sensitive`) | `Remember/Forget/Purge/ForgetScope` ↔ the same-named methods; `LooksSensitive` ↔ `looks_sensitive` |

Properties proved (abstract model):

- An approval that has been consumed once can never be consumed again at any
  later time (`ConsumeIsSingleUse`) — replay resistance.
- Any change to the bound user or command digest, expiry, or revocation makes
  an approval invalid (`MismatchIsRejected`, `ExpiredIsRejected`, `RevokedIsRejected`).
- R3 operations always require approval **and** OS authorization when their
  scopes are granted (`PrivilegedAlwaysNeedsApproval`); a missing scope is a
  denial, never an approval prompt (`MissingScopeNeverAllowed`); grants are
  monotone (`GrantsMonotone`).
- Terminal command states are absorbing (`TerminalIsAbsorbing`,
  `TerminalRunIsStuck`) and `Running` is reachable only through a policy
  allowance or an explicit approval (`RunningNeedsAuthority`).
- Capability access requires one capability covering scope, operation and
  origin; expired capabilities never authorize; revocation only removes access;
  a plugin's capabilities (a subset) cannot widen scope.
- Memory: sensitive text is never stored, lookups never cross scopes, edit
  preserves identity/scope, forget/purge/forget-scope remove exactly the
  intended entries and deletion is stable.

## Model boundary and unproved assumptions (WUN-FORMAL-005)

- `LooksSensitive` is an opaque predicate. The proof shows the *contract*
  (never store what the detector flags) is maintained; it does not prove the
  detector's heuristics (`fcl_ai::looks_sensitive`) are complete.
- Digest equality (`a.digest == digest`) is assumed collision-free; the
  implementation uses SHA-256 of the canonical command JSON plus uid.
- The models do not cover Polkit, the Linux kernel, the C privileged helper,
  the UI, the network, or upstream packages (WUN-FORMAL-008). No claim is made
  that the compiled Rust/C system is verified by these proofs; the mapping
  above is a reviewed contract correspondence backed by the Rust unit tests in
  each crate and the QEMU acceptance suite.

Implementation tests that mirror each lemma live in `crates/fcl-broker/src/lib.rs`
(`approval_is_bound_to_exact_command_args_user_and_single_use`,
`approvals_expire`, `revocation_invalidates_approvals_and_handles`,
`fails_closed_when_policy_state_is_unavailable`) and `crates/fcl-ai/src/lib.rs`
(`secrets_are_never_stored`, `retention_and_scope_isolation`).
