mod consts;
mod grid;
mod components;
mod entities;
mod systems;
mod match_3;
mod scoreboard;
mod hint;

use macroquad::{
    input::{KeyCode, is_key_pressed}, 
    math::vec2,
    rand::gen_range,
};
use hecs::Entity;
use crate::{
    Context, 
    SCREEN_RECT, 
    gui::components::UiSimpleButtonType,
    draw::{ Sprite, TextBox, draw_buffer::Text }, 
    particles::systems as particle_systems, 
    utils::Timer,
};
use consts::*;
use systems::*;
use grid::{ Grid, GridPosition };
use components::SpecialPiece;
use scoreboard::ScoreBoard;
use hint::Hint;

enum State {
    Title,
    DropPieces,
    Play {
        current_piece: Option<(Entity, GridPosition)>,
        hint: Hint,
        accept_input: bool,
        spawn_delay: [Timer; GRID_W as usize],
    },
    LevelTransition,
    GameOverTransition,
    GameOver { 
        levels_completed: Text,
        score: Text,
    },
}

impl State {
    fn play(valid_move: Option<GridPosition>) -> Self {
        Self::Play {
            current_piece: None,
            hint: Hint::new(valid_move),
            accept_input: true,
            spawn_delay: [Timer::new(PIECE_SPAWN_DELAY_DURATION, false); GRID_W as usize],
        }
    }
}

pub struct Bejeweled {
    grid: Grid<Entity>,
    select_icon: Sprite,
    scoreboard: ScoreBoard,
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

        entities::spawn_default_title_screen_entities(ctx, "Bejeweled", "instructions_bejeweled");
        
