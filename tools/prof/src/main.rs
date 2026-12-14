//! dft-prof: a sampling profiler for the simulation (Windows only).
//!
//! Runs the "500k cutters" bench set-up (cutters and haulers, zoomed out)
//! and, once it has warmed up, pauses the simulation's thread every
//! millisecond, walks its stack, and counts where it was. At the end it
//! prints the functions it was most often in (self) and under (inclusive),
//! and the source lines most often running.
//!
//! Environment: BODY (living-world), KM (35), DRONES (1000000), WARM (game
//! seconds before sampling, 600), SECS (game seconds sampled, 200), TOP (40).
//! Build and run: cd tools/prof && cargo run --release

use dft_sim::economy::Economy;
use dft_sim::production::Unit;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Diagnostics::Debug::*;
use windows_sys::Win32::System::Threading::*;

const DEPTH: usize = 128;

/// CONTEXT must be 16-byte aligned for GetThreadContext.
#[repr(C, align(16))]
struct Ctx(CONTEXT);

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// One stack: the program counters, innermost first.
unsafe fn sample(th: HANDLE, out: &mut [u64; DEPTH]) -> usize {
    let mut c: Ctx = unsafe { std::mem::zeroed() };
    c.0.ContextFlags = CONTEXT_CONTROL_AMD64 | CONTEXT_INTEGER_AMD64;
    if unsafe { SuspendThread(th) } == u32::MAX {
        return 0;
    }
    let mut n = 0;
    if unsafe { GetThreadContext(th, &mut c.0) } != 0 {
        while n < DEPTH {
            let pc = c.0.Rip;
            if pc == 0 {
                break;
            }
            out[n] = pc;
            n += 1;
            let mut base = 0u64;
            let fe = unsafe { RtlLookupFunctionEntry(pc, &mut base, std::ptr::null_mut()) };
            if fe.is_null() {
                // A leaf with no unwind data: its return address is on top.
                if c.0.Rsp == 0 {
                    break;
                }
                c.0.Rip = unsafe { *(c.0.Rsp as *const u64) };
                c.0.Rsp += 8;
            } else {
                let mut hd = std::ptr::null_mut();
                let mut est = 0u64;
                unsafe { RtlVirtualUnwind(UNW_FLAG_NHANDLER, base, pc, fe, &mut c.0, &mut hd, &mut est, std::ptr::null_mut()) };
            }
        }
    }
    unsafe { ResumeThread(th) };
    n
}

struct Names {
    proc_: HANDLE,
    funcs: HashMap<u64, String>,
    lines: HashMap<u64, String>,
}

impl Names {
    fn new() -> Self {
        let proc_ = unsafe { GetCurrentProcess() };
        unsafe {
            SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS | SYMOPT_LOAD_LINES | SYMOPT_DEBUG);
            let exe = std::env::current_exe().unwrap();
            let dir = exe.parent().unwrap().to_string_lossy().to_string();
            let path = std::ffi::CString::new(format!("{dir};{dir}/deps")).unwrap();
            if SymInitialize(proc_, path.as_ptr() as *const u8, 1) == 0 {
                eprintln!("SymInitialize failed: {}", windows_sys::Win32::Foundation::GetLastError());
            }
        }
        Names { proc_, funcs: HashMap::new(), lines: HashMap::new() }
    }

    fn func(&mut self, pc: u64) -> String {
        if let Some(s) = self.funcs.get(&pc) {
            return s.clone();
        }
        let mut buf = vec![0u64; (std::mem::size_of::<SYMBOL_INFO>() + 2048) / 8 + 1];
        let si = buf.as_mut_ptr() as *mut SYMBOL_INFO;
        let name = unsafe {
            (*si).SizeOfStruct = std::mem::size_of::<SYMBOL_INFO>() as u32;
            (*si).MaxNameLen = 2000;
            let mut disp = 0u64;
            if SymFromAddr(self.proc_, pc, &mut disp, si) != 0 {
                let p = (*si).Name.as_ptr() as *const u8;
                let s = std::slice::from_raw_parts(p, (*si).NameLen as usize);
                tidy(&String::from_utf8_lossy(s))
            } else {
                static ONCE: std::sync::Once = std::sync::Once::new();
                ONCE.call_once(|| eprintln!("SymFromAddr failed: {}", windows_sys::Win32::Foundation::GetLastError()));
                format!("?{pc:x}")
            }
        };
        self.funcs.insert(pc, name.clone());
        name
    }

    fn line(&mut self, pc: u64) -> String {
        if let Some(s) = self.lines.get(&pc) {
            return s.clone();
        }
        let mut l: IMAGEHLP_LINE64 = unsafe { std::mem::zeroed() };
        l.SizeOfStruct = std::mem::size_of::<IMAGEHLP_LINE64>() as u32;
        let mut disp = 0u32;
        let s = unsafe {
            if SymGetLineFromAddr64(self.proc_, pc, &mut disp, &mut l) != 0 && !l.FileName.is_null() {
                let f = std::ffi::CStr::from_ptr(l.FileName as *const i8).to_string_lossy().to_string();
                let short = f.rsplit(['\\', '/']).take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("/");
                format!("{short}:{}", l.LineNumber)
            } else {
                "?".into()
            }
        };
        self.lines.insert(pc, s.clone());
        s
    }
}

