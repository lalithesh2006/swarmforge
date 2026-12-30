# ROS 2 Integration Design

`src/ros2.rs` defines the initial safety-gated message adapter (`Ros2AgentPoseMsg` and `Ros2SafetyLimits`) mapping simulated swarm state onto standard `/swarmforge/robot_<id>/pose` topics.

By default:
- `real_robot_actuation_enabled = false`
- `emergency_stop_engaged = true`

Real-robot bridging must remain strictly opt-in with explicit velocity bounds.
