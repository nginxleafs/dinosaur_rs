use bevy::{color::palettes::css::BLACK, prelude::*};

use crate::{app::GameState, sounds::GameSounds};

const SCORE_SPEED: f32 = 120.;

#[derive(Component)]
pub struct Score(pub f32);

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_score);
        app.add_systems(Update, update_score.run_if(in_state(GameState::Playing)));
    }
}

fn setup_score(mut commands: Commands, asset: Res<AssetServer>) {
    let font: FontSource = asset.load("fonts/FiraSans-Bold.ttf").into();
    commands.spawn((
        Text::new("Score: 0"),
        TextFont {
            font: font,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(5.),
            left: px(5.),
            ..default()
        },
        TextColor(BLACK.into()),
        Score(0.),
    ));
}

fn update_score(
    mut score_text: Single<&mut Text, With<Score>>,
    mut score: Single<&mut Score>,
    time: Res<Time>,
    mut commands: Commands,
    sounds: Res<GameSounds>,
) {
    score_text.0 = format!("Score: {}", score.0);
    score.0 += (SCORE_SPEED * time.delta_secs()).round();
    if score.0 % 1000. == 0. && score.0 > 0. {
        commands.spawn(sounds.point.clone());
    }
}
