//! The smoke module on the drawing thread: its compute pipelines (one per
//! pass of shaders/smoke.wgsl), and each frame's steps recorded and handed
//! to the graphics card before the frame is drawn, so the drawing reads the
//! step's fields.
use super::{GridFrame, FRAMES, MG_COARSEST, N, REMAPPED, REMAP_SHADER, SLOTS, SLOT_SOLID, STEP_SHADER};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{storage_buffer_read_only_sized, storage_buffer_sized, uniform_buffer_sized};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use std::collections::HashMap;
use std::num::NonZeroU64;
use wgpu::{ComputePassTimestampWrites, Features, QuerySet, QuerySetDescriptor, QueryType};

/// The passes, by their entry points in shaders/smoke.wgsl.
const ENTRIES: [&str; 22] = ["calm", "forces", "adv_fwd", "adv_back", "adv_fix", "curl", "confine", "divergence", "relax", "residual", "coarsen", "prolong", "project", "carry", "carry_done", "grain", "grain_done", "light", "bottom", "facediv", "activity", "coarse_map"];
/// Levels this size and under are solved by `bottom` in one dispatch.
const BOTTOM_FROM: u32 = 64;
/// A pass's parameters (shaders/smoke.wgsl's `P`): 36 words, each block
/// at a 256-byte step for the dynamic offset.
const PARAM_BYTES: u64 = 256;
const BLOCK: u64 = 256;

pub(super) fn build(app: &mut App) {
    let Some(ra) = app.get_sub_app_mut(RenderApp) else { return };
    ra.add_systems(RenderStartup, init).add_systems(Render, run.in_set(RenderSystems::Render).before(bevy::render::renderer::render_system));
}

#[derive(Resource)]
struct Pipes {
    layout: BindGroupLayoutDescriptor,
    ids: HashMap<&'static str, CachedComputePipelineId>,
    /// The copy of one grid's air into the grid taking over from it.
    remap_layout: BindGroupLayoutDescriptor,
    remap: CachedComputePipelineId,
}

fn init(mut commands: Commands, cache: Res<PipelineCache>) {
    let layout = BindGroupLayoutDescriptor::new(
        "smoke",
        &BindGroupLayoutEntries::sequential(ShaderStages::COMPUTE, (uniform_buffer_sized(true, NonZeroU64::new(PARAM_BYTES)), storage_buffer_sized(false, None), storage_buffer_read_only_sized(false, None))),
    );
    let mut ids = HashMap::new();
    for name in ENTRIES {
        let id = cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some(format!("smoke {name}").into()),
            layout: vec![layout.clone()],
            shader: STEP_SHADER,
            entry_point: Some(name.into()),
            ..default()
        });
        ids.insert(name, id);
    }
    let remap_layout = BindGroupLayoutDescriptor::new(
        "smoke remap",
        &BindGroupLayoutEntries::sequential(ShaderStages::COMPUTE, (uniform_buffer_sized(false, NonZeroU64::new(32)), storage_buffer_read_only_sized(false, None), storage_buffer_sized(false, None))),
    );
    let remap = cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("smoke remap".into()),
        layout: vec![remap_layout.clone()],
        shader: REMAP_SHADER,
        entry_point: Some("remap".into()),
        ..default()
    });
    commands.insert_resource(Pipes { layout, ids, remap_layout, remap });
}

/// One pass's parameters, as the shader's `P` lays them out.
#[derive(Clone, Copy, Default)]
struct Params {
    n: u32,
    ln: u32,
    off_p: u32,
    off_rhs: u32,
    off_res: u32,
    off_pc: u32,
    off_rhsc: u32,
    color: u32,
    nsrc: u32,
    flags: u32,
    off_sol: u32,
    off_solc: u32,
    h: f32,
    lh: f32,
    dt: f32,
    g: f32,
    ox: f32,
    oy: f32,
    time: f32,
    tune: [f32; 6],
    expand_k: f32,
    surf_r: f32,
    entrain: f32,
    npulse: f32,
    r0: f32,
    life: f32,
    front_b: f32,
    edge: f32,
    fines: f32,
    quiet: [f32; 4],
    /// The multigrid's coarse correction's share, and how it is handed back (0 each cell's
    /// coarse cell's, 1 bilinear).
    mg_damp: f32,
    mg_mode: f32,
    /// The box this pass works in, in its level's cells (corner, size; size 0 the whole level).
    rx: u32,
    ry: u32,
    rw: u32,
    rh: u32,
    wind: f32,
    stir: f32,
    settle_from: f32,
    settle_s: f32,
}

impl Params {
    /// Its box at multigrid level `k` (the level 0 box `b`, halved k times).
    fn boxed(mut self, b: [u32; 4], k: u32) -> Self {
        self.rx = b[0] >> k;
        self.ry = b[1] >> k;
        self.rw = b[2] >> k;
        self.rh = b[3] >> k;
        self
    }
}

