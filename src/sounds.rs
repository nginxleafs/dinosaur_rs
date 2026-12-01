use bevy::prelude::*;

pub struct SoundsPlugin;

impl Plugin for SoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_sounds);
    }
}

#[derive(Resource)]
pub struct GameSounds {
    pub die: AudioPlayer<AudioSource>,
    pub point: AudioPlayer<AudioSource>,
    pub jump: AudioPlayer<AudioSource>,
}

impl GameSounds {
    pub fn new(asset_server: Res<AssetServer>) -> Self {
        Self {
            die: AudioPlayer::new(asset_server.load("sounds/die.ogg")),
            point: AudioPlayer::new(asset_server.load("sounds/point.ogg")),
            jump: AudioPlayer::new(asset_server.load("sounds/jump.ogg")),
        }
    }
}
fn load_sounds(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(GameSounds::new(asset_server));
}
