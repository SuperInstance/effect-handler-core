# Proving ground — effect-handler-core

Thor aarch64 + ProArt x86_64, `cargo run --release --example proving`: value=43 spent=21 trace_checksum=43b1b5921c620199 replay_ok=true; overspend (21 > 15 remaining) refused with nothing charged. 5 unit tests + doctest.

Method: `cargo run --release --example proving` on Thor
(aarch64, cargo 1.100) and ProArt (x86_64), 2026-12-27, plus
`cargo test` (unit + doctest), `cargo clippy --all-targets --
-D warnings`, `cargo fmt --check`. Deterministic seeds throughout;
no wall-clock or network input, so numbers reproduce exactly.
