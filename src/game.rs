use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::snake::{Direction, Point, Snake};

pub struct Game {
    width: u32,
    height: u32,
    cell_size: u32,
    snake: Snake,
    food: Point,
    score: u32,
    game_over: bool,
}

impl Game {
    pub fn new(width: u32, height: u32, cell_size: u32) -> Self {
        let snake = Snake::new((width / 2) as i32, (height / 2) as i32);
        let mut game = Game {
            width,
            height,
            cell_size,
            snake,
            food: Point { x: 0, y: 0 },
            score: 0,
            game_over: false,
        };
        game.place_food();
        game
    }

    fn place_food(&mut self) {
        loop {
            let x = (random_u32() % self.width) as i32;
            let y = (random_u32() % self.height) as i32;
            let point = Point { x, y };
            if !self.snake.occupies(point) {
                self.food = point;
                break;
            }
        }
    }

    fn next_head_position(&self) -> Point {
        let head = self.snake.head();
        match self.snake.direction {
            Direction::Up => Point { x: head.x, y: head.y - 1 },
            Direction::Down => Point { x: head.x, y: head.y + 1 },
            Direction::Left => Point { x: head.x - 1, y: head.y },
            Direction::Right => Point { x: head.x + 1, y: head.y },
        }
    }

    pub fn tick(&mut self) {
        if self.game_over {
            return;
        }

        let next = self.next_head_position();
        let grow = next == self.food;

        self.snake.advance(grow);

        let head = self.snake.head();

        if head.x < 0 || head.y < 0 || head.x >= self.width as i32 || head.y >= self.height as i32
        {
            self.game_over = true;
            return;
        }

        if self.snake.collides_with_self() {
            self.game_over = true;
            return;
        }

        if grow {
            self.score += 10;
            self.place_food();
        }
    }

    pub fn render(&self, ctx: &CanvasRenderingContext2d) {
        let cs = self.cell_size as f64;
        let canvas_w = (self.width * self.cell_size) as f64;
        let canvas_h = (self.height * self.cell_size) as f64;

        // Clear canvas
        ctx.set_fill_style(&JsValue::from_str("#1a1a2e"));
        ctx.fill_rect(0.0, 0.0, canvas_w, canvas_h);

        // Draw grid lines (subtle)
        ctx.set_stroke_style(&JsValue::from_str("#16213e"));
        ctx.set_line_width(0.5);
        for x in 0..=self.width {
            ctx.begin_path();
            ctx.move_to((x * self.cell_size) as f64, 0.0);
            ctx.line_to((x * self.cell_size) as f64, canvas_h);
            ctx.stroke();
        }
        for y in 0..=self.height {
            ctx.begin_path();
            ctx.move_to(0.0, (y * self.cell_size) as f64);
            ctx.line_to(canvas_w, (y * self.cell_size) as f64);
            ctx.stroke();
        }

        // Draw food
        ctx.set_fill_style(&JsValue::from_str("#e94560"));
        ctx.begin_path();
        let food_cx = self.food.x as f64 * cs + cs / 2.0;
        let food_cy = self.food.y as f64 * cs + cs / 2.0;
        let _ = ctx.arc(food_cx, food_cy, cs / 2.0 - 2.0, 0.0, std::f64::consts::TAU);
        ctx.fill();

        // Draw snake
        for (i, segment) in self.snake.body.iter().enumerate() {
            let x = segment.x as f64 * cs;
            let y = segment.y as f64 * cs;

            if i == 0 {
                // Head
                ctx.set_fill_style(&JsValue::from_str("#0f3460"));
                ctx.fill_rect(x + 1.0, y + 1.0, cs - 2.0, cs - 2.0);
                ctx.set_fill_style(&JsValue::from_str("#53d8fb"));
                ctx.fill_rect(x + 2.0, y + 2.0, cs - 4.0, cs - 4.0);
            } else {
                // Body with gradient based on distance from head
                let ratio = 1.0 - (i as f64 / self.snake.body.len() as f64) * 0.5;
                let g = (200.0 * ratio) as u32;
                let b = (251.0 * ratio) as u32;
                let color = format!("rgb(30, {}, {})", g, b);
                ctx.set_fill_style(&JsValue::from_str(&color));
                ctx.fill_rect(x + 1.0, y + 1.0, cs - 2.0, cs - 2.0);
            }
        }

        // Game over overlay
        if self.game_over {
            ctx.set_fill_style(&JsValue::from_str("rgba(0, 0, 0, 0.7)"));
            ctx.fill_rect(0.0, 0.0, canvas_w, canvas_h);

            ctx.set_fill_style(&JsValue::from_str("#e94560"));
            ctx.set_font("bold 36px monospace");
            ctx.set_text_align("center");
            let cx = canvas_w / 2.0;
            let cy = canvas_h / 2.0;
            let _ = ctx.fill_text("GAME OVER", cx, cy - 20.0);

            ctx.set_fill_style(&JsValue::from_str("#eee"));
            ctx.set_font("18px monospace");
            let _ = ctx.fill_text(&format!("Score: {}", self.score), cx, cy + 15.0);
            let _ = ctx.fill_text("Press SPACE to restart", cx, cy + 45.0);
        }
    }

    pub fn handle_key(&mut self, key: &str) {
        if self.game_over {
            if key == " " {
                self.restart();
            }
            return;
        }

        match key {
            "ArrowUp" | "w" | "W" => self.snake.set_direction(Direction::Up),
            "ArrowDown" | "s" | "S" => self.snake.set_direction(Direction::Down),
            "ArrowLeft" | "a" | "A" => self.snake.set_direction(Direction::Left),
            "ArrowRight" | "d" | "D" => self.snake.set_direction(Direction::Right),
            _ => {}
        }
    }

    pub fn is_game_over(&self) -> bool {
        self.game_over
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn restart(&mut self) {
        self.snake = Snake::new((self.width / 2) as i32, (self.height / 2) as i32);
        self.score = 0;
        self.game_over = false;
        self.place_food();
    }

    pub fn canvas_width(&self) -> u32 {
        self.width * self.cell_size
    }

    pub fn canvas_height(&self) -> u32 {
        self.height * self.cell_size
    }
}

fn random_u32() -> u32 {
    let mut buf = [0u8; 4];
    getrandom::getrandom(&mut buf).unwrap();
    u32::from_le_bytes(buf)
}
