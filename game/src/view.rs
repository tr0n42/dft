//! The view: where the camera looks, in the body's own metres (f64), and
//! how many metres one screen pixel covers. Bevy's camera itself never
//! moves: everything is drawn relative to this, so positions stay exact at
//! any distance from the body's centre.
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Resource, Clone, Copy, Debug)]
pub struct View {
    /// The point at the middle of the window, metres from the body's centre (+y up).
    pub x: f64,
    pub y: f64,
    /// Metres per screen pixel.
    pub mpp: f64,
    /// The window's size in pixels.
    pub w: f64,
    pub h: f64,
}

impl View {
    /// Screen pixel offset from the window's middle (+y up) of world point (x, y).
    pub fn to_screen(&self, x: f64, y: f64) -> Vec2 {
        Vec2::new(((x - self.x) / self.mpp) as f32, ((y - self.y) / self.mpp) as f32)
    }

    /// The world rectangle in view: (left, bottom, right, top).
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        let (hw, hh) = (self.w * 0.5 * self.mpp, self.h * 0.5 * self.mpp);
        (self.x - hw, self.y - hh, self.x + hw, self.y + hh)
    }

    /// Fit the whole body (and its atmosphere) in the window.
    pub fn fit(&mut self, p: &dft_sim::planet::Planet) {
        let span = 2.0 * (p.max_radius + p.spec.atmosphere_m) * 1.06;
        self.x = 0.0;
        self.y = 0.0;
        self.mpp = span / self.w.min(self.h).max(1.0);
    }
}

/// The wheel's zoom, glided to rather than jumped to (Benjamin: smoothing
/// covers the switch between the swarm worked as a count far off and
/// flown drone by drone close up), and where the view is heading, for the
/// simulation to get ready there first (see `Heading`).
#[derive(Resource, Default)]
pub struct Glide {
    /// The zoom wanted (m per pixel), and the world point held still under
    /// the cursor while getting there, with its offset from the window's
    /// middle (pixels, +y up).
    pub to: Option<(f64, (f64, f64), (f64, f64))>,
    /// The view's own speed lately (m per second), from drags and keys.
    vel: (f64, f64),
    last: Option<(f64, f64, f64)>,
}

/// Fastest the wheel's zoom goes: this factor per second (a whole body to
/// close up in a few seconds), and how quickly it closes on what's wanted.
const ZOOM_PER_S: f64 = 4.0;
const ZOOM_EASE: f64 = 8.0;

/// Where the view will be shortly: where a zoom under way ends, and where
/// a pan carries it in a second (the world rectangle, and the zoom).
#[derive(Resource, Default, Clone, Copy)]
pub struct Heading(pub Option<((f64, f64, f64, f64), f64)>);

/// How far from the body's middle the view's middle may go (m): out past its air and past the
/// mother swarm and the ships over it, with room (Benjamin, 21 Dec: "implement a boundary
/// scrolling away from the planet").
pub fn bound_r(max_radius: f64, atmosphere_m: f64, swarm: &crate::swarmview::Shape) -> f64 {
    let swarm_top = if swarm.exists() { swarm.alt + 6.0 * swarm.h + 250.0 } else { 0.0 };
    (max_radius + atmosphere_m).max(swarm_top) + 400.0
}

/// Where things coming from orbit start (m from the body's middle): beyond anything the view can
/// show from anywhere inside `bound_r` at its widest zoom (Benjamin, 21 Dec: "ensure that all
/// orbital entities spawn offscreen and enter view"). `w`, `h`: the window (px).
pub fn spawn_r(max_radius: f64, atmosphere_m: f64, swarm: &crate::swarmview::Shape, w: f64, h: f64) -> f64 {
    // (The widest zoom: the controls' own bound, `controls`.)
    let max_mpp = 4.0 * (max_radius + atmosphere_m) / w.min(h).max(1.0);
    bound_r(max_radius, atmosphere_m, swarm) + max_mpp * w.hypot(h) * 0.5 + 300.0
}

/// The view's middle kept within `bound_r` of the body's (after the player's controls and the
/// action camera have moved it).
pub fn keep_in_bounds(mut view: ResMut<View>, body: Res<crate::Body>, swarm: Res<crate::swarmview::SwarmNow>) {
    let b = bound_r(body.0.max_radius, body.0.spec.atmosphere_m, &swarm.0);
    let r = view.x.hypot(view.y);
    if r > b {
        let k = b / r;
        view.x *= k;
        view.y *= k;
    }
}

