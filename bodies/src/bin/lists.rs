//! `lists STANDARD KERN`: reads the footprints and writes lists of the models they need, one call of a script per line.
//!
//! What a footprint says, its name and its pads, decides on the body, the number of legs, which are missing and the metal below.
//! Heights, spans and the legs themselves come from the tables in here, by the outline standards (JEDEC MO-153, MS-012, MS-026 and so on).
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone)]
struct Pad { number: String, x: f64, y: f64, w: f64, h: f64 }

#[derive(Debug)]
struct Footprint { name: String, pads: Vec<Pad> }

/// The numbers after `word` up to the next bracket.
fn numbers(text: &str, word: &str) -> Vec<f64> {
    let Some(at) = text.find(word) else { return vec![] };
    let rest = &text[at + word.len()..];
    rest[..rest.find(')').unwrap_or(rest.len())].split_whitespace().filter_map(|n| n.parse().ok()).collect()
}

fn read(path: &Path) -> Option<Footprint> {
    let text = std::fs::read_to_string(path).ok()?;
    let pads = text.split("(pad \"").skip(1).filter(|p| p.contains("F.Cu") || p.contains("*.Cu")).filter_map(|p| {
        let (at, size) = (numbers(p, "(at "), numbers(p, "(size "));
        let turned = at.get(2).is_some_and(|t| (t.rem_euclid(180.0) - 90.0).abs() < 1.0);
        let (w, h) = if turned { (size.get(1)?, size.first()?) } else { (size.first()?, size.get(1)?) };
        Some(Pad { number: p.split('"').next()?.to_owned(), x: *at.first()?, y: -*at.get(1)?, w: *w, h: *h })
    }).collect();
    Some(Footprint { name: path.file_stem()?.to_str()?.to_owned(), pads })
}

