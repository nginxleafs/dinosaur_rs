use crate::app::GameState;
use crate::dinosaur::Dinosaur;
use crate::obstacle::Obstacle;
use crate::sounds::GameSounds;
use bevy::prelude::*;

const HITBOX_OFFSET: u32 = 5;

#[derive(Component)]
pub struct Hitbox {
    pub size: Vec2,
}

pub struct HitboxPlugin;

impl Plugin for HitboxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                add_obstacle_hitboxes,
                add_dinosaur_hitbox,
                check_for_collide,
            )
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn add_obstacle_hitboxes(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    obstacles: Query<(Entity, &Sprite), (With<Obstacle>, Without<Hitbox>)>,
) {
    for (entity, sprite) in &obstacles {
        let Some(image) = images.get(&sprite.image) else {
            continue;
        };
        let size = Vec2::new(
            (image.width() - HITBOX_OFFSET) as f32,
            (image.height() - HITBOX_OFFSET) as f32,
        );
        commands.entity(entity).insert(Hitbox { size: size });
    }
}

fn add_dinosaur_hitbox(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    dinosaurs: Query<(Entity, &Sprite), (With<Dinosaur>, Without<Hitbox>)>,
) {
    for (entity, sprite) in &dinosaurs {
        let Some(image) = images.get(&sprite.image) else {
            continue;
        };
        let size = Vec2::new(
            (image.width() - HITBOX_OFFSET) as f32,
            (image.height() - HITBOX_OFFSET) as f32,
        );
        commands.entity(entity).insert(Hitbox { size: size });
    }
}

fn check_for_collide(
    dinosaur_hitbox: Single<(&Transform, &Hitbox), With<Dinosaur>>,
    obstacles_hitbox: Query<(&Transform, &Hitbox), With<Obstacle>>,
    mut dinosaur_sprite: Single<&mut Sprite, With<Dinosaur>>,
    dinosaur: Single<&mut Dinosaur>,
    mut game_state: ResMut<NextState<GameState>>,
    mut commands: Commands,
    sounds: Res<GameSounds>,
) {
    if is_collide(dinosaur_hitbox, obstacles_hitbox) {
        dinosaur_sprite.image = dinosaur.defeat_frame.clone();
        game_state.set(GameState::GameOver);
        commands.spawn(sounds.die.clone());
    }
}
fn is_collide(
    dinosaur: Single<(&Transform, &Hitbox), With<Dinosaur>>,
    obstacles: Query<(&Transform, &Hitbox), With<Obstacle>>,
) -> bool {
    for (obst_trans, obst_hitbox) in obstacles {
        let dino_r = dinosaur.0.translation.x + dinosaur.1.size.x / 2.;
        let dino_l = dinosaur.0.translation.x - dinosaur.1.size.x / 2.;
        let dino_t = dinosaur.0.translation.y + dinosaur.1.size.y / 2.;
        let dino_b = dinosaur.0.translation.y - dinosaur.1.size.y / 2.;

        let obst_r = obst_trans.translation.x + obst_hitbox.size.x / 2.;
        let obst_l = obst_trans.translation.x - obst_hitbox.size.x / 2.;
        let obst_t = obst_trans.translation.y + obst_hitbox.size.y / 2.;
        let obst_b = obst_trans.translation.y - obst_hitbox.size.y / 2.;
        if dino_r > obst_l && dino_l < obst_r && dino_t > obst_b && dino_b < obst_t {
            return true;
        } else {
            continue;
        }
    }
    false
}
