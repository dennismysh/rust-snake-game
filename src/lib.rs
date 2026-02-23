use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

mod snake;
mod game;

use game::Game;

#[wasm_bindgen]
pub struct GameWrapper {
    game: Game,
}

#[wasm_bindgen]
impl GameWrapper {
    #[wasm_bindgen(constructor)]
    pub fn new(width: u32, height: u32, cell_size: u32) -> Self {
        Self {
            game: Game::new(width, height, cell_size),
        }
    }

    pub fn tick(&mut self) {
        self.game.tick();
    }

    pub fn render(&self, ctx: &CanvasRenderingContext2d) {
        self.game.render(ctx);
    }

    pub fn handle_key(&mut self, key: &str) {
        self.game.handle_key(key);
    }

    pub fn is_game_over(&self) -> bool {
        self.game.is_game_over()
    }

    pub fn score(&self) -> u32 {
        self.game.score()
    }

    pub fn restart(&mut self) {
        self.game.restart();
    }

    pub fn canvas_width(&self) -> u32 {
        self.game.canvas_width()
    }

    pub fn canvas_height(&self) -> u32 {
        self.game.canvas_height()
    }
}
