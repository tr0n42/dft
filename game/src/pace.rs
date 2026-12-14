//! Frame pacing: the clock everything on the screen moves by steps in whole
//! refreshes of the screen.
//!
//! With vsync the screen shows a new frame every refresh (16.7 ms at 60 Hz),
//! however unevenly the processor gets them ready. Measured on the
//! processor, one frame can take 22 ms and the next 11; moved by those
//! times, drones, smoke and the camera jump forward in one shown frame and
//! barely move in the next, though the screen showed them 16.7 ms apart
//! (the performance critic's "uneven gaps", 11 Dec: every second had its 60
//! frames, yet 14 of them over 20 ms).
//!
//! So each frame the clock moves on by a whole number of refreshes: the real
//! time gone since the last frame, rounded to refreshes, never less than
//! one, with whatever rounding leaves over carried into the next frame, so
//! the clock never drifts from real time by more than about a refresh. A
//! freeze longer than eight refreshes is taken whole (as it was before).
//! Frames coming faster than the screen refreshes (vsync off, or a faster
//! screen than the monitor says) move by the real time, as before.
//!
//! This sets Bevy's `TimeUpdateStrategy`, so `Time<Real>` and `Time` are the
//! paced clock. The real time between frames, for the log's honest frame
//! figures, is `Pace::raw`. DFT_NOPACE=1 turns pacing off.

use bevy::prelude::*;
use bevy::time::{TimeSystems, TimeUpdateStrategy};
use bevy::window::{Monitor, PrimaryMonitor};
use std::time::{Duration, Instant};

pub struct PacePlugin;

impl Plugin for PacePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Pace {
            on: std::env::var_os("DFT_NOPACE").is_none(),
            period: 1.0 / 60.0,
            ..default()
        })
        .add_systems(First, pace.before(TimeSystems));
    }
}

/// The pacer's state, and this frame's two times.
#[derive(Resource, Default)]
pub struct Pace {
    on: bool,
    last: Option<Instant>,
    /// Real time and paced time since pacing (re)started.
    real: f64,
    shown: f64,
    /// The screen's refresh period, seconds.
    pub period: f64,
    /// Frames in a row that came well under a refresh.
    fast: u32,
    /// This frame's real time since the last frame, and the paced step.
    pub raw: f64,
    pub step: f64,
    /// Frames whose step differed from their real time by over a quarter
    /// refresh (counted for the log).
    pub evened: u64,
}

fn pace(mut p: ResMut<Pace>, mut strat: ResMut<TimeUpdateStrategy>, monitors: Query<&Monitor, With<PrimaryMonitor>>) {
    let now = Instant::now();
    if let Some(hz) = monitors.iter().next().and_then(|m| m.refresh_rate_millihertz) {
        if hz >= 20_000 {
            p.period = 1000.0 / hz as f64;
        }
    }
    let period = p.period;
    let raw = p.last.map_or(period, |l| (now - l).as_secs_f64());
    p.last = Some(now);
    p.raw = raw;
    // (A tape running: the screen's clock moves by the tape's frame, not by
    // the wall clock: tape.rs.)
    if let Some(step) = crate::tape::real_step() {
        p.step = step;
        *strat = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(step));
        return;
    }
    p.fast = if raw < 0.7 * period { p.fast + 1 } else { 0 };
    let step = if !p.on || p.fast > 10 {
        p.real = 0.0;
        p.shown = 0.0;
        raw
    } else {
        p.real += raw;
        let e = p.real - p.shown;
        if e > 8.0 * period {
            // (A freeze: take it whole and start again from here.)
            p.real = 0.0;
            p.shown = 0.0;
            e
        } else {
            let n = (e / period).round().clamp(1.0, 8.0);
            p.shown += n * period;
            n * period
        }
    };
    if (step - raw).abs() > 0.25 * period {
        p.evened += 1;
    }
    p.step = step;
    *strat = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(step));
}
