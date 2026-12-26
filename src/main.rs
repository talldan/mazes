use bevy::{platform::collections::HashSet, prelude::*};

mod components;
mod maze_builders;
mod resources;
mod systems;
mod utils;

pub use crate::resources::*;
pub use crate::systems::*;

pub fn resource_updated<T>(res: Option<Res<T>>) -> bool
where
    T: Resource,
{
    match res {
        Some(res) => !res.is_added() && res.is_changed(),
        None => false,
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(GridMap::new(15, 15))
        .insert_resource(RngSeed(0))
        .insert_resource(MazeBuilderType::AldousBroder)
        .insert_resource(OverlayState(false))
        .insert_resource(RemovedWalls(HashSet::new()))
        .insert_resource(Solution { ..default() })
        .add_systems(
            Startup,
            (
                setup_camera,
                setup_hud,
                update_maze_resources.before(setup_grid_map),
                setup_grid_map,
            ),
        )
        .add_systems(
            Update,
            (
                update_button_colors,
                update_maze_resources.run_if(
                    resource_updated::<RngSeed>
                        .or_eager(resource_updated::<MazeBuilderType>)
                        .or_eager(resource_updated::<GridMap>),
                ),
                (update_cell_content, update_wall_visibility)
                    .run_if(resource_updated::<RemovedWalls>),
                update_overlay_visibility.run_if(resource_updated::<OverlayState>),
            ),
        )
        .add_observer(handle_hud_action)
        .add_observer(update_toggle_button_state)
        .add_observer(update_dropdown_menu_open_state)
        .add_observer(update_radio_state)
        .run();
}
