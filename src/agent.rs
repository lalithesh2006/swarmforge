use serde::{Deserialize, Serialize};

use crate::math::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentStatus {
    Active,
    FailedMotor,
    DepletedBattery,
    CommLost,
    Shutdown,
}

impl AgentStatus {
    pub fn is_operational(self) -> bool {
        matches!(self, Self::Active | Self::CommLost)
    }

    pub fn can_communicate(self) -> bool {
        matches!(self, Self::Active)
    }
}

/// Complete local state of one autonomous robotic agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub acceleration: Vec2,
    pub heading: f64,
    pub perception_radius: f64,
    pub communication_radius: f64,
    pub max_speed: f64,
    pub max_accel: f64,
    pub energy: f64,
    pub battery_capacity: f64,
    pub status: AgentStatus,
    pub assigned_task: Option<usize>,
    pub consensus_estimate: f64,
    pub distance_traveled: f64,
    pub neighbors_perceived: usize,
    pub messages_sent: u64,
    pub messages_received: u64,
}

/// Read-only snapshot taken at the beginning of each tick for deterministic parallel updates.
#[derive(Debug, Clone)]
pub struct AgentSnapshot {
    pub id: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub status: AgentStatus,
    pub assigned_task: Option<usize>,
    pub consensus_estimate: f64,
    pub energy: f64,
}

impl Agent {
    pub fn snapshot(&self) -> AgentSnapshot {
        AgentSnapshot {
            id: self.id,
            position: self.position,
            velocity: self.velocity,
            status: self.status,
            assigned_task: self.assigned_task,
            consensus_estimate: self.consensus_estimate,
            energy: self.energy,
        }
    }
}
