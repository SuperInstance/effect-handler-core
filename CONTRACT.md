# effect-handler-core — contract

run() either returns Outcome with spent == trace.total_spent() <= budget, or Refusal charging nothing for the refused operation. verify_trace(make, trace, value) is true iff replaying make() against trace answers reproduces value consuming exactly the trace.

Non-goals and limitations: see README "Honest limitations" —
they are part of the contract, not fine print. A behaviour not
promised here may change in any 0.x release; a behaviour promised
here changing is a bug.
