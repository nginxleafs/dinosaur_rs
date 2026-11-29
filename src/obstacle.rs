use bevy::prelude::*;
use rand::RngExt;

use crate::app::GameState;

pub struct ObstaclePlugin;

const OBSTACLE_SPEED: f32 = 700.0;
const SPAWN_X: f32 = 1000.0;
const DESPAWN_X: f32 = -1000.0;
const SPAWN_Y: f32 = 0.0;

#[derive(Component)]
pub struct Obstacle;

#[derive(Resource)]
struct ObstacleModels([Handle<Image>; 6]);

#[derive(Resource)]
struct ObstacleSpawnTimer(Timer);

impl Plugin for ObstaclePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_obstacle_control);
        app.add_systems(
            Update,
            (update_obstacle_pos, check_and_spawn)
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn setup_obstacle_control(mut commands: Commands, asset: Res<AssetServer>) {
    commands.insert_resource(ObstacleModels([
        asset.load("SmallCactus1.png"),
        asset.load("SmallCactus2.png"),
        asset.load("SmallCactus3.png"),
        asset.load("LargeCactus1.png"),
        asset.load("LargeCactus2.png"),
        asset.load("LargeCactus3.png"),
    ]));
    commands.insert_resource(ObstacleSpawnTimer(Timer::from_seconds(
        2.0,
        TimerMode::Once,
    )));
}

fn update_obstacle_pos(
    mut commands: Commands,
    obstacles: Query<(Entity, &mut Transform), With<Obstacle>>,
    time: Res<Time>,
) {
    for (entity, mut transform) in obstacles {
        if transform.translation.x >= DESPAWN_X {
            transform.translation.x -= OBSTACLE_SPEED * time.delta_secs();
        } else {
            commands.entity(entity).despawn();
        }
    }
}

fn check_and_spawn(
    mut commands: Commands,
    models: ResMut<ObstacleModels>,
    mut timer: ResMut<ObstacleSpawnTimer>,
    time: Res<Time>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }
    let index = rand::rng().random_range(0..models.0.len());
    commands.spawn((
        Sprite::from(models.0[index].clone()),
        Transform::from_xyz(SPAWN_X, SPAWN_Y, 0.),
        Obstacle,
    ));
    timer.0 = Timer::from_seconds(rand::rng().random_range(1.0..3.0), TimerMode::Once)
}
