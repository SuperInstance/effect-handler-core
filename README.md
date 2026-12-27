# effect-handler-core

**Algebraic effect handlers with budget refusal and trace certificates.** Zero dependencies, MIT, edition 2021.

A program is a tree of operations — `Ask`, `Spend`, `Emit`, `Random` — with continuations; a `Handler` interprets it. Swap handlers and the same program runs against a mock environment, a budgeted production environment, or a recorded trace. Overspend and unknown keys *refuse* (nothing charged) instead of failing silently, and every run emits a trace that `verify_trace` replays as a certificate.

## Why this exists (documented absence)

TRENDING-SCOUT #16 (2026-12-27): OCaml 5 / Haskell effect systems have no Rust counterpart — crates.io search for effect systems surfaces only unrelated haft libraries; the name `effect-handler-core` returned 404 on crates.io and GitHub SuperInstance on 2026-12-27. Rust async has no handler semantics; this is the checked core: budget as a handler, trace as proof.

## Use

```rust
use effect_handler_core::{ask, spend, pure, Handler, verify_trace};
let make = || ask("price").and_then(|p| spend(p as u64).and_then(move |_| pure(p * 2)));
let mut h = Handler::new(100).with("price", 21);
let out = h.run(make()).unwrap();
assert!(verify_trace(make, &out.trace, out.value));
```

Full API in the crate docs (`cargo doc`); runnable proving ground in
`examples/proving.rs`.

## Near-miss routing — when this is the wrong crate

- Want rate limiting only? `governor` (106M downloads) — a handler is for *composable* effects with a replayable record.
- Want linear budget tokens at compile time? Sibling `linear-budget`. This crate is the runtime/interpreter dual.
- Want async IO effects? Not here: continuations are synchronous `FnOnce`; that is the stated scope.

## What it goes with

`linear-budget` (compile-time budget), `escrow-budget` (multi-agent conservation), `cost-algebra` (priced receipts), `proof-carrying-generation` (trace checking). Agent tool-use is the intended consumer: budget/perception effects as handlers.

## Honest limitations

Values are `i64`; effects are the four built in (no user-defined effect rows — the enum is closed, stated); no async, no multi-shot continuations (each continuation runs at most once, unlike OCaml). Trace checksum is FNV-1a: tamper-evidence against accidents, not adversaries.

## Proving ground (measured, not claimed)

Thor aarch64 + ProArt x86_64, `cargo run --release --example proving`: value=43 spent=21 trace_checksum=43b1b5921c620199 replay_ok=true; overspend (21 > 15 remaining) refused with nothing charged. 5 unit tests + doctest.

Reproduce: `cargo run --release --example proving`. Numbers above are
from that command on Thor (aarch64) and ProArt (x86_64), 2026-12-27;
checksums identical across architectures where printed.

## Help improve it

The limitations list is the roadmap, in order. Issues/PRs welcome —
especially a failing case for the contract in `CONTRACT.md`: a
counterexample is worth more than a feature. If you build on this,
the synergy notes in SuperInstance/synergy-brainstorming record how
it composes with the certificates-and-honesty family.

## License

MIT. Not yet on crates.io at first push; the publish sequencer owns
registry publication and the manifest version will match the
registry when it lands.
