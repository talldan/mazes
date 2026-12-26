use super::handle_hud_action::{randomise_seed, update_maze_builder_type, update_overlay_state};
use crate::components::MazeBuilderOption;
use crate::resources::{MazeBuilderType, OverlayState};
use bevy::feathers::{
    controls::{FeathersButton, FeathersListRow, FeathersSelect, FeathersToggleSwitch},
    display::{caption, label},
};
use bevy::prelude::*;
use bevy::ui::{Checked, Selected};
use bevy::ui_widgets::checkbox_self_update;

fn get_maze_builder_name(maze_builder_type: MazeBuilderType) -> &'static str {
    match maze_builder_type {
        MazeBuilderType::BinaryTree => "Binary Tree",
        MazeBuilderType::Sidewinder => "Sidewinder",
        MazeBuilderType::AldousBroder => "Aldous Broder",
        MazeBuilderType::Wilson => "Wilson",
    }
}

pub fn setup_hud(
    mut commands: Commands,
    overlay_state: Res<OverlayState>,
    maze_builder_type: Res<MazeBuilderType>,
) {
    let options = maze_builder_options(*maze_builder_type);

    commands.spawn_scene(bsn! {
        Node {
            width: Val::Vw(100.0),
            height: Val::Px(75.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(32.0),
        }
        Children [
            @FeathersButton {
                @caption: bsn! { @caption("Rando-maze") },
            }
            on(randomise_seed)
            --
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
            }
            Children [
                @FeathersToggleSwitch
                on(checkbox_self_update)
                on(update_overlay_state)
                @{(overlay_state.0).then_some(bsn! {Checked})}
                --
                @label("Show solution")
            ]
            --
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
            }
            Children [
                @label("Maze type:")
                --
                @FeathersSelect {
                    @options: {options},
                    @max_visible: 4,
                }
                on(update_maze_builder_type)
                Node {
                    width: Val::Px(200.0),
                }
            ]
        ]
    });
}

fn maze_builder_options(selected: MazeBuilderType) -> Box<dyn SceneList> {
    Box::new(
        [
            MazeBuilderType::BinaryTree,
            MazeBuilderType::Sidewinder,
            MazeBuilderType::AldousBroder,
            MazeBuilderType::Wilson,
        ]
        .into_iter()
        .map(|maze_type| -> Box<dyn SceneList> {
            let option = MazeBuilderOption(maze_type);
            let label = get_maze_builder_name(maze_type);
            if maze_type == selected {
                bsn! {
                    @FeathersListRow
                    Selected
                    ~{option}
                    Children [ @caption(label) ]
                }
                .into()
            } else {
                bsn! {
                    @FeathersListRow
                    ~{option}
                    Children [ @caption(label) ]
                }
                .into()
            }
        })
        .collect::<Vec<_>>(),
    )
}