pub struct ViewPlugin;

/// The player's camera controls run in this set (the director runs after).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Controls;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(View { x: 0.0, y: 0.0, mpp: 1.0, w: 1.0, h: 1.0 }).init_resource::<Glide>().init_resource::<Heading>().add_systems(Startup, start_view).add_systems(PreUpdate, (track_window, controls.run_if(not(bevy_egui::input::egui_wants_any_pointer_input)), pan).chain().in_set(Controls));
    }
}

fn start_view(mut view: ResMut<View>, body: Res<crate::Body>, o: Res<crate::Options>, windows: Query<&Window, With<PrimaryWindow>>) {
    if let Ok(w) = windows.single() {
        view.w = w.width() as f64;
        view.h = w.height() as f64;
    }
    match o.view {
        Some((x, y, mpp)) => {
            view.x = x;
            view.y = y;
            view.mpp = mpp;
        }
        None => view.fit(&body.0),
    }
    // (DFT_VIEW_TOP=<m a pixel>: start over the top of the map, on its
    // ground, where the test planet's swarm comes in: units stand upright.)
    if let Some(mpp) = std::env::var("DFT_VIEW_TOP").ok().and_then(|v| v.parse::<f64>().ok()).filter(|&m| m > 0.01) {
        view.x = 0.0;
        view.y = body.0.surface_radius(0.0, 1.0) + 60.0;
        view.mpp = mpp;
    }
}

/// --pan: the view swung side to side along the ground round --view's
/// point, `amp` m each way, once every `period` s (on the paced clock).
fn pan(o: Res<crate::Options>, fleet: Res<crate::drones::Fleet>, mut view: ResMut<View>) {
    let (Some((amp, period)), Some((x, y, _))) = (o.pan, o.view) else { return };
    let r = x.hypot(y).max(1.0);
    // (DFT_PAN_RADIAL: up and down, toward the ground and away, instead of along it.)
    let side = if std::env::var_os("DFT_PAN_RADIAL").is_some() { (x / r, y / r) } else { (-y / r, x / r) };
    // (On the game's clock, so a taped run swings the same way every time.)
    let s = amp * (std::f64::consts::TAU * fleet.clock / period).sin();
    view.x = x + side.0 * s;
    view.y = y + side.1 * s;
}

fn track_window(mut view: ResMut<View>, windows: Query<&Window, With<PrimaryWindow>>) {
    if let Ok(w) = windows.single() {
        view.w = w.width() as f64;
        view.h = w.height() as f64;
    }
}

