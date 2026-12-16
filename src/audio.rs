use macroquad::audio::{PlaySoundParams, Sound};

use crate::assets::Assets;

pub const SOUND_BYTES: &[&[u8]] = &[
    include_bytes!("../assets/sound/flappy_goal.wav"),
    include_bytes!("../assets/sound/flappy_hurt.wav"),
    include_bytes!("../assets/sound/flappy_jump.wav"),
    
    include_bytes!("../assets/sound/gui_no.wav"),
    include_bytes!("../assets/sound/gui_pause.wav"),
    include_bytes!("../assets/sound/gui_yes.wav"),

    include_bytes!("../assets/sound/pong_bounce_paddle.wav"),
    include_bytes!("../assets/sound/pong_bounce_wall.wav"),
    include_bytes!("../assets/sound/pong_goal.wav"),

    include_bytes!("../assets/sound/asteroids_boom.wav"),
    include_bytes!("../assets/sound/asteroids_laser.wav"),
    include_bytes!("../assets/sound/asteroids_one_up.wav"),
    include_bytes!("../assets/sound/asteroids_teleport.wav"),
    include_bytes!("../assets/sound/asteroids_ufo_big.wav"),
    include_bytes!("../assets/sound/asteroids_ufo_small.wav"),

    include_bytes!("../assets/sound/bejeweled_adapt_activate.wav"),
    include_bytes!("../assets/sound/bejeweled_bomb_explosion.wav"),
    include_bytes!("../assets/sound/bejeweled_bomb_shatter.wav"),
    include_bytes!("../assets/sound/bejeweled_match_3.wav"),
    include_bytes!("../assets/sound/bejeweled_match_adapt.wav"),
    include_bytes!("../assets/sound/bejeweled_match_bomb.wav"),
    include_bytes!("../assets/sound/bejeweled_match_star.wav"),
    include_bytes!("../assets/sound/bejeweled_piece_activate.wav"),
    include_bytes!("../assets/sound/bejeweled_piece_landing.wav"),
    include_bytes!("../assets/sound/bejeweled_select_piece.wav"),
    include_bytes!("../assets/sound/bejeweled_star_ray.wav"),
    include_bytes!("../assets/sound/bejeweled_swap_back.wav"),
    include_bytes!("../assets/sound/bejeweled_swap.wav"),

    include_bytes!("../assets/sound/breakout_ball_launch.wav"),
    include_bytes!("../assets/sound/breakout_ball_spawn.wav"),
    include_bytes!("../assets/sound/breakout_balloon_despawn.wav"),
    include_bytes!("../assets/sound/breakout_barrier_on.wav"),
    include_bytes!("../assets/sound/breakout_barrier_off.wav"),
    include_bytes!("../assets/sound/breakout_bomb_explode.wav"),
    include_bytes!("../assets/sound/breakout_bomb_tick.wav"),
    include_bytes!("../assets/sound/breakout_bounce_1.wav"),
    include_bytes!("../assets/sound/breakout_bounce_2.wav"),
    include_bytes!("../assets/sound/breakout_bounce_3.wav"),
    include_bytes!("../assets/sound/breakout_bounce_4.wav"),
    include_bytes!("../assets/sound/breakout_death.wav"),
    include_bytes!("../assets/sound/breakout_enemy_hit.wav"),
    include_bytes!("../assets/sound/breakout_expand.wav"),
    include_bytes!("../assets/sound/breakout_one_up.wav"),
    include_bytes!("../assets/sound/breakout_shrink.wav"),
    include_bytes!("../assets/sound/breakout_slow_down.wav"),
    include_bytes!("../assets/sound/breakout_speed_up.wav"),
    include_bytes!("../assets/sound/breakout_split.wav"),

    include_bytes!("../assets/sound/shmup_player_bullet.wav"),
    include_bytes!("../assets/sound/shmup_player_death.wav"),
    include_bytes!("../assets/sound/shmup_player_lazer.wav"),
    include_bytes!("../assets/sound/shmup_ship_explode_1.wav"),
    include_bytes!("../assets/sound/shmup_ship_explode_2.wav"),
    include_bytes!("../assets/sound/shmup_ship_explode_3.wav"),
];

pub enum SoundName {
    FlappyGoal,
    FlappyHurt,
    FlappyJump,

    GuiNo,
    GuiPause,
    GuiYes,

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
    BejeweledBombShatter,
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

    ShmupPlayerBullet,
    ShmupPlayerDeath,
    ShmupPlayerLazer,
    ShmupShipExplode1,
    ShmupShipExplode2,
    ShmupShipExplode3,
}

pub struct Audio {
    volume: f32,
    sounds: [Sound; SOUND_BYTES.len()],
    play_sound_queue: [bool; SOUND_BYTES.len()],
}

impl Audio {
    pub fn new(assets: &Assets) -> Self {
        Self {
            volume: 1.0,
            sounds: assets.get_sounds(),
            play_sound_queue: [false; SOUND_BYTES.len()],
        }
    }
    
    pub fn stop_sound(&mut self, name: SoundName) {
        if self.volume == 0.0 { return }
        let sound = &self.sounds[name as usize];
        macroquad::audio::stop_sound(sound);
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