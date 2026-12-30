use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const DEFAULT_CONFIG_FILE: &str = "swarmforge.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmConfig {
    pub simulation: SimulationSettings,
    #[serde(default)]
    pub world: WorldSettings,
    #[serde(default)]
    pub agents: AgentSettings,
    #[serde(default)]
    pub behaviour: BehaviourSettings,
    #[serde(default)]
    pub coordination: CoordinationSettings,
    #[serde(default)]
    pub communication: CommunicationSettings,
    #[serde(default)]
    pub failures: FailureSettings,
    #[serde(default)]
    pub visualization: VisualizationSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationSettings {
    pub name: String,
    #[serde(default = "default_agents")]
    pub agents: usize,
    #[serde(default = "default_ticks")]
    pub ticks: usize,
    #[serde(default = "default_seed")]
    pub seed: u64,
    #[serde(default = "default_fixed_timestep_ms")]
    pub fixed_timestep_ms: u64,
    #[serde(default = "default_scenario")]
    pub scenario: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSettings {
    #[serde(default = "default_world_size")]
    pub width: f64,
    #[serde(default = "default_world_size")]
    pub height: f64,
    #[serde(default = "default_grid_cell")]
    pub exploration_cell_size: f64,
    #[serde(default = "default_dimensions")]
    pub dimensions: u8,
}

impl Default for WorldSettings {
    fn default() -> Self {
        Self {
            width: default_world_size(),
            height: default_world_size(),
            exploration_cell_size: default_grid_cell(),
            dimensions: default_dimensions(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSettings {
    #[serde(default = "default_perception_radius")]
    pub perception_radius: f64,
    #[serde(default = "default_comm_radius")]
    pub communication_radius: f64,
    #[serde(default = "default_max_speed")]
    pub maximum_speed: f64,
    #[serde(default = "default_max_accel")]
    pub maximum_acceleration: f64,
    #[serde(default = "default_agent_radius")]
    pub body_radius: f64,
    #[serde(default = "default_initial_energy")]
    pub initial_energy: f64,
    #[serde(default = "default_energy_drain")]
    pub energy_drain_per_tick: f64,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            perception_radius: default_perception_radius(),
            communication_radius: default_comm_radius(),
            maximum_speed: default_max_speed(),
            maximum_acceleration: default_max_accel(),
            body_radius: default_agent_radius(),
            initial_energy: default_initial_energy(),
            energy_drain_per_tick: default_energy_drain(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviourSettings {
    #[serde(default = "default_true")]
    pub separation: bool,
    #[serde(default = "default_true")]
    pub alignment: bool,
    #[serde(default = "default_true")]
    pub cohesion: bool,
    #[serde(default = "default_true")]
    pub obstacle_avoidance: bool,
    #[serde(default = "default_true")]
    pub formation_control: bool,
    #[serde(default = "default_formation_shape")]
    pub formation_shape: String,
    #[serde(default = "default_sep_weight")]
    pub separation_weight: f64,
    #[serde(default = "default_align_weight")]
    pub alignment_weight: f64,
    #[serde(default = "default_coh_weight")]
    pub cohesion_weight: f64,
    #[serde(default = "default_avoid_weight")]
    pub avoidance_weight: f64,
    #[serde(default = "default_goal_weight")]
    pub goal_weight: f64,
}

impl Default for BehaviourSettings {
    fn default() -> Self {
        Self {
            separation: true,
            alignment: true,
            cohesion: true,
            obstacle_avoidance: true,
            formation_control: true,
            formation_shape: default_formation_shape(),
            separation_weight: default_sep_weight(),
            alignment_weight: default_align_weight(),
            cohesion_weight: default_coh_weight(),
            avoidance_weight: default_avoid_weight(),
            goal_weight: default_goal_weight(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoordinationSettings {
    #[serde(default = "default_coord_mode")]
    pub mode: String,
    #[serde(default = "default_task_alloc")]
    pub task_allocation: String,
}

impl Default for CoordinationSettings {
    fn default() -> Self {
        Self {
            mode: default_coord_mode(),
            task_allocation: default_task_alloc(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationSettings {
    #[serde(default = "default_comm_strategy")]
    pub strategy: String,
    #[serde(default = "default_max_neighbors")]
    pub max_neighbors: usize,
    #[serde(default)]
    pub packet_loss_rate: f64,
}

impl Default for CommunicationSettings {
    fn default() -> Self {
        Self {
            strategy: default_comm_strategy(),
            max_neighbors: default_max_neighbors(),
            packet_loss_rate: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureSettings {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub random_failure_probability: f64,
    #[serde(default)]
    pub scheduled_failure_tick: Option<usize>,
    #[serde(default)]
    pub scheduled_failure_count: usize,
}

impl Default for FailureSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            random_failure_probability: 0.0,
            scheduled_failure_tick: None,
            scheduled_failure_count: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizationSettings {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub show_trajectories: bool,
    #[serde(default = "default_true")]
    pub show_communication_links: bool,
    #[serde(default)]
    pub show_sensor_ranges: bool,
    #[serde(default = "default_record_stride")]
    pub record_stride: usize,
}

impl Default for VisualizationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_trajectories: true,
            show_communication_links: true,
            show_sensor_ranges: false,
            record_stride: default_record_stride(),
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_agents() -> usize {
    100
}
fn default_ticks() -> usize {
    240
}
fn default_seed() -> u64 {
    42
}
fn default_fixed_timestep_ms() -> u64 {
    20
}
fn default_scenario() -> String {
    "formation".into()
}
fn default_world_size() -> f64 {
    1200.0
}
fn default_grid_cell() -> f64 {
    40.0
}
fn default_dimensions() -> u8 {
    2
}
fn default_perception_radius() -> f64 {
    75.0
}
fn default_comm_radius() -> f64 {
    110.0
}
fn default_max_speed() -> f64 {
    5.5
}
fn default_max_accel() -> f64 {
    0.85
}
fn default_agent_radius() -> f64 {
    5.0
}
fn default_initial_energy() -> f64 {
    100.0
}
fn default_energy_drain() -> f64 {
    0.04
}
fn default_formation_shape() -> String {
    "circle".into()
}
fn default_sep_weight() -> f64 {
    1.8
}
fn default_align_weight() -> f64 {
    0.9
}
fn default_coh_weight() -> f64 {
    0.7
}
fn default_avoid_weight() -> f64 {
    2.8
}
fn default_goal_weight() -> f64 {
    1.5
}
fn default_coord_mode() -> String {
    "decentralized".into()
}
fn default_task_alloc() -> String {
    "distributed_auction".into()
}
fn default_comm_strategy() -> String {
    "k_nearest".into()
}
fn default_max_neighbors() -> usize {
    6
}
fn default_record_stride() -> usize {
    2
}

impl Default for SwarmConfig {
    fn default() -> Self {
        Self {
            simulation: SimulationSettings {
                name: "autonomous-swarm".into(),
                agents: default_agents(),
                ticks: default_ticks(),
                seed: default_seed(),
                fixed_timestep_ms: default_fixed_timestep_ms(),
                scenario: default_scenario(),
            },
            world: WorldSettings::default(),
            agents: AgentSettings::default(),
            behaviour: BehaviourSettings::default(),
            coordination: CoordinationSettings::default(),
            communication: CommunicationSettings::default(),
            failures: FailureSettings::default(),
            visualization: VisualizationSettings::default(),
        }
    }
}

impl SwarmConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config `{}`", path.display()))?;
        let parsed: Self = toml::from_str(&raw)
            .with_context(|| format!("Failed to parse TOML in `{}`", path.display()))?;
        Ok(parsed)
    }

    pub fn write_starter(path: &Path, force: bool) -> Result<PathBuf> {
        if path.exists() && !force {
            anyhow::bail!(
                "`{}` already exists. Pass `--force` to overwrite.",
                path.display()
            );
        }
        let cfg = Self::default();
        let body = toml::to_string_pretty(&cfg)?;
        let header = "# SWARMFORGE Configuration\n# No Central Command. Collective Intelligence.\n\n";
        fs::write(path, format!("{header}{body}"))
            .with_context(|| format!("Failed to write `{}`", path.display()))?;
        Ok(path.to_path_buf())
    }
}