/// Shorter names: drop the hash and the crate paths.
fn tidy(s: &str) -> String {
    let s = match s.rfind("::h") {
        Some(i) if s.len() - i == 19 => &s[..i],
        _ => s,
    };
    s.replace("dft_sim::", "").replace("core::", "").replace("alloc::", "").replace("std::", "")
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data = root.join("data");
    let body: String = env("BODY", "living-world".to_string());
    let km: f64 = env("KM", 35.0);
    let drones: u64 = env("DRONES", 1_000_000);
    let warm: f64 = env("WARM", 600.0);
    let secs: f64 = env("SECS", 200.0);
    let top: usize = env("TOP", 40);

    let text = std::fs::read_to_string(data.join("bodies").join(format!("{body}.toml"))).unwrap();
    let text = dft_sim::spec::resize_text(&text, km * 1000.0).unwrap();
    let mut spec = dft_sim::spec::BodySpec::parse(&text).unwrap();
    if spec.life.is_none() {
        spec.life = Some(1.0);
    }
    let mats = dft_sim::materials::MaterialTable::load(&data.join("materials.toml").to_string_lossy()).unwrap();
    let planet = dft_sim::planet::Planet::new(spec, mats).unwrap();
    let mut e = Economy::load_flown(&data.join("economy.toml").to_string_lossy()).unwrap();
    e.seed_swarm.start_harvesters = drones.min(1_000_000) as u32;
    // UNITS=1: every unit's bays (specialists too), as the game's
    // --bench-drones has them.
    if std::env::var_os("UNITS").is_none() {
        e.units.bay.retain(|b| matches!(b.unit, Unit::Cutter | Unit::Hauler));
    }
    let mut s = Sim::new(World::new(planet), e);
    s.free_drones = Some(drones);
    s.set_attention(Some(None));
    // FARSWITCH=t (with FAR): the camera comes in close at game time t.
    let switch: Option<f64> = std::env::var("FARSWITCH").ok().and_then(|v| v.parse().ok());
    // FAR=1: a camera zoomed out over the whole body (see units/far.rs).
    if std::env::var("FAR").is_ok() {
        let r = s.world.planet.max_radius as i64 + 1000;
        s.set_view(Some(([-r, r, -r, r], 2.0 * r as f64 / 1000.0)));
    }
    if std::env::var("NOFOCUS").is_err() {
        s.set_focus(Some(None));
    }
    // FARBUDGET=b: a fixed budget for the far swarm (it otherwise follows
    // the sim's own cost, so a cheaper part makes room for more work).
    if let Some(b) = std::env::var("FARBUDGET").ok().and_then(|v| v.parse::<f64>().ok()) {
        s.far.budget = b.max(1e-9);
        s.far.fixed = true;
    }
    println!("dft-prof: {body} {km} km, {drones} drones; warming {warm:.0} game s, then sampling {secs:.0} game s");
    let t0 = std::time::Instant::now();
    s.run(warm);
    if switch.is_some() {
        let (x, y) = s.mother_pos_now();
        let (x, y) = (x as i64, y as i64);
        s.set_view(Some(([x - 1600, x + 1600, y - 900, y + 900], 2.0)));
        s.set_focus(Some(Some([x - 3200, x + 3200, y - 1800, y + 1800])));
    }
    println!("  warm in {:.1} s real; {} working", t0.elapsed().as_secs_f64(), {
        let (_, w, o, h) = s.phase_counts();
        w + o + h
    });

    let me = Arc::new(AtomicU32::new(unsafe { GetCurrentThreadId() }));
    let stop = Arc::new(AtomicBool::new(false));
    let (me2, stop2) = (me.clone(), stop.clone());
    let sampler = std::thread::spawn(move || {
        let th = unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, me2.load(Ordering::Relaxed)) };
        let mut stacks: Vec<Vec<u64>> = Vec::new();
        let mut buf = [0u64; DEPTH];
        // NOSAMPLE=1: time the run only.
        let off = std::env::var("NOSAMPLE").is_ok();
        while !stop2.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(1));
            if off {
                continue;
            }
            let n = unsafe { sample(th, &mut buf) };
            if n > 0 {
                stacks.push(buf[..n].to_vec());
            }
        }
        unsafe { CloseHandle(th) };
        stacks
    });
    let t1 = std::time::Instant::now();
    // BATCH=w,h,depth: the ground moving in bulk, nothing going off: under
    // STRESS_AT (degrees; default the top), a cavity w m wide and h m tall,
    // depth m down, hollowed at once and all the ground over it made loose
    // rubble (Sim::test_collapse), the camera over it as on the game's
    // screen (MPP); stepped tick by tick for SECS game seconds.
    // STRESS=kt: the camera close over the swarm as on a maximized screen
    // (MPP, default 1.5 m a pixel, 2560 x 1440), and a charge of each kind
    // in STRESS_KINDS (default every built kind) going off in view in turn,
    // STRESS_GAP game seconds apart (default 60), stepped tick by tick as
    // the game does: per game second, the time the steps took, and the
    // worst single step (the physics under the upcoming designs' load).
    if let Some(kt) = std::env::var("STRESS").ok().and_then(|x| x.parse::<f64>().ok()) {
        stress(&mut s, kt);
    }

    if let Some(v) = std::env::var("BATCH").ok() {
        batch(&mut s, &v, secs);
    }
    // SHOT=kind,kt[;kind,kt...]: charges set off in view as on the game's
    // screen (STRESS_AT, MPP; each SHOT_GAP game s after the last, 400 m
    // along), then pictures of the ground cell by cell (SHOT_OUT-<t>.ppm)
    // and a count of what is left over open space, at SHOT_TIMES (game s
    // after the first). What looks wrong on screen, found without it.
    if let Some(v) = std::env::var("SHOT").ok() {
        shot(&mut s, &v);
    }
    // FARPAN=m (with FARSWITCH): the close camera slides along the surface
    // at m metres per game second while sampling.
    if let Some(v) = std::env::var("FARPAN").ok().and_then(|x| x.parse::<f64>().ok()) {
        let (x0, y0) = s.mother_pos_now();
        let r = (x0 * x0 + y0 * y0).sqrt();
        let a0 = y0.atan2(x0);
        let mut t = warm;
        while t < warm + secs {
            t += 1.0;
            let a = a0 + v * (t - warm) / r;
            let (x, y) = ((a.cos() * r) as i64, (a.sin() * r) as i64);
            s.set_view(Some(([x - 1200, x + 1200, y - 675, y + 675], 1.5)));
            s.set_focus(Some(Some([x - 2400, x + 2400, y - 1350, y + 1350])));
            // (In sight too, as the game's screen is at this zoom.)
            s.set_attention(Some(Some([x - 1328, x + 1328, y - 803, y + 803])));
            s.run(t);
        }
    }
    // BLAST_KT=k (BLAST_EVERY=s, default 15): the camera close over the
    // swarm's landing point, everything there in sight as on the game's
    // screen, and a test blast of k kt going off in view every s game
    // seconds, at spots stepping along the ground (0: no blasts, the camera
    // close all the same): the physics under load.
    if let Some(kt) = std::env::var("BLAST_KT").ok().and_then(|x| x.parse::<f64>().ok()) {
        let every: f64 = env("BLAST_EVERY", 15.0);
        let (x0, y0) = s.mother_pos_now();
        let r = (x0 * x0 + y0 * y0).sqrt();
        let a0 = y0.atan2(x0);
        let (x, y) = (x0 as i64, y0 as i64);
        s.set_view(Some(([x - 1200, x + 1200, y - 675, y + 675], 1.5)));
        s.set_focus(Some(Some([x - 2400, x + 2400, y - 1350, y + 1350])));
        s.set_attention(Some(Some([x - 1328, x + 1328, y - 803, y + 803])));
        let mut t = warm;
        let mut k = 0;
        while t < warm + secs {
            let a = a0 + ((k % 5) as f64 - 2.0) * 250.0 / r;
            let g = s.world.planet.surface_radius(a.cos(), a.sin());
            if kt > 0.0 {
                s.test_blast((a.cos() * (g + 5.0), a.sin() * (g + 5.0)), kt);
            }
            k += 1;
            t = (t + every).min(warm + secs);
            s.run(t);
        }
    }
    if std::env::var("STRESS").is_err() && std::env::var("BATCH").is_err() && std::env::var("SHOT").is_err() {
        s.run(warm + secs);
    }
    let real = t1.elapsed().as_secs_f64();
    stop.store(true, Ordering::Relaxed);
    let stacks = sampler.join().unwrap();
    println!("  sampled {secs:.0} game s in {real:.1} s real ({:.1}x); {} samples", secs / real, stacks.len());
    if std::env::var("NOSAMPLE").is_ok() {
        let p = s.prof;
        let p2 = s.prof2;
        let sp = &s.sandbox.stats;
        println!("  sandbox s: gather {:.2} heat {:.2} cell pass {:.2} (out-of-sight settling {:.2}); cells stepped {}, far tries {:?} stuck {:?}, far moves {}, moves {}", sp.prof[0], sp.prof[1], sp.prof[2], sp.prof[3], sp.cells_stepped, sp.far_tries, sp.far_stuck, sp.far_moves, sp.moves);
        let bp = s.bodies.prof;
        println!("  bodies s: slabs {:.2} drops {:.2} ground colliders {:.2} engine {:.2}", bp[0], bp[1], bp[2], bp[3]);
        println!("  whole run s: events {:.2} sand+heat {:.2} bodies {:.2} per-second {:.2} | sandbox {:.2} blast {:.2} bodies step {:.2} free {:.2}", p[0], p[1], p[2], p[3], p2[4], p2[6], p2[2], p2[1]);
        return;
    }

    let mut names = Names::new();
    let n = stacks.len().max(1) as f64;
    let mut selff: HashMap<String, u64> = HashMap::new();
    let mut incl: HashMap<String, u64> = HashMap::new();
    let mut lines: HashMap<String, u64> = HashMap::new();
    for st in &stacks {
        let f0 = names.func(st[0]);
        *selff.entry(f0.clone()).or_default() += 1;
        let l0 = names.line(st[0]);
        *lines.entry(format!("{l0}  [{f0}]")).or_default() += 1;
        let mut seen = std::collections::HashSet::new();
        for &pc in st {
            // (Return addresses point just past the call.)
            let f = names.func(pc.saturating_sub(1));
            if seen.insert(f.clone()) {
                *incl.entry(f).or_default() += 1;
            }
        }
    }
    let show = |title: &str, m: &HashMap<String, u64>| {
        let mut v: Vec<(&String, &u64)> = m.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        println!("\n{title}");
        for (k, c) in v.iter().take(top) {
            let k = if k.len() > 150 { &k[..150] } else { k.as_str() };
            println!("  {:5.1}%  {k}", **c as f64 / n * 100.0);
        }
    };
    // CALLERS=name: who calls the functions whose names contain it (the
    // nearest frame outside them), by share of all samples.
    if let Ok(want) = std::env::var("CALLERS") {
        for w in want.split(',') {
            let mut by: HashMap<String, u64> = HashMap::new();
            for st in &stacks {
                let fs: Vec<String> = st.iter().enumerate().map(|(i, &pc)| names.func(if i == 0 { pc } else { pc.saturating_sub(1) })).collect();
                if let Some(i) = fs.iter().position(|f| f.contains(w)) {
                    let mut j = i + 1;
                    while j < fs.len() && fs[j].contains(w) {
                        j += 1;
                    }
                    let caller = fs.get(j).cloned().unwrap_or("-".into());
                    let line = if j < st.len() { names.line(st[j].saturating_sub(1)) } else { "-".into() };
                    *by.entry(format!("{caller}  ({line})")).or_default() += 1;
                }
            }
            show(&format!("callers of {w}"), &by);
        }
    }
    // LINES=name: where in the functions whose names contain it the time
    // goes (the line of the innermost frame inside them).
    if let Ok(want) = std::env::var("LINES") {
        let mut by: HashMap<String, u64> = HashMap::new();
        for st in &stacks {
            for (i, &pc) in st.iter().enumerate() {
                let pc = if i == 0 { pc } else { pc.saturating_sub(1) };
                if names.func(pc).contains(&want) {
                    *by.entry(names.line(pc)).or_default() += 1;
                    break;
                }
            }
        }
        show(&format!("lines in {want}"), &by);
    }
    show("inclusive (in it or under it)", &incl);
    show("self (running in it)", &selff);
    show("lines (running)", &lines);
}

