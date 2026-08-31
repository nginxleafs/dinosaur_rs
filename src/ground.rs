use crate::config::RESOLUTION_WIDTH;
use bevy::color::palettes::basic::GRAY;
use bevy::prelude::*;

#[derive(Component)]
pub struct Ground;

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ground)
            .add_systems(Update, update_ground);
    }
}

impl Ground {
    pub fn new(asset_server: AssetServer) -> Vec<(Ground, Sprite, Transform)> {
        let sprite = Sprite::from_color(GRAY, Vec2::new(1., 1.));
        // let xyz = Transform::from_xyz(745., -35., 0.);
        let mut pixels: Vec<(Ground, Sprite, Transform)> = vec![];
        for pixel in 0..RESOLUTION_WIDTH {
            let xyz = Transform::from_xyz(-(RESOLUTION_WIDTH as f32 / 2.) + pixel as f32, -40., 0.);
            pixels.push((Ground, sprite.clone(), xyz));
        }
        pixels
    }
}

pub fn update_ground(ground: Query<&mut Transform, With<Ground>>) {
    return;
}

pub fn setup_ground(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    let ground = Ground::new(asset_server.clone());
    ground.into_iter().for_each(|o| {
        commands.spawn(o);
    });
}
