use std::f64::consts::PI;

use crate::agent::AgentSnapshot;
use crate::math::Vec2;

/// Separation: push away from overly close neighboring robots.
pub fn separation_force(
    me: &AgentSnapshot,
    neighbors: &[&AgentSnapshot],
    desired_sep: f64,
) -> Vec2 {
    let mut steer = Vec2::ZERO;
    let mut count = 0usize;

    for n in neighbors {
        let diff = me.position - n.position;
        let d = diff.length();
        if d > 1e-6 && d < desired_sep {
            steer += diff.normalized() * ((desired_sep - d) / desired_sep);
            count += 1;
        }
    }

    if count > 0 {
        steer / (count as f64)
    } else {
        Vec2::ZERO
    }
}

/// Alignment: steer toward the average velocity vector of local neighbors.
pub fn alignment_force(me: &AgentSnapshot, neighbors: &[&AgentSnapshot]) -> Vec2 {
    if neighbors.is_empty() {
        return Vec2::ZERO;
    }
    let mut avg_vel = Vec2::ZERO;
    for n in neighbors {
        avg_vel += n.velocity;
    }
    let mean_vel = avg_vel / (neighbors.len() as f64);
    (mean_vel - me.velocity).normalized()
}

/// Cohesion: steer gently toward the center of mass of local neighbors.
pub fn cohesion_force(me: &AgentSnapshot, neighbors: &[&AgentSnapshot]) -> Vec2 {
    if neighbors.is_empty() {
        return Vec2::ZERO;
    }
    let mut center = Vec2::ZERO;
    for n in neighbors {
        center += n.position;
    }
    let centroid = center / (neighbors.len() as f64);
    (centroid - me.position).normalized()
}

/// Seek: move smoothly toward a target point, slowing down on arrival.
pub fn seek_force(pos: Vec2, vel: Vec2, target: Vec2, max_speed: f64) -> Vec2 {
    let to_target = target - pos;
    let dist = to_target.length();
    if dist < 1e-6 {
        return Vec2::ZERO;
    }
    let desired_speed = if dist < 45.0 {
        max_speed * (dist / 45.0)
    } else {
        max_speed
    };
    let desired = to_target.normalized() * desired_speed;
    (desired - vel).clamped_magnitude(max_speed)
}

/// Soft repulsion from world boundaries so agents remain inside the arena.
pub fn boundary_force(pos: Vec2, width: f64, height: f64, margin: f64) -> Vec2 {
    let mut f = Vec2::ZERO;
    if pos.x < margin {
        f.x += (margin - pos.x) / margin;
    } else if pos.x > width - margin {
        f.x -= (pos.x - (width - margin)) / margin;
    }
    if pos.y < margin {
        f.y += (margin - pos.y) / margin;
    } else if pos.y > height - margin {
        f.y -= (pos.y - (height - margin)) / margin;
    }
    f * 2.5
}

/// Computes decentralized formation slot coordinates from local agent index and active count.
pub fn formation_target(
    shape: &str,
    slot_idx: usize,
    total_active: usize,
    world_w: f64,
    world_h: f64,
) -> Vec2 {
    let cx = world_w * 0.5;
    let cy = world_h * 0.5;
    let n = total_active.max(1);
    let idx = slot_idx % n;
    let radius = world_w.min(world_h) * 0.32;

    match shape.to_lowercase().as_str() {
        "grid" => {
            let cols = (n as f64).sqrt().ceil() as usize;
            let rows = n.div_ceil(cols);
            let r = idx / cols;
            let c = idx % cols;
            let spacing_x = (world_w * 0.62) / (cols.max(2) - 1) as f64;
            let spacing_y = (world_h * 0.62) / (rows.max(2) - 1) as f64;
            let x0 = cx - (cols.saturating_sub(1) as f64 * spacing_x) * 0.5;
            let y0 = cy - (rows.saturating_sub(1) as f64 * spacing_y) * 0.5;
            Vec2::new(x0 + c as f64 * spacing_x, y0 + r as f64 * spacing_y)
        }
        "line" => {
            let span = world_w * 0.72;
            let t = if n <= 1 {
                0.5
            } else {
                idx as f64 / (n - 1) as f64
            };
            Vec2::new(cx - span * 0.5 + t * span, cy)
        }
        "diamond" => {
            let t = (idx as f64 / n as f64) * 4.0;
            let side = t.floor() as usize;
            let frac = t - side as f64;
            let corners = [
                Vec2::new(cx, cy - radius),
                Vec2::new(cx + radius, cy),
                Vec2::new(cx, cy + radius),
                Vec2::new(cx - radius, cy),
            ];
            let a = corners[side % 4];
            let b = corners[(side + 1) % 4];
            a + (b - a) * frac
        }
        "triangle" => {
            let t = (idx as f64 / n as f64) * 3.0;
            let side = t.floor() as usize;
            let frac = t - side as f64;
            let corners = [
                Vec2::new(cx, cy - radius),
                Vec2::new(cx + radius * 0.866, cy + radius * 0.5),
                Vec2::new(cx - radius * 0.866, cy + radius * 0.5),
            ];
            let a = corners[side % 3];
            let b = corners[(side + 1) % 3];
            a + (b - a) * frac
        }
        "spiral" => {
            let frac = (idx as f64 + 1.0) / n as f64;
            let angle = frac * 6.0 * PI;
            let r = 35.0 + frac * radius;
            Vec2::new(cx + r * angle.cos(), cy + r * angle.sin())
        }
        _ => {
            let angle = (idx as f64 / n as f64) * 2.0 * PI;
            Vec2::new(cx + radius * angle.cos(), cy + radius * angle.sin())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::AgentStatus;

    fn dummy_snap(id: usize, x: f64, y: f64, vx: f64, vy: f64) -> AgentSnapshot {
        AgentSnapshot {
            id,
            position: Vec2::new(x, y),
            velocity: Vec2::new(vx, vy),
            status: AgentStatus::Active,
            assigned_task: None,
            consensus_estimate: 0.0,
            energy: 100.0,
        }
    }

    #[test]
    fn test_separation_pushes_away() {
        let a = dummy_snap(0, 100.0, 100.0, 0.0, 0.0);
        let b = dummy_snap(1, 105.0, 100.0, 0.0, 0.0);
        let f = separation_force(&a, &[&b], 25.0);
        assert!(f.x < 0.0);
    }

    #[test]
    fn test_alignment_matches_neighbor_direction() {
        let a = dummy_snap(0, 100.0, 100.0, 0.0, 0.0);
        let b = dummy_snap(1, 120.0, 100.0, 4.0, 0.0);
        let f = alignment_force(&a, &[&b]);
        assert!(f.x > 0.5);
    }

    #[test]
    fn test_cohesion_pulls_toward_group() {
        let a = dummy_snap(0, 100.0, 100.0, 0.0, 0.0);
        let b = dummy_snap(1, 140.0, 100.0, 0.0, 0.0);
        let f = cohesion_force(&a, &[&b]);
        assert!(f.x > 0.5);
    }
}