/// STRESS: blasts of every built kind in view, one after another, stepped
/// tick by tick (see main).
fn stress(s: &mut Sim, kt: f64) {
    use dft_sim::charge::Charge;
    let mpp: f64 = env("MPP", 1.5);
    let gap: f64 = env("STRESS_GAP", 60.0);
    let kinds: Vec<Charge> = match std::env::var("STRESS_KINDS") {
        Ok(v) => v.split(',').filter_map(Charge::parse).collect(),
        Err(_) => Charge::ALL.into_iter().filter(|c| c.built()).collect(),
    };
    let (mut x0, mut y0) = s.mother_pos_now();
    // STRESS_AT=deg: over that direction instead (90: the top, as the
    // game's --view 0,<r>).
    if let Some(d) = std::env::var("STRESS_AT").ok().and_then(|v| v.parse::<f64>().ok()) {
        let a = d.to_radians();
        let g = s.world.planet.surface_radius(a.cos(), a.sin());
        (x0, y0) = (a.cos() * g, a.sin() * g);
    }
    let r = (x0 * x0 + y0 * y0).sqrt();
    let a0 = y0.atan2(x0);
    let (hw, hh) = (1280.0 * mpp, 720.0 * mpp);
    let (x, y) = (x0 as i64, y0 as i64);
    let (w, h) = (hw as i64, hh as i64);
    s.set_view(Some(([x - w, x + w, y - h, y + h], mpp)));
    s.set_focus(Some(Some([x - 2 * w, x + 2 * w, y - 2 * h, y + 2 * h])));
    s.set_attention(Some(Some([x - w - 128, x + w + 128, y - h - 128, y + h + 128])));
    // A quiet stretch first, for the baseline.
    let base = per_second(s, 10.0);
    let bavg = base.iter().map(|p| p.0).sum::<f64>() / base.len().max(1) as f64;
    println!("  STRESS {kt} kt, view {:.0} x {:.0} m; quiet: {:.1} ms a game s, worst step {:.1} ms", 2.0 * hw, 2.0 * hh, bavg, base.iter().map(|p| p.1).fold(0.0, f64::max));
    let mut all_worst = 0.0f64;
    let mut over_1x = 0;
    let mut secs = 0;
    for (i, k) in kinds.iter().enumerate() {
        // Each a little along the ground from the last, all in view.
        let a = a0 + ((i % 3) as f64 - 1.0) * 0.25 * hw / r;
        let g = s.world.planet.surface_radius(a.cos(), a.sin());
        let over = (a.cos() * (g + 5.0), a.sin() * (g + 5.0));
        let depth = s.test_blast_depth(kt);
        let t0 = std::time::Instant::now();
        s.test_blast_of(over, kt, depth, *k);
        let set_off = t0.elapsed().as_secs_f64() * 1000.0;
        let ps = per_second(s, gap);
        let peak = ps.iter().map(|p| p.0).fold(0.0, f64::max);
        let worst = ps.iter().map(|p| p.1).fold(set_off, f64::max);
        let total: f64 = ps.iter().map(|p| p.0).sum::<f64>() + set_off;
        // Settled: the first game second from which every later one costs
        // under twice the quiet baseline (plus 5 ms).
        let lim = 2.0 * bavg + 5.0;
        let settled = ps.iter().rposition(|p| p.0 > lim).map(|i| i + 1).unwrap_or(0);
        let over = ps.iter().filter(|p| p.0 > 1000.0).count();
        over_1x += over;
        secs += ps.len();
        all_worst = all_worst.max(worst);
        println!(
            "  {:<12} set off {:6.1} ms | peak {:7.1} ms a game s, worst step {:6.1} ms, {} s over real time | {:.1} s of work over {gap:.0} game s | busy {} s | bodies {} drops {}",
            k.name(), set_off, peak, worst, over, total / 1000.0, settled, s.bodies.count(), s.bodies.drops()
        );
        {
            let b = &s.bodies.stats;
            println!("      bodies so far: broke free {}, set down {} (after <1/1-3/3-10/10-30/30+ s: {:?}), shattered {}", b.broken_free, b.settled, b.settled_after, b.shattered);
        }
        let line: Vec<String> = ps.iter().take(120).map(|p| format!("{:.0}", p.0)).collect();
        println!("      ms per game s: {}", line.join(" "));
        let line: Vec<String> = ps.iter().take(120).map(|p| format!("{:.0}", p.1)).collect();
        println!("      worst step:    {}", line.join(" "));
        let w = WORST.with(|w| std::mem::take(&mut *w.borrow_mut()));
        println!("      worst step {:.0} ms at {}", w.0, w.1);
        if std::env::var_os("DRAWN").is_some() {
            let (d, n) = DRAWN_MAX.with(|m| std::mem::take(&mut *m.borrow_mut()));
            println!("      flying cells for the screen: at most {n}, listing them at most {d:.1} ms");
        }
    }
    // STRESS_TAIL=s: on for s game seconds more after the last charge (to
    // see blasts set off close together play out).
    let tail: f64 = env("STRESS_TAIL", 0.0);
    if tail > 0.0 {
        let ps = per_second(s, tail);
        let over = ps.iter().filter(|p| p.0 > 1000.0).count();
        over_1x += over;
        secs += ps.len();
        let worst = ps.iter().map(|p| p.1).fold(0.0, f64::max);
        all_worst = all_worst.max(worst);
        println!("  tail {tail:.0} s: peak {:.0} ms a game s, worst step {worst:.0} ms, {over} s over real time, {:.1} s of work", ps.iter().map(|p| p.0).fold(0.0, f64::max), ps.iter().map(|p| p.0).sum::<f64>() / 1000.0);
        let line: Vec<String> = ps.iter().map(|p| format!("{:.0}", p.0)).collect();
        println!("      ms per game s: {}", line.join(" "));
    }
    println!("  STRESS done: worst step {all_worst:.1} ms; {over_1x} of {secs} game s slower than real time");
}

