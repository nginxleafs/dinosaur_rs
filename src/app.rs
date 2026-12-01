use crate::camera::CameraPlugin;
use crate::dinosaur::DinosaurPlugin;
use crate::ground::GroundPlugin;
use crate::hitbox::HitboxPlugin;
use crate::obstacle::ObstaclePlugin;
use crate::restart::RestartPlugin;
use crate::score::ScorePlugin;
use crate::sounds::SoundsPlugin;
use crate::window::window_settings;
use bevy::prelude::*;

pub struct Game {
    app: App,
}

#[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
pub enum GameState {
    #[default]
    Playing,
    GameOver,
}

impl Game {
    pub fn init() -> Self {
        let mut game = Game { app: App::new() };
        game.app.add_plugins((
            DefaultPlugins.set(window_settings()),
            DinosaurPlugin,
            CameraPlugin,
            ObstaclePlugin,
            HitboxPlugin,
            RestartPlugin,
            ScorePlugin,
            SoundsPlugin,
            GroundPlugin,
        ));
        game.app.init_state::<GameState>();
        game
    }

    pub fn run(mut self) -> AppExit {
        self.app.run()
    }
}
