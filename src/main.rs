mod app;
mod camera;
mod config;
mod dino;
mod ground;
mod models;
mod obstacles;
mod overlay;
mod step;
mod window;

use crate::app::Game;

fn main() {
    let game = Game::init();
    game.run();
}
