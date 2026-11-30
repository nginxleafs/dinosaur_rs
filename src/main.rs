mod app;
mod camera;
mod config;
mod dinosaur;
mod hitbox;
mod obstacle;
mod restart;
mod score;
mod window;

use crate::app::Game;

fn main() {
    let game = Game::init();
    game.run();
}
