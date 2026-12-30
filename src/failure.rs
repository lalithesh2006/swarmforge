use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::agent::{Agent, AgentStatus};
use crate::world::{TaskStatus, World};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureEvent {
    pub tick: usize,
    pub agents_failed: usize,
    pub tasks_released: usize,
    pub reason: String,
}

/// Injects controlled shutdown/motor failures into active agents and releases
/// their incomplete tasks so nearby agents can discover and reallocate them.
pub fn inject_failures(
    agents: &mut [Agent],
    world: &mut World,
    count: usize,
    tick: usize,
    reason: &str,
    rng: &mut ChaCha8Rng,
) -> FailureEvent {
    let mut active_indices: Vec<usize> = agents
        .iter()
        .enumerate()
        .filter(|(_, a)| a.status.is_operational())
        .map(|(idx, _)| idx)
        .collect();

    let to_fail = count.min(active_indices.len());
    let mut failed = 0usize;
    let mut tasks_released = 0usize;

    for _ in 0..to_fail {
        let pick = rng.gen_range(0..active_indices.len());
        let idx = active_indices.swap_remove(pick);

        agents[idx].status = AgentStatus::Shutdown;
        agents[idx].velocity = crate::math::Vec2::ZERO;
        agents[idx].acceleration = crate::math::Vec2::ZERO;
        failed += 1;

        if let Some(tid) = agents[idx].assigned_task.take() {
            if let Some(task) = world.tasks.get_mut(tid) {
                if task.status != TaskStatus::Completed {
                    task.status = TaskStatus::Unassigned;
                    task.claimed_by = None;
                    tasks_released += 1;
                }
            }
        }
    }

    FailureEvent {
        tick,
        agents_failed: failed,
        tasks_released,
        reason: reason.to_string(),
    }
}

/// Detects dead or depleted agents whose tasks are still marked in-progress and releases them.
pub fn release_orphaned_tasks(agents: &[Agent], world: &mut World) -> usize {
    let mut released = 0usize;
    for task in &mut world.tasks {
        if task.status == TaskStatus::InProgress {
            let still_alive = task
                .claimed_by
                .and_then(|aid| agents.get(aid))
                .is_some_and(|a| a.status.is_operational());
            if !still_alive {
                task.status = TaskStatus::Unassigned;
                task.claimed_by = None;
                released += 1;
            }
        }
    }
    released
}