thread_local! {
    static WORST: std::cell::RefCell<(f64, String)> = const { std::cell::RefCell::new((0.0, String::new())) };
    static DRAWN_MAX: std::cell::RefCell<(f64, usize)> = const { std::cell::RefCell::new((0.0, 0)) };
}

/// Steps `s` tick by tick for `secs` game seconds: per game second, the
/// time spent stepping (ms) and the worst single step (ms).
fn per_second(s: &mut Sim, secs: f64) -> Vec<(f64, f64)> {
    let end = s.time() + secs - 1e-6;
    let mut out = Vec::new();
    let mut cur = (0.0, 0.0f64);
    let mut next = s.time().floor() + 1.0;
    while s.time() < end {
        let t0 = std::time::Instant::now();
        let (p0, q0, b0, r0, z0) = (s.prof, s.sandbox.stats.prof, s.bodies.prof, s.prof2, s.settle_prof);
        s.step();
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        WORST.with(|w| {
            let mut w = w.borrow_mut();
            let slow: f64 = env("STEP_LOG", f64::INFINITY);
            if ms > w.0 || ms > slow {
                let d = |a: &[f64], b: &[f64], n: usize| (0..n).map(|i| format!("{:.0}", (a[i] - b[i]) * 1000.0)).collect::<Vec<_>>().join("/");
                let line = format!("t {:.1}: events/sand+heat/bodies/per-second {} | sandbox gather/heat/cells/far {} | bodies slabs/drops/ground/engine {} | prof2 {}", s.time(), d(&s.prof, &p0, 4), d(&s.sandbox.stats.prof, &q0, 4), d(&s.bodies.prof, &b0, 4), d(&s.prof2, &r0, 12)) + &format!(" | settle/pour/step/landed/left/lift {}/{}/{}/{}/{}/{}", ((s.settle_prof[0] - z0[0]) * 1000.0) as i64, ((s.settle_prof[3] - z0[3]) * 1000.0) as i64, ((s.settle_prof[4] - z0[4]) * 1000.0) as i64, ((s.settle_prof[5] - z0[5]) * 1000.0) as i64, ((s.settle_prof[6] - z0[6]) * 1000.0) as i64, ((s.settle_prof[7] - z0[7]) * 1000.0) as i64);
                if ms > slow {
                    println!("      slow step {ms:.0} ms at {line}");
                }
                if ms > w.0 {
                    *w = (ms, line);
                }
            }
        });
        cur.0 += ms;
        cur.1 = cur.1.max(ms);
        // DRAWN=1: what the game's screen list of flying cells costs (it is
        // made after every step).
        if std::env::var_os("DRAWN").is_some() {
            let t1 = std::time::Instant::now();
            let n = s.bodies.drawn().len();
            let d = t1.elapsed().as_secs_f64() * 1000.0;
            DRAWN_MAX.with(|m| {
                let mut m = m.borrow_mut();
                m.0 = m.0.max(d);
                m.1 = m.1.max(n);
            });
        }
        if s.time() >= next - 1e-6 {
            // QUEUES=1: the sandbox's queues every 5 game s.
            if std::env::var_os("QUEUES").is_some() && (next as i64) % 5 == 0 {
                let q = s.sandbox.load();
                let st = &s.sandbox.stats;
                println!("      t {:.0}: queues next/warm/slow/far/temps {:?}, moves {} stepped {}", s.time(), q, st.moves, st.cells_stepped);
            }
            out.push(cur);
            cur = (0.0, 0.0);
            next += 1.0;
        }
    }
    out
}

