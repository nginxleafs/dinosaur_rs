use bevy::prelude::{Window, WindowPlugin, default};

use crate::config::{GAME_HEIGHT, GAME_WIDTH};

pub fn window_settings() -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            resolution: (GAME_WIDTH as u32, GAME_HEIGHT as u32).into(),
            title: "Chrome dinosaur".into(),
            ..default()
        }),
        ..default()
    }
}
