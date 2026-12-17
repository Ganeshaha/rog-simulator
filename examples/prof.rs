//! A sampling profiler that needs no admin rights: a second thread suspends the game thread every ~0.5 ms, reads its
//! instruction pointer and resumes it; addresses are resolved to function and line at the end.
//!   cargo run --release --example prof -- <deck file> <games> [seed]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
use rogsim::sim::{self, Cfg, Game};
use rogsim::util::Rng;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use windows_sys::Win32::System::Diagnostics::Debug::{GetThreadContext, CONTEXT};
use windows_sys::Win32::System::Threading::*;

#[repr(align(16))]
struct Ctx16(CONTEXT);

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let file = a.first().cloned().unwrap_or("decks/rogsi_classic.txt".into());
    let games: usize = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(200);
    let seed: u32 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(3);
    let done = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();
    let d2 = done.clone();
    let worker = std::thread::Builder::new().stack_size(256 << 20).spawn(move || {
        tx.send(unsafe { GetCurrentThreadId() }).unwrap();
        let db = sim::load_cards();
        let deck = sim::load_deck(std::path::Path::new(&file), &db).unwrap();
        let cfg = Cfg::default();
        let mut ctx = sim::make_ctx(&deck, &cfg);
        let mut rng = Rng::new(seed);
        let t0 = std::time::Instant::now();
        for _ in 0..games { let mut g = Game::new(&deck, &cfg, &mut ctx, rng); g.run(); rng = g.rng; }
        eprintln!("{games} games in {:.2} s, {} nodes", t0.elapsed().as_secs_f64(), ctx.nodes);
        d2.store(true, Ordering::SeqCst);
    }).unwrap();
    let tid = rx.recv().unwrap();
    let h = unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, tid) };
    let mut ips: HashMap<u64, u64> = HashMap::with_capacity(1 << 16);
    unsafe { windows_sys::Win32::Media::timeBeginPeriod(1); }
    let mut n = 0u64;
    while !done.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_micros(500));
        unsafe {
            if SuspendThread(h) == u32::MAX { break; }
            let mut c: Ctx16 = std::mem::zeroed();
            c.0.ContextFlags = 0x0010_0001; // CONTEXT_AMD64 | CONTEXT_CONTROL
            // no allocation while the other thread is stopped: it may hold the heap lock
            let ok = GetThreadContext(h, &mut c.0) != 0;
            ResumeThread(h);
            if ok { *ips.entry(c.0.Rip).or_default() += 1; n += 1; }
        }
    }
    worker.join().unwrap();
    let mut by_fn: HashMap<String, u64> = HashMap::new();
    let mut by_line: HashMap<String, u64> = HashMap::new();
    for (&ip, &c) in &ips {
        let mut name = String::from("?");
        let mut line = String::from("?");
        let mut first = true;
        backtrace::resolve(ip as *mut _, |sym| {
            if !first { return; }
            first = false;
            name = sym.name().map(|n| format!("{n:#}")).unwrap_or("?".into());
            line = format!("{}:{}", sym.filename().map(|f| f.file_name().unwrap().to_string_lossy().to_string()).unwrap_or("?".into()), sym.lineno().unwrap_or(0));
        });
        *by_fn.entry(name.clone()).or_default() += c;
        *by_line.entry(format!("{line}  {name}")).or_default() += c;
    }
    let show = |m: HashMap<String, u64>, k: usize| {
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        for (s, c) in v.into_iter().take(k) { println!("{:6.2}%  {s}", 100.0 * c as f64 / n as f64); }
    };
    println!("{n} samples\n-- functions (innermost inlined frame)");
    show(by_fn, 30);
    println!("-- lines");
    show(by_line, 40);
}
