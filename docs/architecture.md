# SWARMFORGE Architecture

## Read-Compute-Commit Determinism

To scale across hundreds or thousands of autonomous agents using `rayon` without race conditions:
1. **Snapshot:** Immutable `AgentSnapshot` vectors and a `SpatialHashGrid` are built once per tick.
2. **Parallel Compute:** Every agent independently evaluates local sensors, flocking, obstacle avoidance, and mission goals in parallel.
3. **Deterministic Commit:** Physics integration, collision resolution, energy drain, exploration coverage, and task completion commit in deterministic agent-ID order.

## Decoupled Visualization
The headless engine produces `SimulationRecording` frames that can be consumed by the built-in HTML5 Canvas viewer, terminal analytics, JSON exports, or future Bevy 2D/3D GPU frontends without modifying swarm logic.
