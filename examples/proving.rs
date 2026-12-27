use effect_handler_core::*;
fn program() -> Comp {
    ask("price").and_then(|p| {
        emit("buying").and_then(move |_| {
            spend(p as u64).and_then(move |_| random().map(move |r| p * 2 + (r & 1)))
        })
    })
}
fn main() {
    let mut h = Handler::new(100).with("price", 21).with_seed(7);
    let out = h.run(program()).unwrap();
    println!(
        "value={} spent={} log={:?} trace_checksum={:016x} replay_ok={}",
        out.value,
        out.spent,
        out.log,
        out.trace.checksum(),
        verify_trace(program, &out.trace, out.value)
    );
    let mut h2 = Handler::new(15).with("price", 21);
    match h2.run(program()) {
        Err(Refusal::Overspend {
            requested,
            remaining,
            ..
        }) => println!("overspend refused: requested={requested} remaining={remaining}"),
        other => println!("unexpected {other:?}"),
    }
}
