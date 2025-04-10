use super::{
    consts::MATCH3_CONFIGURATIONS,
    grid::GridPosition,
};

pub enum MatchShape {
    ThreeLine,
    FourLine,
    FiveLine,
    FiveCross,
    FiveL,
    SixCross,
    SevenCross,
}

pub enum Match3Error {
    InvalidStartState, // Starting piece was not in CheckFall or CheckSwap state
    AdaptStartPiece, // Starting piece had no PieceId with which to compare (Adapt Special Piece)
    InvalidLength, // Less than 3 matching pieces in subgraph
    ContainsFallingPiece, // One of the pieces in Match3 is still falling
    NoSuchStartPiece, // Starting piece was already despawned
}

pub struct Match3 {
    positions: Vec<GridPosition>,
    shape: MatchShape,
}

impl Match3 {        
    pub fn new(positions: Vec<GridPosition>) -> Self {
        let shape = match positions.len() {
            0..3 => unreachable!(),
            3 => MatchShape::ThreeLine,
            4 => MatchShape::FourLine,
            5 => match min_distance_from_origin(&positions) {
                0 => MatchShape::FiveLine,
                1 => MatchShape::FiveCross,
                _ => MatchShape::FiveL,
            }
            6 => MatchShape::SixCross,
            _ => MatchShape::SevenCross,
        };
        
        Self { positions, shape }
    }
    
    pub fn shape(&self) -> &MatchShape {
        &self.shape
    }
    
    pub fn split_at_origin(&self) -> (&GridPosition, &[GridPosition]) {
        self.positions.split_first().unwrap()
    }
    
    pub fn iter<'a>(&'a self) -> impl Iterator<Item=&'a GridPosition> {
        self.positions.iter()
    }
}

impl TryFrom<Vec<GridPosition>> for Match3 {
    type Error = Match3Error;
    
    fn try_from(subgraph: Vec<GridPosition>) -> Result<Self, Self::Error> {
        if subgraph.len() < 3 { return Err(Match3Error::InvalidLength) }
        
        let valid: Vec<_> = subgraph
            .iter()
            .map(|&g_pos| g_pos)
            .filter(|g_pos| MATCH3_CONFIGURATIONS
                    .iter()
                    .any(|offsets| offsets
                        .iter()
                        .map(|&off| g_pos.offset(off))
                        .all(|pos| subgraph.contains(&pos))))
            .collect();
        
        match valid.len() > 2 {
            true => Ok(Self::new(valid)),
            false => Err(Match3Error::InvalidLength),
        }
    }
}

// Returns the minimum x/y distance from origin position.
// Used to determine MatchShape of length 5.
fn min_distance_from_origin(subgraph: &[GridPosition]) -> i32 {
    let GridPosition(x, y) = subgraph[0];
    let x_dist = subgraph.iter().skip(1).map(|pos| (pos.0 - x).abs()).max().unwrap();
    let y_dist = subgraph.iter().skip(1).map(|pos| (pos.1 - y).abs()).max().unwrap();
    i32::min(x_dist, y_dist)
}