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
    origin: GridPosition,
}

impl Match3 {        
    pub fn new(positions: Vec<GridPosition>) -> Self {
        let origin = positions[0];
        let shape = match positions.len() {
            0..3 => unreachable!(),
            3 => MatchShape::ThreeLine,
            4 => MatchShape::FourLine,
            5 => match get_min_bounds_dimension(&positions) {
                0 => MatchShape::FiveLine,
                1 => MatchShape::FiveCross,
                2 => MatchShape::FiveL,
                _ => unreachable(),
            },
            6 => MatchShape::SixCross,
            7 => MatchShape::SevenCross,
            8.. => unreachable!(),
        };
        
        println!("origin: {origin:?}, shape: {shape:?}");
        
        Self { positions, shape, origin }
    }
    
    pub fn iter(&self) -> impl Iterator<Item = GridPosition> + '_ {
        self.positions.iter().map(|&g_pos| g_pos)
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
        
        match valid.is_empty() {
            true => Err(()),
            false => Ok(Self::new(valid)),
        }
    }
}

// Returns the smaller dimension of the bounds of given subgraph.
// Used to determine whether or not subgraph is a line.
fn get_min_bounds_dimension(subgraph: &[GridPosition]) -> i32 {
    let x_min = subgraph.iter().map(|pos| pos.0).min().unwrap();
    let x_max = subgraph.iter().map(|pos| pos.0).max().unwrap();
    let y_min = subgraph.iter().map(|pos| pos.1).min().unwrap();
    let y_max = subgraph.iter().map(|pos| pos.1).max().unwrap();
    i32::min(x_max - x_min, y_max - y_min)
}

fn min_bounding_distance_from_origin(subgraph: &[GridPosition]) -> i32 {
    let origin = subgraph[0];
    subgraph
        .iter()
        .skip(1)
        .map(|&g_pos| origin.distance(g_pos))
        .min()
        .unwrap();
}