        Self {
            grid: new_level(ctx, debug),
            select_icon: ctx.assets.get_sprite("bejeweled_select"),
            scoreboard: ScoreBoard::new(START_MAX_SCORE),
            state: State::Title,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let Self { grid, scoreboard, .. } = self;
        
        match &mut self.state {
            State::Title => {
                press_ui_buttons(&mut ctx.world);                
                scroll_instruction_source_rects(&mut ctx.world);
                
                match handle_title_screen_button_press(ctx) {
                    Some(UiSimpleButtonType::Back) => return Some("MainMenu"),
                    Some(UiSimpleButtonType::Play) => {
                        despawn_all_non_piece_entities(ctx);  
                        self.state = State::DropPieces;
                    },
                    None => (),
                }
            },

            State::DropPieces => {
                drop_pieces(ctx);
                update_sprites(ctx);
                update_adapt_missile_emitter_timers(ctx);
                update_bomb_particle_emitters(ctx);
                particle_systems::update_particles(ctx);
                ctx.particle_emitter.run_on(&mut ctx.world);

                if has_dropping_pieces(ctx) == false {
                    self.state = State::play(get_or_make_valid_move(ctx, grid));
                }
            },

            State::Play { current_piece, hint, accept_input, spawn_delay } => {
                update_sprites(ctx);
                update_current_piece_ref(ctx, current_piece);
                if *accept_input {
                    handle_player_input(ctx, grid, current_piece, scoreboard);                 
                } 
                move_entities(ctx);
                accelerate_falling_pieces(ctx);
                transition_swap_pieces_to_check(ctx, grid);
                if let Some(swapped_pairs) = get_swapped_pairs(ctx) {
                    check_swapped_pieces(&swapped_pairs, ctx, grid, scoreboard);
                    hint.valid_move = None;
                }
                transition_swapback_pieces_to_idle(ctx, grid);
                resize_pieces(ctx);
                update_despawn_pieces(ctx, grid);
                transition_pieces_to_fall(ctx, grid);
                update_falling_piece_move_targets(ctx, grid);
                transition_fallen_pieces(ctx, grid);
                check_fallen_pieces(ctx, grid, scoreboard);
                remove_combined_pieces(ctx, grid);
                spawn_new_top_row_pieces(ctx, grid, spawn_delay);
                run_convert_timers(ctx);
                convert_pieces(ctx);
                _debug_piece(ctx, scoreboard);
                activate_regular_pieces(ctx);
                activate_bomb_pieces(ctx, scoreboard);
                activate_star_pieces(ctx);
                activate_adapt_piece(ctx, grid);
                transition_pieces(ctx);
                update_shoot_ray_positions(ctx);
                run_shoot_ray_timers(ctx);
                thin_rays(ctx);
                remove_rays_spawn_activators(ctx);
                run_activators(ctx, scoreboard);
                despawn_activators(ctx);
                update_missile_current_targets(ctx);
                despawn_adapt_missiles(ctx);
                update_missile_move_targets(ctx);
                activate_missile_impacted_pieces(ctx, scoreboard);
                despawn_score_text(ctx);
                update_adapt_missile_emitter_timers(ctx);
                update_bomb_particle_emitters(ctx);
                particle_systems::update_particles(ctx);
                ctx.particle_emitter.run_on(&mut ctx.world);
                scoreboard.decay_multiplier();
                hint.update();

                match scoreboard.is_score_reached() {
                    true => {
                        *accept_input = false;
                        deselect_current_piece(ctx, current_piece);
                        if all_pieces_settled(ctx, grid) && no_more_score_text(ctx) {
                            entities::spawn_text_bar(ctx, "Level Complete!");
                            self.state = State::LevelTransition;
                        }
                    },
                    false => if *accept_input && hint.valid_move.is_none() {
                        match get_valid_move(ctx, grid) {
                            Err(_) => (),
                            Ok(None) => match special_pieces_present(ctx) {
                                true => force_activate_special_pieces(ctx, scoreboard),
                                false => {
                                    entities::spawn_text_bar(ctx, "No More Moves!");
                                    self.state = State::GameOverTransition;                                    
                                },
                            },
                            Ok(valid) => hint.valid_move = valid,
                        }
                    },
                }
            },
            
            State::LevelTransition => {
                grow_text_bar(ctx);
                move_text_bar_text_to_center(ctx);
                hold_text_bar_text(ctx);
                move_text_bar_text_offscreen(ctx);
                cover_screen_with_text_bar(ctx);
                if text_bar_cleared(ctx) {
                    particle_systems::clear_particles(ctx);
                    let new_grid = new_level(ctx, None);
                    *grid = new_grid;
                    scoreboard.next_level();
                    self.state = State::DropPieces;
                }
            },
            
            State::GameOverTransition => {
                grow_text_bar(ctx);
                move_text_bar_text_to_center(ctx);
                hold_text_bar_text(ctx);
                move_text_bar_text_offscreen(ctx);
                cover_screen_with_text_bar(ctx);
                if text_bar_cleared(ctx) {
                    let levels_completed = Text::string(
                        format!("Levels Completed: {}", scoreboard.levels_completed)
                    );
                    let score = scoreboard.score_text.clone();
                    self.state = State::GameOver { levels_completed, score };
                }
            }
            
            State::GameOver {..} => if is_key_pressed(KeyCode::Space) {
                return Some("Bejeweled");
            },
        }
        
        match &self.state {
            State::Title => {
                let Context { world, draw, .. } = ctx;
                systems::draw_ui_rects(world, draw);
                systems::draw_ui_text(world, draw);
                systems::highlight_mouseover_ui_rect(world, draw);
                systems::draw_sprites(ctx);
            },

            State::Play { hint, .. } => {
                scoreboard.draw(ctx);
                draw_sprites(ctx);
                draw_select_icon(ctx, &self.select_icon);
                draw_star_rays(ctx);
                draw_score_text(ctx);
                particle_systems::draw_particles(ctx);
                // grid._debug_draw(ctx);        
                hint.draw(ctx);     
            },
            
            State::DropPieces
            | State::LevelTransition 
            | State::GameOverTransition {..} => {
                draw_sprites(ctx);  
                draw_text_bar(ctx);
                particle_systems::draw_particles(ctx);
            },
            
            State::GameOver { levels_completed, score } => {
                let x = SCREEN_RECT.center().x;
                let h = SCREEN_RECT.h;
                ctx.draw.text(&TextBox::new(), &Text::Str("Game Over!"), vec2(x, h * 0.4));
                ctx.draw.text(&TextBox::new(), levels_completed, vec2(x, h * 0.5));
                ctx.draw.text(&TextBox::new(), score, vec2(x, h * 0.6));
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

fn new_level(ctx: &mut Context, debug: Option<&[usize]>) -> Grid<Entity> {
    let special_pieces = get_special_pieces(ctx);
    
    despawn_all_pieces(ctx);
    
    let grid = match debug {
        Some(debug_grid) => Grid::from(
            debug_grid
                .iter()
                .enumerate()
                .map(|(i, &id)| entities::spawn_piece(ctx, i.into(), Some(id)))
        ),
        None => starting_grid(ctx),
    };
    
    convert_random_pieces_to_specials(ctx, special_pieces);
    raise_pieces_for_drop_state(ctx);
    
    grid
}

// Find an initial valid move. On rare occasion when none exist, turn a random piece 
// into an Adapt piece to create a valid move
fn get_or_make_valid_move(ctx: &mut Context, grid: &Grid<Entity>) -> Option<GridPosition> {
    get_valid_move_skip_checks(ctx, grid).or_else(|| {
        let rnd_pos = GridPosition::from(gen_range(0, GRID_SIZE));
        let selected_id = grid.get(rnd_pos).unwrap();
        let components = (SpecialPiece::adapt(None), ctx.assets.get_sprite("bejeweled_adapt"));
        ctx.world.insert(selected_id, components).unwrap();
        Some(rnd_pos)
    })
}