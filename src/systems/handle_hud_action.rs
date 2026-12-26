use crate::components::MazeBuilderOption;
use crate::resources::{MazeBuilderType, OverlayState, RngSeed};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ValueChange};
use fastrand;

pub fn randomise_seed(_: On<Activate>, mut rng_seed: ResMut<RngSeed>) {
    rng_seed.0 = fastrand::u64(..u64::MAX);
}

pub fn update_overlay_state(
    value_change: On<ValueChange<bool>>,
    mut overlay_state: ResMut<OverlayState>,
) {
    overlay_state.0 = value_change.value;
}

pub fn update_maze_builder_type(
    value_change: On<ValueChange<Entity>>,
    options: Query<&MazeBuilderOption>,
    mut maze_builder_type: ResMut<MazeBuilderType>,
) {
    let Ok(option) = options.get(value_change.value) else {
        return;
    };
    *maze_builder_type = option.0;
}
