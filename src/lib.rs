use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

const GRID_SIZE: i32 = 20;
const CELL_SIZE: i32 = 20;
const BOARD_SIZE: i32 = GRID_SIZE * CELL_SIZE;
const SCORE_HEIGHT: i32 = 30;
const CANVAS_WIDTH: i32 = BOARD_SIZE;
const CANVAS_HEIGHT: i32 = BOARD_SIZE + SCORE_HEIGHT;
const INITIAL_SPEED_MS: i32 = 150;
const MIN_SPEED_MS: i32 = 60;

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

struct Game {
    snake: Vec<Point>,
    direction: Direction,
    next_direction: Direction,
    food: Point,
    score: u32,
    high_score: u32,
    game_over: bool,
    speed_ms: i32,
    rng_state: u32,
}

impl Game {
    fn new(seed: u32) -> Self {
        let mid = GRID_SIZE / 2;
        let snake = vec![
            Point { x: mid, y: mid },
            Point { x: mid - 1, y: mid },
            Point { x: mid - 2, y: mid },
        ];
        let mut game = Game {
            snake,
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: Point { x: 0, y: 0 },
            score: 0,
            high_score: 0,
            game_over: false,
            speed_ms: INITIAL_SPEED_MS,
            rng_state: seed,
        };
        game.place_food();
        game
    }

    fn xorshift(&mut self) -> u32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        x
    }

    fn place_food(&mut self) {
        loop {
            let x = (self.xorshift() % GRID_SIZE as u32) as i32;
            let y = (self.xorshift() % GRID_SIZE as u32) as i32;
            let pos = Point { x, y };
            if !self.snake.contains(&pos) {
                self.food = pos;
                return;
            }
        }
    }

    fn change_direction(&mut self, dir: Direction) {
        if dir != self.direction.opposite() {
            self.next_direction = dir;
        }
    }

    fn tick(&mut self) -> bool {
        if self.game_over {
            return false;
        }

        self.direction = self.next_direction;

        let head = self.snake[0];
        let new_head = match self.direction {
            Direction::Up => Point { x: head.x, y: head.y - 1 },
            Direction::Down => Point { x: head.x, y: head.y + 1 },
            Direction::Left => Point { x: head.x - 1, y: head.y },
            Direction::Right => Point { x: head.x + 1, y: head.y },
        };

        // Wall collision
        if new_head.x < 0 || new_head.x >= GRID_SIZE
            || new_head.y < 0 || new_head.y >= GRID_SIZE
        {
            self.game_over = true;
            return false;
        }

        // Self collision
        if self.snake.contains(&new_head) {
            self.game_over = true;
            return false;
        }

        self.snake.insert(0, new_head);

        if new_head == self.food {
            self.score += 1;
            if self.score > self.high_score {
                self.high_score = self.score;
            }
            // Speed up slightly every 5 points
            if self.score % 5 == 0 && self.speed_ms > MIN_SPEED_MS {
                self.speed_ms -= 10;
            }
            self.place_food();
        } else {
            self.snake.pop();
        }

        true
    }

    fn restart(&mut self) {
        let mid = GRID_SIZE / 2;
        self.snake = vec![
            Point { x: mid, y: mid },
            Point { x: mid - 1, y: mid },
            Point { x: mid - 2, y: mid },
        ];
        self.direction = Direction::Right;
        self.next_direction = Direction::Right;
        self.score = 0;
        self.game_over = false;
        self.speed_ms = INITIAL_SPEED_MS;
        self.place_food();
    }

    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let cs = CELL_SIZE as f64;

        // Background
        ctx.set_fill_style_str("#0f0f23");
        ctx.fill_rect(0.0, 0.0, CANVAS_WIDTH as f64, CANVAS_HEIGHT as f64);
        ctx.set_fill_style_str("#1a1a2e");
        ctx.fill_rect(0.0, 0.0, BOARD_SIZE as f64, BOARD_SIZE as f64);

        // Grid lines (subtle)
        ctx.set_stroke_style_str("#16213e");
        ctx.set_line_width(0.5);
        for i in 0..=GRID_SIZE {
            let pos = (i * CELL_SIZE) as f64;
            ctx.begin_path();
            ctx.move_to(pos, 0.0);
            ctx.line_to(pos, BOARD_SIZE as f64);
            ctx.stroke();
            ctx.begin_path();
            ctx.move_to(0.0, pos);
            ctx.line_to(BOARD_SIZE as f64, pos);
            ctx.stroke();
        }

        // Food
        let fx = self.food.x as f64 * cs;
        let fy = self.food.y as f64 * cs;
        ctx.set_fill_style_str("#e94560");
        ctx.begin_path();
        let _ = ctx.arc(
            fx + cs / 2.0,
            fy + cs / 2.0,
            cs / 2.0 - 2.0,
            0.0,
            std::f64::consts::PI * 2.0,
        );
        ctx.fill();

        // Snake body
        for (i, seg) in self.snake.iter().enumerate() {
            let sx = seg.x as f64 * cs;
            let sy = seg.y as f64 * cs;

            if i == 0 {
                // Head - brighter
                ctx.set_fill_style_str("#0fff50");
            } else {
                ctx.set_fill_style_str("#0fa33e");
            }

            let padding = 1.0;
            ctx.fill_rect(sx + padding, sy + padding, cs - padding * 2.0, cs - padding * 2.0);
        }

        // Score display
        ctx.set_fill_style_str("#eee");
        ctx.set_font("16px monospace");
        let score_text = format!("Score: {}  Best: {}", self.score, self.high_score);
        let _ = ctx.fill_text(&score_text, 8.0, BOARD_SIZE as f64 + 20.0);

        // Game over overlay
        if self.game_over {
            ctx.set_fill_style_str("rgba(0, 0, 0, 0.7)");
            ctx.fill_rect(0.0, 0.0, BOARD_SIZE as f64, BOARD_SIZE as f64);

            ctx.set_fill_style_str("#e94560");
            ctx.set_font("bold 30px monospace");
            let _ = ctx.fill_text("GAME OVER", 95.0, 180.0);

            ctx.set_fill_style_str("#eee");
            ctx.set_font("18px monospace");
            let final_score = format!("Score: {}", self.score);
            let _ = ctx.fill_text(&final_score, 145.0, 220.0);

            ctx.set_font("14px monospace");
            let _ = ctx.fill_text("Press SPACE to restart", 90.0, 260.0);
        }
    }
}

