use macroquad::audio::{PlaySoundParams, Sound};

use crate::assets::Assets;

pub const SOUND_FILENAMES: &[&'static str] = &[
    "flappy_goal",
    "flappy_hurt",
    "flappy_jump",

    "pong_bounce_paddle",
    "pong_bounce_wall",
    "pong_goal",

    "asteroids_boom",
    "asteroids_laser",
    "asteroids_one_up",
    "asteroids_teleport",
    "asteroids_ufo_big",
    "asteroids_ufo_small",

    "bejeweled_adapt_activate",
    "bejeweled_bomb_explosion",
    "bejeweled_match_3",
    "bejeweled_match_adapt",
    "bejeweled_match_bomb",
    "bejeweled_match_star",
    "bejeweled_piece_activate",
    "bejeweled_piece_landing",
    "bejeweled_select_piece",
    "bejeweled_star_ray",
    "bejeweled_swap_back",
    "bejeweled_swap",

    "breakout_ball_launch",
    "breakout_ball_spawn",
    "breakout_balloon_despawn",
    "breakout_barrier_on",
    "breakout_barrier_off",
    "breakout_bomb_explode",
    "breakout_bomb_tick",
    "breakout_bounce_1",
    "breakout_bounce_2",
    "breakout_bounce_3",
    "breakout_bounce_4",
    "breakout_death",
    "breakout_enemy_hit",
    "breakout_expand",
    "breakout_one_up",
    "breakout_shrink",
    "breakout_slow_down",
    "breakout_speed_up",
    "breakout_split",

    "shmup_fire_player_bullet",
    "shmup_fire_player_lazer",
    "shmup_player_death",
    "shmup_ship_explode",
];

pub enum SoundName {
    FlappyGoal,
    FlappyHurt,
    FlappyJump,

    PongBouncePaddle,
    PongBounceWall,
    PongGoal,

    AsteroidsBoom,
    AsteroidsLaser,
    AsteroidsOneUp,
    AsteroidsTeleport,
    AsteroidsSaucerLarge,
    AsteroidsSaucerSmall,

    BejeweledAdaptActivate,
    BejeweledBombExplosion,
    BejeweledMatch3,
    BejeweledMatchAdapt,
    BejeweledMatchBomb,
    BejeweledMatchStar,
    BejeweledPieceActivate,
    BejeweledPieceLanding,
    BejeweledSelectPiece,
    BejeweledStarRay,
    BejeweledSwapBack,
    BejeweledSwap,

    BreakoutBallLaunch,
    BreakoutBallSpawn,
    BreakoutBalloonDespawn,
    BreakoutBarrierOn,
    BreakoutBarrierOff,
    BreakoutBombExplode,
    BreakoutBombTick,
    BreakoutBounce1,
    BreakoutBounce2,
    BreakoutBounce3,
    BreakoutBounce4,
    BreakoutDeath,
    BreakoutEnemyHit,
    BreakoutExpand,
    BreakoutOneUp,
    BreakoutShrink,
    BreakoutSlowDown,
    BreakoutSpeedUp,
    BreakoutSplit,

    ShmupFirePlayerBullet,
    ShmupFirePlayerLazer,
    ShmupPlayerDeath,
    ShmupShipExplode,
}

pub struct Audio {
    volume: f32,
    sounds: Vec<Sound>,
    play_sound_queue: [bool; SOUND_FILENAMES.len()],
}

impl Audio {
    pub fn new(assets: &Assets) -> Self {
        Self {
            volume: 1.0,
            sounds: assets.get_sounds().to_vec(),
            play_sound_queue: [false; SOUND_FILENAMES.len()],
        }
    }

    /// Queues a sound. Sound will play when flush() is called
    pub fn play_sound(&mut self, name: SoundName) {
        if self.volume == 0.0 { return }
        self.play_sound_queue[name as usize] = true;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    /// Flushes and plays all audio from queue. Will stop the sound before playing to  
    /// prevent multiple instances of the same sound overlapping.
    pub fn flush(&mut self) {
        self.play_sound_queue.iter_mut().enumerate().for_each(|(i, will_play)| if *will_play {
            *will_play = false;
            let sound = &self.sounds[i];
            let params = PlaySoundParams { looped: false, volume: self.volume };
            macroquad::audio::stop_sound(sound);
            macroquad::audio::play_sound(sound, params);
        })
    }
}