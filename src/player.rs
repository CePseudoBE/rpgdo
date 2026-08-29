use macroquad::math::{ivec2, IVec2};

pub struct Player {
    pub pos: IVec2,
    pub movement_state: MovementState,
    pub facing: Direction,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub(crate) fn to_ivec2(self) -> IVec2 {
        match self {
            Direction::Left => ivec2(-1, 0),
            Direction::Right => ivec2(1, 0),
            Direction::Down => ivec2(0, 1),
            Direction::Up => ivec2(0, -1),
        }
    }
}

#[derive(Debug)]
pub enum MovementState {
    Still,
    Moving { direction: IVec2, progress: f32 },
}

impl Player {
    pub fn new(pos: IVec2) -> Player {
        Self {
            pos,
            movement_state: MovementState::Still,
            facing: Direction::Down,
        }
    }
}