/// Either mouse button (or the arrow keys / WASD) drags the view; the wheel
/// (or Page Up / Page Down) zooms toward the cursor. Any of them takes the
/// camera from the director, if it's on (C toggles it). Middle click or Home
/// hands it back (Home fits the whole body when there's no director).
#[allow(clippy::too_many_arguments)]
fn controls(
    mut glide: ResMut<Glide>,
    mut heading: ResMut<Heading>,
    mut cam: ResMut<crate::camera::Camera>,
    time: Res<Time<Real>>,
    mut view: ResMut<View>,
    body: Res<crate::Body>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let now = time.elapsed_secs_f64();
    // C: the action cam on or off.
    if keys.just_pressed(KeyCode::KeyC) && cam.can_direct {
        cam.director = !cam.director;
        cam.resume();
        glide.to = None;
    }
    // Pan with the keyboard (arrows or WASD), a screen's width in about 1.5 s.
    let dt = time.delta_secs_f64().min(0.1);
    let (mut kx, mut ky) = (0.0, 0.0);
    if keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) {
        kx -= 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) {
        kx += 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        ky += 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
        ky -= 1.0;
    }
    if kx != 0.0 || ky != 0.0 {
        cam.manual(now);
        cam.follow = None;
        cam.on_acc = false;
        let speed = view.w.max(view.h) * view.mpp / 1.5;
        view.x += kx * speed * dt;
        view.y += ky * speed * dt;
    }
    if keys.just_pressed(KeyCode::Home) || buttons.just_pressed(MouseButton::Middle) {
        glide.to = None;
        cam.follow = None;
        if cam.director {
            cam.resume();
        } else {
            view.fit(&body.0);
        }
    }
    if (buttons.pressed(MouseButton::Right) || buttons.pressed(MouseButton::Left)) && motion.delta != Vec2::ZERO {
        cam.manual(now);
        cam.follow = None;
        cam.on_acc = false;
        let (dx, dy) = (-(motion.delta.x as f64) * view.mpp, motion.delta.y as f64 * view.mpp);
        view.x += dx;
        view.y += dy;
        // (A zoom under way keeps its point under the cursor as it drags.)
        if let Some((_, w, _)) = &mut glide.to {
            w.0 += dx;
            w.1 += dy;
        }
    }
    let mut notches = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y as f64,
        MouseScrollUnit::Pixel => scroll.delta.y as f64 / 40.0,
    };
    if keys.just_pressed(KeyCode::PageUp) {
        notches += 2.0;
    }
    if keys.just_pressed(KeyCode::PageDown) {
        notches -= 2.0;
    }
    if notches != 0.0 {
        cam.manual(now);
        let f = 0.8f64.powf(notches);
        // Bounds: a block 64 pixels across at most; as far out as the zoom
        // limit allows (twice the whole body at most).
        let max_mpp = (4.0 * (body.0.max_radius + body.0.spec.atmosphere_m) / view.w.min(view.h).max(1.0)).min(cam.max_mpp.max(view.mpp.min(1.0)));
        let from = glide.to.map_or(view.mpp, |g| g.0);
        let new = (from * f).clamp(1.0 / 64.0, max_mpp.max(1.0 / 64.0));
        // The point under the cursor stays still as the zoom glides there.
        // (Following a unit: about the unit, in the middle.)
        let off = if cam.follow.is_some() { None } else { windows.single().ok().and_then(|w| w.cursor_position()) }.map_or((0.0, 0.0), |c| (c.x as f64 - view.w / 2.0, view.h / 2.0 - c.y as f64));
        let at = (view.x + off.0 * view.mpp, view.y + off.1 * view.mpp);
        glide.to = Some((new, at, off));
    }
    // The zoom, a little nearer what's wanted each frame (no faster than
    // ZOOM_PER_S), the cursor's point held still.
    if let Some((want, at, off)) = glide.to {
        let gap = (want / view.mpp).ln();
        let step = (gap * (1.0 - (-ZOOM_EASE * dt).exp())).clamp(-ZOOM_PER_S.ln() * dt, ZOOM_PER_S.ln() * dt);
        let done = gap.abs() < 1e-3;
        view.mpp = if done { want } else { view.mpp * step.exp() };
        view.x = at.0 - off.0 * view.mpp;
        view.y = at.1 - off.1 * view.mpp;
        if done {
            glide.to = None;
        }
    }
    // Where the view is heading: the zoom's end, and a second on at the
    // speed it has been moving.
    let (x, y) = (view.x, view.y);
    let screen = view.w.max(view.h) * view.mpp;
    if dt > 0.0 {
        if let Some((lx, ly, lm)) = glide.last {
            // (A jump, a screen or more in one frame or a big change of
            // zoom, is a cut to somewhere else, not a movement.)
            if (x - lx).hypot(y - ly) > screen || (view.mpp / lm.max(1e-9)).ln().abs() > 0.7 {
                glide.vel = (0.0, 0.0);
            } else {
                let k = 1.0 - (-dt / 0.25f64).exp();
                glide.vel.0 += ((x - lx) / dt - glide.vel.0) * k;
                glide.vel.1 += ((y - ly) / dt - glide.vel.1) * k;
            }
        }
    }
    glide.last = Some((x, y, view.mpp));
    // (A second on, but never more than a screen ahead.)
    let (vx, vy) = glide.vel;
    let sp = vx.hypot(vy);
    let f = if sp > screen { screen / sp } else { 1.0 };
    let (mut hx, mut hy, mut hm) = (x + vx * f, y + vy * f, view.mpp);
    if let Some((want, at, off)) = glide.to {
        hm = want;
        hx = at.0 - off.0 * want;
        hy = at.1 - off.1 * want;
    }
    let (hw, hh) = (view.w * 0.5 * hm, view.h * 0.5 * hm);
    heading.0 = Some(((hx - hw, hy - hh, hx + hw, hy + hh), hm));
}

impl From<&View> for crate::machines::Screen {
    fn from(v: &View) -> Self {
        crate::machines::Screen { mpp: v.mpp, w: v.w as f32, h: v.h as f32 }
    }
}
