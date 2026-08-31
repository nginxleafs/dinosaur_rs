use bevy::prelude::*;

use crate::step::Step;

#[derive(Resource)]
pub struct DinoInfo {
    pub step: Step,
    pub is_jump: bool,
    pub velocity_y: f32,
    pub gravity: f32,
    pub time: f32,
}

impl DinoInfo {
    pub fn default(&mut self) {
        self.velocity_y = 10.;
        self.gravity = 4.81;
        self.time = 0.;
    }
}

#[derive(Resource)]
pub struct DinoPos {
    pub x: f32,
    pub y: f32,
    pub max_x: f32,
    pub min_x: f32,
}

#[derive(Component)]
pub struct Dino;

pub struct DinoPlugin;

impl Plugin for DinoPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_dino)
            .add_systems(Update, update_dino);
    }
}

impl Dino {
    pub fn new(asset_server: ResMut<AssetServer>) -> (Self, Sprite, Transform) {
        (
            Dino,
            Sprite::from_image(asset_server.load("dinosaur-static.png")),
            Transform::from_xyz(0., 0., 0.),
        )
    }
}

pub fn update_dino(
    keys: Res<ButtonInput<KeyCode>>,
    translation: Query<&mut Transform, With<Dino>>,
    mut dino_pos: ResMut<DinoPos>,
    mut dino_info: ResMut<DinoInfo>,
) {
    let start = std::time::Instant::now();
    for mut trans in translation {
        if keys.pressed(KeyCode::KeyA) {
            if trans.translation.x <= dino_pos.min_x {
                break;
            }
            trans.translation.x -= 2.;
            dino_pos.x -= 2.;
        }
        if keys.pressed(KeyCode::KeyD) {
            if trans.translation.x >= dino_pos.max_x {
                break;
            }
            trans.translation.x += 2.;
            dino_pos.x += 2.;
        }
        if keys.pressed(KeyCode::Space) {
            if !dino_info.is_jump {
                dino_info.default();
                dino_info.is_jump = true;
            }
        }
        if dino_info.is_jump {
            jump(
                &mut trans,
                &mut dino_pos,
                &mut dino_info,
                start.elapsed().as_secs_f32(),
            )
        }
        info!("ISJUMP: {}", dino_info.is_jump);
    }
}

pub fn setup_dino(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    let dino = Dino::new(asset_server);
    let dino_info = DinoInfo {
        step: Step::Left,
        is_jump: false,
        velocity_y: 10.,
        gravity: 4.81,
        time: 0.,
    };
    commands.spawn(dino);
    commands.spawn(dino_info);
}

pub fn jump(
    translation: &mut Transform,
    dino_pos: &mut ResMut<DinoPos>,
    info: &mut DinoInfo,
    delta_time: f32,
) {
    info.time += delta_time * 60.;
    let height = (info.velocity_y * info.time * 60.)
        - (0.5 * info.gravity * 2. * info.time * 60. * info.time * 60.);
    info.velocity_y -= info.gravity * info.time;
    // dino_pos.y += info.velocity_y * delta_time;
    // translation.translation.y += info.velocity_y * delta_time;
    translation.translation.y += height;
    dino_pos.y += height;
    if dino_pos.y <= 0. {
        dino_pos.y = 0.;
        translation.translation.y = 0.;
        info.is_jump = false;
    }
}
