mod app;
mod camera;
mod dinosaur;
mod hitbox;
mod obstacle;
mod restart;

use crate::app::Game;

fn main() {
    let game = Game::init();
    game.run();
}
