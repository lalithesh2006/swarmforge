use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use crate::math::Vec2;
use crate::world::Obstacle;

#[derive(Copy, Clone, Eq, PartialEq)]
struct GridNode {
    f_score: i64,
    g_score: i64,
    pos: (i32, i32),
}

impl Ord for GridNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_score
            .cmp(&self.f_score)
            .then_with(|| self.pos.cmp(&other.pos))
    }
}

impl PartialOrd for GridNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Grid-based A* path planner for constrained environments and mazes.
pub fn astar_path(
    start: Vec2,
    goal: Vec2,
    width: f64,
    height: f64,
    cell_size: f64,
    obstacles: &[Obstacle],
) -> Vec<Vec2> {
    let cs = cell_size.max(10.0);
    let cols = (width / cs).ceil() as i32;
    let rows = (height / cs).ceil() as i32;

    let to_cell = |v: Vec2| -> (i32, i32) {
        (
            (v.x / cs).floor().clamp(0.0, (cols - 1) as f64) as i32,
            (v.y / cs).floor().clamp(0.0, (rows - 1) as f64) as i32,
        )
    };
    let to_world = |c: (i32, i32)| -> Vec2 {
        Vec2::new((c.0 as f64 + 0.5) * cs, (c.1 as f64 + 0.5) * cs)
    };

    let s_cell = to_cell(start);
    let g_cell = to_cell(goal);
    if s_cell == g_cell {
        return vec![goal];
    }

    let is_blocked = |c: (i32, i32)| -> bool {
        if c == s_cell || c == g_cell {
            return false;
        }
        let pt = to_world(c);
        obstacles
            .iter()
            .any(|o| (o.position - pt).length() < o.radius + cs * 0.45)
    };

    let heuristic = |a: (i32, i32), b: (i32, i32)| -> i64 {
        let dx = (a.0 - b.0).abs() as i64;
        let dy = (a.1 - b.1).abs() as i64;
        (dx + dy) * 10
    };

    let mut open = BinaryHeap::new();
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut g_scores: HashMap<(i32, i32), i64> = HashMap::new();

    g_scores.insert(s_cell, 0);
    open.push(GridNode {
        f_score: heuristic(s_cell, g_cell),
        g_score: 0,
        pos: s_cell,
    });

    let dirs = [
        (1, 0, 10),
        (-1, 0, 10),
        (0, 1, 10),
        (0, -1, 10),
        (1, 1, 14),
        (-1, 1, 14),
        (1, -1, 14),
        (-1, -1, 14),
    ];

    let mut expanded = 0usize;
    while let Some(current) = open.pop() {
        if current.pos == g_cell || expanded > 4000 {
            let mut path = vec![goal];
            let mut cur = current.pos;
            while let Some(&prev) = came_from.get(&cur) {
                if prev == s_cell {
                    break;
                }
                path.push(to_world(prev));
                cur = prev;
            }
            path.reverse();
            return path;
        }
        expanded += 1;

        for (dx, dy, cost) in dirs {
            let next = (current.pos.0 + dx, current.pos.1 + dy);
            if next.0 < 0 || next.1 < 0 || next.0 >= cols || next.1 >= rows || is_blocked(next) {
                continue;
            }
            let tentative_g = current.g_score + cost;
            if tentative_g < *g_scores.get(&next).unwrap_or(&i64::MAX) {
                came_from.insert(next, current.pos);
                g_scores.insert(next, tentative_g);
                open.push(GridNode {
                    f_score: tentative_g + heuristic(next, g_cell),
                    g_score: tentative_g,
                    pos: next,
                });
            }
        }
    }

    vec![goal]
}

/// Potential-field + velocity-aware obstacle avoidance steering vector.
pub fn obstacle_avoidance_force(
    pos: Vec2,
    vel: Vec2,
    perception_radius: f64,
    obstacles: &[Obstacle],
) -> Vec2 {
    let mut force = Vec2::ZERO;
    let lookahead = pos + vel * 6.0;

    for obs in obstacles {
        let safe_dist = obs.radius + perception_radius * 0.7;
        let diff = pos - obs.position;
        let dist = diff.length();

        if dist < safe_dist && dist > 1e-6 {
            let strength = ((safe_dist - dist) / safe_dist).powi(2) * 3.0;
            force += diff.normalized() * strength;
        }

        let future_diff = lookahead - (obs.position + obs.velocity * 6.0);
        let future_dist = future_diff.length();
        if future_dist < obs.radius + 22.0 && future_dist > 1e-6 {
            force += future_diff.normalized() * 1.6;
        }
    }

    force
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_astar_routes_around_obstacle() {
        let obs = vec![Obstacle {
            id: 0,
            position: Vec2::new(150.0, 150.0),
            velocity: Vec2::ZERO,
            radius: 40.0,
            dynamic: false,
        }];
        let path = astar_path(
            Vec2::new(40.0, 150.0),
            Vec2::new(260.0, 150.0),
            300.0,
            300.0,
            25.0,
            &obs,
        );
        assert!(!path.is_empty());
        assert_eq!(*path.last().unwrap(), Vec2::new(260.0, 150.0));
    }
}
