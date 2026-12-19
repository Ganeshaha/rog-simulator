//! Reads a dump written by after/verify/dump.py (inputs and outputs of the Python pure functions) and reproduces every output.
use crate::rules::*;
use crate::trace::*;
use serde_json::Value;

pub fn cfg_from(v: &Value) -> Config {
    Config {
        extra: v["extra"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect(),
        strict: v["strict"].as_bool().unwrap(), no_intent: v["no_intent"].as_bool().unwrap(), opal: v["opal"].as_bool().unwrap(),
        grasp: v["grasp"].as_u64().unwrap() as u8, loop_test: v["loop"].as_bool().unwrap(), necro_cap: true, dominance: false, necro_early: 8, necro_main: false, goryo_exile: false, adn_fix: false, gris2: false, adn_own: false, necro_gris: false, adn_life: false, adn_margin: 1, led_loop: false, led_breach: false, breach_escape: false, led_fuel: 3, consult_cost: 1, consult_no_oracle: false, more_tutors: false,
    }
}

/// the dump writes card names as indices into its "names" table (-1 = the empty name)
struct Tab<'a> { r: &'a Rules, names: Vec<String> }
impl<'a> Tab<'a> {
    fn one(&self, x: &Value) -> Id { let i = x.as_i64().unwrap() as usize; self.r.id(&self.names[i]).unwrap_or_else(|| panic!("unknown card {}", self.names[i])) }
    fn ids(&self, v: &Value) -> Vec<Id> { v.as_array().unwrap().iter().map(|x| self.one(x)).collect() }
    fn set(&self, v: &Value) -> Set { Set::from_ids(&self.ids(v)) }
    fn opt_ids(&self, v: &Value) -> Vec<Option<Id>> { v.as_array().unwrap().iter().map(|x| if x.as_i64().unwrap() < 0 { None } else { Some(self.one(x)) }).collect() }
}

pub struct Report { pub name: String, pub total: usize, pub mismatches: usize, pub first: Vec<String> }
impl Report { fn new(n: &str) -> Report { Report { name: n.into(), total: 0, mismatches: 0, first: vec![] } }
    fn rec(&mut self, ok: bool, msg: impl FnOnce() -> String) { self.total += 1; if !ok { self.mismatches += 1; if self.first.len() < 5 { self.first.push(msg()); } } } }

