use std::time::Instant;

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::agent::{Agent, AgentStatus};
use crate::behaviour::{
    alignment_force, boundary_force, cohesion_force, formation_target, seek_force,
    separation_force,
};
use crate::communication::{build_communication_step, NetworkMetrics};
use crate::config::SwarmConfig;
use crate::failure::{inject_failures, release_orphaned_tasks, FailureEvent};
use crate::math::Vec2;
use crate::navigation::obstacle_avoidance_force;
use crate::scenarios::populate_world;
use crate::spatial::SpatialHashGrid;
use crate::world::{Obstacle, TaskStatus, World};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactAgentFrame {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub energy: f32,
    pub status: AgentStatus,
    pub task: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactTaskFrame {
    pub x: f32,
    pub y: f32,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedFrame {
    pub tick: usize,
    pub agents: Vec<CompactAgentFrame>,
    pub obstacles: Vec<Obstacle>,
    pub tasks: Vec<CompactTaskFrame>,
    pub links: Vec<(usize, usize)>,
    pub coverage_pct: f64,
    pub mission_pct: f64,
    pub active_agents: usize,
    pub collisions_so_far: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationAnalytics {
    pub scenario: String,
    pub simulation_name: String,
    pub seed: u64,
    pub initial_agents: usize,
    pub surviving_agents: usize,
    pub survival_rate_pct: f64,
    pub total_ticks: usize,
    pub wall_time_ms: f64,
    pub steps_per_second: f64,
    pub mission_completion_pct: f64,
    pub tasks_completed: usize,
    pub total_tasks: usize,
    pub exploration_coverage_pct: f64,
    pub average_distance_traveled: f64,
    pub total_collisions: u64,
    pub total_messages_exchanged: u64,
    pub final_network: NetworkMetrics,
    pub average_remaining_energy: f64,
    pub formation_accuracy_pct: f64,
    pub consensus_variance: f64,
    pub failure_events: Vec<FailureEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationRecording {
    pub config: SwarmConfig,
    pub analytics: SimulationAnalytics,
    pub frames: Vec<RecordedFrame>,
}

/// Core headless deterministic multi-agent simulation engine.
/// Independent of any renderer so it runs identically in CLI, CI tests, and visual viewers.
pub struct SimulationEngine {
    pub config: SwarmConfig,
    pub world: World,
    pub agents: Vec<Agent>,
    pub tick: usize,
    pub total_collisions: u64,
    pub total_messages: u64,
    pub last_network: NetworkMetrics,
    pub last_links: Vec<(usize, usize)>,
    pub failure_events: Vec<FailureEvent>,
    rng: ChaCha8Rng,
}

impl SimulationEngine {
    pub fn new(config: SwarmConfig) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(config.simulation.seed);
        let world = populate_world(&config, &mut rng);

        let mut agents = Vec::with_capacity(config.simulation.agents);
        for id in 0..config.simulation.agents {
            let pos = Vec2::new(
                rng.gen_range(40.0..config.world.width - 40.0),
                rng.gen_range(40.0..config.world.height - 40.0),
            );
            let angle = rng.gen_range(0.0..std::f64::consts::TAU);
            let speed = rng.gen_range(1.0..config.agents.maximum_speed * 0.6);
            let vel = Vec2::new(angle.cos() * speed, angle.sin() * speed);

            agents.push(Agent {
                id,
                position: pos,
                velocity: vel,
                acceleration: Vec2::ZERO,
                heading: angle,
                perception_radius: config.agents.perception_radius,
                communication_radius: config.agents.communication_radius,
                max_speed: config.agents.maximum_speed,
                max_accel: config.agents.maximum_acceleration,
                energy: config.agents.initial_energy,
                battery_capacity: config.agents.initial_energy,
                status: AgentStatus::Active,
                assigned_task: None,
                consensus_estimate: rng.gen_range(0.0..100.0),
                distance_traveled: 0.0,
                neighbors_perceived: 0,
                messages_sent: 0,
                messages_received: 0,
            });
        }

        Self {
            config,
            world,
            agents,
            tick: 0,
            total_collisions: 0,
            total_messages: 0,
            last_network: NetworkMetrics::default(),
            last_links: Vec::new(),
            failure_events: Vec::new(),
            rng,
        }
    }

    /// Executes one deterministic read-compute-commit simulation tick.
    pub fn step(&mut self) {
        self.tick += 1;

        // 0. Controlled / scheduled failure injection
        if self.config.failures.enabled {
            if self.config.failures.scheduled_failure_tick == Some(self.tick)
                && self.config.failures.scheduled_failure_count > 0
            {
                let ev = inject_failures(
                    &mut self.agents,
                    &mut self.world,
                    self.config.failures.scheduled_failure_count,
                    self.tick,
                    "scheduled_swarm_failure_test",
                    &mut self.rng,
                );
                self.failure_events.push(ev);
            } else if self.config.failures.random_failure_probability > 0.0 {
                let mut random_fails = 0usize;
                for a in &self.agents {
                    if a.status.is_operational()
                        && self.rng.gen::<f64>() < self.config.failures.random_failure_probability
                    {
                        random_fails += 1;
                    }
                }
                if random_fails > 0 {
                    let ev = inject_failures(
                        &mut self.agents,
                        &mut self.world,
                        random_fails,
                        self.tick,
                        "stochastic_failure",
                        &mut self.rng,
                    );
                    self.failure_events.push(ev);
                }
            }
        }

        let _ = release_orphaned_tasks(&self.agents, &mut self.world);

        // 1. Update dynamic obstacles
        self.world.step_obstacles();

        // 2. Distributed local task bidding (auction by distance / priority / energy)
        self.run_distributed_task_auction();

        // 3. Snapshot phase (immutable read view for parallel deterministic compute)
        let snapshots: Vec<_> = self.agents.iter().map(|a| a.snapshot()).collect();
        let positions: Vec<Vec2> = snapshots.iter().map(|s| s.position).collect();
        let grid_cell = self
            .config
            .agents
            .perception_radius
            .max(self.config.agents.communication_radius)
            .max(20.0);
        let spatial_grid = SpatialHashGrid::build(&positions, grid_cell);

        // 4. Communication graph & distributed consensus update
        let (net_metrics, links, consensus_next) = build_communication_step(
            &snapshots,
            &spatial_grid,
            self.config.agents.communication_radius,
            &self.config.communication,
            self.tick,
        );
        self.total_messages += net_metrics.messages_exchanged;
        self.last_network = net_metrics;
        self.last_links = links;

        // Active rank map so formations dynamically reorganize when agents fail
        let mut active_slot = vec![0usize; self.agents.len()];
        let mut active_total = 0usize;
        for (idx, snap) in snapshots.iter().enumerate() {
            if snap.status.is_operational() {
                active_slot[idx] = active_total;
                active_total += 1;
            }
        }

        let cfg = &self.config;
        let world = &self.world;
        let agents_ref = &self.agents;

        // 5. Parallel independent agent decision compute (no shared mutable writes)
        let decisions: Vec<(Vec2, usize)> = (0..snapshots.len())
            .into_par_iter()
            .map(|i| {
                let me = &snapshots[i];
                if !me.status.is_operational() {
                    return (Vec2::ZERO, 0);
                }

                let near_ids = spatial_grid.query_radius(
                    me.position,
                    agents_ref[i].perception_radius,
                    &positions,
                    Some(i),
                );
                let neighbors: Vec<_> = near_ids
                    .iter()
                    .map(|&j| &snapshots[j])
                    .filter(|s| s.status.is_operational())
                    .collect();

                let mut steer = Vec2::ZERO;

                if cfg.behaviour.separation {
                    steer += separation_force(me, &neighbors, cfg.agents.body_radius * 5.0)
                        * cfg.behaviour.separation_weight;
                }
                if cfg.behaviour.alignment {
                    steer += alignment_force(me, &neighbors) * cfg.behaviour.alignment_weight;
                }
                if cfg.behaviour.cohesion {
                    steer += cohesion_force(me, &neighbors) * cfg.behaviour.cohesion_weight;
                }
                if cfg.behaviour.obstacle_avoidance {
                    steer += obstacle_avoidance_force(
                        me.position,
                        me.velocity,
                        agents_ref[i].perception_radius,
                        &world.obstacles,
                    ) * cfg.behaviour.avoidance_weight;
                }

                if let Some(tid) = me.assigned_task {
                    if let Some(task) = world.tasks.get(tid) {
                        if task.status != TaskStatus::Completed {
                            steer += seek_force(
                                me.position,
                                me.velocity,
                                task.position,
                                agents_ref[i].max_speed,
                            ) * (cfg.behaviour.goal_weight * 1.4);
                        }
                    }
                } else if cfg.behaviour.formation_control {
                    let target = formation_target(
                        &cfg.behaviour.formation_shape,
                        active_slot[i],
                        active_total,
                        world.width,
                        world.height,
                    );
                    steer += seek_force(
                        me.position,
                        me.velocity,
                        target,
                        agents_ref[i].max_speed,
                    ) * cfg.behaviour.goal_weight;
                } else if let Some(frontier) = world.exploration.nearest_frontier(me.position) {
                    steer += seek_force(
                        me.position,
                        me.velocity,
                        frontier,
                        agents_ref[i].max_speed,
                    ) * cfg.behaviour.goal_weight;
                }

                steer += boundary_force(me.position, world.width, world.height, 45.0);

                (
                    steer.clamped_magnitude(agents_ref[i].max_accel),
                    neighbors.len(),
                )
            })
            .collect();

        // 6. Deterministic commit phase: physics integration, collisions, energy, exploration, tasks
        let body_r = self.config.agents.body_radius;
        let mut tick_collisions = 0u64;

        for (i, agent) in self.agents.iter_mut().enumerate() {
            agent.consensus_estimate = consensus_next[i];

            if !agent.status.is_operational() {
                agent.velocity = Vec2::ZERO;
                agent.acceleration = Vec2::ZERO;
                continue;
            }

            let (accel, neighbor_count) = decisions[i];
            agent.acceleration = accel;
            agent.neighbors_perceived = neighbor_count;
            agent.velocity = (agent.velocity + accel).clamped_magnitude(agent.max_speed);

            let prev_pos = agent.position;
            agent.position += agent.velocity;

            if agent.position.x < body_r {
                agent.position.x = body_r;
                agent.velocity.x = agent.velocity.x.abs();
            } else if agent.position.x > self.world.width - body_r {
                agent.position.x = self.world.width - body_r;
                agent.velocity.x = -agent.velocity.x.abs();
            }
            if agent.position.y < body_r {
                agent.position.y = body_r;
                agent.velocity.y = agent.velocity.y.abs();
            } else if agent.position.y > self.world.height - body_r {
                agent.position.y = self.world.height - body_r;
                agent.velocity.y = -agent.velocity.y.abs();
            }

            for obs in &self.world.obstacles {
                let diff = agent.position - obs.position;
                let dist = diff.length();
                let min_dist = obs.radius + body_r;
                if dist < min_dist {
                    let push_dir = if dist > 1e-6 {
                        diff / dist
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    agent.position = obs.position + push_dir * min_dist;
                    agent.velocity = push_dir * (agent.velocity.length() * 0.5);
                    tick_collisions += 1;
                }
            }

            if agent.velocity.length_sq() > 1e-6 {
                agent.heading = agent.velocity.heading();
            }
            let moved = agent.position.distance_to(prev_pos);
            agent.distance_traveled += moved;

            let drain = self.config.agents.energy_drain_per_tick * (1.0 + moved * 0.05);
            agent.energy = (agent.energy - drain).max(0.0);
            if agent.energy <= 0.0 {
                agent.status = AgentStatus::DepletedBattery;
                agent.velocity = Vec2::ZERO;
                if let Some(tid) = agent.assigned_task.take() {
                    if let Some(task) = self.world.tasks.get_mut(tid) {
                        if task.status != TaskStatus::Completed {
                            task.status = TaskStatus::Unassigned;
                            task.claimed_by = None;
                        }
                    }
                }
                continue;
            }

            self.world
                .exploration
                .mark_radius(agent.position, agent.perception_radius * 0.75);

            if let Some(tid) = agent.assigned_task {
                if let Some(task) = self.world.tasks.get_mut(tid) {
                    if task.status != TaskStatus::Completed
                        && agent.position.distance_to(task.position) <= 28.0
                    {
                        task.progress += 1.0;
                        if task.progress >= task.required_work {
                            task.status = TaskStatus::Completed;
                            task.completed_at_tick = Some(self.tick);
                            agent.assigned_task = None;
                        }
                    }
                }
            }
        }

        // Count agent-to-agent overlaps via spatial hash
        let post_positions: Vec<Vec2> = self.agents.iter().map(|a| a.position).collect();
        let col_grid = SpatialHashGrid::build(&post_positions, body_r * 3.0);
        let min_agent_dist = body_r * 2.0;
        for (i, (&pos, agent)) in post_positions.iter().zip(self.agents.iter()).enumerate() {
            if !agent.status.is_operational() {
                continue;
            }
            let hits = col_grid.query_radius(pos, min_agent_dist, &post_positions, Some(i));
            for j in hits {
                if i < j && self.agents[j].status.is_operational() {
                    tick_collisions += 1;
                }
            }
        }
        self.total_collisions += tick_collisions;
    }

    fn run_distributed_task_auction(&mut self) {
        for task in &mut self.world.tasks {
            if task.status != TaskStatus::Unassigned {
                continue;
            }
            let mut best_bid: Option<(usize, f64)> = None;
            for (idx, agent) in self.agents.iter().enumerate() {
                if !agent.status.is_operational() || agent.assigned_task.is_some() {
                    continue;
                }
                let dist = agent.position.distance_to(task.position).max(1.0);
                let discovery_range = agent.perception_radius * 4.5;
                if dist > discovery_range {
                    continue;
                }
                let bid = (task.priority * (agent.energy / agent.battery_capacity.max(1.0))) / dist;
                if best_bid.is_none_or(|(_, b)| bid > b) {
                    best_bid = Some((idx, bid));
                }
            }

            if let Some((winner_idx, _)) = best_bid {
                task.status = TaskStatus::InProgress;
                task.claimed_by = Some(winner_idx);
                self.agents[winner_idx].assigned_task = Some(task.id);
            }
        }
    }

    pub fn inject_manual_failure(&mut self, count: usize, reason: &str) -> FailureEvent {
        let ev = inject_failures(
            &mut self.agents,
            &mut self.world,
            count,
            self.tick,
            reason,
            &mut self.rng,
        );
        self.failure_events.push(ev.clone());
        ev
    }

    pub fn capture_frame(&self) -> RecordedFrame {
        let agents = self
            .agents
            .iter()
            .map(|a| CompactAgentFrame {
                id: a.id,
                x: a.position.x as f32,
                y: a.position.y as f32,
                vx: a.velocity.x as f32,
                vy: a.velocity.y as f32,
                energy: a.energy as f32,
                status: a.status,
                task: a.assigned_task,
            })
            .collect();

        let tasks = self
            .world
            .tasks
            .iter()
            .map(|t| CompactTaskFrame {
                x: t.position.x as f32,
                y: t.position.y as f32,
                done: t.status == TaskStatus::Completed,
            })
            .collect();

        let completed = self
            .world
            .tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Completed)
            .count();
        let mission_pct = if self.world.tasks.is_empty() {
            100.0
        } else {
            (completed as f64 / self.world.tasks.len() as f64) * 100.0
        };
        let active_agents = self
            .agents
            .iter()
            .filter(|a| a.status.is_operational())
            .count();

        RecordedFrame {
            tick: self.tick,
            agents,
            obstacles: self.world.obstacles.clone(),
            tasks,
            links: self.last_links.clone(),
            coverage_pct: self.world.exploration.coverage_ratio() * 100.0,
            mission_pct,
            active_agents,
            collisions_so_far: self.total_collisions,
        }
    }

    pub fn compute_analytics(&self, wall_time_ms: f64) -> SimulationAnalytics {
        let initial = self.agents.len().max(1);
        let surviving = self
            .agents
            .iter()
            .filter(|a| a.status.is_operational())
            .count();

        let total_tasks = self.world.tasks.len();
        let tasks_completed = self
            .world
            .tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Completed)
            .count();
        let mission_completion_pct = if total_tasks == 0 {
            100.0
        } else {
            (tasks_completed as f64 / total_tasks as f64) * 100.0
        };

        let avg_dist =
            self.agents.iter().map(|a| a.distance_traveled).sum::<f64>() / initial as f64;
        let avg_energy = self.agents.iter().map(|a| a.energy).sum::<f64>() / initial as f64;

        let formation_accuracy_pct = if self.config.behaviour.formation_control && surviving > 0 {
            let mut slot = 0usize;
            let mut err_sum = 0.0;
            for a in &self.agents {
                if !a.status.is_operational() {
                    continue;
                }
                let target = formation_target(
                    &self.config.behaviour.formation_shape,
                    slot,
                    surviving,
                    self.world.width,
                    self.world.height,
                );
                let d = a.position.distance_to(target);
                let norm = (1.0 - (d / (self.world.width * 0.35))).clamp(0.0, 1.0);
                err_sum += norm;
                slot += 1;
            }
            (err_sum / surviving as f64) * 100.0
        } else {
            0.0
        };

        let active_vals: Vec<f64> = self
            .agents
            .iter()
            .filter(|a| a.status.is_operational())
            .map(|a| a.consensus_estimate)
            .collect();
        let consensus_variance = if active_vals.is_empty() {
            0.0
        } else {
            let mean = active_vals.iter().sum::<f64>() / active_vals.len() as f64;
            active_vals
                .iter()
                .map(|v| (v - mean).powi(2))
                .sum::<f64>()
                / active_vals.len() as f64
        };

        let steps_per_second = if wall_time_ms > 0.0 {
            (self.tick as f64) / (wall_time_ms / 1000.0)
        } else {
            0.0
        };

        SimulationAnalytics {
            scenario: self.config.simulation.scenario.clone(),
            simulation_name: self.config.simulation.name.clone(),
            seed: self.config.simulation.seed,
            initial_agents: self.agents.len(),
            surviving_agents: surviving,
            survival_rate_pct: (surviving as f64 / initial as f64) * 100.0,
            total_ticks: self.tick,
            wall_time_ms,
            steps_per_second,
            mission_completion_pct,
            tasks_completed,
            total_tasks,
            exploration_coverage_pct: self.world.exploration.coverage_ratio() * 100.0,
            average_distance_traveled: avg_dist,
            total_collisions: self.total_collisions,
            total_messages_exchanged: self.total_messages,
            final_network: self.last_network.clone(),
            average_remaining_energy: avg_energy,
            formation_accuracy_pct,
            consensus_variance,
            failure_events: self.failure_events.clone(),
        }
    }

    pub fn run_to_completion(&mut self, record_frames: bool) -> SimulationRecording {
        let total_ticks = self.config.simulation.ticks;
        let stride = self.config.visualization.record_stride.max(1);
        let mut frames = Vec::new();

        let start = Instant::now();
        if record_frames {
            frames.push(self.capture_frame());
        }

        for t in 1..=total_ticks {
            self.step();
            if record_frames && (t % stride == 0 || t == total_ticks) {
                frames.push(self.capture_frame());
            }
        }

        let wall_time_ms = start.elapsed().as_secs_f64() * 1000.0;
        let analytics = self.compute_analytics(wall_time_ms);

        SimulationRecording {
            config: self.config.clone(),
            analytics,
            frames,
        }
    }
}
