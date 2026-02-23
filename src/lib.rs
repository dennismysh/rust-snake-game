mod game;

use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

use game::{Direction, Game, GameState, CELL_SIZE, GRID_HEIGHT, GRID_WIDTH};

const TICK_MS: i32 = 120;
const BG_COLOR: &str = "#1a1a2e";
const SNAKE_COLOR: &str = "#00d4aa";
const SNAKE_HEAD_COLOR: &str = "#00ffcc";
const FOOD_COLOR: &str = "#ff6b6b";
const GRID_LINE_COLOR: &str = "#16213e";
const TEXT_COLOR: &str = "#eee";

fn window() -> web_sys::Window {
    web_sys::window().expect("no global window")
}

fn document() -> web_sys::Document {
    window().document().expect("no document")
}

fn now_ms() -> u64 {
    (window().performance().expect("no performance").now() * 1000.0) as u64
}

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    window()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("should register rAF");
}

fn set_interval(f: &Closure<dyn FnMut()>, ms: i32) {
    window()
        .set_interval_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), ms)
        .expect("should register setInterval");
}

fn draw(ctx: &CanvasRenderingContext2d, game: &Game) {
    let w = (GRID_WIDTH * CELL_SIZE) as f64;
    let h = (GRID_HEIGHT * CELL_SIZE) as f64;

    // Background
    ctx.set_fill_style_str(BG_COLOR);
    ctx.fill_rect(0.0, 0.0, w, h);

    // Grid lines
    ctx.set_stroke_style_str(GRID_LINE_COLOR);
    ctx.set_line_width(0.5);
    for i in 0..=GRID_WIDTH {
        let x = (i * CELL_SIZE) as f64;
        ctx.begin_path();
        ctx.move_to(x, 0.0);
        ctx.line_to(x, h);
        ctx.stroke();
    }
    for i in 0..=GRID_HEIGHT {
        let y = (i * CELL_SIZE) as f64;
        ctx.begin_path();
        ctx.move_to(0.0, y);
        ctx.line_to(w, y);
        ctx.stroke();
    }

    // Snake
    for (i, segment) in game.snake.iter().enumerate() {
        let color = if i == 0 { SNAKE_HEAD_COLOR } else { SNAKE_COLOR };
        ctx.set_fill_style_str(color);
        let x = (segment.x * CELL_SIZE) as f64 + 1.0;
        let y = (segment.y * CELL_SIZE) as f64 + 1.0;
        let size = CELL_SIZE as f64 - 2.0;
        ctx.begin_path();
        round_rect(ctx, x, y, size, size, 4.0);
        ctx.fill();
    }

    // Food
    ctx.set_fill_style_str(FOOD_COLOR);
    let fx = (game.food.x * CELL_SIZE) as f64 + CELL_SIZE as f64 / 2.0;
    let fy = (game.food.y * CELL_SIZE) as f64 + CELL_SIZE as f64 / 2.0;
    let radius = CELL_SIZE as f64 / 2.0 - 2.0;
    ctx.begin_path();
    ctx.arc(fx, fy, radius, 0.0, std::f64::consts::TAU).unwrap();
    ctx.fill();

    // Score
    ctx.set_fill_style_str(TEXT_COLOR);
    ctx.set_font("bold 16px monospace");
    ctx.set_text_align("left");
    let score_text = format!("Score: {}", game.score);
    ctx.fill_text(&score_text, 8.0, h + 24.0).unwrap();

    // Game over overlay
    if game.state == GameState::GameOver {
        ctx.set_fill_style_str("rgba(0, 0, 0, 0.6)");
        ctx.fill_rect(0.0, 0.0, w, h);

        ctx.set_fill_style_str(TEXT_COLOR);
        ctx.set_font("bold 32px monospace");
        ctx.set_text_align("center");
        ctx.fill_text("GAME OVER", w / 2.0, h / 2.0 - 20.0).unwrap();

        ctx.set_font("16px monospace");
        let final_score = format!("Score: {}", game.score);
        ctx.fill_text(&final_score, w / 2.0, h / 2.0 + 15.0).unwrap();
        ctx.fill_text("Press SPACE to restart", w / 2.0, h / 2.0 + 45.0)
            .unwrap();
    }
}

fn round_rect(
    ctx: &CanvasRenderingContext2d,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    r: f64,
) {
    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    ctx.arc_to(x + w, y, x + w, y + r, r).unwrap();
    ctx.line_to(x + w, y + h - r);
    ctx.arc_to(x + w, y + h, x + w - r, y + h, r).unwrap();
    ctx.line_to(x + r, y + h);
    ctx.arc_to(x, y + h, x, y + h - r, r).unwrap();
    ctx.line_to(x, y + r);
    ctx.arc_to(x, y, x + r, y, r).unwrap();
}

#[wasm_bindgen(start)]
pub fn main() {
    let canvas: HtmlCanvasElement = document()
        .get_element_by_id("game-canvas")
        .expect("no #game-canvas element")
        .dyn_into()
        .unwrap();

    let canvas_width = GRID_WIDTH * CELL_SIZE;
    let canvas_height = GRID_HEIGHT * CELL_SIZE + 36; // extra space for score
    canvas.set_width(canvas_width as u32);
    canvas.set_height(canvas_height as u32);

    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();

    let game = Rc::new(RefCell::new(Game::new(now_ms())));

    // Keyboard input
    {
        let game = Rc::clone(&game);
        let closure = Closure::<dyn FnMut(_)>::new(move |event: KeyboardEvent| {
            let mut g = game.borrow_mut();
            match event.key().as_str() {
                "ArrowUp" | "w" | "W" => g.set_direction(Direction::Up),
                "ArrowDown" | "s" | "S" => g.set_direction(Direction::Down),
                "ArrowLeft" | "a" | "A" => g.set_direction(Direction::Left),
                "ArrowRight" | "d" | "D" => g.set_direction(Direction::Right),
                " " => {
                    if g.state == GameState::GameOver {
                        g.restart(now_ms());
                    }
                }
                _ => {}
            }
            // Prevent scrolling with arrow keys
            match event.key().as_str() {
                "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | " " => {
                    event.prevent_default();
                }
                _ => {}
            }
        });
        document()
            .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())
            .unwrap();
        closure.forget();
    }

    // Game tick (fixed interval)
    {
        let game = Rc::clone(&game);
        let tick = Closure::<dyn FnMut()>::new(move || {
            game.borrow_mut().tick();
        });
        set_interval(&tick, TICK_MS);
        tick.forget();
    }

    // Render loop (rAF)
    {
        let game = Rc::clone(&game);
        let f = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
        let g = Rc::clone(&f);

        *g.borrow_mut() = Some(Closure::new(move || {
            draw(&ctx, &game.borrow());
            request_animation_frame(f.borrow().as_ref().unwrap());
        }));

        request_animation_frame(g.borrow().as_ref().unwrap());
    }
}
