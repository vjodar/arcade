use std::{ hash::Hash, collections::HashMap };
use macroquad::prelude::{ Vec2, Rect };

const ERROR_MARGIN: f32 = 1.0e-6;
const MAX_COLLISION_COUNT: usize = 3;

#[derive(Copy, Clone)]
pub enum CollisionResponse {
    // Pass through other, ignoring the collision.
    Ignore,
    // Stop at collision with other.    
    Touch,
    // Stop at collision with other, slide vertically/horizontally the rest of the way.
    Slide,
    // Stop at collision with other, reflect velocity about collision's normal and continue.
    Bounce,
}

pub trait CollisionFilter {
    fn respond(&self, other: &Self) -> CollisionResponse;
}

struct Item<I, F> {
    id: I,
    rect: Rect,
    filter: F,
}

#[derive(Copy, Clone)]
pub struct Collision<I> {
    pub id: I,
    #[allow(dead_code)] // TODO
    pub position: Vec2,
}

pub struct MoveResult<I> {
    pos_delta: Vec2, 
    vel_signum: Vec2,
    collisions: [Option<Collision<I>>; MAX_COLLISION_COUNT],
}

impl<I: Copy> MoveResult<I> {
    pub fn pos_delta(&self) -> Vec2 {
        self.pos_delta
    }
    
    pub fn vel_signum(&self) -> Vec2 {
        self.vel_signum
    }
    
    pub fn collisions(&self) -> impl Iterator<Item=Collision<I>> + use<'_, I> {
        self.collisions.iter().filter_map(|c| *c)
    }
}

pub struct PhysicsWorld<I, F> {
    map: HashMap<I, usize>,
    array: Vec<Item<I, F>>,
}

impl<I: Eq + Hash + Copy, F: CollisionFilter> PhysicsWorld<I, F> {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            array: Vec::new(),
        }
    }
    
    pub fn spawn_item(&mut self, id: I, rect: Rect, filter: F) {
        if self.map.contains_key(&id) { panic!() }        
        self.array.push(Item { id, rect, filter });
        self.map.insert(id, self.array.len() - 1);
    }
    
    pub fn despawn_item(&mut self, id: I) {
        let last_i = self.array.len() - 1;
        let i = self.map.remove(&id).unwrap();
        match i == last_i {
            true => {
                self.array.pop();
            },
            false => {
                let prev_last_id = self.array.last().unwrap().id;
                self.map.insert(prev_last_id, i);
                self.array.swap_remove(i);
            }
        }
    }
    
    pub fn move_item(&mut self, id: I, velocity: Vec2) -> MoveResult<I> {
        // Swap moving item to front so all others are contiguous, update map accordingly.
        match self.map.insert(id, 0).unwrap() {
            0 => (),
            i => {
                let other_id = self.array[0].id;
                self.map.insert(other_id, i);
                self.array.swap(0, i);
            }
        }
        let (item, others) = self.array.split_first_mut().unwrap();
        let move_result = resolve(item, velocity, others);
        item.rect = item.rect.offset(move_result.pos_delta); // Move item interally
        
        move_result
    }
    
    pub fn contains_item(&self, id: I) -> bool {
        self.map.contains_key(&id)
    }
    
    pub fn relocate_item(&mut self, id: I, position: Vec2, align: Vec2) {
        let rect = &mut self.get_item_mut(id).rect;
        rect.move_to(position - rect.size() * align);
    }
    
    pub fn get_rect(&self, id: I) -> Rect {
        self.get_item(id).rect
    }
    
    pub fn get_rect_mut(&mut self, id: I) -> &mut Rect {
        &mut self.get_item_mut(id).rect
    }
    
    #[allow(dead_code)]
    pub fn iter_rects(&self) -> impl Iterator<Item=Rect> + use<'_, I, F> {
        self.array.iter().map(|c| c.rect)
    }
    
    pub fn set_item_filter(&mut self, id: I, filter: F) {
        self.get_item_mut(id).filter = filter;
    }
    
    pub fn query_rect(&self, rect: Rect) -> impl Iterator<Item=I> + use<'_, I, F> {
        self.array
            .iter()
            .filter_map(move |item| match rect.overlaps(&item.rect) {
                true => Some(item.id),
                false => None,
            })
    }
    
    fn get_item(&self, id: I) -> &Item<I, F> {
        &self.array[self.map[&id]]
    }
    
    fn get_item_mut(&mut self, id: I) -> &mut Item<I, F> {
        &mut self.array[self.map[&id]]
    }
}