pub fn verify_dump(trace_path: &str, dump_path: &str) -> Result<Vec<Report>, String> {
    let d: Value = serde_json::from_slice(&std::fs::read(dump_path).map_err(|e| format!("{}: {}", dump_path, e))?).map_err(|e| e.to_string())?;
    let cfg = cfg_from(&d["cfg"]);
    let mut tr = Trace::read(trace_path)?;
    tr.apply_standin(d["cfg"]["standin"].as_str().unwrap_or(""));
    let w = World::new(tr, if d.get("necro_games").is_some() { cfg.for_necro() } else { cfg });
    if d.get("positions").is_some() || d.get("necro_games").is_some() { return Ok(verify_parse(&w, &d)); }
    let r = &w.rules;
    let tab = Tab { r, names: d["names"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect() };
    let (ids, set, opt_ids) = (|v: &Value| tab.ids(v), |v: &Value| tab.set(v), |v: &Value| tab.opt_ids(v));
    let mut reps = vec![];
    let none = Set::new();

    let mut rep = Report::new("mana");
    for c in d["mana"].as_array().unwrap_or(&vec![]) {
        let got = r.mana(&set(&c["pool"]), c["ld"].as_bool().unwrap(), c["lo"].as_i64().unwrap() as i32, c["led"].as_bool().unwrap(), c["start"].as_i64().unwrap() as i32, c["art"].as_i64().unwrap() as i32);
        let o = &c["out"];
        let exp = (o[0].as_i64().unwrap() as i32, o[1].as_i64().unwrap() as i32, o[2].as_i64().unwrap() as i32);
        rep.rec(got == exp, || format!("{} -> rust {:?} python {:?}", c, got, exp));
    }
    reps.push(rep);

    let mut rep = Report::new("ways");
    for c in d["ways"].as_array().unwrap_or(&vec![]) {
        let piece = tab.one(&c["piece"]);
        let used_ids = ids(&c["used"]);
        let used = match used_ids.len() { 0 => Used::none(), 1 => Used::one(used_ids[0]), _ => Used::two(used_ids[0], used_ids[1]) };
        let got = r.ways(piece, &set(&c["pool"]), &set(&c["lib"]), c["tops"].as_i64().unwrap() as i32, &set(&c["stage1"]), &used, c["bo"].as_bool().unwrap(), &set(&c["gy"]));
        let exp = c["out"].as_array().unwrap();
        let mut ok = got.len() == exp.len();
        if ok {
            for (g, e) in got.iter().zip(exp) {
                let eu = ids(&e[1]);
                if g.cost as i64 != e[0].as_i64().unwrap() || g.used.ids() != &eu[..] || g.tops as i64 != e[2].as_i64().unwrap() || g.chance != e[3].as_f64().unwrap() { ok = false; }
            }
        }
        rep.rec(ok, || format!("{} -> rust {:?}", c, got));
    }
    reps.push(rep);

    let mut rep = Report::new("wins");
    for c in d["wins"].as_array().unwrap_or(&vec![]) {
        let got = r.wins(&set(&c["pool"]), &set(&c["stage1"]), &set(&c["lib"]), c["ld"].as_bool().unwrap(), c["lo"].as_i64().unwrap() as i32,
            c["tops"].as_i64().unwrap() as i32, c["oracle"].as_bool().unwrap(), c["start"].as_i64().unwrap() as i32, &set(&c["gy"]), c["art"].as_i64().unwrap() as i32);
        let o = &c["out"];
        rep.rec(got.0 == o[0].as_f64().unwrap() && got.1 == o[1].as_bool().unwrap(), || format!("{} -> rust {:?}", c, got));
    }
    reps.push(rep);

    let mut rep = Report::new("sample");
    for c in d["samples"].as_array().unwrap_or(&vec![]) {
        let p = &c["p"];
        let bf: Vec<&str> = p["bf"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        let played_min = p["played"].as_array().unwrap().iter().map(|x| x[0].as_i64().unwrap() as i32).min();
        let turn = p["turn"].as_i64().unwrap() as i32;
        let core = PositionCore {
            left: p["left"].as_i64().unwrap() as i32, fetches: p["fetches"].as_i64().unwrap() as i32, turn, land_drop: p["land_drop"].as_bool().unwrap(),
            first_played: played_min.unwrap_or(turn), vamp: p["vamp"].as_i64().unwrap() as i32, seal: p["seal"].as_i64().unwrap() as i32, reanimate: p["reanimate"].as_bool().unwrap(),
            bf_land: bf.iter().map(|k| w.kind(k).map_or(false, |i| w.land_kind[i])).collect(), bf_tomb: bf.iter().map(|k| *k == "TOMB").collect(), wishclaw: bf.contains(&"WISHCLAW"), chain: (0, 0),
        };
        let got = r.sample_core(&core, &ids(&c["lib"]), &ids(&c["hand"]), &opt_ids(&c["out"]), c["cap"].as_i64().unwrap() as i32, c["oracle"].as_bool().unwrap());
        let o = &c["res"];
        rep.rec(got.0 == o[0].as_f64().unwrap() && got.1 == o[1].as_bool().unwrap() && got.2 as i64 == o[2].as_i64().unwrap(), || format!("{} -> rust {:?}", c, got));
    }
    reps.push(rep);

    let mut rep = Report::new("necro_sample");
    for c in d["necro"].as_array().unwrap_or(&vec![]) {
        let keep: Vec<String> = c["keep"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        let got = r.necro_core(&keep, c["rog"].as_bool().unwrap(), c["loss"].as_i64().unwrap() as i32, &ids(&c["lib"]), &ids(&c["hand"]), &ids(&c["out"]));
        let exp = c["res"].as_array().unwrap();
        let ok = got.len() == exp.len() && got.iter().zip(exp).all(|(g, e)| g.0 == e[0].as_str().unwrap() && g.1 == e[1].as_f64().unwrap());
        rep.rec(ok, || format!("{} -> rust {:?}", c, got));
    }
    reps.push(rep);
    let _ = none;
    Ok(reps)
}

/// the trace reader: positions (convert) and Necropotence games as the Python extracts them
fn verify_parse(w: &World, d: &Value) -> Vec<Report> {
    let kn = |i: usize| w.trace.kind_keys[i].clone();
    // kinds the trace does not define (the commander, ROG) are '' on the Rust side, as `take` drops them
    let strs = |v: &Value| -> Vec<String> { v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect() };
    let known = |v: Vec<String>| -> Vec<String> { v.into_iter().map(|s| if w.kind(&s).is_some() { s } else { String::new() }).collect() };
    let known_only = |v: Vec<String>| -> Vec<String> { v.into_iter().filter(|s| w.kind(s).is_some()).collect() };
    let mut reps = vec![];
    if let Some(ps) = d.get("positions").and_then(|x| x.as_array()) {
        let mut rep = Report::new("parse_position");
        let got = crate::convert::positions(w);
        rep.rec(got.len() == ps.len(), || format!("position count rust {} python {}", got.len(), ps.len()));
        for (g, p) in got.iter().zip(ps) {
            let c = &g.core;
            let ok = c.left as i64 == p["left"].as_i64().unwrap() && c.fetches as i64 == p["fetches"].as_i64().unwrap() && c.turn as i64 == p["turn"].as_i64().unwrap()
                && c.land_drop == p["land_drop"].as_bool().unwrap() && c.vamp as i64 == p["vamp"].as_i64().unwrap() && c.seal as i64 == p["seal"].as_i64().unwrap()
                && g.reanimate == p["reanimate"].as_bool().unwrap() && c.first_played as i64 == p["first_played"].as_i64().unwrap()
                && g.hand.iter().map(|&i| kn(i)).collect::<Vec<_>>() == known_only(strs(&p["hand"])) && g.lib.iter().map(|&i| kn(i)).collect::<Vec<_>>() == known_only(strs(&p["lib"]))
                && g.bf.iter().map(|i| i.map_or(String::new(), kn)).collect::<Vec<_>>() == known(strs(&p["bf"]));
            rep.rec(ok, || format!("{} vs rust left={} fetches={} turn={} land_drop={} vamp={} seal={} first={} reanimate={} hand={:?} bf={:?}", p.to_string().chars().take(200).collect::<String>(), c.left, c.fetches, c.turn, c.land_drop, c.vamp, c.seal, c.first_played, g.reanimate, g.hand.iter().map(|&i| kn(i)).collect::<Vec<_>>(), g.bf.iter().map(|i| i.map_or(String::new(), kn)).collect::<Vec<_>>()));
        }
        reps.push(rep);
    }
    if let Some(gs) = d.get("necro_games").and_then(|x| x.as_array()) {
        let mut rep = Report::new("parse_necro");
        let got = crate::necro::necro_games(w);
        rep.rec(got.len() == gs.len(), || format!("necro game count rust {} python {}", got.len(), gs.len()));
        for (g, p) in got.iter().zip(gs) {
            let ok = g.rog == p["rog"].as_bool().unwrap() && g.loss as i64 == p["loss"].as_i64().unwrap()
                && g.hand0.iter().map(|&i| kn(i)).collect::<Vec<_>>() == known_only(strs(&p["hand0"])) && g.bf0.iter().map(|&i| kn(i)).collect::<Vec<_>>() == known_only(strs(&p["bf0"]))
                && g.lib0.iter().map(|&i| kn(i)).collect::<Vec<_>>() == known_only(strs(&p["lib0"]));
            rep.rec(ok, || format!("{} vs rust loss={} rog={}", p, g.loss, g.rog));
        }
        reps.push(rep);
    }
    reps
}

/// pod.py: card flags and the London mulligan with the shuffles given
pub fn verify_pod(pod: &crate::pod::Pod, d: &Value) -> Vec<Report> {
    let mut reps = vec![];
    let names: Vec<String> = d["names"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let mut rep = Report::new("pod_info");
    for c in d["cards"].as_array().unwrap() {
        let n = c["name"].as_str().unwrap();
        let i = pod.cards.idx[n];
        let ok = pod.cards.land[i] == c["land"].as_bool().unwrap() && pod.cards.fast[i] == c["fast"].as_bool().unwrap() && pod.cards.blue[i] == c["blue"].as_bool().unwrap() && pod.prio(i) as i64 == c["prio"].as_i64().unwrap();
        rep.rec(ok, || format!("{} rust land={} fast={} blue={} prio={}", c, pod.cards.land[i], pod.cards.fast[i], pod.cards.blue[i], pod.prio(i)));
    }
    reps.push(rep);
    let mut rep = Report::new("pod_mulligan");
    let to_idx = |v: &Value| -> Vec<usize> { v.as_array().unwrap().iter().map(|x| pod.cards.idx[&names[x.as_i64().unwrap() as usize]]).collect() };
    for c in d["cases"].as_array().unwrap() {
        let rule = c["rule"].as_u64().unwrap() as u8;
        let mut got = None;
        for (m, p) in c["perms"].as_array().unwrap().iter().enumerate() {
            if let Some((h, l)) = pod.try_keep(&to_idx(p), m as i32, rule) { got = Some((h, l, m as i64)); break; }
        }
        let exp = &c["out"];
        let ok = match &got { Some((h, l, m)) => *h == to_idx(&exp[0]) && *l == to_idx(&exp[1]) && *m == exp[2].as_i64().unwrap(), None => false };
        rep.rec(ok, || format!("case rule {} -> rust {:?}", rule, got.as_ref().map(|g| (g.0.len(), g.2))));
    }
    reps.push(rep);
    reps
}