// --- WASM bindings ---

fn window() -> web_sys::Window {
    web_sys::window().expect("no global window")
}

fn document() -> web_sys::Document {
    window().document().expect("no document")
}

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    window()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("should register rAF");
}

fn set_timeout(f: &Closure<dyn FnMut()>, ms: i32) {
    window()
        .set_timeout_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), ms)
        .expect("should set timeout");
}

#[wasm_bindgen(start)]
pub fn start() {
    let canvas = document()
        .get_element_by_id("game-canvas")
        .expect("no canvas element")
        .dyn_into::<HtmlCanvasElement>()
        .expect("not a canvas");

    canvas.set_width(CANVAS_WIDTH as u32);
    canvas.set_height(CANVAS_HEIGHT as u32);

    let ctx = canvas
        .get_context("2d")
        .expect("getContext failed")
        .expect("no 2d context")
        .dyn_into::<CanvasRenderingContext2d>()
        .expect("not a CanvasRenderingContext2d");

    let seed = (js_sys::Date::now() as u32).wrapping_mul(2654435761);
    let game = Rc::new(RefCell::new(Game::new(seed)));

    // Keyboard handler
    {
        let game = Rc::clone(&game);
        let handler = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
            let mut g = game.borrow_mut();
            match event.key().as_str() {
                "ArrowUp" | "w" | "W" => g.change_direction(Direction::Up),
                "ArrowDown" | "s" | "S" => g.change_direction(Direction::Down),
                "ArrowLeft" | "a" | "A" => g.change_direction(Direction::Left),
                "ArrowRight" | "d" | "D" => g.change_direction(Direction::Right),
                " " => {
                    if g.game_over {
                        g.restart();
                    }
                }
                _ => return,
            }
            event.prevent_default();
        });
        document()
            .add_event_listener_with_callback("keydown", handler.as_ref().unchecked_ref())
            .expect("failed to add keydown listener");
        handler.forget();
    }

    // Game loop
    let game_loop = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
    let game_loop_clone = Rc::clone(&game_loop);

    *game_loop.borrow_mut() = Some(Closure::new(move || {
        let mut g = game.borrow_mut();
        g.tick();
        g.draw(&ctx);
        let speed = g.speed_ms;
        drop(g);

        if let Some(ref cb) = *game_loop_clone.borrow() {
            set_timeout(cb, speed);
        }
    }));

    // Kick off the first frame
    if let Some(ref cb) = *game_loop.borrow() {
        request_animation_frame(cb);
    }
}
