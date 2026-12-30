use rand::Rng;
use rand_chacha::ChaCha8Rng;

use crate::config::SwarmConfig;
use crate::math::Vec2;
use crate::world::{MissionTask, Obstacle, TaskStatus, World};

pub const AVAILABLE_SCENARIOS: &[(&str, &str)] = &[
    (
        "formation",
        "Demo 01 — 100 agents self-organize into a geometric formation without central path control",
    ),
    (
        "exploration",
        "Demo 02 — 200 agents collaboratively discover an unknown world with local perception",
    ),
    (
        "failure-test",
        "Demo 03 — 500 agents execute a collective mission; 100 agents fail mid-run and the swarm recovers",
    ),
    (
        "dynamic-maze",
        "Demo 04 — 300 agents navigate shifting obstacles while minimizing collisions",
    ),
    (
        "1000-agent-challenge",
        "Demo 05 — 1,000 autonomous agents disperse, allocate tasks, avoid obstacles, and survive failures",
    ),
];

/// Applies sensible defaults for each named signature scenario while preserving explicit CLI overrides.
pub fn configure_scenario(
    mut cfg: SwarmConfig,
    scenario: &str,
    agents_override: Option<usize>,
    ticks_override: Option<usize>,
) -> SwarmConfig {
    cfg.simulation.scenario = scenario.to_string();

    match scenario {
        "formation" => {
            cfg.simulation.name = "Demo 01 — The Perfect Formation".into();
            cfg.simulation.agents = 100;
            cfg.simulation.ticks = 260;
            cfg.world.width = 1000.0;
            cfg.world.height = 1000.0;
            cfg.behaviour.formation_control = true;
            cfg.behaviour.formation_shape = "circle".into();
        }
        "exploration" | "search-and-rescue" => {
            cfg.simulation.name = "Demo 02 — The Unknown World".into();
            cfg.simulation.agents = 200;
            cfg.simulation.ticks = 280;
            cfg.world.width = 1400.0;
            cfg.world.height = 1400.0;
            cfg.behaviour.formation_control = false;
        }
        "failure-test" => {
            cfg.simulation.name = "Demo 03 — The Failure Test".into();
            cfg.simulation.agents = 500;
            cfg.simulation.ticks = 260;
            cfg.world.width = 1600.0;
            cfg.world.height = 1600.0;
            cfg.behaviour.formation_control = true;
            cfg.behaviour.formation_shape = "diamond".into();
            cfg.failures.enabled = true;
            cfg.failures.scheduled_failure_tick = Some(110);
            cfg.failures.scheduled_failure_count = 100;
        }
        "dynamic-maze" => {
            cfg.simulation.name = "Demo 04 — The Dynamic Maze".into();
            cfg.simulation.agents = 300;
            cfg.simulation.ticks = 260;
            cfg.world.width = 1400.0;
            cfg.world.height = 1000.0;
            cfg.behaviour.formation_control = true;
            cfg.behaviour.formation_shape = "grid".into();
        }
        "1000-agent-challenge" => {
            cfg.simulation.name = "Demo 05 — The 1,000-Agent Challenge".into();
            cfg.simulation.agents = 1000;
            cfg.simulation.ticks = 240;
            cfg.world.width = 2000.0;
            cfg.world.height = 2000.0;
            cfg.behaviour.formation_control = true;
            cfg.behaviour.formation_shape = "spiral".into();
            cfg.failures.enabled = true;
            cfg.failures.scheduled_failure_tick = Some(100);
            cfg.failures.scheduled_failure_count = 150;
            cfg.visualization.record_stride = 3;
        }
        _ => {}
    }

    if let Some(a) = agents_override {
        cfg.simulation.agents = a;
    }
    if let Some(t) = ticks_override {
        cfg.simulation.ticks = t;
    }

    cfg
}

/// Populates scenario-specific static/dynamic obstacles and distributed mission tasks.
pub fn populate_world(cfg: &SwarmConfig, rng: &mut ChaCha8Rng) -> World {
    let mut world = World::new(
        cfg.world.width,
        cfg.world.height,
        cfg.world.exploration_cell_size,
    );

    let (num_obstacles, dynamic_ratio, num_tasks) = match cfg.simulation.scenario.as_str() {
        "formation" => (2, 0.0, 12),
        "exploration" | "search-and-rescue" => (10, 0.2, 40),
        "failure-test" => (8, 0.25, 60),
        "dynamic-maze" => (18, 0.8, 36),
        "1000-agent-challenge" => (16, 0.5, 100),
        _ => (6, 0.3, 24),
    };

    for id in 0..num_obstacles {
        let radius = rng.gen_range(26.0..54.0);
        let pos = Vec2::new(
            rng.gen_range(radius + 80.0..cfg.world.width - radius - 80.0),
            rng.gen_range(radius + 80.0..cfg.world.height - radius - 80.0),
        );
        let dynamic = rng.gen::<f64>() < dynamic_ratio;
        let vel = if dynamic {
            Vec2::new(rng.gen_range(-2.2..2.2), rng.gen_range(-2.2..2.2))
        } else {
            Vec2::ZERO
        };
        world.obstacles.push(Obstacle {
            id,
            position: pos,
            velocity: vel,
            radius,
            dynamic,
        });
    }

    for id in 0..num_tasks {
        let pos = Vec2::new(
            rng.gen_range(70.0..cfg.world.width - 70.0),
            rng.gen_range(70.0..cfg.world.height - 70.0),
        );
        world.tasks.push(MissionTask {
            id,
            position: pos,
            priority: rng.gen_range(1.0..3.0),
            required_work: 12.0,
            progress: 0.0,
            status: TaskStatus::Unassigned,
            claimed_by: None,
            completed_at_tick: None,
        });
    }

    world
}