/// The workgroups a pass is dispatched over: its box's, or the whole of its `cells`. (`coarsen`
/// and `calm` always the whole level: they clear what lies outside the box.)
fn groups_for(name: &str, p: &Params, cells: u32) -> (u32, u32) {
    // (`coarsen` always over the whole level, clearing what lies outside the box: boxed between
    // the box's changes, it saved next to nothing and the smoke broke into blocks (18 Dec).)
    if p.rw > 0 && name != "calm" && name != "coarsen" {
        (p.rw.div_ceil(8), p.rh.div_ceil(8))
    } else {
        let g = cells.div_ceil(8);
        (g, g)
    }
}

impl Params {
    fn bytes(&self, out: &mut Vec<u8>) {
        let start = out.len();
        for v in [self.n, self.ln, self.off_p, self.off_rhs, self.off_res, self.off_pc, self.off_rhsc, self.color, self.nsrc, self.flags, self.off_sol, self.off_solc] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in [self.h, self.lh, self.dt, self.g, self.ox, self.oy, self.time] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in self.tune {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.expand_k.to_le_bytes());
        out.extend_from_slice(&self.mg_damp.to_le_bytes());
        out.extend_from_slice(&self.surf_r.to_le_bytes());
        out.extend_from_slice(&self.entrain.to_le_bytes());
        out.extend_from_slice(&self.npulse.to_le_bytes());
        out.extend_from_slice(&self.r0.to_le_bytes());
        out.extend_from_slice(&self.life.to_le_bytes());
        out.extend_from_slice(&self.front_b.to_le_bytes());
        out.extend_from_slice(&self.edge.to_le_bytes());
        out.extend_from_slice(&self.fines.to_le_bytes());
        for v in self.quiet {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.mg_mode.to_le_bytes());
        for v in [self.rx, self.ry, self.rw, self.rh] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.wind.to_le_bytes());
        out.extend_from_slice(&self.stir.to_le_bytes());
        out.extend_from_slice(&self.settle_from.to_le_bytes());
        out.extend_from_slice(&self.settle_s.to_le_bytes());
        out.resize(start + BLOCK as usize, 0);
    }
}

