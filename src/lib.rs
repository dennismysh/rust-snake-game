use std::collections::VecDeque;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const GRID_W: i32 = 20;
const GRID_H: i32 = 20;
const CELL: f64 = 24.0;

#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Playing,
    Over,
}

#[wasm_bindgen]
pub struct Game {
    snake: VecDeque<Point>,
    dir: Dir,
    next_dir: Dir,
    food: Point,
    score: u32,
    state: State,
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        let mut snake = VecDeque::new();
        let cx = GRID_W / 2;
        let cy = GRID_H / 2;
        // Head is at front, tail at back
        snake.push_back(Point { x: cx, y: cy });
        snake.push_back(Point { x: cx - 1, y: cy });
        snake.push_back(Point { x: cx - 2, y: cy });

        let mut game = Game {
            snake,
            dir: Dir::Right,
            next_dir: Dir::Right,
            food: Point { x: 0, y: 0 },
            score: 0,
            state: State::Playing,
        };
        game.spawn_food();
        game
    }

    pub fn tick(&mut self) {
        if self.state == State::Over {
            return;
        }

        self.dir = self.next_dir;

        let head = self.snake[0];
        let (dx, dy) = self.dir.delta();
        let next = Point {
            x: head.x + dx,
            y: head.y + dy,
        };

        // Wall collision
        if next.x < 0 || next.x >= GRID_W || next.y < 0 || next.y >= GRID_H {
            self.state = State::Over;
            return;
        }

        // Self collision: check all segments except the last (it will vacate)
        let len = self.snake.len();
        for i in 0..len - 1 {
            if self.snake[i] == next {
                self.state = State::Over;
                return;
            }
        }

        self.snake.push_front(next);

        if next == self.food {
            self.score += 1;
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }

    pub fn set_dir(&mut self, key: &str) {
        let desired = match key {
            "ArrowUp" | "w" | "W" => Dir::Up,
            "ArrowDown" | "s" | "S" => Dir::Down,
            "ArrowLeft" | "a" | "A" => Dir::Left,
            "ArrowRight" | "d" | "D" => Dir::Right,
            _ => return,
        };

        if desired != self.dir.opposite() {
            self.next_dir = desired;
        }
    }

    pub fn is_over(&self) -> bool {
        self.state == State::Over
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn restart(&mut self) {
        *self = Game::new();
    }

    pub fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let w = (GRID_W as f64) * CELL;
        let h = (GRID_H as f64) * CELL;

        // Background
        ctx.set_fill_style_str("#1a1a2e");
        ctx.fill_rect(0.0, 0.0, w, h);

        // Grid lines
        ctx.set_stroke_style_str("#16213e");
        ctx.set_line_width(0.5);
        for i in 0..=GRID_W {
            let x = (i as f64) * CELL;
            ctx.begin_path();
            ctx.move_to(x, 0.0);
            ctx.line_to(x, h);
            ctx.stroke();
        }
        for i in 0..=GRID_H {
            let y = (i as f64) * CELL;
            ctx.begin_path();
            ctx.move_to(0.0, y);
            ctx.line_to(w, y);
            ctx.stroke();
        }

        // Food (filled circle)
        ctx.set_fill_style_str("#e94560");
        ctx.begin_path();
        let fx = (self.food.x as f64) * CELL + CELL / 2.0;
        let fy = (self.food.y as f64) * CELL + CELL / 2.0;
        let radius = CELL / 2.0 - 2.0;
        ctx.arc(fx, fy, radius, 0.0, std::f64::consts::TAU)
            .unwrap();
        ctx.fill();

        // Snake
        for (i, seg) in self.snake.iter().enumerate() {
            let (color, pad) = if i == 0 {
                ("#0f3460", 1.0)
            } else {
                ("#16c79a", 2.0)
            };
            ctx.set_fill_style_str(color);
            ctx.fill_rect(
                (seg.x as f64) * CELL + pad,
                (seg.y as f64) * CELL + pad,
                CELL - pad * 2.0,
                CELL - pad * 2.0,
            );
        }

        // Game over overlay
        if self.state == State::Over {
            ctx.set_fill_style_str("rgba(0,0,0,0.6)");
            ctx.fill_rect(0.0, 0.0, w, h);

            ctx.set_fill_style_str("#e94560");
            ctx.set_font("bold 36px monospace");
            ctx.set_text_align("center");
            ctx.fill_text("GAME OVER", w / 2.0, h / 2.0 - 10.0)
                .unwrap();

            ctx.set_fill_style_str("#ffffff");
            ctx.set_font("18px monospace");
            ctx.fill_text("Press R to restart", w / 2.0, h / 2.0 + 25.0)
                .unwrap();
        }
    }
}

impl Game {
    fn spawn_food(&mut self) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        loop {
            let p = Point {
                x: rng.gen_range(0..GRID_W),
                y: rng.gen_range(0..GRID_H),
            };
            if !self.snake.contains(&p) {
                self.food = p;
                return;
            }
        }
    }
}