fn resolve<I: Copy, F: CollisionFilter>(
    item: &Item<I, F>, 
    velocity: Vec2, 
    others: &[Item<I, F>],
) -> MoveResult<I> { 
    let rect = item.rect;
    let start_pos = rect.point();
    let mut p1 = start_pos;
    let mut p2 = start_pos + velocity;
    let mut vel_signum = Vec2::ONE;
    let mut collisions = [None; MAX_COLLISION_COUNT];
        
    for current_substep in 0..MAX_COLLISION_COUNT {
        if p1 == p2 { break }
        
        match check(p1, p2, item, others) {
            Some((id, time, response, horizontal_entry)) => {                
                let next_vel_signum = match (response, horizontal_entry) {
                    (CollisionResponse::Touch, _) => Vec2::ZERO,
                    (CollisionResponse::Slide, true) => Vec2::new(0.0, 1.0),
                    (CollisionResponse::Slide, false) => Vec2::new(1.0, 0.0),
                    (CollisionResponse::Bounce, true) => Vec2::new(-1.0, 1.0),
                    (CollisionResponse::Bounce, false) => Vec2::new(1.0, -1.0),
                    (CollisionResponse::Ignore, _) => unreachable!(),
                };
                let vel = p2 - p1;
                let remaining_time = 1.0 - time;
                let next_vel = vel * next_vel_signum;
                
                p1 += vel * time;
                p2 = p1 + next_vel * remaining_time;
                vel_signum *= next_vel_signum;
                
                collisions[current_substep] = Some(Collision { id, position: p1 });
            },
            None => {
                p1 = p2;
            },
        }
    }
    
    MoveResult {
        pos_delta: p1 - start_pos,
        vel_signum,
        collisions,
    }
}

fn check<I: Copy, F: CollisionFilter>(
    p1: Vec2, 
    p2: Vec2, 
    item: &Item<I, F>,
    others: &[Item<I, F>],
) -> Option<(I, f32, CollisionResponse, bool)> {
    let vel = p2 - p1;
    let Vec2 { x: aw, y: ah } = item.rect.size();
    let broadphase = Rect::new(p1.x, p1.y, aw, ah).combine_with(Rect::new(p2.x, p2.y, aw, ah));    
    
    use CollisionResponse as CR;
    others
        .iter()
        .filter_map(|other| match broadphase.overlaps(&other.rect) {
            true => {
                let response = item.filter.respond(&other.filter);
                match response {
                    CR::Touch | CR::Slide | CR::Bounce => Some((other.id, other.rect, response)),
                    CR::Ignore => None,
                }
            },
            false => None,
        })
        .filter_map(|(id, rect, response)| {
            let Vec2 { x: ax, y: ay } = p1;
            let Rect { x: bx, y: by, w: bw, h: bh } = rect;
            
            let (entry_time_x, exit_time_x) = match vel.x != 0.0 {
                true => {
                    let tx_entry = (bx - (ax + aw)) / vel.x;
                    let tx_exit = (bx + bw - ax) / vel.x;
                    (f32::min(tx_entry, tx_exit), f32::max(tx_entry, tx_exit))
                },
                false => (f32::NEG_INFINITY, f32::INFINITY),
            };

            let (entry_time_y, exit_time_y) = match vel.y != 0.0 {
                true => {
                    let ty_entry = (by - (ay + ah)) / vel.y;
                    let ty_exit = (by + bh - ay) / vel.y;
                    (f32::min(ty_entry, ty_exit), f32::max(ty_entry, ty_exit))                 
                },
                false => (f32::NEG_INFINITY, f32::INFINITY),
            };

            let exit_time = f32::min(exit_time_x, exit_time_y);
            let entry_time = f32::max(entry_time_x, entry_time_y);
            let horizontal_entry = entry_time == entry_time_x;

            match entry_time < exit_time && entry_time > -ERROR_MARGIN && entry_time <= 1.0 {
                true => Some((id, entry_time, response, horizontal_entry)),
                false => None,
            }
        })
        .reduce(|acc, e| match e.1 < acc.1 {
            true => e,
            false => acc,
        })
}

pub mod test {
    use std::sync::Arc;
    use macroquad::prelude::*;
    use crate::{context::Context, draw::{TextBox, draw_buffer::Text}};
    use super::*;
    
    #[allow(unused)]
    #[derive(Clone, Copy)]
    enum Filter { Ball, Bounce, Touch, Slide }
    impl CollisionFilter for Filter {
        fn respond(&self, other: &Self) -> CollisionResponse {
            if matches!(self, &Self::Ball) == false { panic!() }
            match other {
                Self::Touch => CollisionResponse::Touch,
                Self::Slide => CollisionResponse::Slide,
                Self::Bounce => CollisionResponse::Bounce,
                Self::Ball => CollisionResponse::Ignore,
            }
        }
    }
    
