use bevy::prelude::*;

use crate::{app::GameState, sounds::GameSounds};

#[derive(Component)]
pub struct Dinosaur {
    frames: [Handle<Image>; 2],
    pub defeat_frame: Handle<Image>,
    static_frame: Handle<Image>,
    current_frame: usize,
    timer: Timer,
}

#[derive(Component)]
struct VerticalVelocity(f32);

pub struct DinosaurPlugin;

impl Plugin for DinosaurPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_dinosaur);
        app.add_systems(
            Update,
            (animate_dinosaur, apply_gravity, handle_jump_input)
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

pub fn spawn_dinosaur(mut commands: Commands, asset: Res<AssetServer>) {
    commands.spawn((
        Sprite::from_image(asset.load("dinosaur-walk1.png")),
        VerticalVelocity { 0: 0. },
        Transform::default(),
        Dinosaur {
            frames: [
                asset.load("dinosaur-walk1.png"),
                asset.load("dinosaur-walk2.png"),
            ],
            defeat_frame: asset.load("dinosaur-defeat.png"),
            static_frame: asset.load("dinosaur-static.png"),
            current_frame: 0,
            timer: Timer::from_seconds(0.12, TimerMode::Repeating),
        },
    ));
}

pub fn animate_dinosaur(
    time: Res<Time>,
    mut dinosaurs: Query<(&mut Dinosaur, &mut Sprite)>,
    dino_trans: Single<&Transform, With<Dinosaur>>,
) {
    for (mut dinosaur, mut sprite) in &mut dinosaurs {
        dinosaur.timer.tick(time.delta());

        if dinosaur.timer.just_finished() && dino_trans.translation.y == 0. {
            dinosaur.current_frame = (dinosaur.current_frame + 1) % 2;
            sprite.image = dinosaur.frames[dinosaur.current_frame].clone();
        }
    }
}

fn handle_jump_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut dinosaurs: Query<(&mut VerticalVelocity, &Transform, &mut Sprite, &Dinosaur)>,
    sounds: Res<GameSounds>,
    mut commands: Commands,
) {
    for (mut velocity, transform, mut sprite, dinosaur) in &mut dinosaurs {
        let on_ground = transform.translation.y <= 0.0;

        if on_ground && keyboard.just_pressed(KeyCode::Space) {
            velocity.0 = 900.0;
            commands.spawn(sounds.jump.clone());
            sprite.image = dinosaur.static_frame.clone();
        }
    }
}

fn apply_gravity(
    time: Res<Time>,
    mut dinosaurs: Query<(&mut Transform, &mut VerticalVelocity), With<Dinosaur>>,
) {
    for (mut transform, mut velocity) in &mut dinosaurs {
        velocity.0 -= 2500. * time.delta_secs();
        transform.translation.y += velocity.0 * time.delta_secs();
        if transform.translation.y <= 0.0 {
            transform.translation.y = 0.0;
            velocity.0 = 0.0;
        }
    }
}
