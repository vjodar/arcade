// Greedy Best First Search pathfinding implementation for 2D clearance annotated grids
// to find paths for arbitrarily sized entities as fast as possible.

use std::collections::HashSet;
type Point = (usize, usize);

// Approximate Euclidean distance between two points, for efficiently comparing distances
fn distance(x1: usize, y1: usize, x2: usize, y2: usize) -> usize {
	let dx = x2 - x1;
	let dy = y2 - y1;
	return dx * dx + dy * dy;
}

#[derive(Eq, PartialEq, Hash)]
struct Node {
	x: usize,
	y: usize,
	score: usize,
	parent_index: Option<usize>,
}

impl Node {
	fn new(x1: usize, y1: usize, x2: usize, y2: usize, parent_index: Option<usize>) -> Self {
		return Self {
			x: x1, y: y1,
			score: distance(x1, y1, x2, y2),
			parent_index,
		}
	}
}

pub struct Pathfinder {
	w: usize,
	h: usize,
	search_limit: u32,
}

impl Pathfinder {
	pub fn new(w: usize, h: usize, search_limit: Option<u32>) -> Self {
		let search_limit = search_limit.unwrap_or(u32::MAX);
		return Self { w, h, search_limit };
	}
	
	pub fn find<P>(
		&self, start_x: usize, start_y: usize, 
		goal_x: usize, goal_y: usize, predicate: P) -> Option<Vec<Point>> 
	where 
		P: Fn((usize, usize)) -> bool 
	{
		let mut open = vec![Node::new(start_x, start_y, goal_x, goal_y, None)];
		let mut closed = Vec::new();
		let mut visited: HashSet<Point> = HashSet::new();
		
		let mut res = None;
		while open.len() > 0 {
			let current = get_next_node(&mut open);
			
			if current.x == goal_x && current.y == goal_y {
				res = Some(current);
				break;
			}
			
			// Index of the current node in the closed list once it's been processed.
			// Will be used as the parent_index of all adjacent nodes.
			let current_index = closed.len();
			
			// Add to the open list all valid adjacent positions that are within grid bounds,
			// aren't already visite, pass the predicate function test.
			for pos in self.get_adjacent(&current) {
				if visited.get(&pos).is_none() && predicate(pos) {
					let (x, y) = pos;
					visited.insert(pos);					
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
		
		// testing
		path.iter().rev().for_each(|(x, y)| println!("({x}, {y})"));
		// testing
		
		return Some(path);
	}
	
	fn within_bounds(&self, x: isize, y: isize) -> bool {
		return x >= 0 && y >= 0 && x <= self.w as isize && y <= self.h as isize;
	}
	
	fn get_adjacent(&self, node: &Node) -> Vec<Point> {		
		let x = node.x as isize;
		let y = node.y as isize;
		
		return [(-1, 0), (1, 0), (0, -1), (0, 1)]
			.iter_mut()
			.map(|(dx, dy)| (x + *dx, y + *dy))
			.filter(|(x, y)| self.within_bounds(*x, *y))
			.map(|(x, y)| (x as usize, y as usize))
			.collect();
	}
}

// Removes the lowest scoring node from open list and returns it.
fn get_next_node(open: &mut Vec<Node>) -> Node {
	let (smallest_index, _) = open.iter().enumerate().min_by_key(|(_, node)| node.score).unwrap();
	return open.swap_remove(smallest_index);
}