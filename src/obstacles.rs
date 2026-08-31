use crate::config::RESOLUTION_WIDTH;
use crate::models::Models;
use bevy::prelude::*;
use rand::random_range;
// use config:

#[derive(Component)]
pub struct Obstacle;

#[derive(Resource)]
pub struct ObstacleInfo {
    is_obstacle: bool,
}

impl Plugin for Obstacle {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_obstacle);
    }
}

pub fn update_obstacle(
    commands: Commands,
    transform: Query<&mut Transform, With<Obstacle>>,
    info: ResMut<ObstacleInfo>,
    models: &Models,
) {
    if info.is_obstacle {
        for mut trans in transform {
            if trans.translation.x < -(RESOLUTION_WIDTH as f32 / 2.) {
                return;
            } else {
                trans.translation.x -= 5.;
            }
        }
    } else {
        spawn_obstacle(commands, &models);
    }
}

pub fn spawn_obstacle(mut commands: Commands, models: &Models) {
    let ran_model = random_range(1..6);
    if ran_model == 1 {
        commands.spawn((
            models.obstacle1.clone(),
            Transform::from_xyz(RESOLUTION_WIDTH as f32 / 2., 0., 0.),
        ));
    }
    if ran_model == 2 {
        commands.spawn((
            models.obstacle2.clone(),
            Transform::from_xyz(RESOLUTION_WIDTH as f32 / 2., 0., 0.),
        ));
    }
    if ran_model == 3 {
        commands.spawn((
            models.obstacle3.clone(),
            Transform::from_xyz(RESOLUTION_WIDTH as f32 / 2., 0., 0.),
        ));
    }
    if ran_model == 4 {
        commands.spawn((
            models.obstacle4.clone(),
            Transform::from_xyz(RESOLUTION_WIDTH as f32 / 2., 0., 0.),
        ));
    }
    if ran_model == 5 {
        commands.spawn((
            models.obstacle5.clone(),
            Transform::from_xyz(RESOLUTION_WIDTH as f32 / 2., 0., 0.),
        ));
    }
    if ran_model == 6 {
        commands.spawn((
            models.obstacle6.clone(),
            Transform::from_xyz(RESOLUTION_WIDTH as f32 / 2., 0., 0.),
        ));
    }
}
