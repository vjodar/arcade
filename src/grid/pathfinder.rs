// Greedy Best First Search pathfinding implementation for 2D clearance annotated grids
// to find paths for arbitrarily sized entities as fast as possible.

use std::{
    collections::HashSet,
    iter::Iterator,
};
type Point = (i32, i32);

// Approximate Euclidean distance between two points, for efficiently comparing distances
fn distance(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
	let dx = x2 - x1;
	let dy = y2 - y1;
	return dx * dx + dy * dy;
}

#[derive(Eq, PartialEq, Hash)]
struct Node {
	x: i32,
	y: i32,
	score: i32,
	parent_index: Option<usize>,
}

impl Node {
	fn new(x1: i32, y1: i32, x2: i32, y2: i32, parent_index: Option<usize>) -> Self {
		return Self {
			x: x1, y: y1,
			score: distance(x1, y1, x2, y2),
			parent_index,
		}
	}
}

pub struct Pathfinder {
	w: i32,
	h: i32,
	search_limit: u32,
}

impl Pathfinder {
	pub fn new(w: i32, h: i32, search_limit: Option<u32>) -> Self {
		let search_limit = search_limit.unwrap_or(u32::MAX);
		return Self { w, h, search_limit };
	}
	
	pub fn find<P>(
		&self, start_x: i32, start_y: i32, 
		goal_x: i32, goal_y: i32, predicate: P) -> Option<Vec<Point>> 
	where 
		P: Fn((i32, i32)) -> bool 
	{
		let mut open = vec![Node::new(start_x, start_y, goal_x, goal_y, None)];
		let mut closed = Vec::new();
		let mut visited: HashSet<Point> = HashSet::new();
		let mut cells_traversed = 0;
		
		let mut res = None;
		while open.len() > 0 {
			let current = get_next_node(&mut open);
			
			if current.x == goal_x && current.y == goal_y {
				res = Some(current);
				break;
			}
			
			// Early return upon exceeding search limit
			cells_traversed += 1;
			if cells_traversed > self.search_limit {
				return None;
			}
			
			// Index of the current node in the closed list once it's been processed.
			// Will be used as the parent_index of all adjacent nodes.
			let current_index = closed.len();
			
            // Get all valid adjacent positions 
            let adjacent = adjacent_points().filter_map(|(dx, dy)| {
                let (x, y) = (current.x + dx, current.y + dy);
                match self.within_bounds(x, y) {
                    true => Some((x, y)),
                    false => None,
                }
            });
            
			// Add to the open list all valid adjacent positions that are within grid bounds,
			// aren't already visited, and pass the predicate function test.
			for pos in adjacent {
				if visited.insert(pos) && predicate(pos) {
					let (x, y) = pos;
					open.push(Node::new(x, y, goal_x, goal_y, Some(current_index)));
				}
			}
			
			// Finish processing current node by adding it to closed list. It's index will be 
			// used to traverse up the node's parents
			closed.push(current);
		}
		
		let mut node = match res {
			None => return None, 
			Some(ref n) => n, 
		};
		
		// Traverse parent nodes to build path 
		let mut path = Vec::new();		
		while let Node { x, y, parent_index: Some(i), .. } = node {
			path.push((*x, *y));
			node = closed.get(*i).unwrap();
		}
		
		// Finally, add start position (This may not be necessary, may delete in the future)
		path.push((start_x, start_y));
		
		return Some(path);
	}
	
	fn within_bounds(&self, x: i32, y: i32) -> bool {
		return x >= 0 && y >= 0 && x <= self.w && y <= self.h;
	}
}

// Removes the lowest scoring node from open list and returns it.
fn get_next_node(open: &mut Vec<Node>) -> Node {
	let (smallest_index, _) = open.iter().enumerate().min_by_key(|(_, node)| node.score).unwrap();
	return open.swap_remove(smallest_index);
}

fn adjacent_points() -> impl Iterator<Item=Point> {
    [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1)].into_iter()
}