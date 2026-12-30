use proptest::prelude::*;
use std::process::Command;

use assert_cmd::Command as AssertCommand;
use tempfile::TempDir;

use swarmforge::agent::AgentStatus;
use swarmforge::config::SwarmConfig;
use swarmforge::engine::SimulationEngine;
use swarmforge::scenarios::configure_scenario;

fn swarmforge_cmd() -> AssertCommand {
    AssertCommand::from_std(Command::new(env!("CARGO_BIN_EXE_swarmforge")))
}

#[test]
fn test_deterministic_reproducibility_with_same_seed() {
    let cfg_a = configure_scenario(SwarmConfig::default(), "formation", Some(60), Some(50));
    let cfg_b = cfg_a.clone();

    let mut eng_a = SimulationEngine::new(cfg_a);
    let mut eng_b = SimulationEngine::new(cfg_b);

    let rec_a = eng_a.run_to_completion(false);
    let rec_b = eng_b.run_to_completion(false);

    assert_eq!(
        rec_a.analytics.total_collisions,
        rec_b.analytics.total_collisions
    );
    assert_eq!(
        rec_a.analytics.total_messages_exchanged,
        rec_b.analytics.total_messages_exchanged
    );
    assert!(
        (rec_a.analytics.average_distance_traveled - rec_b.analytics.average_distance_traveled)
            .abs()
            < 1e-9
    );
}

#[test]
fn test_failure_injection_stops_failed_agents_and_releases_tasks() {
    let mut cfg = configure_scenario(SwarmConfig::default(), "failure-test", Some(80), Some(80));
    cfg.failures.scheduled_failure_tick = Some(20);
    cfg.failures.scheduled_failure_count = 20;

    let mut eng = SimulationEngine::new(cfg);
    let rec = eng.run_to_completion(false);

    assert_eq!(rec.analytics.failure_events.len(), 1);
    assert_eq!(rec.analytics.failure_events[0].agents_failed, 20);
    assert!(rec.analytics.surviving_agents <= 60);

    for a in &eng.agents {
        if a.status == AgentStatus::Shutdown {
            assert_eq!(a.velocity.length(), 0.0);
            assert!(a.assigned_task.is_none());
        }
    }
}

#[test]
fn test_cli_init_record_and_replay_workflow() {
    let tmp = TempDir::new().unwrap();

    swarmforge_cmd()
        .current_dir(tmp.path())
        .arg("init")
        .assert()
        .success();
    assert!(tmp.path().join("swarmforge.toml").exists());

    swarmforge_cmd()
        .current_dir(tmp.path())
        .args([
            "record",
            "--scenario",
            "formation",
            "--agents",
            "40",
            "--ticks",
            "30",
            "--output",
            "test.swarm",
        ])
        .assert()
        .success();
    assert!(tmp.path().join("test.swarm").exists());

    swarmforge_cmd()
        .current_dir(tmp.path())
        .args(["replay", "test.swarm", "--html", "viewer.html"])
        .assert()
        .success();
    let html = std::fs::read_to_string(tmp.path().join("viewer.html")).unwrap();
    assert!(html.contains("SWARMFORGE"));
    assert!(html.contains("<canvas"));
}

proptest! {
    #[test]
    fn prop_agents_stay_inside_world_and_respect_max_speed(
        seed in 1u64..1000u64,
        agent_count in 10usize..60usize
    ) {
        let mut cfg = SwarmConfig::default();
        cfg.simulation.seed = seed;
        cfg.simulation.agents = agent_count;
        cfg.simulation.ticks = 25;

        let mut eng = SimulationEngine::new(cfg.clone());
        eng.run_to_completion(false);

        for a in &eng.agents {
            prop_assert!((0.0..=cfg.world.width).contains(&a.position.x));
            prop_assert!((0.0..=cfg.world.height).contains(&a.position.y));
            prop_assert!(a.velocity.length() <= cfg.agents.maximum_speed + 1e-6);
        }
    }
}