/// BATCH (see main).
fn batch(s: &mut Sim, spec: &str, secs: f64) {
    let v: Vec<f64> = spec.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    let (w, h, depth) = (v.first().copied().unwrap_or(400.0), v.get(1).copied().unwrap_or(100.0), v.get(2).copied().unwrap_or(100.0));
    let mpp: f64 = env("MPP", 1.5);
    let a = env("STRESS_AT", 90.0f64).to_radians();
    let g = s.world.planet.surface_radius(a.cos(), a.sin());
    let (x, y) = ((a.cos() * (g - depth * 0.5)) as i64, (a.sin() * (g - depth * 0.5)) as i64);
    let (hw, hh) = ((1280.0 * mpp) as i64, (720.0 * mpp) as i64);
    s.set_view(Some(([x - hw, x + hw, y - hh, y + hh], mpp)));
    s.set_focus(Some(Some([x - 2 * hw, x + 2 * hw, y - 2 * hh, y + 2 * hh])));
    s.set_attention(Some(Some([x - hw - 128, x + hw + 128, y - hh - 128, y + hh + 128])));
    let quiet = per_second(s, 3.0);
    let t0 = std::time::Instant::now();
    // BATCH_SAND=1: the ground over the cavity made regolith (the sand the
    // sandbox moves) rather than loose rubble.
    let powder = std::env::var_os("BATCH_SAND").and_then(|_| s.world.planet.mats.id("regolith").ok());
    let (hollow, loose) = s.test_collapse_of(a, w, h, depth, powder);
    let made = t0.elapsed().as_secs_f64() * 1000.0;
    println!("  BATCH {w} x {h} m cavity {depth} m down: {hollow} cells hollowed, {loose} loosened in {made:.0} ms; quiet {:.0} ms a game s", quiet.iter().map(|p| p.0).sum::<f64>() / quiet.len().max(1) as f64);
    let (m0, sm0) = (s.settle_prof[2], s.sandbox.stats.moves);
    let mut t = 0.0;
    let mut settled_at = None;
    let mut total = 0.0;
    let mut worst = 0.0f64;
    while t < secs {
        let ps = per_second(s, 1.0);
        t += 1.0;
        let (ms, wst) = ps.first().copied().unwrap_or((0.0, 0.0));
        total += ms;
        worst = worst.max(wst);
        let (lz, st) = s.loose_count();
        let q = s.sandbox.load();
        if settled_at.is_none() && st == 0 && q[0] < 2000 {
            settled_at = Some(t);
        }
        if (t as i64) % 2 == 0 || t <= 3.0 {
            println!("    t {t:3.0}: {ms:5.0} ms (worst step {wst:4.0}) | rubble loose {lz} settling {st}, moved {:.0} | pouring {} (lifted {} landed {}) | sand awake {} moves {}", s.settle_prof[2] - m0, s.pour.len(), s.pour.lifted_n, s.pour.landed_n, q[0], s.sandbox.stats.moves - sm0);
        }
    }
    // COLDUMP=x1,x2,...: (m along the ground from the middle) each column
    // from over the ground down through the collapse, run by run: what,
    // loose, queued (S settling, W waiting, F held), open.
    if let Ok(xs) = std::env::var("COLDUMP") {
        let (ux, uy) = (a.cos(), a.sin());
        let (tx, ty) = (-uy, ux);
        for xo in xs.split(',').filter_map(|v| v.trim().parse::<f64>().ok()) {
            let mut runs: Vec<(String, i64)> = Vec::new();
            let mut r = g + 5.0;
            while r > g - depth - h - 20.0 {
                let c = ((ux * r + tx * xo).floor() as i64, (uy * r + ty * xo).floor() as i64);
                let m = s.world.material(c.0, c.1);
                let k = if m == 0 {
                    if s.pour.holds(c) { "pour".to_string() } else { ".".to_string() }
                } else {
                    let (st, wt, fh) = s.settle_state(c);
                    format!("{}{}{}{}{}", s.world.planet.mats.get(m).name, if s.in_loose(c) { " L" } else { "" }, if st { "S" } else { "" }, if wt { "W" } else { "" }, if fh { "F" } else { "" })
                };
                match runs.last_mut() {
                    Some(l) if l.0 == k => l.1 += 1,
                    _ => runs.push((k, 1)),
                }
                r -= 1.0;
            }
            let line: Vec<String> = runs.iter().map(|(k, n)| format!("{k} x{n}")).collect();
            println!("  col {xo:+.0}: {}", line.join(" | "));
        }
    }
    println!("  BATCH done: {:.1} s of work over {secs:.0} game s, worst step {worst:.0} ms, settled {}", total / 1000.0, settled_at.map_or("not yet".to_string(), |t| format!("at {t:.0} s")));
    // Left hanging: powder or liquid (or loose rubble) over open space, in
    // the box round the collapse, and how many of those are awake.
    let (ux, uy) = (a.cos(), a.sin());
    let (tx, ty) = (-uy, ux);
    let mut seen = std::collections::HashSet::new();
    let (mut hanging, mut awake) = (0, 0);
    let q = s.sandbox.awake_cells();
    let awake_set: std::collections::HashSet<(i64, i64)> = q.into_iter().collect();
    let mut xx = -0.5 * w - 20.0;
    while xx <= 0.5 * w + 20.0 {
        let mut r = g - depth - h - 10.0;
        while r <= g + 5.0 {
            let c = ((ux * r + tx * xx).floor() as i64, (uy * r + ty * xx).floor() as i64);
            r += 0.7;
            if !seen.insert(c) {
                continue;
            }
            let m = s.world.material(c.0, c.1);
            let st = s.world.planet.mats.get(m).state;
            if m == 0 || !matches!(st, dft_sim::materials::State::Powder | dft_sim::materials::State::Liquid) {
                continue;
            }
            // (Below: toward the centre, the step the sandbox takes.)
            let (fx, fy) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
            let l = (fx * fx + fy * fy).sqrt();
            let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
            let b = (c.0 - step(fx / l), c.1 - step(fy / l));
            if s.world.material(b.0, b.1) == 0 {
                hanging += 1;
                if awake_set.contains(&c) {
                    awake += 1;
                }
            }
        }
        xx += 0.7;
    }
    println!("  left over open space: {hanging} powder/liquid cells (plants' too: they hang), {awake} of them awake");
}

