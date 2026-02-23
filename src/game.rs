use std::collections::VecDeque;

pub const GRID_WIDTH: i32 = 20;
pub const GRID_HEIGHT: i32 = 20;
pub const CELL_SIZE: i32 = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(PartialEq, Eq)]
pub enum GameState {
    Running,
    GameOver,
}

pub struct Game {
    pub snake: VecDeque<Point>,
    pub direction: Direction,
    next_direction: Direction,
    pub food: Point,
    pub score: u32,
    pub state: GameState,
    rng_state: u64,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut snake = VecDeque::new();
        let start_x = GRID_WIDTH / 2;
        let start_y = GRID_HEIGHT / 2;
        snake.push_back(Point { x: start_x, y: start_y });
        snake.push_back(Point { x: start_x - 1, y: start_y });
        snake.push_back(Point { x: start_x - 2, y: start_y });

        let mut game = Game {
            snake,
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: Point { x: 0, y: 0 },
            score: 0,
            state: GameState::Running,
            rng_state: seed,
        };
        game.place_food();
        game
    }

    fn next_random(&mut self) -> u64 {
        // xorshift64
        self.rng_state ^= self.rng_state << 13;
        self.rng_state ^= self.rng_state >> 7;
        self.rng_state ^= self.rng_state << 17;
        self.rng_state
    }

    fn place_food(&mut self) {
        loop {
            let r = self.next_random();
            let x = (r % GRID_WIDTH as u64) as i32;
            let y = ((r / GRID_WIDTH as u64) % GRID_HEIGHT as u64) as i32;
            let point = Point { x, y };
            if !self.snake.contains(&point) {
                self.food = point;
                return;
            }
        }
    }

    pub fn set_direction(&mut self, dir: Direction) {
        if dir != self.direction.opposite() {
            self.next_direction = dir;
        }
    }

    pub fn tick(&mut self) {
        if self.state == GameState::GameOver {
            return;
        }

        self.direction = self.next_direction;

        let head = self.snake.front().unwrap();
        let new_head = Point {
            x: head.x
                + match self.direction {
                    Direction::Left => -1,
                    Direction::Right => 1,
                    _ => 0,
                },
            y: head.y
                + match self.direction {
                    Direction::Up => -1,
                    Direction::Down => 1,
                    _ => 0,
                },
        };

        // Wall collision
        if new_head.x < 0
            || new_head.x >= GRID_WIDTH
            || new_head.y < 0
            || new_head.y >= GRID_HEIGHT
        {
            self.state = GameState::GameOver;
            return;
        }

        // Self collision
        if self.snake.contains(&new_head) {
            self.state = GameState::GameOver;
            return;
        }

        self.snake.push_front(new_head);

        if new_head == self.food {
            self.score += 1;
            self.place_food();
        } else {
            self.snake.pop_back();
        }
    }

    pub fn restart(&mut self, seed: u64) {
        *self = Game::new(seed);
    }
}
