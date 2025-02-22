use super::{
    consts::MATCH3_CONFIGURATIONS,
    grid::GridPosition,
};

#[derive(Debug)]
pub enum MatchShape {
    ThreeLine,
    FourLine,
    FiveLine,
    FiveCross,
    FiveL,
    SixCross,
    SevenCross,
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
        
        println!("shape: {shape:?}");
        
        Self { positions, shape }
    }
    
    pub fn iter(&self) -> impl Iterator<Item = GridPosition> + '_ {
        self.positions.iter().map(|&g_pos| g_pos)
    }
    
    pub fn _origin(&self) -> GridPosition {
        self.positions[0]
    }
}

impl TryFrom<Vec<GridPosition>> for Match3 {
    type Error = ();
    
    fn try_from(subgraph: Vec<GridPosition>) -> Result<Self, Self::Error> {
        if subgraph.len() < 3 { return Err(()) }
        
        let valid: Vec<_> = subgraph
            .iter()
            .filter_map(|&g_pos| match MATCH3_CONFIGURATIONS
                    .iter()
                    .any(|offsets| offsets
                        .iter()
                        .map(|&off| g_pos.offset(off))
                        .all(|pos| subgraph.contains(&pos)))
                {
                    true => Some(g_pos),
                    false => None,
                })
            .collect();
        
        match valid.len() < 3 {
            true => Err(()),
            false => Ok(Self::new(valid)),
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