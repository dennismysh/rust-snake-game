use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Snake {
    pub body: VecDeque<Point>,
    pub direction: Direction,
    next_direction: Direction,
}

impl Snake {
    pub fn new(start_x: i32, start_y: i32) -> Self {
        let mut body = VecDeque::new();
        body.push_back(Point { x: start_x, y: start_y });
        body.push_back(Point { x: start_x - 1, y: start_y });
        body.push_back(Point { x: start_x - 2, y: start_y });

        Snake {
            body,
            direction: Direction::Right,
            next_direction: Direction::Right,
        }
    }

    pub fn head(&self) -> Point {
        self.body[0]
    }

    pub fn set_direction(&mut self, dir: Direction) {
        if dir != self.direction.opposite() {
            self.next_direction = dir;
        }
    }

    pub fn advance(&mut self, grow: bool) {
        self.direction = self.next_direction;
        let head = self.head();
        let new_head = match self.direction {
            Direction::Up => Point { x: head.x, y: head.y - 1 },
            Direction::Down => Point { x: head.x, y: head.y + 1 },
            Direction::Left => Point { x: head.x - 1, y: head.y },
            Direction::Right => Point { x: head.x + 1, y: head.y },
        };

        self.body.push_front(new_head);
        if !grow {
            self.body.pop_back();
        }
    }

    pub fn collides_with_self(&self) -> bool {
        let head = self.head();
        self.body.iter().skip(1).any(|p| *p == head)
    }

    pub fn occupies(&self, point: Point) -> bool {
        self.body.iter().any(|p| *p == point)
    }
}
