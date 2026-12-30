use std::collections::HashMap;

use crate::math::Vec2;

/// Uniform spatial hash grid for O(1) average local neighborhood queries
/// across hundreds or thousands of autonomous agents.
pub struct SpatialHashGrid {
    cell_size: f64,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl SpatialHashGrid {
    pub fn new(cell_size: f64) -> Self {
        Self {
            cell_size: cell_size.max(1.0),
            cells: HashMap::new(),
        }
    }

    fn cell_coords(&self, pos: Vec2) -> (i32, i32) {
        (
            (pos.x / self.cell_size).floor() as i32,
            (pos.y / self.cell_size).floor() as i32,
        )
    }

    pub fn insert(&mut self, index: usize, pos: Vec2) {
        let key = self.cell_coords(pos);
        self.cells.entry(key).or_default().push(index);
    }

    pub fn build(positions: &[Vec2], cell_size: f64) -> Self {
        let mut grid = Self::new(cell_size);
        for (idx, &pos) in positions.iter().enumerate() {
            grid.insert(idx, pos);
        }
        grid
    }

    /// Queries indices of all entities within `radius` of `pos` (excluding `exclude_idx`).
    pub fn query_radius(
        &self,
        pos: Vec2,
        radius: f64,
        positions: &[Vec2],
        exclude_idx: Option<usize>,
    ) -> Vec<usize> {
        let span = (radius / self.cell_size).ceil() as i32;
        let (cx, cy) = self.cell_coords(pos);
        let r_sq = radius * radius;
        let mut found = Vec::new();

        for dx in -span..=span {
            for dy in -span..=span {
                if let Some(bucket) = self.cells.get(&(cx + dx, cy + dy)) {
                    for &idx in bucket {
                        if Some(idx) == exclude_idx {
                            continue;
                        }
                        if (positions[idx] - pos).length_sq() <= r_sq {
                            found.push(idx);
                        }
                    }
                }
            }
        }

        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spatial_grid_finds_exact_neighbors() {
        let pts = vec![
            Vec2::new(10.0, 10.0),
            Vec2::new(25.0, 10.0),
            Vec2::new(500.0, 500.0),
        ];
        let grid = SpatialHashGrid::build(&pts, 40.0);
        let near = grid.query_radius(pts[0], 30.0, &pts, Some(0));
        assert_eq!(near, vec![1]);
    }
}
