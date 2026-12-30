# Contributing to SWARMFORGE

Contributions across swarm algorithms, pathfinding, communication models, visualization, and ROS 2 bridges are welcome!

## Local Verification
```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Engineering Rules
1. Keep the simulation core (`src/engine.rs`) strictly decoupled from renderers.
2. Preserve deterministic read-compute-commit phase separation so identical seeds remain reproducible.
3. Never publish invented benchmark numbers—run `cargo run --release -- bench` and document hardware.
4. Keep any real-robot ROS 2 actuation opt-in behind explicit safety limits and emergency-stop guards.
