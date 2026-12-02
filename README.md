<h1 align="center">Rust chrome dinosaur</h1>

<p align="center">
  <img src="https://img.shields.io/github/repo-size/nginxleafs/dinosaur_rs" alt="Repository size">
  <img src="https://img.shields.io/github/license/nginxleafs/dinosaur_rs" alt="License">
  <img src="https://img.shields.io/badge/built_with-Rust-orange?logo=rust&logoColor=white" alt="Built with Rust">
  <img src="https://img.shields.io/badge/engine-Bevy-blue" alt="Bevy">
</p>

<p align="center">
  A Rust and Bevy remake of Chrome's offline dinosaur game.
</p>

## Libraries
  - [`bevy`](https://crates.io/crates/bevy) - The game engine.
  - [`rand`](https://crates.io/crates/rand) - Random numbers generating.

## How to install
  Install [Rust](https://www.rust-lang.org/tools/install), then: 

  ```bash
  git clone https://github.com/nginxleafs/dinosaur_rs.git
  cd dinosaur_rs
  cargo run --release
```
  

## Control
  | Key | Action |
  |-----|--------|
  | Space | Jump |
  | Enter | Retry |

<details>
<summary>Screenshots</summary>
  
![Game](docs/showcase1.png)
![Game](docs/showcase2.png)
  
</details>

## About bevy
  Bevy is a modern game engine built around the Entity Component System (ECS) architecture. This approach makes game logic modular and simplifies the development of gameplay systems. 
