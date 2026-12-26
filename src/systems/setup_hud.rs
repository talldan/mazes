use crate::components::*;
use crate::resources::*;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const HOVERED_PRESSED_BUTTON: Color = Color::srgb(0.25, 0.65, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);
const BUTTON_WIDTH: f32 = 200.0;
const BUTTON_HEIGHT: f32 = 50.0;

fn get_maze_builder_name(maze_builder_type: MazeBuilderType) -> String {
    match maze_builder_type {
        MazeBuilderType::BinaryTree => String::from("Binary Tree"),
        MazeBuilderType::Sidewinder => String::from("Sidewinder"),
        MazeBuilderType::AldousBroder => String::from("Aldous Broder"),
        MazeBuilderType::Wilson => String::from("Wilson"),
    }
}

pub fn setup_hud(
    mut commands: Commands,
    overlay_state: Res<OverlayState>,
    maze_builder_type: Res<MazeBuilderType>,
) {
    commands
        .spawn(Node {
            width: Val::Vw(100.0),
            height: Val::Px(75.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(16.0),
            ..default()
        })
        .with_children(|parent| {
            make_hud_button(
                parent,
                ButtonVariant::Normal,
                HudAction::RandomiseSeed,
                String::from("Rando-maze"),
            );
            make_hud_button(
                parent,
                ButtonVariant::Toggle(overlay_state.0),
                HudAction::ToggleOverlay,
                String::from("Show solution"),
            );

            make_dropdown(
                parent,
                vec![
                    (
                        get_maze_builder_name(MazeBuilderType::BinaryTree),
                        HudAction::ChangeMazeType(MazeBuilderType::BinaryTree),
                    ),
                    (
                        get_maze_builder_name(MazeBuilderType::Sidewinder),
                        HudAction::ChangeMazeType(MazeBuilderType::Sidewinder),
                    ),
                    (
                        get_maze_builder_name(MazeBuilderType::AldousBroder),
                        HudAction::ChangeMazeType(MazeBuilderType::AldousBroder),
                    ),
                    (
                        get_maze_builder_name(MazeBuilderType::Wilson),
                        HudAction::ChangeMazeType(MazeBuilderType::Wilson),
                    ),
                ],
                get_maze_builder_name(*maze_builder_type),
                String::from("Maze type"),
            );
        });
}

pub fn make_hud_button(
    builder: &mut ChildSpawnerCommands<'_>,
    variant: ButtonVariant,
    action: HudAction,
    text: String,
) -> Entity {
    let button_node = Node {
        width: Val::Px(BUTTON_WIDTH),
        height: Val::Px(BUTTON_HEIGHT),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };

    let button_text_font = TextFont {
        font_size: FontSize::Px(16.0),
        ..default()
    };

    builder
        .spawn((
            Button,
            Hovered::default(),
            button_node,
            BackgroundColor(NORMAL_BUTTON),
            variant,
            action,
        ))
        .with_children(|parent| {
            parent.spawn((Text::new(text), button_text_font));
        })
        .id()
}

fn make_dropdown(
    builder: &mut ChildSpawnerCommands<'_>,
    options: Vec<(String, HudAction)>,
    active_option: String,
    label: String,
) {
    // Parent everything within a 'Dropdown' node.
    builder
        .spawn((
            Dropdown,
            Node {
                width: Val::Px(BUTTON_WIDTH),
                height: Val::Px(BUTTON_HEIGHT),
                align_items: AlignItems::FlexStart,
                justify_content: JustifyContent::FlexStart,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip_x(),
                ..default()
            },
        ))
        .with_children(|dropdown| {
            // The 'Dropdown' contains an opener button.
            make_hud_button(
                dropdown,
                ButtonVariant::DropdownOpener(false),
                HudAction::None,
                label,
            );

            let option_count = options.len() as f32;

            // And a 'DropdownMenu', which is hidden by default.
            dropdown
                .spawn((
                    DropdownMenu,
                    RadioGroup,
                    Node {
                        top: Val::Px(BUTTON_HEIGHT + 10.0),
                        width: Val::Px(BUTTON_WIDTH),
                        height: Val::Px(option_count * BUTTON_HEIGHT),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        flex_direction: FlexDirection::Column,
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                    Visibility::Hidden,
                ))
                .with_children(|dropdown_menu| {
                    // The 'DropdownMenu' contains each option.
                    options.into_iter().for_each(|(option_text, action)| {
                        let is_active = active_option == option_text;
                        make_hud_button(
                            dropdown_menu,
                            ButtonVariant::Radio(is_active),
                            action,
                            option_text,
                        );
                    });
                });
        });
}

// This system handles changing all buttons color based on mouse interaction.
// TODO - radio and toggle buttons should probably be updated as a result of their
// state changing rather than only the mouse input. This would allow limiting of this
// query to only Changed<Interaction>.
pub fn update_button_colors(
    mut interaction_query: Query<
        (&Hovered, Has<Pressed>, &ButtonVariant, &mut BackgroundColor),
        With<Button>,
    >,
) {
    for (hovered, pressed, button_variant, mut background_color) in &mut interaction_query {
        *background_color = if pressed {
            match *button_variant {
                ButtonVariant::Normal => HOVERED_BUTTON,
                ButtonVariant::Toggle(state)
                | ButtonVariant::Radio(state)
                | ButtonVariant::DropdownOpener(state) => {
                    if state {
                        // button is switching from active to inactive.
                        HOVERED_BUTTON
                    } else {
                        // button is switching from inactive to active.
                        HOVERED_PRESSED_BUTTON
                    }
                }
            }
        } else if hovered.get() {
            match *button_variant {
                ButtonVariant::Normal => HOVERED_BUTTON,
                ButtonVariant::Toggle(state)
                | ButtonVariant::Radio(state)
                | ButtonVariant::DropdownOpener(state) => {
                    if state {
                        // button is active.
                        HOVERED_PRESSED_BUTTON
                    } else {
                        // button is inactive.
                        HOVERED_BUTTON
                    }
                }
            }
        } else {
            match *button_variant {
                ButtonVariant::Normal => NORMAL_BUTTON,
                ButtonVariant::Toggle(state)
                | ButtonVariant::Radio(state)
                | ButtonVariant::DropdownOpener(state) => {
                    if state {
                        // button is active.
                        PRESSED_BUTTON
                    } else {
                        // button is inactive.
                        NORMAL_BUTTON
                    }
                }
            }
        }
        .into();
    }
}

// This system handles changing all buttons color based on mouse interaction
pub fn update_toggle_button_state(activate: On<Activate>, mut buttons: Query<&mut ButtonVariant>) {
    let Ok(mut button_variant) = buttons.get_mut(activate.entity) else {
        return;
    };

    if let ButtonVariant::Toggle(state) = *button_variant {
        *button_variant = ButtonVariant::Toggle(!state);
    }
}

// This system handles opening and closing dropdown menus.
pub fn update_dropdown_menu_open_state(
    activate: On<Activate>,
    mut buttons: Query<(&mut ButtonVariant, &ChildOf)>,
    dropdown_children_query: Query<&Children, With<Dropdown>>,
    mut dropdown_menu_query: Query<&mut Visibility, With<DropdownMenu>>,
) {
    let Ok((mut button_variant, parent)) = buttons.get_mut(activate.entity) else {
        return;
    };
    let ButtonVariant::DropdownOpener(is_open) = *button_variant else {
        return;
    };
    let Ok(dropdown_children) = dropdown_children_query.get(parent.parent()) else {
        return;
    };
    let Ok(mut dropdown_menu_visibility) = dropdown_menu_query.get_mut(dropdown_children[1]) else {
        return;
    };

    *dropdown_menu_visibility = if is_open {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    *button_variant = ButtonVariant::DropdownOpener(!is_open);
}

// This system handles toggling radio buttons.
pub fn update_radio_state(
    activate: On<Activate>,
    mut buttons: Query<(&mut ButtonVariant, &ChildOf)>,
    radio_group_query: Query<&Children, With<RadioGroup>>,
) {
    let Ok((_, parent)) = buttons.get(activate.entity) else {
        return;
    };
    let radio_group_entity = parent.parent();

    let Ok(radio_buttons) = radio_group_query.get(radio_group_entity) else {
        return;
    };

    for button_entity in radio_buttons.iter() {
        if let Ok((mut button_variant, _)) = buttons.get_mut(button_entity) {
            if matches!(*button_variant, ButtonVariant::Radio(_)) {
                *button_variant = ButtonVariant::Radio(button_entity == activate.entity)
            }
        }
    }
}
