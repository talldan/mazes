use crate::resources::MazeBuilderType;
use bevy::prelude::*;

#[derive(Component, Eq, PartialEq, Copy, Clone)]
pub enum WallOrientation {
    Horizontal,
    Vertical,
}

#[derive(Component, Hash, Eq, PartialEq, Copy, Clone)]
pub struct Wall {
    pub from: IVec2,
    pub to: IVec2,
}

#[derive(Component, Hash, Eq, PartialEq, Copy, Clone)]
pub struct Cell {
    pub position: IVec2,
}

#[derive(Component)]
pub struct CellContentText;
#[derive(Component)]
pub struct CellContentBackground;

#[derive(Component)]
pub struct CellOverlayText;
#[derive(Component)]
pub struct CellOverlayBackground;

#[derive(Component)]
pub struct OverlayVisibility(pub bool);

#[derive(Component, Clone, Copy, Default)]
pub struct MazeBuilderOption(pub MazeBuilderType);
