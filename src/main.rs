mod app;
mod camera;
mod config;
mod dinosaur;
mod ground;
mod hitbox;
mod obstacle;
mod restart;
mod score;
mod sounds;
mod window;

use crate::app::Game;

fn main() {
    let game = Game::init();
    game.run();
}
