mod consts;
mod grid;
mod components;
mod entities;
mod systems;
mod match_3;
mod score_board;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode,
    rand::gen_range,
};
use hecs::Entity;
use crate::{
    Context,
    SCREEN_RECT,
    utils::Timer,
    draw::{ Sprite, TextBox },
    particles::systems as particle_systems,
};
use consts::*;
use grid::{ Grid, GridPosition };
use components::SpecialPiece;
use score_board::ScoreBoard;

enum State {
    Play {
        current_piece: Option<(Entity, GridPosition)>,
        valid_move: Option<GridPosition>,
        score_board: ScoreBoard,
        accept_input: bool,
        spawn_delay: [Timer; GRID_W as usize],
    },
    LevelTransition(f32),
    GameOverTransition,
    GameOver,
}

impl State {
    fn play(valid_move: Option<GridPosition>, max_score: f32) -> Self {
        Self::Play {
            current_piece: None,
            valid_move,
            score_board: ScoreBoard::new(max_score),
            accept_input: true,
            spawn_delay: [Timer::new(PIECE_SPAWN_DELAY_DURATION, false); GRID_W as usize],
        }
    }
}

pub struct Bejeweled {
    grid: Grid<Entity>,
    select_icon: Sprite,
    state: State,
}

impl Bejeweled {
    pub fn new(ctx: &mut Context) -> Self {
        
        let debug_grid: &[usize] = &[
            0, 1, 0, 1, 0, 1, 0, 1,
            1, 0, 2, 0, 1, 0, 1, 0,
            0, 1, 0, 1, 0, 1, 0, 1,
            1, 0, 1, 0, 1, 0, 1, 0,
            2, 2, 3, 2, 2, 1, 0, 1,
            1, 0, 2, 0, 1, 0, 1, 0,
            0, 1, 3, 1, 0, 1, 0, 1,
            1, 0, 3, 0, 1, 0, 1, 0,
        ];
        let debug = match false {
            true => Some(debug_grid),
            false => None,
        };
        let (grid, valid_move) = new_level(ctx, debug);
        
        Self {
            grid,
            select_icon: ctx.assets.get_sprite("bejeweled_select"),
            state: State::play(valid_move, START_MAX_SCORE),
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let grid = &mut self.grid;
        
        match &mut self.state {
            State::Play { current_piece, valid_move, score_board, accept_input, spawn_delay } => {
                systems::update_sprites(ctx);
                systems::update_current_piece_ref(ctx, current_piece);
                if *accept_input {
                    systems::handle_player_input(ctx, grid, current_piece, score_board);                 
                } 
                systems::move_entities(ctx);
                systems::accelerate_falling_pieces(ctx);
                systems::transition_swap_pieces_to_check(ctx, grid);
                if let Some(swapped_pairs) = systems::get_swapped_pairs(ctx) {
                    systems::check_swapped_pieces(&swapped_pairs, ctx, grid, score_board);
                    *valid_move = None;
                }
                systems::transition_swapback_pieces_to_idle(ctx, grid);
                systems::resize_pieces(ctx);
                systems::update_despawn_pieces(ctx);
                systems::transition_pieces_to_fall(ctx, grid);
                systems::update_falling_piece_move_targets(ctx, grid);
                systems::transition_fallen_pieces(ctx, grid);
                systems::check_fallen_pieces(ctx, grid, score_board);
                systems::remove_combined_pieces(ctx, grid);
                systems::spawn_new_top_row_pieces(ctx, grid, spawn_delay);
                systems::run_convert_timers(ctx);
                systems::convert_pieces(ctx);
                systems::_debug_piece(ctx, score_board);
                systems::activate_regular_pieces(ctx);
                systems::activate_bomb_pieces(ctx);
                systems::activate_star_pieces(ctx);
                systems::activate_adapt_piece(ctx, grid);
                systems::transition_pieces(ctx);
                systems::update_shoot_ray_positions(ctx);
                systems::run_shoot_ray_timers(ctx);
                systems::thin_rays(ctx);
                systems::remove_rays_spawn_activators(ctx);
                systems::run_activators(ctx, score_board);
                systems::despawn_activators(ctx);
                systems::grow_bomb_explosions(ctx);
                systems::transition_completed_bomb_explosions(ctx);
                systems::activate_exploded_pieces(ctx, score_board);
                systems::despawn_bomb_explosions(ctx);
                systems::update_missile_current_targets(ctx);
                systems::despawn_adapt_missiles(ctx);
                systems::update_missile_move_targets(ctx);
                systems::activate_missile_impacted_pieces(ctx, score_board);
                systems::despawn_score_text(ctx);
                systems::update_adapt_missile_emitter_timers(ctx);
                systems::update_bomb_particle_emitters(ctx);
                systems::despawn_pieces(ctx, grid);
                particle_systems::update_particles(ctx);
                ctx.particle_emitter.run_on(&mut ctx.world);
                score_board.decay_multiplier();
                match score_board.score_reached() {
                    true => {
                        *accept_input = false;
                        systems::deselect_current_piece(ctx, current_piece);
                        if systems::all_pieces_settled(ctx, grid) {
                            entities::spawn_text_bar(ctx, "Level Complete!");
                            self.state = State::LevelTransition(score_board.max());
                        }
                    },
                    false => if *accept_input && valid_move.is_none() {
                        match systems::get_valid_move(ctx, grid) {
                            Err(_) => (),
                            Ok(None) => match systems::special_pieces_present(ctx) {
                                true => systems::force_activate_special_pieces(ctx, score_board),
                                false => {
                                    entities::spawn_text_bar(ctx, "No More Moves!");
                                    self.state = State::GameOverTransition;                                    
                                },
                            },
                            Ok(valid) => *valid_move = valid,
                        }
                    },
                }
            },
            
            State::LevelTransition(prev_level_max) => {
                systems::grow_text_bar(ctx);
                systems::move_text_bar_text_to_center(ctx);
                systems::hold_text_bar_text(ctx);
                systems::move_text_bar_text_offscreen(ctx);
                systems::cover_screen_with_text_bar(ctx);
                if systems::text_bar_cleared(ctx) {
                    particle_systems::clear_particles(ctx);
                    let (new_grid, valid_move) = new_level(ctx, None);
                    *grid = new_grid;
                    self.state = State::play(valid_move, *prev_level_max * 1.1);
                }
            },
            
            State::GameOverTransition => {
                systems::grow_text_bar(ctx);
                systems::move_text_bar_text_to_center(ctx);
                systems::hold_text_bar_text(ctx);
                systems::move_text_bar_text_offscreen(ctx);
                systems::cover_screen_with_text_bar(ctx);
                if systems::text_bar_cleared(ctx) {
                    self.state = State::GameOver;
                }
            }
            
            State::GameOver => if is_key_pressed(KeyCode::Space) {
                return Some("Bejeweled");
            },
        }
        
        match &self.state {
            State::Play { score_board, .. } => {
                score_board.draw();
                systems::draw_sprites(ctx);
                systems::draw_select_icon(ctx, &self.select_icon);
                systems::draw_star_rays(ctx);
                systems::draw_bomb_explosions(ctx);
                systems::draw_score_text(ctx);
                particle_systems::draw_particles(ctx);
                // grid._debug_draw();                
            },
            
            State::LevelTransition(_) => {
                systems::draw_sprites(ctx);  
                systems::draw_text_bar(ctx);
                particle_systems::draw_particles(ctx);
            },
            
            State::GameOverTransition => {
                systems::draw_sprites(ctx);  
                systems::draw_text_bar(ctx);
                particle_systems::draw_particles(ctx);
            },
            
            State::GameOver => {
                TextBox::new().draw("Game Over!", SCREEN_RECT.center());
            },
        }
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

// Create an initial grid layout with no immediate Match3's.
// Start with a fully random board, then iterate through each piece on the grid.
// For any two matching pieces in a row to the left or above, set the current piece 
// to be any other piece_id so that a Match3 won't be formed
fn starting_grid(ctx: &mut Context) -> Grid<Entity> {
    let max_id = ctx.assets.get_sprite_names("bejeweled_pieces").len();
    let rnd_id = || gen_range(0, max_id);
    let rnd_except = |except: &[usize]| {
        let valid = (0..max_id).filter(|i| !except.contains(i)).collect::<Vec<_>>();
        valid[gen_range(0, valid.len())]
    };    
    let mut id_grid = Grid::from((0..GRID_SIZE).map(|_| rnd_id()));
    
    (0..GRID_SIZE)
        .map(|i| GridPosition::from(i))
        .map(|p| (p, p.left(), p.left().left(), p.above(), p.above().above()))
        .for_each(|(p, l_pos, ll_pos, u_pos, uu_pos)| {
            let (l_res, ll_res) = (id_grid.try_get(l_pos), id_grid.try_get(ll_pos));
            let (u_res, uu_res) = (id_grid.try_get(u_pos), id_grid.try_get(uu_pos));
            
            match (l_res, ll_res, u_res, uu_res) {
                (Ok(Some(l)), Ok(Some(ll)), Ok(Some(u)), Ok(Some(uu))) => {
                    match (l == ll, u == uu, l == u) {
                        (true, true, true) => id_grid.set(p, rnd_except(&[l])),
                        (true, true, false) => id_grid.set(p, rnd_except(&[l, u])),
                        (true, false, _) => id_grid.set(p, rnd_except(&[l])),
                        (false, true, _) => id_grid.set(p, rnd_except(&[u])),
                        _ => (),
                    }
                }
                (Ok(Some(l)), Ok(Some(ll)), ..) if l == ll => id_grid.set(p, rnd_except(&[l])),
                (.., Ok(Some(u)), Ok(Some(uu))) if u == uu => id_grid.set(p, rnd_except(&[u])),
                _ => (),
            }
        });
    
    let spawn_iter = (0..GRID_SIZE).map(|i| {
       let pos = GridPosition::from(i);
       let piece_id = id_grid.get(pos).unwrap();
       entities::spawn_piece(ctx, pos, Some(piece_id))
    });
    
    Grid::from(spawn_iter)
}

fn new_level(ctx: &mut Context, debug: Option<&[usize]>) -> (Grid<Entity>, Option<GridPosition>) {
    let special_pieces = systems::get_special_pieces(ctx);
    
    systems::despawn_all_pieces(ctx);
    
    let grid = match debug {
        Some(debug_grid) => Grid::from(
            debug_grid
                .iter()
                .enumerate()
                .map(|(i, &id)| entities::spawn_piece(ctx, i.into(), Some(id)))
        ),
        None => starting_grid(ctx),
    };
    
    systems::convert_random_pieces_to_specials(ctx, special_pieces);
    
    // Find an initial valid move. On rare occasion when none exist, turn a random piece 
    // into an Adapt piece to create a valid move
    let valid_move = match systems::get_valid_move_skip_checks(ctx, &grid) {
        None => {
            let rnd_pos = GridPosition::from(gen_range(0, GRID_SIZE));
            let selected_id = grid.get(rnd_pos).unwrap();
            let components = (SpecialPiece::adapt(None), ctx.assets.get_sprite("bejeweled_adapt"));
            ctx.world.insert(selected_id, components).unwrap();
            Some(rnd_pos)
        },
        valid => valid,
    };
    
    (grid, valid_move)
}