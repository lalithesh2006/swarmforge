# Security & Robotics Safety Policy

- **Simulation-First:** SWARMFORGE operates 100% locally and makes zero network requests by default.
- **Robotics Safety Boundary:** Future or custom ROS 2 bridges must never transmit real hardware actuation commands by default. Velocity clamping, command validation, and emergency-stop defaults (`Ros2SafetyLimits::default()`) are mandatory.
