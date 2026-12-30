use serde::{Deserialize, Serialize};

use crate::math::Vec2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Obstacle {
    pub id: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f64,
    pub dynamic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Unassigned,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionTask {
    pub id: usize,
    pub position: Vec2,
    pub priority: f64,
    pub required_work: f64,
    pub progress: f64,
    pub status: TaskStatus,
    pub claimed_by: Option<usize>,
    pub completed_at_tick: Option<usize>,
}

/// Discrete exploration coverage grid tracking collective world discovery.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorationGrid {
    pub cols: usize,
    pub rows: usize,
    pub cell_size: f64,
    pub visited: Vec<bool>,
}

impl ExplorationGrid {
    pub fn new(width: f64, height: f64, cell_size: f64) -> Self {
        let cs = cell_size.max(10.0);
        let cols = (width / cs).ceil().max(1.0) as usize;
        let rows = (height / cs).ceil().max(1.0) as usize;
        Self {
            cols,
            rows,
            cell_size: cs,
            visited: vec![false; cols * rows],
        }
    }

    pub fn mark_radius(&mut self, pos: Vec2, radius: f64) {
        let span = (radius / self.cell_size).ceil() as isize;
        let cx = (pos.x / self.cell_size).floor() as isize;
        let cy = (pos.y / self.cell_size).floor() as isize;
        let r_sq = radius * radius;

        for dx in -span..=span {
            for dy in -span..=span {
                let gx = cx + dx;
                let gy = cy + dy;
                if gx < 0 || gy < 0 || gx >= self.cols as isize || gy >= self.rows as isize {
                    continue;
                }
                let center = Vec2::new(
                    (gx as f64 + 0.5) * self.cell_size,
                    (gy as f64 + 0.5) * self.cell_size,
                );
                if (center - pos).length_sq() <= r_sq {
                    let idx = (gy as usize) * self.cols + (gx as usize);
                    self.visited[idx] = true;
                }
            }
        }
    }

    pub fn coverage_ratio(&self) -> f64 {
        if self.visited.is_empty() {
            return 0.0;
        }
        let discovered = self.visited.iter().filter(|&&v| v).count();
        discovered as f64 / self.visited.len() as f64
    }

    /// Finds the nearest unvisited frontier cell center relative to `pos`.
    pub fn nearest_frontier(&self, pos: Vec2) -> Option<Vec2> {
        let mut best: Option<(f64, Vec2)> = None;
        for gy in 0..self.rows {
            for gx in 0..self.cols {
                let idx = gy * self.cols + gx;
                if self.visited[idx] {
                    continue;
                }
                let center = Vec2::new(
                    (gx as f64 + 0.5) * self.cell_size,
                    (gy as f64 + 0.5) * self.cell_size,
                );
                let dist_sq = (center - pos).length_sq();
                if best.is_none_or(|(b_d, _)| dist_sq < b_d) {
                    best = Some((dist_sq, center));
                }
            }
        }
        best.map(|(_, pt)| pt)
    }
}

#[derive(Debug, Clone)]
pub struct World {
    pub width: f64,
    pub height: f64,
    pub obstacles: Vec<Obstacle>,
    pub tasks: Vec<MissionTask>,
    pub exploration: ExplorationGrid,
}

impl World {
    pub fn new(width: f64, height: f64, cell_size: f64) -> Self {
        Self {
            width,
            height,
            obstacles: Vec::new(),
            tasks: Vec::new(),
            exploration: ExplorationGrid::new(width, height, cell_size),
        }
    }

    /// Updates dynamic obstacles with deterministic wall bounce physics.
    pub fn step_obstacles(&mut self) {
        for obs in &mut self.obstacles {
            if !obs.dynamic {
                continue;
            }
            obs.position += obs.velocity;
            if obs.position.x - obs.radius < 0.0 {
                obs.position.x = obs.radius;
                obs.velocity.x = obs.velocity.x.abs();
            } else if obs.position.x + obs.radius > self.width {
                obs.position.x = self.width - obs.radius;
                obs.velocity.x = -obs.velocity.x.abs();
            }
            if obs.position.y - obs.radius < 0.0 {
                obs.position.y = obs.radius;
                obs.velocity.y = obs.velocity.y.abs();
            } else if obs.position.y + obs.radius > self.height {
                obs.position.y = self.height - obs.radius;
                obs.velocity.y = -obs.velocity.y.abs();
            }
        }
    }
}
