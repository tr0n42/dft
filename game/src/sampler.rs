//! DFT_SAMPLE=<from>,<to> (developer only, Windows): samples the main
//! thread's stack every millisecond between those real seconds after start,
//! then prints on stderr the functions it was most often in and under (the
//! tools/prof sampler, aimed at the drawing).
#![cfg(windows)]
use std::collections::HashMap;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Diagnostics::Debug::*;
use windows_sys::Win32::System::Threading::*;

const DEPTH: usize = 128;

#[repr(C, align(16))]
struct Ctx(CONTEXT);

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
}

impl Names {
    fn new() -> Self {
        let proc_ = unsafe { GetCurrentProcess() };
        unsafe {
            SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS);
            let exe = std::env::current_exe().unwrap();
            let dir = exe.parent().unwrap().to_string_lossy().to_string();
            let path = std::ffi::CString::new(dir).unwrap();
            SymInitialize(proc_, path.as_ptr() as *const u8, 1);
        }
        Names { proc_, funcs: HashMap::new() }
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
                let s = String::from_utf8_lossy(s).to_string();
                let s = match s.rfind("::h") {
                    Some(i) if s.len() - i == 19 => s[..i].to_string(),
                    _ => s,
                };
                if s.len() > 140 { s[..140].to_string() } else { s }
            } else {
                format!("?{pc:x}")
            }
        };
        self.funcs.insert(pc, name.clone());
        name
    }
}

/// A thread's name (its description), or "".
fn thread_name(h: HANDLE) -> String {
    let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
    if unsafe { GetThreadDescription(h, &mut p) } < 0 || p.is_null() {
        return String::new();
    }
    let mut n = 0;
    while unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n) })
}

/// A readable name from a Rust symbol (v0 mangling: the identifiers kept,
/// joined with ::).
fn readable(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let n: usize = s[i..j].parse().unwrap_or(0);
            let k = if j < b.len() && b[j] == b'_' { j + 1 } else { j };
            if n > 1 && k + n <= b.len() && s[k..k + n].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') && s[k..k + n].bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
                out.push(s[k..k + n].to_string());
                i = k + n;
                continue;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    if out.is_empty() { s.to_string() } else { out.join("::") }
}

/// Start sampling every thread of the game, if DFT_SAMPLE asks for it:
/// each stack is put down to the innermost of the game's own functions in
/// it (by how many samples: about milliseconds of a thread's time).
pub fn start() {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    let Ok(v) = std::env::var("DFT_SAMPLE") else { return };
    let w: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if w.len() != 2 {
        return;
    }
    let (from, to) = (w[0], w[1]);
    let main_id = unsafe { GetCurrentThreadId() };
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        let me = unsafe { GetCurrentThreadId() };
        let pid = std::process::id();
        let mut stacks: Vec<Vec<u64>> = Vec::new();
        let mut buf = [0u64; DEPTH];
        let mut threads: Vec<(u32, HANDLE)> = Vec::new();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(1));
            let t = t0.elapsed().as_secs_f64();
            if t < from {
                continue;
            }
            if t > to {
                break;
            }
            if threads.is_empty() {
                let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
                let mut te: THREADENTRY32 = unsafe { std::mem::zeroed() };
                te.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
                let mut ok = unsafe { Thread32First(snap, &mut te) };
                while ok != 0 {
                    if te.th32OwnerProcessID == pid && te.th32ThreadID != me {
                        let h = unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, te.th32ThreadID) };
                        // (DFT_SAMPLE_ONLY=a,b: only threads whose names
                        // hold one of those, "main" for the main thread.)
                        let keep = match std::env::var("DFT_SAMPLE_ONLY") {
                            Ok(only) => {
                                let name = thread_name(h);
                                let name = if te.th32ThreadID == main_id { "main".to_string() } else { name };
                                only.split(',').any(|w| name.contains(w.trim()))
                            }
                            Err(_) => true,
                        };
                        if !h.is_null() && keep {
                            threads.push((te.th32ThreadID, h));
                        } else if !h.is_null() {
                            unsafe { CloseHandle(h) };
                        }
                    }
                    ok = unsafe { Thread32Next(snap, &mut te) };
                }
                unsafe { CloseHandle(snap) };
            }
            for &(_, th) in &threads {
                let n = unsafe { sample(th, &mut buf) };
                if n > 0 {
                    stacks.push(buf[..n].to_vec());
                }
            }
        }
        for (_, h) in threads {
            unsafe { CloseHandle(h) };
        }
        let mut names = Names::new();
        let mut own: HashMap<String, u64> = HashMap::new();
        let mut incl: HashMap<String, u64> = HashMap::new();
        for st in &stacks {
            let fs: Vec<String> = st.iter().enumerate().map(|(i, &pc)| readable(&names.func(if i == 0 { pc } else { pc.saturating_sub(1) }))).collect();
            let idle = ["Wait", "Sleep", "Delay", "RemoveIo", "GetMessage", "MsgWait", "KeyedEvent"];
            if idle.iter().any(|w| fs[0].contains(w)) {
                continue;
            }
            // The innermost of the game's own functions, and the innermost
            // library one under it (or, outside the game's code, the
            // innermost library function at all).
            let lib = |f: &&String| f.contains("bevy") || f.contains("wgpu") || f.contains("naga") || f.contains("egui") || f.contains("dft_sim") || f.contains("rayon") || f.contains("hashbrown") || f.contains("alloc") || f.contains("core");
            let key = if std::env::var_os("DFT_SAMPLE_CHAIN").is_some() {
                // (The innermost few of the simulation's and the game's own
                // frames, innermost first.)
                let own: Vec<String> = fs.iter().filter(|f| f.contains("dft_sim") || f.starts_with("dark_forest")).take(std::env::var("DFT_SAMPLE_DEPTH").ok().and_then(|v| v.parse().ok()).unwrap_or(5)).map(|f| f.rsplit("::").take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("::")).collect();
                own.join(" < ")
            } else {
                match fs.iter().position(|f| f.starts_with("dark_forest")) {
                    Some(i) => format!("{}  <-  {}", fs[i], fs[..i].iter().find(lib).cloned().unwrap_or_else(|| fs[0].clone())),
                    None => format!("(outside) {}", fs.iter().find(lib).cloned().unwrap_or_else(|| fs[0].clone())),
                }
            };
            *own.entry(key).or_default() += 1;
            let mut seen = std::collections::HashSet::new();
            for f in fs {
                if seen.insert(f.clone()) {
                    *incl.entry(f).or_default() += 1;
                }
            }
        }
        for (title, m) in [("by the game's innermost function", &own)] {
            let mut v: Vec<(&String, &u64)> = m.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            eprintln!("sample {title} (busy samples over all threads, {from}-{to} s; about ms):");
            for (k, c) in v.iter().take(50) {
                let k = if k.len() > 230 { &k[..230] } else { k.as_str() };
                eprintln!("  {:6}  {k}", c);
            }
        }
    });
}
