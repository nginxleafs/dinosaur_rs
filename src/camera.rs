use bevy::camera::Viewport;
use bevy::window::PrimaryWindow;
use bevy::{camera::ScalingMode, prelude::*};

use crate::config::{GAME_HEIGHT, GAME_WIDTH};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::linear_rgb(1.0, 1.0, 1.0)));
        app.add_systems(Startup, setup_camera);
        app.add_systems(Update, update_camera_viewport);
    }
}

pub fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: GAME_WIDTH,
                height: GAME_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn update_camera_viewport(
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera, With<Camera2d>>,
) {
    let window_width = window.physical_width();
    let window_height = window.physical_height();

    if window_width == 0 || window_height == 0 {
        return;
    }

    let scale = (window_width as f32 / GAME_WIDTH).min(window_height as f32 / GAME_HEIGHT);

    let viewport_width = (GAME_WIDTH * scale).round() as u32;
    let viewport_height = (GAME_HEIGHT * scale).round() as u32;

    let offset_x = (window_width - viewport_width) / 2;
    let offset_y = (window_height - viewport_height) / 2;

    camera.viewport = Some(Viewport {
        physical_position: UVec2::new(offset_x, offset_y),
        physical_size: UVec2::new(viewport_width, viewport_height),
        ..default()
    });
}
