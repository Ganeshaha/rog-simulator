//! Running many games on every core.
//!
//! Games are cut into chunks. Chunk i always holds the same games and uses its own random stream (seeded
//! `seed + i * 7919`), so a run's results depend on --seed, --games and --chunk but not on the number of threads or on
//! which thread ran which chunk. Threads take the next chunk as soon as they finish one (rayon's work stealing), so
//! fast cores do more chunks than slow ones and a few very long games do not leave the rest of the machine idle.
//!
//! The original JavaScript runner gave each of its T workers one chunk of ceil(games / T) games with seed
//! `seed + i * 7919`, so `--chunk ceil(games / T)` reproduces a JavaScript run made on T threads exactly.

pub const SEED_STEP: u32 = 7919;

/// Every logical CPU.
pub fn default_threads() -> usize { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) }

/// (seed, games) for each chunk of a run.
pub fn chunks(games: usize, seed: u32, size: usize) -> Vec<(u32, usize)> {
    let size = size.max(1);
    let mut out = Vec::new();
    let mut done = 0;
    let mut i: u32 = 0;
    while done < games {
        let n = size.min(games - done);
        out.push((seed.wrapping_add(i.wrapping_mul(SEED_STEP)), n));
        done += n;
        i += 1;
    }
    out
}

/// A thread pool for simulations: big stacks (the planner recurses), and the process asks Windows to keep it on full
/// clock speed even when its window is in the background.
pub fn pool(threads: usize) -> rayon::ThreadPool {
    high_qos();
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads.max(1))
        .stack_size(64 << 20)
        .thread_name(|i| format!("sim-{i}"))
        .build()
        .expect("thread pool")
}

/// Run `f` on every task, in parallel, and return the results in task order.
pub fn run<T: Send, R: Send>(threads: usize, tasks: Vec<T>, f: impl Fn(T) -> R + Sync + Send) -> Vec<R> {
    use rayon::prelude::*;
    pool(threads).install(|| tasks.into_par_iter().with_max_len(1).map(f).collect())
}

/// Run `f` on a thread with a big stack (for single-threaded work such as traces and tests).
pub fn big_stack<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    std::thread::Builder::new().stack_size(256 << 20).spawn(f).expect("thread").join().unwrap_or_else(|e| std::panic::resume_unwind(e))
}

/// Windows 11 runs background processes at "efficiency" QoS (E-cores, low clocks). Opt out, as a compute job should.
#[cfg(windows)]
fn high_qos() {
    #[repr(C)]
    struct PowerThrottlingState { version: u32, control_mask: u32, state_mask: u32 }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetProcessInformation(process: isize, class: i32, info: *const core::ffi::c_void, size: u32) -> i32;
    }
    const PROCESS_POWER_THROTTLING: i32 = 4; // ProcessPowerThrottling
    const EXECUTION_SPEED: u32 = 1;
    let st = PowerThrottlingState { version: 1, control_mask: EXECUTION_SPEED, state_mask: 0 };
    unsafe { SetProcessInformation(GetCurrentProcess(), PROCESS_POWER_THROTTLING, &st as *const _ as *const _, std::mem::size_of::<PowerThrottlingState>() as u32); }
}
#[cfg(not(windows))]
fn high_qos() {}

/// `--key value` arguments as the JavaScript runners read them: a flag with no value is "true".
pub fn parse_args(args: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(k) = args[i].strip_prefix("--") {
            let v = if i + 1 < args.len() && !args[i + 1].is_empty() && !args[i + 1].starts_with("--") { i += 1; args[i].clone() } else { "true".to_string() };
            match out.iter_mut().find(|(kk, _)| kk == k) { Some(e) => e.1 = v, None => out.push((k.to_string(), v)) }
        }
        i += 1;
    }
    out
}
pub fn opt<'a>(opts: &'a [(String, String)], k: &str) -> Option<&'a str> {
    opts.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.as_str()).filter(|v| !v.is_empty())
}
/// `+(opt.x || default)` for counts.
pub fn opt_num(opts: &[(String, String)], k: &str, default: f64) -> f64 {
    match opt(opts, k) { Some(v) => v.trim().parse::<f64>().unwrap_or(f64::NAN), None => default }
}

/// An ordered string-keyed counter (a JavaScript object used as a tally keeps its keys in insertion order).
#[derive(Clone, Debug, Default)]
pub struct Tally(pub Vec<(String, i64)>);
impl Tally {
    pub fn add(&mut self, k: &str, n: i64) {
        match self.0.iter_mut().find(|(kk, _)| kk == k) { Some(e) => e.1 += n, None => self.0.push((k.to_string(), n)) }
    }
    pub fn get(&self, k: &str) -> i64 { self.0.iter().find(|(kk, _)| kk == k).map_or(0, |e| e.1) }
    pub fn merge(&mut self, o: &Tally) { for (k, v) in &o.0 { self.add(k, *v); } }
    /// Object.entries(x).sort((a, b) => b[1] - a[1]) (stable)
    pub fn sorted_desc(&self) -> Vec<(String, i64)> {
        let mut v = self.0.clone();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v
    }
    /// As JSON.stringify writes the object: keys that are array indices ("5") first in ascending order, then the rest
    /// in insertion order.
    pub fn to_json(&self) -> serde_json::Value {
        let index = |k: &str| -> Option<u32> {
            if k.is_empty() || (k.len() > 1 && k.starts_with('0')) || !k.bytes().all(|b| b.is_ascii_digit()) { return None; }
            k.parse::<u32>().ok().filter(|&n| n != u32::MAX)
        };
        let mut ints: Vec<(u32, &String, i64)> = self.0.iter().filter_map(|(k, v)| index(k).map(|n| (n, k, *v))).collect();
        ints.sort_by_key(|e| e.0);
        let mut m = serde_json::Map::new();
        for (_, k, v) in ints { m.insert(k.clone(), v.into()); }
        for (k, v) in &self.0 { if index(k).is_none() { m.insert(k.clone(), (*v).into()); } }
        serde_json::Value::Object(m)
    }
}

/// JSON.stringify(value, null, indent)
pub fn json_pretty(v: &serde_json::Value, indent: usize) -> String {
    use serde::Serialize;
    let ind = " ".repeat(indent);
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(ind.as_bytes());
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).unwrap();
    String::from_utf8(buf).unwrap()
}
