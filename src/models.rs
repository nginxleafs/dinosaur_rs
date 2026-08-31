use bevy::prelude::*;

#[derive(Component)]
pub struct Models {
    pub dino_static: Sprite,
    pub dino_step2: Sprite,
    pub dino_step1: Sprite,
    pub dino_defeat: Sprite,
    pub obstacle1: Sprite,
    pub obstacle2: Sprite,
    pub obstacle3: Sprite,
    pub obstacle4: Sprite,
    pub obstacle5: Sprite,
    pub obstacle6: Sprite,
}

pub struct ModelsPlugin;

impl Models {
    pub fn new(asset_server: ResMut<AssetServer>) -> Self {
        let dino_static = Sprite::from_image(asset_server.load("dinosaur-static.png"));
        let dino_step2 = Sprite::from_image(asset_server.load("dinosaur-walk2.png"));
        let dino_step1 = Sprite::from_image(asset_server.load("dinosaur-walk1.png"));
        let dino_defeat = Sprite::from_image(asset_server.load("dinosaur-defeat.png"));
        let obstacle1 = Sprite::from_image(asset_server.load("LargeCactus1.png"));
        let obstacle2 = Sprite::from_image(asset_server.load("LargeCactus2.png"));
        let obstacle3 = Sprite::from_image(asset_server.load("LargeCactus3.png"));
        let obstacle4 = Sprite::from_image(asset_server.load("SmallCactus1.png"));
        let obstacle5 = Sprite::from_image(asset_server.load("SmallCactus2.png"));
        let obstacle6 = Sprite::from_image(asset_server.load("SmallCactus3.png"));

        Models {
            dino_static: dino_static,
            dino_step2: dino_step2,
            dino_step1: dino_step1,
            dino_defeat: dino_defeat,
            obstacle1: obstacle1,
            obstacle2: obstacle2,
            obstacle3: obstacle3,
            obstacle4: obstacle4,
            obstacle5: obstacle5,
            obstacle6: obstacle6,
        }
    }
}

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_models);
    }
}

fn setup_models(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    commands.spawn(Models::new(asset_server));
}
