use bevy::{color::palettes::css::GRAY, prelude::*};

use crate::config::GAME_WIDTH;

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ground);
    }
}

fn setup_ground(mut commands: Commands) {
    commands.spawn((
        Transform::from_xyz(0., -45., 0.),
        Sprite::from_color(GRAY, Vec2::new(GAME_WIDTH, 1.)),
    ));
}
