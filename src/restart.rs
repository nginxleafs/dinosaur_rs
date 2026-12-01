use bevy::prelude::*;

use crate::{
    app::GameState,
    config::OBSTACLE_SPEED_DEFAULT,
    dinosaur::Dinosaur,
    obstacle::{Obstacle, ObstaclesSpeed},
    score::Score,
};

pub struct RestartPlugin;

impl Plugin for RestartPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, restart_game.run_if(in_state(GameState::GameOver)));
    }
}

fn restart_game(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut dinosaur: Single<&mut Transform, With<Dinosaur>>,
    obstacles: Query<Entity, With<Obstacle>>,
    mut game_state: ResMut<NextState<GameState>>,
    mut score: Single<&mut Score>,
    mut obstacles_speed: ResMut<ObstaclesSpeed>,
) {
    if keyboard.just_pressed(KeyCode::Enter) {
        dinosaur.translation.x = 0.;
        dinosaur.translation.y = 0.;
        for entity in obstacles {
            commands.entity(entity).despawn();
        }
        game_state.set(GameState::Playing);
        score.0 = 0.;
        obstacles_speed.0 = OBSTACLE_SPEED_DEFAULT;
    }
}
