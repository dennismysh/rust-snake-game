use js_sys::Math;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const COLS: i32 = 20;
const ROWS: i32 = 20;
const CELL: f64 = 20.0;
const MS_PER_TICK: f64 = 150.0;

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[wasm_bindgen]
pub struct Game {
    snake: Vec<(i32, i32)>,
    dir: Dir,
    queued: Dir,
    food: (i32, i32),
    score: u32,
    over: bool,
    last_tick: f64,
}

fn rand_food(snake: &[(i32, i32)]) -> (i32, i32) {
    loop {
        let x = (Math::random() * COLS as f64) as i32;
        let y = (Math::random() * ROWS as f64) as i32;
        if !snake.contains(&(x, y)) {
            return (x, y);
        }
    }
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let snake = vec![(10, 10), (9, 10), (8, 10)];
        let food = rand_food(&snake);
        Game {
            snake,
            dir: Dir::Right,
            queued: Dir::Right,
            food,
            score: 0,
            over: false,
            last_tick: 0.0,
        }
    }

    pub fn key_down(&mut self, key: &str) {
        let d = match key {
            "ArrowUp" | "w" | "W" => Dir::Up,
            "ArrowDown" | "s" | "S" => Dir::Down,
            "ArrowLeft" | "a" | "A" => Dir::Left,
            "ArrowRight" | "d" | "D" => Dir::Right,
            _ => return,
        };
        let is_opposite = matches!(
            (self.dir, d),
            (Dir::Up, Dir::Down)
                | (Dir::Down, Dir::Up)
                | (Dir::Left, Dir::Right)
                | (Dir::Right, Dir::Left)
        );
        if !is_opposite {
            self.queued = d;
        }
    }

    pub fn tick(&mut self, ts: f64) {
        if self.over || ts - self.last_tick < MS_PER_TICK {
            return;
        }
        self.last_tick = ts;
        self.dir = self.queued;

        let (hx, hy) = self.snake[0];
        let new_head = match self.dir {
            Dir::Up => (hx, hy - 1),
            Dir::Down => (hx, hy + 1),
            Dir::Left => (hx - 1, hy),
            Dir::Right => (hx + 1, hy),
        };

        // Wall collision
        if new_head.0 < 0 || new_head.0 >= COLS || new_head.1 < 0 || new_head.1 >= ROWS {
            self.over = true;
            return;
        }

        // Self-collision (tail will move, so exclude last segment)
        let body_len = self.snake.len();
        if self.snake[..body_len - 1].contains(&new_head) {
            self.over = true;
            return;
        }

        self.snake.insert(0, new_head);

        if new_head == self.food {
            self.score += 1;
            self.food = rand_food(&self.snake);
        } else {
            self.snake.pop();
        }
    }

    pub fn render(&self, ctx: &CanvasRenderingContext2d) {
        let w = COLS as f64 * CELL;
        let h = ROWS as f64 * CELL;

        // Background
        ctx.set_fill_style(&JsValue::from_str("#1a1a2e"));
        ctx.fill_rect(0.0, 0.0, w, h);

        // Subtle grid lines
        ctx.set_stroke_style(&JsValue::from_str("#16213e"));
        ctx.set_line_width(0.5);
        for i in 0..=COLS {
            ctx.begin_path();
            ctx.move_to(i as f64 * CELL, 0.0);
            ctx.line_to(i as f64 * CELL, h);
            ctx.stroke();
        }
        for i in 0..=ROWS {
            ctx.begin_path();
            ctx.move_to(0.0, i as f64 * CELL);
            ctx.line_to(w, i as f64 * CELL);
            ctx.stroke();
        }

        // Food
        ctx.set_fill_style(&JsValue::from_str("#e94560"));
        let (fx, fy) = self.food;
        ctx.fill_rect(
            fx as f64 * CELL + 3.0,
            fy as f64 * CELL + 3.0,
            CELL - 6.0,
            CELL - 6.0,
        );

        // Snake — head is brighter
        for (i, &(x, y)) in self.snake.iter().enumerate() {
            let color = if i == 0 { "#4ecca3" } else { "#2ecc71" };
            ctx.set_fill_style(&JsValue::from_str(color));
            ctx.fill_rect(
                x as f64 * CELL + 1.0,
                y as f64 * CELL + 1.0,
                CELL - 2.0,
                CELL - 2.0,
            );
        }

        // Game-over overlay
        if self.over {
            ctx.set_fill_style(&JsValue::from_str("rgba(0,0,0,0.65)"));
            ctx.fill_rect(0.0, 0.0, w, h);

            ctx.set_fill_style(&JsValue::from_str("#ffffff"));
            ctx.set_font("bold 34px monospace");
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            let _ = ctx.fill_text("GAME OVER", w / 2.0, h / 2.0 - 24.0);

            ctx.set_font("15px monospace");
            let msg = format!("Score: {}   |   Press R to restart", self.score);
            let _ = ctx.fill_text(&msg, w / 2.0, h / 2.0 + 16.0);
        }
    }

    pub fn is_over(&self) -> bool {
        self.over
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn restart(&mut self) {
        let snake = vec![(10, 10), (9, 10), (8, 10)];
        let food = rand_food(&snake);
        self.snake = snake;
        self.dir = Dir::Right;
        self.queued = Dir::Right;
        self.food = food;
        self.score = 0;
        self.over = false;
        self.last_tick = 0.0;
    }
}