/// A coarse copy on its way back from the card.
struct Read {
    id: AssetId<bevy::render::storage::ShaderBuffer>,
    corner: (f64, f64),
    h: f64,
    buf: Buffer,
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

static READS: std::sync::Mutex<Vec<Read>> = std::sync::Mutex::new(Vec::new());

/// The multigrid's levels: cells across, and where each level's pressure,
/// right side, residual and ground mask start in the buffer (floats).
fn levels() -> Vec<(u32, u32, u32, u32, u32)> {
    let mut v = Vec::new();
    let mut at = SLOTS * N * N;
    let mut l = N;
    while l >= MG_COARSEST {
        let size = l * l;
        v.push((l, at, at + size, at + 2 * size, at + 3 * size));
        at += 4 * size;
        l /= 2;
    }
    v
}

fn run(device: Res<RenderDevice>, queue: Res<RenderQueue>, cache: Res<PipelineCache>, pipes: Option<Res<Pipes>>, buffers: Res<RenderAssets<GpuShaderBuffer>>) {
    // (Nothing is taken until every pipeline is ready: taken first, the
    // smoke's first frames were thrown away while its shaders compiled.)
    let Some(pipes) = pipes else { return };
    let mut pipe = HashMap::new();
    for (name, id) in &pipes.ids {
        let Some(p) = cache.get_compute_pipeline(*id) else {
            if dft_sim::flag!("DFT_SMOKEDBG") {
                eprintln!("SMOKEDBG pipeline {name} not ready: {:?}", cache.get_compute_pipeline_state(*id));
            }
            return;
        };
        pipe.insert(*name, p);
    }
    let frames = std::mem::take(&mut *FRAMES.lock().unwrap_or_else(|e| e.into_inner()));
    if frames.is_empty() {
        return;
    }
    // (A grid whose buffer is not on the card yet waits its turn, at the
    // head of the line, in place of being dropped.)
    let (frames, not_ready): (Vec<GridFrame>, Vec<GridFrame>) = frames.into_iter().partition(|fr| buffers.get(fr.buffer).is_some());
    if !not_ready.is_empty() {
        let mut q = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
        let newer = std::mem::take(&mut *q);
        *q = not_ready;
        q.extend(newer);
    }
    let layout = cache.get_bind_group_layout(&pipes.layout);
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("smoke") });
    let mut timing = (dft_sim::flag!("DFT_SMOKETIME") && device.features().contains(Features::TIMESTAMP_QUERY)).then(|| Timing::new(&device, 512));
    let vcycles = crate::tune::screen("smoke_vcycles", 1.0).round().max(1.0) as usize;
    let mut last_buffer: Option<Buffer> = None;
    // The coarse copies read back (smoke::MAPS): finished ones taken in, a
    // new one asked for of each grid with none on its way, every few
    // frames; never waited for.
    let _ = device.poll(PollType::Poll);
    let mut reads = std::mem::take(&mut *READS.lock().unwrap_or_else(|e| e.into_inner()));
    reads.retain(|r| {
        if !r.done.load(std::sync::atomic::Ordering::Acquire) {
            return true;
        }
        if let Ok(data) = r.buf.slice(..).get_mapped_range() {
            let v: Vec<f32> = data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
            drop(data);
            let mut maps = super::MAPS.lock().unwrap_or_else(|e| e.into_inner());
            maps.retain(|m| m.0 != r.id && m.3.elapsed().as_secs_f64() < 5.0);
            maps.push((r.id, r.corner, r.h, std::time::Instant::now(), v));
        }
        r.buf.unmap();
        false
    });
    static N_READ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let read_now = N_READ.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 6 == 0;
    let mut seen: Vec<(AssetId<bevy::render::storage::ShaderBuffer>, (f64, f64), f64)> = Vec::new();
    let mut last_meta = ((0.0f32, 0.0f32), 1.0f32, 0.0f32);
    for fr in frames {
        let Some(gb) = buffers.get(fr.buffer) else { continue };
        seen.push((fr.buffer, (fr.corner.0 as f64, fr.corner.1 as f64), fr.h as f64));
        // (The debug readback looks at the first grid: the first blast's.)
        if last_buffer.is_none() {
            last_buffer = Some(gb.buffer.clone());
            last_meta = (fr.corner, fr.h, fr.surf_r);
        }
        // (A new grid's buffer cleared before its first step: not left to
        // the driver, its warm-started pressure read garbage as not-a-number.)
        {
            static SEEN: std::sync::Mutex<Vec<AssetId<bevy::render::storage::ShaderBuffer>>> = std::sync::Mutex::new(Vec::new());
            let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
            if !seen.contains(&fr.buffer) {
                seen.push(fr.buffer);
                encoder.clear_buffer(&gb.buffer, 0, None);
            }
        }
        // The grid it took over from: its air copied in (once), before any
        // step, over what the clear left.
        // (Several when grids merge: each writes only where it reached, onto
        // the cleared buffer; all of them in one frame or none.)
        if !fr.remap.is_empty() {
            let done = REMAPPED.lock().unwrap_or_else(|e| e.into_inner()).contains(&fr.buffer);
            let olds: Vec<_> = fr.remap.iter().filter_map(|(old, oc, oh)| buffers.get(*old).map(|ob| (ob, *oc, *oh))).collect();
            if let (false, true, Some(rp)) = (done, olds.len() == fr.remap.len(), cache.get_compute_pipeline(pipes.remap)) {
                for (ob, oc, oh) in olds {
                    let k = (fr.h / oh).max(1.0);
                    let sub = (k.round() as u32).clamp(1, 4);
                    let mut bytes = Vec::with_capacity(32);
                    for v in [fr.n, sub, 0, 0] {
                        bytes.extend_from_slice(&v.to_le_bytes());
                    }
                    for v in [oh, fr.h, fr.corner.0 - oc.0, fr.corner.1 - oc.1] {
                        bytes.extend_from_slice(&v.to_le_bytes());
                    }
                    let rb = device.create_buffer_with_data(&BufferInitDescriptor { label: Some("smoke remap params"), contents: &bytes, usage: BufferUsages::UNIFORM });
                    let rl = cache.get_bind_group_layout(&pipes.remap_layout);
                    let bg = device.create_bind_group("smoke remap", &rl, &BindGroupEntries::sequential((rb.as_entire_binding(), ob.buffer.as_entire_binding(), gb.buffer.as_entire_binding())));
                    let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("smoke remap"), timestamp_writes: None });
                    pass.set_pipeline(rp);
                    pass.set_bind_group(0, &bg, &[]);
                    let groups = fr.n.div_ceil(8);
                    pass.dispatch_workgroups(groups, groups, 1);
                }
                let mut done = REMAPPED.lock().unwrap_or_else(|e| e.into_inner());
                done.push(fr.buffer);
                if done.len() > 64 {
                    done.remove(0);
                }
            }
        }
        if let Some(w) = &fr.walls {
            // (The floats' own bytes, not copied one by one: 9 MB with the
            // fine mask: the performance critic, 12 Dec.)
            // SAFETY: f32 has no padding; the slice is read only here.
            let bytes: &[u8] = unsafe { std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 4) };
            // (The ground mask, then the drawing's fine one: smoke/mod.rs
            // SLOT_FINE.)
            let nn = (N * N) as usize * 4;
            queue.write_buffer(&gb.buffer, SLOT_SOLID as u64 * (N * N) as u64 * 4, &bytes[..nn.min(bytes.len())]);
            if bytes.len() > nn {
                queue.write_buffer(&gb.buffer, super::SLOT_FINE as u64 * (N * N) as u64 * 4, &bytes[nn..]);
            }
        }
        if fr.steps.is_empty() {
            continue;
        }
        let plan = plan(&fr, vcycles, read_now);
        let mut blocks = Vec::with_capacity(plan.len() * BLOCK as usize);
        for (_, p, _) in &plan {
            p.bytes(&mut blocks);
        }
        let ub = device.create_buffer_with_data(&BufferInitDescriptor { label: Some("smoke params"), contents: &blocks, usage: BufferUsages::UNIFORM });
        let mut src_bytes = Vec::with_capacity(fr.sources.len().max(1) * 80);
        for s in &fr.sources {
            for v in s {
                src_bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        if src_bytes.is_empty() {
            src_bytes.resize(80, 0);
        }
        let sb = device.create_buffer_with_data(&BufferInitDescriptor { label: Some("smoke sources"), contents: &src_bytes, usage: BufferUsages::STORAGE });
        let bg = device.create_bind_group(
            "smoke",
            &layout,
            &BindGroupEntries::sequential((BufferBinding { buffer: &ub, offset: 0, size: NonZeroU64::new(PARAM_BYTES) }, gb.buffer.as_entire_binding(), sb.as_entire_binding())),
        );
        // (DFT_SMOKETIME: each group of passes in its own compute pass with
        // the card's timers either side, summed by group.)
        if let Some(t) = timing.as_mut() {
            let mut k = 0;
            while k < plan.len() {
                let g = group_of(plan[k].0, plan[k].1.ln);
                let mut e = k;
                while e < plan.len() && group_of(plan[e].0, plan[e].1.ln) == g {
                    e += 1;
                }
                if t.used + 2 > t.cap {
                    break;
                }
                let at = t.used;
                t.used += 2;
                t.labels.push(g);
                let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("smoke timed"), timestamp_writes: Some(ComputePassTimestampWrites { query_set: &t.set, beginning_of_pass_write_index: Some(at), end_of_pass_write_index: Some(at + 1) }) });
                for (i, (name, p, cells)) in plan.iter().enumerate().take(e).skip(k) {
                    pass.set_pipeline(pipe[name]);
                    pass.set_bind_group(0, &bg, &[(i as u64 * BLOCK) as u32]);
                    let (gx, gy) = groups_for(name, p, *cells);
                    pass.dispatch_workgroups(gx, gy, 1);
                }
                drop(pass);
                k = e;
            }
            continue;
        }
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("smoke step"), timestamp_writes: None });
        for (k, (name, p, cells)) in plan.iter().enumerate() {
            pass.set_pipeline(pipe[name]);
            pass.set_bind_group(0, &bg, &[(k as u64 * BLOCK) as u32]);
            let (gx, gy) = groups_for(name, p, *cells);
            pass.dispatch_workgroups(gx, gy, 1);
        }
    }
    // (DFT_SMOKEDBG: every 60th frame, the first grid's soot, heat and
    // wind read back and summed; a debugging aid, it waits for the card.)
    static N_DBG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dbg = dft_sim::flag!("DFT_SMOKEDBG") && N_DBG.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 0;
    let mut staging = None;
    if dbg {
        if let Some(gb) = last_buffer.as_ref() {
            let bytes = (N * N) as u64 * 4 * 8;
            let st = device.create_buffer(&BufferDescriptor { label: Some("smoke dbg"), size: bytes, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
            // Slots 6..11? (dust, soot, steam, heat) and the wind (0, 1).
            encoder.copy_buffer_to_buffer(gb, 0, &st, 0, (N * N) as u64 * 4 * 2);
            encoder.copy_buffer_to_buffer(gb, 6 * (N * N) as u64 * 4, &st, (N * N) as u64 * 4 * 2, (N * N) as u64 * 4 * 4);
            encoder.copy_buffer_to_buffer(gb, SLOT_SOLID as u64 * (N * N) as u64 * 4, &st, (N * N) as u64 * 4 * 6, (N * N) as u64 * 4);
            // (And the sky's light, slot 25, for DFT_SMOKEDUMP.)
            encoder.copy_buffer_to_buffer(gb, 25 * (N * N) as u64 * 4, &st, (N * N) as u64 * 4 * 7, (N * N) as u64 * 4);
            staging = Some(st);
        }
    }
    // (The coarse copies asked for this frame: copied out after the steps.)
    let mut new_reads: Vec<Read> = Vec::new();
    if read_now {
        for (id, corner, h) in seen {
            if reads.iter().any(|r| r.id == id) {
                continue;
            }
            let Some(gb) = buffers.get(id) else { continue };
            let bytes = (super::MAP_N * super::MAP_N) as u64 * 4;
            let total = super::buffer_floats() * 4;
            let buf = device.create_buffer(&BufferDescriptor { label: Some("smoke map"), size: bytes, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
            encoder.copy_buffer_to_buffer(&gb.buffer, total - 64 - bytes, &buf, 0, bytes);
            new_reads.push(Read { id, corner, h, buf, done: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)) });
        }
    }
    // (Timed (DFT_SMOKETIME), its timers are read as it is sent; the coarse copies still asked
    // for, as the step's box and the held room need them.)
    if let Some(t) = timing.take() {
        t.finish(&device, &queue, encoder);
    } else {
        queue.submit([encoder.finish()]);
    }
    for r in new_reads {
        let done = r.done.clone();
        // (Done either way: a failed read let go, not left blocking that
        // grid's reads for good: the performance critic, 12 Dec.)
        r.buf.slice(..).map_async(MapMode::Read, move |_| {
            done.store(true, std::sync::atomic::Ordering::Release);
        });
        reads.push(r);
    }
    *READS.lock().unwrap_or_else(|e| e.into_inner()) = reads;
    if let Some(st) = staging {
        let slice = st.slice(..);
        slice.map_async(MapMode::Read, |_| {});
        let _ = device.poll(PollType::wait_indefinitely());
        let Ok(data) = slice.get_mapped_range() else { return };
        let v: Vec<f32> = data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let nn = (N * N) as usize;
        let stat = |k: usize| {
            let s = &v[k * nn..(k + 1) * nn];
            let (mut sum, mut mx, mut nan) = (0.0f64, 0.0f32, 0);
            for &x in s {
                if !x.is_finite() {
                    nan += 1;
                    continue;
                }
                sum += x as f64;
                mx = mx.max(x.abs());
            }
            (sum, mx, nan)
        };
        eprintln!("SMOKEDBG gpu vx {:?} vy {:?} dust {:?} soot {:?} steam {:?} heat {:?}", stat(0), stat(1), stat(2), stat(3), stat(4), stat(5));
        // (DFT_SMOKEDUMP: the first grid's smoke, dust + soot + steam, as a
        // picture: logs/smoke-dump-<n>.pgm, north up, by its logarithm (1e-12
        // to 1e-2 kg/m³); the ground white.)
        if dft_sim::flag!("DFT_SMOKEDUMP") {
            static K: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let k = K.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let n = N as usize;
            let mut img = format!("P5 {n} {n} 255
").into_bytes();
            for j in (0..n).rev() {
                for i in 0..n {
                    let c = v[2 * nn + j * n + i] + v[3 * nn + j * n + i] + v[4 * nn + j * n + i];
                    let solid = v[6 * nn + j * n + i] > 0.5;
                    img.push(if solid { 255 } else if c <= 1e-12 { 0 } else { ((c.log10() + 12.0) * 25.0).clamp(1.0, 250.0) as u8 });
                }
            }
            let _ = std::fs::write(format!("../logs/smoke-dump-{k:03}.pgm"), img);
            let mut li = format!("P5 {n} {n} 255
").into_bytes();
            for j in (0..n).rev() {
                for i in 0..n {
                    let c = v[2 * nn + j * n + i] + v[3 * nn + j * n + i] + v[4 * nn + j * n + i];
                    li.push(if c > 1e-9 { (v[7 * nn + j * n + i].clamp(0.0, 1.0) * 250.0) as u8 + 5 } else { 0 });
                }
            }
            let _ = std::fs::write(format!("../logs/smoke-light-{k:03}.pgm"), li);
        }
        {
            // Where the hottest cell and the soot's middle are (cells).
            let n = N as usize;
            let heat = &v[5 * nn..6 * nn];
            let soot = &v[3 * nn..4 * nn];
            let (mut bi, mut bv) = (0usize, f32::MIN);
            let (mut sx, mut sy, mut sm) = (0.0f64, 0.0f64, 0.0f64);
            for i in 0..nn {
                if heat[i].is_finite() && heat[i] > bv {
                    bv = heat[i];
                    bi = i;
                }
                if soot[i].is_finite() {
                    sx += soot[i] as f64 * (i % n) as f64;
                    sy += soot[i] as f64 * (i / n) as f64;
                    sm += soot[i] as f64;
                }
            }
            eprintln!("SMOKEDBG hottest {:.0} K at ({}, {}); soot middle ({:.0}, {:.0}) of {:.3}", bv, bi % n, bi / n, sx / sm.max(1e-12), sy / sm.max(1e-12), sm);
            // The cloud's top over the ground (m): the highest cell with
            // smoke that shows (soot over 1e-6 kg/m³, dust over 1e-5).
            {
                let dust = &v[2 * nn..3 * nn];
                let ((cx, cy), h, sr) = last_meta;
                let mut top = f64::MIN;
                for i in 0..nn {
                    if soot[i] > 1e-6 || dust[i] > 1e-5 {
                        let (x, y) = (cx as f64 + ((i % n) as f64 + 0.5) * h as f64, cy as f64 + ((i / n) as f64 + 0.5) * h as f64);
                        top = top.max(x.hypot(y) - sr as f64);
                    }
                }
                eprintln!("SMOKETOP {:.0} m", top);
            }
            let sol = &v[6 * nn..7 * nn];
            let solid_n = sol.iter().filter(|&&x| x > 0.5).count();
            let col: String = (0..24).map(|k| { let y = (bi / n + k).saturating_sub(8).min(n - 1); if sol[y * n + bi % n] > 0.5 { '#' } else if heat[y * n + bi % n] > 500.0 { 'h' } else { '.' } }).collect();
            eprintln!("SMOKEDBG solid cells {solid_n}; column at hottest from 8 below: {col}; wind there ({:.1}, {:.1})", v[bi], v[nn + bi]);
        }
        drop(data);
        st.unmap();
        // The multigrid's levels: pressure, right side, residual.
        if let Some(gb) = last_buffer.as_ref() {
            let lv = levels();
            let start = lv[0].1 as u64 * 4;
            let total = super::buffer_floats() * 4 - start;
            let st2 = device.create_buffer(&BufferDescriptor { label: Some("smoke dbg2"), size: total, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
            let mut enc = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("smoke dbg2") });
            enc.copy_buffer_to_buffer(gb, start, &st2, 0, total);
            queue.submit([enc.finish()]);
            let sl = st2.slice(..);
            sl.map_async(MapMode::Read, |_| {});
            let _ = device.poll(PollType::wait_indefinitely());
            let Ok(d2) = sl.get_mapped_range() else { return };
            let w: Vec<f32> = d2.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
            let base = lv[0].1 as usize;
            for (n, pp, rh, rs, _) in lv {
                let st = |o: u32| {
                    let s = &w[o as usize - base..o as usize - base + (n * n) as usize];
                    let fin: Vec<f32> = s.iter().copied().filter(|x| x.is_finite()).collect();
                    let rms = (fin.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>() / fin.len().max(1) as f64).sqrt();
                    (s.iter().filter(|x| !x.is_finite()).count(), fin.iter().fold(0.0f32, |a, &x| a.max(x.abs())), rms as f32)
                };
                eprintln!("SMOKEDBG level {n}: p {:?} rhs {:?} res {:?}", st(pp), st(rh), st(rs));
            }
            eprintln!("SMOKEDBG activity {:.2} m/s, peak {:.2}", w[w.len() - 16], w[w.len() - 15]);
        }
    }
}

/// A frame's passes: for each step, forces, the wind carried, eddies kept,
/// the pressure solve (V-cycles), the wind projected, the smoke carried,
/// the grain; then the sky light once.
fn plan(fr: &GridFrame, vcycles: usize, read_map: bool) -> Vec<(&'static str, Params, u32)> {
    let lv = levels();
    let base = Params {
        n: fr.n,
        ln: fr.n,
        off_p: lv[0].1,
        off_rhs: lv[0].2,
        off_res: lv[0].3,
        h: fr.h,
        lh: fr.h,
        g: fr.g,
        ox: fr.corner.0,
        oy: fr.corner.1,
        time: fr.time,
        tune: [fr.tune[0], fr.tune[1], fr.tune[2], fr.tune[3], fr.tune[4], fr.tune[5]],
        expand_k: fr.tune[6],
        surf_r: fr.surf_r,
        entrain: fr.tune[7],
        npulse: fr.npulse as f32,
        r0: fr.r0,
        life: fr.life,
        front_b: fr.front_b,
        edge: fr.edge,
        fines: fr.fines,
        quiet: fr.quiet,
        mg_damp: crate::tune::screen("smoke_mg_damp", 0.8) as f32,
        mg_mode: crate::tune::screen("smoke_prolong", 1.0) as f32,
        wind: fr.wind,
        stir: fr.stir,
        settle_from: crate::tune::screen("smoke_settle_from", 15.0) as f32,
        settle_s: if super::vacuum() { 0.0 } else { crate::tune::screen("smoke_settle_s", 20.0) as f32 },
        ..default()
    }
    .boxed(fr.region, 0);
    let mut out = Vec::new();
    // (Outside the box stilled, on a frame the box changed.)
    if fr.calm && fr.region[2] > 0 {
        out.push(("calm", base, fr.n));
    }

    let mut t = fr.time;
    for (i, &dt) in fr.steps.iter().enumerate() {
        let mut p = base;
        p.dt = dt;
        p.time = t;
        t += dt;

        // (Bodies and blast fronts act on every step; sources once.)
        p.nsrc = if i == 0 { fr.sources.len() as u32 } else { fr.sources_lasting as u32 };
        p.flags = if i == 0 { fr.flags } else { 0 };
        let n = fr.n;
        for e in ["forces", "adv_fwd", "adv_back", "adv_fix", "curl", "confine", "divergence"] {
            out.push((e, p, n));
        }
        for _ in 0..vcycles {
            vcycle(&mut out, &p, &lv);
        }
        for e in ["project", "carry", "carry_done", "grain", "grain_done"] {
            out.push((e, p, n));
        }
        // (DFT_SMOKERESID: the divergence left after the solve, into the
        // finest level's right side, for the readback to compare with the
        // divergence before it: how well the solve works.)
        if dft_sim::flag!("DFT_SMOKERESID") {
            out.push(("facediv", p, n));
        }
    }
    {
        // (The grid's activity, for smoke's clock: one workgroup.)
        // (Over the box: the smoke is all in it.)
        let mut p = base;
        p.dt = fr.steps.iter().sum();
        out.push(("activity", p, 8));
        let mut p = base.boxed([0; 4], 0);
        // (Only on the frames a copy is read back: performance critic.)
        if read_map {
            out.push(("coarse_map", p, 64));
        }
    }
    if fr.light {
        let mut p = base;
        p.dt = *fr.steps.last().unwrap_or(&0.0);
        // (Every source, for the lights among them.)
        p.nsrc = fr.sources.len() as u32;
        out.push(("light", p, fr.n));
    }
    // (DFT_SMOKEPLAN: only the passes named, to find a fault.)
    if let Some(only) = dft_sim::flag_text!("DFT_SMOKEPLAN") {
        let keep: Vec<&str> = only.split(',').collect();
        out.retain(|(e, _, _)| keep.contains(e));
    }
    out
}

/// The step's params `p` (its box level 0's) for a pass on the level `ln` cells across: its box
/// that level's.
fn at_level(p: &Params, ln: u32) -> Params {
    let k = (p.n / ln.max(1)).trailing_zeros();
    p.boxed([p.rx, p.ry, p.rw, p.rh], k)
}

fn relax(out: &mut Vec<(&'static str, Params, u32)>, p: &Params, l: (u32, u32, u32, u32, u32), h: f32, sweeps: usize) {
    for _ in 0..sweeps {
        for color in 0..2 {
            let mut q = at_level(p, l.0);
            q.ln = l.0;
            q.lh = h;
            q.off_p = l.1;
            q.off_rhs = l.2;
            q.off_res = l.3;
            q.off_sol = l.4;
            q.color = color;
            out.push(("relax", q, l.0));
        }
    }
}

fn vcycle(out: &mut Vec<(&'static str, Params, u32)>, p: &Params, lv: &[(u32, u32, u32, u32, u32)]) {
    let depth = dft_sim::flag_text!("DFT_SMOKEMG").and_then(|v| v.parse::<usize>().ok()).unwrap_or(lv.len()).clamp(1, lv.len());
    let lv = &lv[..depth];
    let h = |k: usize| p.h * (1u32 << k) as f32;
    let last = lv.len() - 1;
    // (Levels from BOTTOM_FROM down in one dispatch, unless DFT_SMOKEBOTTOM=0.)
    let bottom = dft_sim::flag_text!("DFT_SMOKEBOTTOM").map(|v| v != "0").unwrap_or(true) && crate::tune::screen("smoke_bottom", BOTTOM_FROM as f64) >= 8.0;
    // (DFT_SMOKEBOTTOM=<cells>: the level the bottom starts at, to compare.)
    let from = crate::tune::screen("smoke_bottom", BOTTOM_FROM as f64) as u32;
    if let Some(b) = lv.iter().position(|l| l.0 == from).filter(|&b| bottom && b < last) {
        for k in 0..b {
            relax(out, p, lv[k], h(k), 3);
            let mut q = at_level(p, lv[k].0);
            q.ln = lv[k].0;
            q.lh = h(k);
            q.off_p = lv[k].1;
            q.off_rhs = lv[k].2;
            q.off_res = lv[k].3;
            q.off_sol = lv[k].4;
            out.push(("residual", q, lv[k].0));
            let mut c = q;
            let cb = at_level(p, lv[k + 1].0);
            (c.rx, c.ry, c.rw, c.rh) = (cb.rx, cb.ry, cb.rw, cb.rh);
            c.ln = lv[k + 1].0;
            c.off_pc = lv[k + 1].1;
            c.off_rhsc = lv[k + 1].2;
            c.off_solc = lv[k + 1].4;
            out.push(("coarsen", c, lv[k + 1].0));
        }
        let mut q = at_level(p, lv[b].0);
        q.ln = lv[b].0;
        q.lh = h(b);
        q.off_p = lv[b].1;
        // (One workgroup: `cells` 8 makes one group.)
        out.push(("bottom", q, 8));
        for k in (0..b).rev() {
            let mut q = at_level(p, lv[k].0);
            q.ln = lv[k].0;
            q.lh = h(k);
            q.off_p = lv[k].1;
            q.off_pc = lv[k + 1].1;
            q.off_sol = lv[k].4;
            q.off_solc = lv[k + 1].4;
            out.push(("prolong", q, lv[k].0));
            relax(out, p, lv[k], h(k), 3);
        }
        return;
    }
    for k in 0..last {
        relax(out, p, lv[k], h(k), 3);
        let mut q = at_level(p, lv[k].0);
        q.ln = lv[k].0;
        q.lh = h(k);
        q.off_p = lv[k].1;
        q.off_rhs = lv[k].2;
        q.off_res = lv[k].3;
        q.off_sol = lv[k].4;
        out.push(("residual", q, lv[k].0));
        let mut c = q;
        let cb = at_level(p, lv[k + 1].0);
        (c.rx, c.ry, c.rw, c.rh) = (cb.rx, cb.ry, cb.rw, cb.rh);
        c.ln = lv[k + 1].0;
        c.off_pc = lv[k + 1].1;
        c.off_rhsc = lv[k + 1].2;
        c.off_solc = lv[k + 1].4;
        out.push(("coarsen", c, lv[k + 1].0));
    }
    relax(out, p, lv[last], h(last), 16);
    for k in (0..last).rev() {
        let mut q = at_level(p, lv[k].0);
        q.ln = lv[k].0;
        q.lh = h(k);
        q.off_p = lv[k].1;
        q.off_pc = lv[k + 1].1;
        q.off_sol = lv[k].4;
        q.off_solc = lv[k + 1].4;
        out.push(("prolong", q, lv[k].0));
        relax(out, p, lv[k], h(k), 3);
    }
}

/// Which group a pass is timed under (DFT_SMOKETIME).
fn group_of(name: &str, ln: u32) -> &'static str {
    // (DFT_SMOKETIME=total: the whole step in one pass, one pair of timers: nothing split, so
    // nothing added by the timing itself, to compare whole setups.)
    if dft_sim::flag_text!("DFT_SMOKETIME").is_some_and(|v| v == "total") {
        return "all";
    }
    if matches!(name, "relax" | "residual" | "coarsen" | "prolong") {
        return match ln {
            512 => "p512",
            256 => "p256",
            128 => "p128",
            64 => "p64",
            32 => "p32",
            16 => "p16",
            _ => "p8",
        };
    }
    match name {
        "forces" => "forces",
        "adv_fwd" | "adv_back" | "adv_fix" => "advect",
        "curl" | "confine" => "curl",
        "divergence" | "facediv" => "divergence",
        "bottom" => "bottom",
        "project" => "project",
        "carry" | "carry_done" => "carry",
        "grain" | "grain_done" => "grain",
        "light" => "light",
        _ => "other",
    }
}

/// The card's timers for one frame's smoke (DFT_SMOKETIME): read back at
/// once (it waits for the card: a measuring aid only), summed by group, and
/// printed as a mean a frame every 60 frames.
struct Timing {
    set: QuerySet,
    cap: u32,
    used: u32,
    labels: Vec<&'static str>,
}

static TIME_SUMS: std::sync::Mutex<(u32, Vec<(&'static str, f64)>)> = std::sync::Mutex::new((0, Vec::new()));

impl Timing {
    fn new(device: &RenderDevice, cap: u32) -> Self {
        let set = device.wgpu_device().create_query_set(&QuerySetDescriptor { label: Some("smoke time"), ty: QueryType::Timestamp, count: cap });
        Timing { set, cap, used: 0, labels: Vec::new() }
    }

    fn finish(self, device: &RenderDevice, queue: &RenderQueue, mut encoder: CommandEncoder) {
        if self.used == 0 {
            queue.submit([encoder.finish()]);
            return;
        }
        let bytes = self.used as u64 * 8;
        let resolve = device.create_buffer(&BufferDescriptor { label: Some("smoke time resolve"), size: bytes, usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC, mapped_at_creation: false });
        let read = device.create_buffer(&BufferDescriptor { label: Some("smoke time read"), size: bytes, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
        encoder.resolve_query_set(&self.set, 0..self.used, &resolve, 0);
        encoder.copy_buffer_to_buffer(&resolve, 0, &read, 0, bytes);
        queue.submit([encoder.finish()]);
        let slice = read.slice(..);
        slice.map_async(MapMode::Read, |_| {});
        let _ = device.poll(PollType::wait_indefinitely());
        let Ok(data) = slice.get_mapped_range() else { return };
        let ticks: Vec<u64> = data.chunks_exact(8).map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])).collect();
        drop(data);
        read.unmap();
        let ns = queue.get_timestamp_period() as f64;
        let mut sums = TIME_SUMS.lock().unwrap_or_else(|e| e.into_inner());
        for (i, g) in self.labels.iter().enumerate() {
            let ms = ticks[2 * i + 1].saturating_sub(ticks[2 * i]) as f64 * ns / 1e6;
            match sums.1.iter_mut().find(|e| e.0 == *g) {
                Some(e) => e.1 += ms,
                None => sums.1.push((g, ms)),
            }
        }
        sums.0 += 1;
        if sums.0 >= 60 {
            let n = sums.0 as f64;
            let total: f64 = sums.1.iter().map(|e| e.1).sum::<f64>() / n;
            let parts: Vec<String> = sums.1.iter().map(|e| format!("{} {:.2}", e.0, e.1 / n)).collect();
            let ph = crate::tune::AB_PHASE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            eprintln!("SMOKETIME ms a frame: total {total:.2} | {} | ab {}{}", parts.join(", "), (ph / 3) % 2, if ph % 3 == 0 { " settling" } else { "" });
            sums.0 = 0;
            sums.1.clear();
        }
    }
}