/// SHOT (see main).
fn shot(s: &mut Sim, spec: &str) {
    use dft_sim::charge::Charge;
    let mpp: f64 = env("MPP", 1.5);
    let gap: f64 = env("SHOT_GAP", 5.0);
    let out: String = env("SHOT_OUT", "shot".to_string());
    let times: Vec<f64> = env("SHOT_TIMES", "0,10,20,40,60".to_string()).split(',').filter_map(|x| x.trim().parse().ok()).collect();
    let charges: Vec<(Charge, f64)> = spec.split(';').filter_map(|p| {
        let mut it = p.split(',');
        let k = Charge::parse(it.next()?.trim())?;
        let kt = it.next()?.trim().parse().ok()?;
        Some((k, kt))
    }).collect();
    let a0 = env("STRESS_AT", 90.0f64).to_radians();
    let g0 = s.world.planet.surface_radius(a0.cos(), a0.sin());
    let (x, y) = ((a0.cos() * g0) as i64, (a0.sin() * g0) as i64);
    let (hw, hh) = ((640.0 * mpp) as i64, (360.0 * mpp) as i64);
    s.set_view(Some(([x - hw, x + hw, y - hh, y + hh], mpp)));
    s.set_focus(Some(Some([x - 2 * hw, x + 2 * hw, y - 2 * hh, y + 2 * hh])));
    // (As the game: cell by cell only at 2 m a pixel or closer; further out
    // the screen's blocks, see sandbox::Shown.)
    s.set_attention(if mpp <= 2.0 { Some(Some([x - hw - 128, x + hw + 128, y - hh - 128, y + hh + 128])) } else { Some(None) });
    s.run(s.time() + 2.0);
    // The picture: the view's box, a pixel a cell (the view's centre a
    // little under the ground's top, as the game's --view 0,<g+130>).
    let (bx0, bx1, by0, by1) = (x - hw, x + hw, y - hh - 300, y + hh - 300);
    let census = |s: &Sim, name: &str| {
        let (w, h) = ((bx1 - bx0) as usize, (by1 - by0) as usize);
        let mut img = vec![0u8; w * h * 3];
        // Kinds of cells over open space (3 cells or more of it straight
        // under them): flora, loose rubble, loose melt or glass, other solid,
        // powder, liquid.
        let mut hang = [0usize; 6];
        let mut names: std::collections::BTreeMap<String, usize> = Default::default();
        for j in 0..h {
            for i in 0..w {
                let c = (bx0 + i as i64, by1 - 1 - j as i64);
                let m = s.world.material(c.0, c.1);
                if m == 0 {
                    continue;
                }
                let mat = s.world.planet.mats.get(m);
                let mut col = mat.colour;
                let loose = s.in_loose(c);
                if loose {
                    col = [col[0] / 2 + 60, col[1] / 2 + 40, col[2] / 2 + 20];
                }
                let (fx, fy) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
                let l = (fx * fx + fy * fy).sqrt();
                let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
                let d = (-step(fx / l), -step(fy / l));
                let open = (1..=3).all(|k| s.world.material(c.0 + d.0 * k, c.1 + d.1 * k) == 0);
                if open {
                    let flora = mat.name.starts_with("flora ");
                    let look = s.world.look(c.0, c.1);
                    let k = if flora {
                        0
                    } else if loose && look != dft_sim::world::Look::GLASS && look != dft_sim::world::Look::MELT {
                        1
                    } else if loose {
                        2
                    } else {
                        match mat.state {
                            dft_sim::materials::State::Powder => 4,
                            dft_sim::materials::State::Liquid => 5,
                            _ => 3,
                        }
                    };
                    hang[k] += 1;
                    if k == 3 || k == 0 {
                        *names.entry(format!("{}{}", mat.name, if s.in_loose(c) { " (loose)" } else { "" })).or_default() += 1;
                    }
                    col = [[0, 255, 0], [255, 0, 0], [255, 128, 0], [255, 0, 255], [255, 255, 0], [0, 128, 255]][k];
                }
                let o = (j * w + i) * 3;
                img[o..o + 3].copy_from_slice(&col);
            }
        }
        // Flying pieces (bodies), cyan.
        let mut flying = 0;
        for a in s.bodies.drawn() {
            let (i, jj) = (a.x.floor() as i64 - bx0, by1 - 1 - a.y.floor() as i64);
            if i >= 0 && jj >= 0 && (i as usize) < w && (jj as usize) < h {
                let o = (jj as usize * w + i as usize) * 3;
                img[o..o + 3].copy_from_slice(&[0, 255, 255]);
                flying += 1;
            }
        }
        // Pouring grains, yellow.
        for a in s.pour.drawn(s.eco.tick_s) {
            let (x, y) = (a.x + a.vx as f64 * s.eco.tick_s, a.y + a.vy as f64 * s.eco.tick_s);
            let (i, jj) = (x.floor() as i64 - bx0, by1 - 1 - y.floor() as i64);
            if i >= 0 && jj >= 0 && (i as usize) < w && (jj as usize) < h {
                let o = (jj as usize * w + i as usize) * 3;
                img[o..o + 3].copy_from_slice(&[255, 255, 0]);
            }
        }
        println!("      flying pieces in the picture: {flying}; pouring {}", s.pour.len());
        let mut f = format!("P6 {w} {h} 255\n").into_bytes();
        f.extend_from_slice(&img);
        std::fs::write(format!("{out}-{name}.ppm"), f).unwrap();
        let (lz, st) = s.loose_count();
        let mut nv: Vec<_> = names.into_iter().collect();
        nv.sort_by(|a, b| b.1.cmp(&a.1));
        let top: Vec<String> = nv.iter().take(8).map(|(n, k)| format!("{n} {k}")).collect();
        println!("      flora/solid over open space by material: {}", top.join(", "));
        println!("    {name}: over open space: flora {} | rubble {} | melt/glass {} | other solid {} | powder {} | liquid {}   (loose {lz}, settling {st}, sand awake {})", hang[0], hang[1], hang[2], hang[3], hang[4], hang[5], s.sandbox.load()[0]);
    };
    census(s, "before");
    let t0 = s.time();
    let r = (x as f64).hypot(y as f64);
    // SHOT_COLLAPSE=w,h,depth: a collapse (as BATCH) rather than charges.
    if let Ok(v) = std::env::var("SHOT_COLLAPSE") {
        let v: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let powder = std::env::var_os("BATCH_SAND").and_then(|_| s.world.planet.mats.id("regolith").ok());
        s.test_collapse_of(a0, v[0], v[1], v[2], powder);
    }
    for (i, &(k, kt)) in charges.iter().enumerate() {
        let a = a0 + (i as f64) * 400.0 / r;
        let g = s.world.planet.surface_radius(a.cos(), a.sin());
        let over = (a.cos() * (g + 5.0), a.sin() * (g + 5.0));
        let depth = s.test_blast_depth(kt);
        s.test_blast_of(over, kt, depth, k);
        if i + 1 < charges.len() {
            s.run(s.time() + gap);
        }
    }
    let mut work = 0.0;
    for &t in &times {
        while s.time() < t0 + t - 1e-6 {
            let w0 = std::time::Instant::now();
            s.step();
            work += w0.elapsed().as_secs_f64();
        }
        census(s, &format!("{t:.0}"));
        println!("      ({work:.1} s of work so far)");
    }
}
