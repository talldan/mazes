use super::get_direction_from_coinflip;
use crate::components::Wall;
use crate::resources::GridMap;
use bevy::{platform::collections::HashSet, prelude::*};
use fastrand::Rng;

pub fn carve_sidewinder_into_grid_map(grid_map: &GridMap, rng_seed: u64) -> HashSet<Wall> {
    let mut rng = Rng::with_seed(rng_seed);
    let mut removed_walls = HashSet::new();
    let mut run = Vec::new();

    grid_map.iter_cells().for_each(|cell_pos| {
        run.push(cell_pos);

        let coinflip = rng.bool();
        let mut direction = get_direction_from_coinflip(coinflip);

        let mut wall = grid_map.inner_wall_from_cell_pos(cell_pos, direction);

        // If we've selected a wall at the boundary then flip the direction.
        if wall.is_none() {
            direction = get_direction_from_coinflip(!coinflip);
        }

        // If we're traveling east, continue carving in that direction building up a
        // 'run' of cells until we hit the boundary, at which point we switch direction
        // to north.
        if direction == Dir2::EAST {
            wall = grid_map.inner_wall_from_cell_pos(cell_pos, direction);
        }

        // When travelling north, pick a random cell to carve north from one of
        // the stored 'run' cells.
        if direction == Dir2::NORTH {
            let run_index = rng.usize(0..run.len());
            let run_cell = run[run_index];
            wall = grid_map.inner_wall_from_cell_pos(run_cell, direction);
            run.clear();
        }

        // Remove the chosen wall.
        if let Some(wall) = wall {
            removed_walls.insert(wall);
        }
    });

    removed_walls
}
