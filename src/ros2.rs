use serde::{Deserialize, Serialize};

use crate::agent::Agent;

/// Safety-gated ROS 2 Twist / Pose interoperability message formats.
/// Real-robot actuation is strictly disabled by default and requires explicit opt-in
/// with velocity clamping and emergency-stop validation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ros2SafetyLimits {
    pub real_robot_actuation_enabled: bool,
    pub emergency_stop_engaged: bool,
    pub max_linear_velocity_mps: f64,
    pub max_angular_velocity_radps: f64,
}

impl Default for Ros2SafetyLimits {
    fn default() -> Self {
        Self {
            real_robot_actuation_enabled: false,
            emergency_stop_engaged: true,
            max_linear_velocity_mps: 1.0,
            max_angular_velocity_radps: 1.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ros2AgentPoseMsg {
    pub topic: String,
    pub agent_id: usize,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub linear_vx: f64,
    pub linear_vy: f64,
    pub battery_pct: f64,
}

impl Ros2AgentPoseMsg {
    pub fn from_agent(agent: &Agent, safety: &Ros2SafetyLimits) -> Self {
        let (vx, vy) = if safety.emergency_stop_engaged {
            (0.0, 0.0)
        } else {
            let max_v = safety.max_linear_velocity_mps.max(0.0);
            let clamped = agent.velocity.clamped_magnitude(max_v);
            (clamped.x, clamped.y)
        };

        Self {
            topic: format!("/swarmforge/robot_{}/pose", agent.id),
            agent_id: agent.id,
            x: agent.position.x,
            y: agent.position.y,
            yaw: agent.heading,
            linear_vx: vx,
            linear_vy: vy,
            battery_pct: (agent.energy / agent.battery_capacity.max(1.0)) * 100.0,
        }
    }
}
