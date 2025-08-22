use crate::physics::{ CollisionFilter, CollisionResponse };

#[derive(Debug)]
pub enum CollisionType {
    Ball,
    Balloon,
    Wall,
    Brick,
    Paddle,
    Barrier,
    Enemy,
    EnterEnemy,
    EnemyWall,
    BalloonFloor,
}

impl CollisionFilter for CollisionType {
    fn respond(&self, other: &Self) -> CollisionResponse {
        match self {
            Self::Ball => match other {
                Self::Ball
                | Self::Balloon
                | Self::BalloonFloor
                | Self::EnemyWall => CollisionResponse::Ignore,
                Self::Brick 
                | Self::Wall 
                | Self::Paddle 
                | Self::Barrier 
                | Self::EnterEnemy
                | Self::Enemy => CollisionResponse::Bounce,
            },
            Self::Balloon => match other {
                Self::Ball
                | Self::Balloon
                | Self::Barrier 
                | Self::EnemyWall => CollisionResponse::Ignore,
                Self::Paddle => CollisionResponse::Touch,
                Self::Brick 
                | Self::Wall
                | Self::BalloonFloor
                | Self::EnterEnemy
                | Self::Enemy => CollisionResponse::Bounce,
            }
            Self::Paddle => match other {
                Self::Wall 
                | Self::Ball
                | Self::Balloon => CollisionResponse::Touch,
                Self::Barrier => CollisionResponse::Ignore,
                _ => panic!("Undefined Collision: {self:?}, {other:?}"),
            },
            Self::Enemy => match other {
                Self::Ball
                | Self::Balloon
                | Self::Wall 
                | Self::Brick 
                | Self::Enemy 
                | Self::EnterEnemy 
                | Self::EnemyWall => CollisionResponse::Slide,
                _ => panic!("Undefined Collision: {self:?}, {other:?}"),
            },
            Self::EnterEnemy => match other {
                Self::EnterEnemy
                | Self::Wall => CollisionResponse::Ignore,
                Self::Enemy 
                | Self::Ball
                | Self::Balloon => CollisionResponse::Slide,
                _ => panic!("Undefined Collision: {self:?}, {other:?}"),
            },
            _ => panic!("Undefined Collision: {self:?}, {other:?}"),
        }
    }
}