    pub fn _test(ctx: &mut Context) {
        let mut world = PhysicsWorld::new();        
        world.spawn_item('l', Rect::new(30.0, 30.0, 1.0, 140.0), Filter::Touch);
        world.spawn_item('u', Rect::new(30.0, 30.0, 140.0, 1.0), Filter::Slide);
        world.spawn_item('r', Rect::new(140.0, 30.0, 1.0, 140.0), Filter::Bounce);
        world.spawn_item('d', Rect::new(30.0, 140.0, 140.0, 1.0), Filter::Bounce);
        world.spawn_item('0', Rect::new(100.0, 100.0, 10.0, 10.0), Filter::Ball);
        
        world.iter_rects().for_each(|r| ctx.draw.rect_lines(r, 1.0, WHITE, None));
        
        let dest = crate::get_virtual_mouse();
        let velocity = dest - world.get_rect('0').point();
        let result = world.move_item('0', velocity);
        let r = world.get_rect('0');
        ctx.draw.rect(r, WHITE, None);
        
        let collision_count = result
            .collisions()
            .map(|c| (world.get_rect(c.id), c.position))
            .inspect(|&(r, p)| {
               draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, RED, None);
               draw_rectangle(p.x, p.y, 1.0, 1.0, GREEN, None);
            })
            .count();
            
        ctx.draw.text(
            &TextBox::new().align(Vec2::ZERO), 
            &Text::String(Arc::new(format!("{collision_count:?}"))),
            Vec2::ZERO,
        );
        
        ['0', 'l', 'r', 'u', 'd'].iter().for_each(|&id| world.despawn_item(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;    
    
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum TestCollisionFilter { A, B }
    
    impl CollisionFilter for TestCollisionFilter {
        fn respond(&self, other: &Self) -> CollisionResponse {
            match (self, other) {
                (Self::A, Self::A) | (Self::B, Self::B) => CollisionResponse::Ignore,
                (Self::A, Self::B) | (Self::B, Self::A) => CollisionResponse::Touch,
            }
        }
    }
    
    #[test]
    fn valid_spawn_item() {
        let mut world = PhysicsWorld::new();        
        world.spawn_item('A', Rect::new(1.0, 1.0, 1.0, 1.0), TestCollisionFilter::A);
        world.spawn_item('B', Rect::new(2.0, 2.0, 2.0, 2.0), TestCollisionFilter::B);
        assert_eq!(world.array.len(), 2);
        
        let &Item { rect: rect_a, filter: filter_a, .. } = world.get_item('A');
        assert_eq!(rect_a, Rect::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(filter_a, TestCollisionFilter::A);
        
        let &Item { rect: rect_b, filter: filter_b, .. } = world.get_item('B');
        assert_eq!(rect_b, Rect::new(2.0, 2.0, 2.0, 2.0));
        assert_eq!(filter_b, TestCollisionFilter::B);
    }
    
    #[test]
    #[should_panic]
    fn invalid_spawn_item() {
        let mut world = PhysicsWorld::new();
        world.spawn_item('A', Rect::default(), TestCollisionFilter::A);
        world.spawn_item('A', Rect::default(), TestCollisionFilter::A);
    }
    
    #[test]
    fn valid_despawn_item() {
        let mut world = PhysicsWorld::new();
        world.spawn_item('A', Rect::default(), TestCollisionFilter::A);
        world.despawn_item('A');
        assert_eq!(world.array.len(), 0)
    }
    
    #[test]
    #[should_panic]
    fn invalid_despawn_item() {
        let mut world = PhysicsWorld::new();
        world.spawn_item('A', Rect::default(), TestCollisionFilter::A);
        world.despawn_item('B');
    }
    
    #[test]
    fn shuffle_items() {
        let mut world = PhysicsWorld::new();
        world.spawn_item(0, Rect::new(0.0, 0.0, 0.0, 0.0), TestCollisionFilter::A);
        world.spawn_item(1, Rect::new(0.0, 0.0, 1.0, 0.0), TestCollisionFilter::A);
        world.spawn_item(2, Rect::new(0.0, 0.0, 2.0, 0.0), TestCollisionFilter::A);
        world.spawn_item(3, Rect::new(0.0, 0.0, 3.0, 0.0), TestCollisionFilter::A);
        
        (0..4).rev().for_each(|id| { world.move_item(id, Vec2::ZERO); });
        assert_eq!(world.get_item(0).rect.w, 0.0);
        assert_eq!(world.get_item(1).rect.w, 1.0);
        assert_eq!(world.get_item(2).rect.w, 2.0);
        assert_eq!(world.get_item(3).rect.w, 3.0);
    }
    
    #[test]
    fn tunnel_test() {
        let mut world = PhysicsWorld::new();
        world.spawn_item("ball", Rect::new(100.0, 182.0, 24.0, 5.0), TestCollisionFilter::A);
        world.spawn_item("wall", Rect::new(0.0, 0.0, 1.0, 200.0), TestCollisionFilter::B);
        
        (1..=100).rev().for_each(|i| {
            let x = i as f32;
            let x = x - 0.0001 * x;
            world.relocate_item("ball", Vec2::new(x, 182.0), Vec2::ZERO);
            world.move_item("ball", Vec2::new(-200.0, 0.0));
            let res_x = world.get_rect("ball").x;
            println!("start x: {x}, end x: {res_x}");
            assert!(res_x > 0.0);
        })        
    }
}