/// `EP3x4.2mm` with the word `_EP`.
fn size(name: &str, word: &str) -> Option<[f64; 2]> {
    let rest = &name[name.find(word)? + word.len()..];
    let (x, y) = rest[..rest.find("mm")?].split_once('x')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

/// The size of the body: the first `_AxBmm`.
fn body(name: &str) -> Option<[f64; 2]> {
    name.split('_').find_map(|p| {
        let (x, y) = p.strip_suffix("mm")?.split_once('x')?;
        Some([x.parse().ok()?, y.parse().ok()?])
    })
}

fn pitch(name: &str) -> Option<f64> {
    name.split('_').find_map(|p| p.strip_prefix('P')?.strip_suffix("mm")?.parse().ok())
}

/// What the model is called: holes and the opening in the paint are not part of it, if the metal below is as large as it says.
fn model_name(name: &str) -> String {
    name.split("_ThermalVias").next().unwrap_or(name).to_owned()
}

#[derive(Debug)]
struct Rows { nx: usize, ny: usize, gaps: Vec<usize> }

/// Counts places for contacts along the sides, and those where none is.
fn rows(f: &Footprint, pitch: f64, apart: bool) -> Option<Rows> {
    let outer: Vec<&Pad> = f.pads.iter().filter(|p| !p.number.is_empty() && (p.w / p.h > 1.15 || p.h / p.w > 1.15 || !apart)).collect();
    let right = outer.iter().map(|p| p.x).fold(0.0, f64::max);
    let back = outer.iter().map(|p| p.y).fold(0.0, f64::max);
    let sides: Vec<&&Pad> = outer.iter().filter(|p| (p.x.abs() - right).abs() < 0.3 && p.w > p.h).collect();
    let ends: Vec<&&Pad> = outer.iter().filter(|p| (p.y.abs() - back).abs() < 0.3 && p.h > p.w).collect();
    let count = |v: f64| (2.0 * v / pitch).round() as usize + 1;
    let ny = if sides.is_empty() { 0 } else { count(sides.iter().map(|p| p.y.abs()).fold(0.0, f64::max)) };
    let nx = if ends.is_empty() { 0 } else { count(ends.iter().map(|p| p.x.abs()).fold(0.0, f64::max)) };
    let mut gaps = vec![];
    for i in 0..2 * (nx + ny) {
        let along = |n: usize, k: usize| ((n as f64 - 1.0) / 2.0 - k as f64) * pitch;
        let (is_side, sign, t) = match i {
            i if i < ny => (true, -1.0, along(ny, i)),
            i if i < ny + nx => (false, -1.0, -along(nx, i - ny)),
            i if i < 2 * ny + nx => (true, 1.0, -along(ny, i - ny - nx)),
            i => (false, 1.0, along(nx, i - 2 * ny - nx)),
        };
        let is_there = if is_side { sides.iter().any(|p| p.x * sign > 0.0 && (p.y - t).abs() < 0.06) }
            else { ends.iter().any(|p| p.y * sign > 0.0 && (p.x - t).abs() < 0.06) };
        if !is_there { gaps.push(i + 1); }
    }
    Some(Rows { nx, ny, gaps })
}

fn nearest<T: Copy>(table: &[(f64, T)], at: f64) -> T {
    table.iter().min_by(|a, b| (a.0 - at).abs().total_cmp(&(b.0 - at).abs())).expect("no table is empty").1
}

/// Over the toes, by the width of the body.
const SPANS: &[(f64, f64)] = &[(3.0, 4.9), (3.9, 6.0), (4.4, 6.4), (5.3, 7.8), (6.1, 8.1), (7.5, 10.3), (8.0, 10.0), (10.16, 11.76),
    (11.8, 13.4), (12.4, 14.0), (14.4, 16.0), (16.4, 18.0), (18.4, 20.0)];

/// Height, gap below, thickness and foot of a leg.
struct Shape { a: f64, a1: f64, c: f64, foot: f64 }

fn shape(family: &str, w: f64) -> Option<Shape> {
    let (a, a1, c, foot) = match family {
        "SOIC" | "SO" | "SOP" if w > 7.0 => (2.5, 0.2, 0.25, 0.84),
        "SOIC" | "SO" | "SOP" if w > 5.0 => (2.0, 0.15, 0.2, 0.7),
        "SOP" if w > 4.0 => (2.0, 0.1, 0.2, 0.6),
        "SOIC" | "SO" => (1.6, 0.15, 0.2, 0.66),
        "HSOP" | "HTSOP" => (1.6, 0.06, 0.2, 0.66),
        "QSOP" => (1.6, 0.15, 0.2, 0.66),
        "SSOP" if w > 7.0 => (2.5, 0.25, 0.2, 0.75),
        "SSOP" if w < 4.0 => (1.6, 0.15, 0.2, 0.66),
        "SSOP" if w < 5.0 => (1.35, 0.1, 0.15, 0.5),
        "SSOP" => (1.85, 0.1, 0.2, 0.75),
        "TSSOP" | "VSSOP" if w < 3.5 => (1.0, 0.1, 0.15, 0.55),
        "TSSOP" => (1.1, 0.1, 0.13, 0.6),
        "HTSSOP" | "ETSSOP" => (1.1, 0.05, 0.13, 0.6),
        "MSOP" => (1.0, 0.1, 0.15, 0.55),
        "HVSSOP" => (1.0, 0.05, 0.15, 0.55),
        "TSOP" => (1.1, 0.1, 0.13, 0.55),
        "LQFP" => (1.5, 0.1, 0.14, 0.6),
        "EQFP" => (1.5, 0.05, 0.14, 0.6),
        "TQFP" => (1.1, 0.1, 0.14, 0.6),
        "HTQFP" => (1.1, 0.05, 0.14, 0.6),
        "PQFP" if w > 20.0 => (3.75, 0.35, 0.17, 0.75),
        "PQFP" if w > 12.0 => (2.95, 0.25, 0.16, 0.88),
        "PQFP" => (2.2, 0.15, 0.16, 0.8),
        _ => return None,
    };
    Some(Shape { a, a1, c, foot })
}

fn width(family: &str, pitch: f64) -> f64 {
    let fine = if family.ends_with("TSSOP") { 0.24 } else { 0.3 };
    nearest(&[(2.54, 0.41), (1.27, 0.41), (1.0, 0.4), (0.8, 0.37), (0.65, fine), (0.635, 0.25), (0.5, 0.22), (0.4, 0.18)], pitch)
}

/// The words before the number of legs.
fn family(name: &str) -> Option<&str> {
    let known = ["SOIC", "SOP", "SO", "HSOP", "HTSOP", "QSOP", "SSOP", "TSSOP", "VSSOP", "HTSSOP", "ETSSOP", "MSOP", "HVSSOP", "TSOP", "LQFP", "EQFP",
        "TQFP", "HTQFP", "PQFP", "SOJ"];
    name.split(['_', '-']).find(|p| known.contains(p)).or(name.contains("PDSO").then_some("SOIC"))
}

fn short(v: f64) -> String { format!("{}", (v * 1000.0).round() / 1000.0) }

fn join(all: &[f64]) -> String { all.iter().map(|v| short(*v)).collect::<Vec<_>>().join(",") }

/// Metal that shows below: what is free of paint, but never up to the edge of the body.
fn metal(name: &str, w: f64, d: f64) -> [f64; 2] {
    let [x, y] = size(name, "_Mask").or(size(name, "_EP")).unwrap_or([0.0; 2]);
    if x == 0.0 { [0.0; 2] } else { [x.min(w - 0.6), y.min(d - 0.5)] }
}

fn gull(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let family = family(&name)?;
    let (p, [mut w, mut d]) = if name.contains("PDSO-G8") {
        if name.contains("3x3mm") { (0.65, [3.0, 3.0]) } else { (1.27, [3.9, 4.9]) }
    } else { (pitch(&name)?, body(&name)?) };
    let r = rows(f, p, true)?;
    let is_flat_pack = family.ends_with("QFP");
    // Some names say the length first.
    if !is_flat_pack && (r.ny as f64 - 1.0) * p + 0.4 > d { std::mem::swap(&mut w, &mut d); }
    let family = if name.contains("PDSO-G8_3x3") { "VSSOP" } else { family };
    let right = f.pads.iter().filter(|q| q.w > q.h * 1.15 && !q.number.is_empty()).map(|q| (q.x + q.w / 2.0, q.x - q.w / 2.0)).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
    if family == "SOJ" {
        return Some(format!("jay(\"{library}/{name}\",{},{})", r.ny, join(&[p, w, d])) + "\n");
    }
    let s = shape(family, w)?;
    let span = if name.starts_with("MO112") { w + 3.9 } else {
        match family {
            "PQFP" if w > 20.0 => w + 3.2,
            "PQFP" if name.contains("52_10x10") => w + 3.9,
            "PQFP" => w + 3.2,
            f if f.ends_with("QFP") => w + 2.0,
            "SOP" if w < 5.0 => 6.75,
            "SSOP" if w < 5.0 && p > 1.0 => 7.0,
            _ => nearest(SPANS, w),
        }
    };
    // The toe has to stand on the pad.
    let (toe, heel) = (span / 2.0, span / 2.0 - s.foot);
    if toe > right.0 + 0.01 || heel < right.1 - 0.15 { eprintln!("{name}: the foot from {heel:.2} to {toe:.2} is not on the pad from {:.2} to {:.2}", right.1, right.0); }
    let [ew, ed] = metal(&name, w, d);
    let bevel = if matches!(family, "SOIC" | "SO") && w < 8.0 { if w > 7.0 { 0.4 } else { 0.3 } } else { 0.0 };
    let mut line = format!("gull(\"{library}/{name}\",{},{},{}", r.nx, r.ny, join(&[p, w, d, span, s.a, if ew > 0.0 { s.a1.min(0.06) } else { s.a1 }, width(family, p), s.c, s.foot, bevel, ew, ed]));
    if !r.gaps.is_empty() { line += &format!(",gaps={:?}", r.gaps).replace(", ", ","); }
    if let Some([x, y]) = size(&name, "_TopEP") { line += &format!(",tw={},td={}", short(x), short(y)); }
    Some(line + ")\n")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [standard, kern] = &args[..] else { return Err("lists STANDARD KERN".into()) };
    type Maker = fn(&str, &Footprint) -> Option<String>;
    let libraries: &[(&str, &str, Maker)] = &[("Package_SO", "from gull import gull\nfrom jay import jay\n", gull), ("Package_QFP", "from gull import gull\n", gull)];
    for (library, head, make) in libraries {
        let mut files: Vec<_> = std::fs::read_dir(Path::new(standard).join(format!("{library}.pretty")))?.flatten().map(|f| f.path()).collect();
        files.sort();
        let mut lines: BTreeMap<String, String> = BTreeMap::new();
        let mut left = BTreeSet::new();
        for f in files.iter().filter_map(|f| read(f)) {
            let name = model_name(&f.name);
            if lines.contains_key(&name) { continue; }
            match make(library, &f) { Some(l) => { lines.insert(name, l); } None => { left.insert(name); } }
        }
        println!("{library}: {} models, {} footprints without", lines.len(), left.len());
        for l in left { println!("  {l}"); }
        let text = format!("# Written by the tool `lists` from the footprints: change the tool, not this list.\n{head}{}", lines.values().cloned().collect::<String>());
        std::fs::write(Path::new(kern).join(format!("{}.kern", library.to_lowercase())), text)?;
    }
    Ok(())
}
