//! `lists STANDARD KERN`: reads the footprints and writes lists of the models they need, one call of a script per line.
//!
//! What a footprint says, its name and its pads, decides on the body, the number of legs, which are missing and the metal below.
//! Heights, spans and the legs themselves come from the tables in here, by the outline standards (JEDEC MO-153, MS-012, MS-026 and so on).
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone)]
struct Pad { number: String, x: f64, y: f64, w: f64, h: f64, drilled: bool }

#[derive(Debug)]
struct Footprint {
    name: String,
    pads: Vec<Pad>,
    /// Without copper, for pegs: x, y and how wide.
    holes: Vec<[f64; 3]>,
    /// Of the body, as the description has it: `4 x 4 mm`.
    size: Option<[f64; 2]>,
    /// The body as it is drawn: lower left and upper right corner, y to the back.
    fab: [[f64; 2]; 2],
}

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
        Some(Pad { number: p.split('"').next()?.to_owned(), x: *at.first()?, y: -*at.get(1)?, w: *w, h: *h, drilled: p.contains("(drill") })
    }).collect();
    let holes = text.split("(pad \"").skip(1).filter(|p| p.contains("np_thru_hole")).filter_map(|p| { let (at, d) = (numbers(p, "(at "), numbers(p, "(drill ")); Some([*at.first()?, -*at.get(1)?, *d.first()?]) }).collect();
    let about = text.split("(descr \"").nth(1).and_then(|t| t.split('"').next()).unwrap_or("");
    let size = about.split(", ").find_map(|p| {
        let (x, y) = p.strip_suffix(" mm")?.split_once(" x ")?;
        Some([x.parse().ok()?, y.parse().ok()?])
    });
    Some(Footprint { name: path.file_stem()?.to_str()?.to_owned(), pads, holes, size, fab: drawn(&text) })
}

/// Around what is drawn of the body.
fn drawn(text: &str) -> [[f64; 2]; 2] {
    let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
    let mut add = |x: f64, y: f64| {
        low = [low[0].min(x), low[1].min(-y)];
        high = [high[0].max(x), high[1].max(-y)];
    };
    for shape in text.split("\n\t(").filter(|s| s.contains("\"F.Fab\"") && !s.starts_with("fp_text") && !s.starts_with("property")) {
        let (a, b, c) = (numbers(shape, "(start "), numbers(shape, "(end "), numbers(shape, "(center "));
        if let ([x, y], [ex, ey]) = (&c[..], &b[..]) {
            let r = (x - ex).hypot(y - ey);
            add(x - r, y - r);
            add(x + r, y + r);
            continue;
        }
        for p in [a, b] { if let [x, y] = p[..] { add(x, y); } }
        for p in shape.split("(xy ").skip(1) {
            let n: Vec<f64> = p.split(')').next().unwrap_or("").split_whitespace().filter_map(|n| n.parse().ok()).collect();
            if let [x, y] = n[..] { add(x, y); }
        }
    }
    [low, high]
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

/// What the model is called: holes below it and larger pads change nothing about a part. Falkonda does the same (`find.rs` of `ecad-space`).
fn model_name(name: &str) -> String {
    let mut name = name;
    for end in ["_ThermalVias", "_Pad", "_HandSold", "_Handsold"] {
        name = name.split(end).next().unwrap_or(name);
    }
    name.replace("_LongPads", "")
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

fn nolead(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let (p, [w, d]) = (pitch(&name)?, body(&name)?);
    let [x, y] = size(&name, "_EP").unwrap_or([0.0; 2]);
    let r = rows(f, p, true)?;
    let word = name.split(['_', '-']).find(|w| ["QFN", "DFN", "SON", "FPN", "MLF", "MLPQ"].iter().any(|k| w.ends_with(k)))?;
    let a = match word {
        "VQFN" | "MLPQ" | "VDFN" | "VSON" => 0.9,
        "WQFN" | "WDFN" | "WSON" | "TQFN" | "TDFN" | "WFDFPN" => 0.75,
        "UQFN" | "UDFN" | "USON" | "HUSON" | "UFDFPN" | "UFQFPN" => 0.55,
        "HXQFN" => 0.48,
        _ => 0.85,
    };
    let b = nearest(&[(0.4, 0.2), (0.5, 0.25), (0.65, 0.3), (0.8, 0.35)], p);
    // Contacts keep away from the metal in the middle.
    let usual: f64 = nearest(&[(0.4, 0.4), (0.5, 0.4), (0.65, 0.45), (0.8, 0.5)], p);
    let free = if r.nx > 0 { ((w - x) / 2.0).min((d - y) / 2.0) } else { (w - x) / 2.0 } - 0.2;
    let l = if x > 0.0 { usual.min(free).max(0.2) } else { usual };
    let mut line = format!("nolead(\"{library}/{name}\",{},{},{}", r.nx, r.ny, join(&[p, w, d, a, b, l, x, y]));
    if r.nx + r.ny == 0 { return None; }
    if !r.gaps.is_empty() { line += &format!(",gaps={:?}", r.gaps).replace(", ", ","); }
    Some(line + ")\n")
}

/// Length and width by the metric code, such as `_1608Metric`.
fn metric(name: &str) -> Option<[f64; 2]> {
    let code = name.split('_').find_map(|p| p.strip_suffix("Metric"))?;
    let n: f64 = code.parse().ok()?;
    let (l, w) = ((n / 100.0).floor() / 10.0, (n % 100.0) / 10.0);
    // The 52 of 3652 and so on is the way from contact to contact.
    Some(if code == "3652" { [w, l] } else { [l, w] })
}

fn chip(library: &str, f: &Footprint) -> Option<String> {
    if f.name.contains("Shunt") { return None; }
    let name = model_name(&f.name);
    let full = format!("{library}/{name}");
    let first = name.split('_').next()?;
    if first == "CP" && name.contains("EIA") {
        // Length, width and height, as in 7343-31.
        let code = name.strip_prefix("CP_EIA-")?.split('_').next()?;
        let (size, high) = code.split_once('-')?;
        let n: f64 = size.parse().ok()?;
        let (l, w) = ((n / 100.0).floor() / 10.0, (n % 100.0) / 10.0);
        let h: f64 = high.parse::<f64>().ok()? / if high.len() == 3 { 100.0 } else { 10.0 };
        let (wide, pad) = nearest(&[(2.0, (0.9, 0.5)), (3.2, (1.2, 0.8)), (3.5, (2.2, 0.8)), (6.0, (2.2, 1.3)), (7.3, (2.4, 1.3))], l);
        let wide = if w > 5.0 { 4.1 } else { wide };
        return Some(format!("moulded(\"{full}\",{},{})\n", join(&[l, w, 0.96 * h, pad, wide]), if l > 5.0 { "0.4" } else { "0" }));
    }
    if name.contains("_Elec_") {
        let (d, h) = name.rsplit('_').next()?.split_once('x')?;
        return Some(format!("can(\"{full}\",{d},{h}{})\n", if first == "C" { ",False" } else { "" }));
    }
    let [l, w] = metric(&name)?;
    Some(match first {
        "R" | "Fuse" => {
            let (h, upper, lower) = nearest(&[(0.4, (0.13, 0.1, 0.1)), (0.6, (0.23, 0.12, 0.15)), (1.0, (0.35, 0.2, 0.25)), (1.6, (0.45, 0.3, 0.3)), (2.0, (0.5, 0.4, 0.4)),
                (2.5, (0.55, 0.5, 0.5)), (3.2, (0.55, 0.5, 0.5)), (4.5, (0.6, 0.5, 0.5)), (5.0, (0.6, 0.6, 0.6)), (6.3, (0.6, 0.6, 0.6)), (7.1, (0.6, 0.6, 1.2))], l);
            format!("resistor(\"{full}\",{}{})\n", join(&[l, w, h, upper, lower]), if first == "Fuse" { ",\"green_glaze\"" } else { "" })
        }
        "LED" => {
            let (h, band): (f64, f64) = nearest(&[(1.0, (0.45, 0.22)), (1.6, (0.6, 0.3)), (2.0, (0.8, 0.4)), (3.2, (1.1, 0.5))], l);
            format!("led(\"{full}\",{})\n", join(&[l, w, h, band]))
        }
        "C" | "L" | "D" => {
            let (h, band): (f64, f64) = nearest(&[(0.4, (0.2, 0.1)), (0.6, (0.3, 0.15)), (1.0, (0.5, 0.25)), (1.3, (1.0, 0.25)), (1.6, (0.8, 0.35)), (2.0, (1.25, 0.5)), (3.2, (1.6, 0.5)),
                (4.5, (1.7, 0.6)), (5.2, (1.1, 0.8)), (5.7, (2.0, 0.65)), (8.0, (1.2, 1.2))], l);
            let stuff = match first { "C" => "ceramic", "L" => "ferrite", _ => "epoxy" };
            let h = if first == "D" { h.min(0.5 * w).min(1.2) } else { h.min(w) };
            format!("capacitor(\"{full}\",{},\"{stuff}\")\n", join(&[l, w, h, band]))
        }
        _ => return None,
    })
}

/// Heights that the name does not say, in millimetres.
const COILS: &[(&str, f64)] = &[("NR-20", 1.2), ("NR-24", 1.2), ("NR-30", 1.5), ("NR-40", 1.8), ("NR-50", 2.0), ("NR-60", 2.8), ("NR-80", 4.0), ("NR-10050", 5.0),
    ("MD-16", 1.0), ("MD-20", 1.2), ("MD-30", 1.5), ("MD-40", 1.8), ("MD-50", 2.0), ("XAL1010", 10.0), ("XAL1510", 10.0), ("XAL1580", 8.0), ("IHLP-1212", 2.0), ("IHLP-1616", 2.0),
    ("IHLP-2020", 3.0), ("IHLP-2525", 3.0), ("IHLP-3232", 4.0), ("IHLP-4040", 4.0), ("IHLP-5050", 5.0), ("IHLP-6767", 7.0), ("IHSM-3825", 4.45), ("IHSM", 6.35),
    ("MSS1583", 8.3), ("SRR1208", 8.0), ("WE-PD-Typ", 4.5), ("WE-PD2", 5.4), ("WE-PDF", 6.4), ("PA4340", 3.0), ("PA4341", 3.0), ("MWSA1204", 4.0), ("MWSA1205", 5.0),
    ("MWSA1206", 6.0), ("2213", 13.0), ("DLG-0302", 2.0), ("DLG-0403", 3.2), ("DLG-0504", 4.5), ("DLG-0703", 3.5), ("DLG-0705", 5.0), ("DLG-1004", 4.0), ("DLG-1005", 5.4),
    ("1515SQ", 3.3), ("2222SQ", 5.3), ("2929SQ", 6.9), ("XHMI-6060", 6.0), ("XHMI-8080", 8.0)];

fn coil(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    if name.contains("Metric") && !name.contains("Coilcraft") { return chip(library, f); }
    let [w, d] = f.size?;
    let has = |words: &[&str]| words.iter().any(|k| name.contains(k));
    let h = COILS.iter().find(|c| name.contains(c.0)).map(|c| c.1).or_else(|| {
        // The last digits of the longest number are the height in tenths, or in hundredths for very flat ones.
        let number = name.split(|c: char| !c.is_ascii_digit()).filter(|n| n.len() >= 4).max_by_key(|n| n.len())?;
        let last: f64 = number[number.len() - 2..].parse().ok()?;
        Some(if number.len() == 4 && last < 9.0 { last } else if number.len() == 6 && last >= 40.0 { last / 100.0 } else { last / 10.0 })
    });
    let low = name.contains("LowProfile");
    let h = if has(&["0604HQ"]) { 1.1 } else if has(&["1008HQ"]) { if low { 1.3 } else { 2.0 } } else { h? };
    let pad = f.pads.iter().find(|p| p.number == "1")?;
    let (x1, b) = (-(pad.x.abs() - pad.w / 2.0).max(0.1) - 0.05, (pad.h - 0.1).min(d - 0.1));
    let full = format!("{library}/{name}");
    let sizes = join(&[w, d, h, x1, b]);
    let maker = if has(&["SQ-"]) { "air" }
        else if has(&["0604HQ", "1008HQ"]) { "wound" }
        else if has(&["DLG", "PD2"]) { return Some(format!("drum(\"{full}\",{sizes},\"enamel\")\n")) }
        else if has(&["SLF", "SRR", "SRU", "MSS", "WE-PD", "VLF", "LPS"]) { "shielded" }
        else if has(&["_NR-", "SWPA", "ANR", "CKCS", "SRN", "_MD-", "FNR", "SMNR", "BWVS", "ASPI-3", "ASPI-4"]) { "drum" }
        else { "pressed" };
    Some(format!("{maker}(\"{full}\",{sizes})\n"))
}

/// Pin headers and sockets, by the sizes in `header.rs` and `strip.rs` of Falkonda's `ecad-standard`.
fn strip(library: &str, f: &Footprint) -> Option<String> {
    let name = &f.name;
    let full = format!("{library}/{name}");
    let p = pitch(name)?;
    let (cols, rows) = name.split('_').nth(1)?.split_once('x')?;
    let (cols, rows): (usize, usize) = (cols.parse().ok()?, rows.parse().ok()?);
    let (s, up, low, deep, out) = match p {
        2.54 => (0.64, 6.0, 3.0, 2.54, 6.0),
        2.0 => (0.5, 4.0, 2.8, 2.0, 4.0),
        1.27 => (0.4, 3.0, 2.3, 0.0, 0.0),
        _ => (0.3, 2.5, 2.1, 0.0, 0.0),
    };
    let h = match p { 2.54 => 2.54, 2.0 => 2.0, 1.27 => 1.5, _ => 1.3 };
    // Sockets: M20-782, BF085, PBS1.27, BC065.
    let tall = match p { 2.54 => 8.5, 2.0 => 4.5, 1.27 => 4.3, _ => 3.5 };
    let end = match p { 2.54 => 1.47, 2.0 => 1.3, 1.27 => 0.885, _ => 0.75 };
    let wide = f.fab[1][0] - f.fab[0][0];
    let plastic = match (p, name.starts_with("PinSocket")) { (1.27, false) => [2.5, 3.4], (1.27, _) => [2.54, 3.0], (1.0, false) => [1.3, 2.3], (1.0, _) => [1.5, 2.5], _ => [p, 2.0 * p] }[cols - 1];
    let is_smd = name.contains("SMD");
    let pad = f.pads.iter().find(|p| p.number == "1")?;
    let first = if pad.x < 0.0 { -1 } else { 1 };
    let toe = pad.x.abs() + pad.w / 2.0 - 0.15 * p;
    let grid = format!("{cols},{rows}");
    Some(match (name.starts_with("PinSocket"), name.contains("Horizontal"), is_smd) {
        (false, true, _) => format!("header_lying(\"{full}\",{grid},{})\n", join(&[p, s, 1.5, deep, out, low])),
        (false, _, true) => format!("header_smd(\"{full}\",{grid},{},{first})\n", join(&[p, s, plastic, h, up, toe])),
        (false, _, _) => format!("header(\"{full}\",{grid},{})\n", join(&[p, s, wide, h, up, low])),
        (true, true, _) => format!("socket_lying(\"{full}\",{grid},{})\n", join(&[p, s, 1.5, if p > 2.3 { 8.5 } else { 6.35 }, low])),
        (true, _, true) => format!("socket_smd(\"{full}\",{grid},{},{first},{})\n", join(&[p, s, plastic, tall, toe]), end),
        (true, _, _) => format!("socket(\"{full}\",{grid},{}{})\n", join(&[p, s, wide, tall, low, end]), if p == 1.0 { ",-0.29" } else { "" }),
    })
}

fn dual(library: &str, f: &Footprint) -> Option<String> {
    let name = f.name.split("_LongPads").next()?.split("_Clearance").next()?;
    let own = &model_name(&f.name);
    let full = format!("{library}/{own}");
    let w: f64 = name.split("_W").nth(1)?.split("mm").next()?.parse().ok()?;
    let ys: Vec<f64> = f.pads.iter().filter(|p| !p.number.is_empty()).map(|p| p.y).collect();
    let (low, high) = (ys.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MIN, f64::max));
    let n = ((high - low) / 2.54).round() as usize + 1;
    let left = f.pads.iter().map(|p| p.x).fold(f64::MAX, f64::min);
    let gaps: Vec<usize> = (0..2 * n).filter(|i| {
        let (y, is_right) = if *i < n { (high - *i as f64 * 2.54, false) } else { (low + (i - n) as f64 * 2.54, true) };
        !f.pads.iter().any(|p| (p.y - y).abs() < 0.1 && (p.x > left + 2.0) == is_right)
    }).map(|i| i + 1).collect();
    // The body as the standards have it, in the middle of what they allow.
    let bw = if w < 12.0 { if n > 10 && w > 9.9 && w < 10.5 { 9.1 } else { 6.35 } } else { w - 1.5 };
    let bl = match (n, w < 12.0) {
        (1..=6, _) => n as f64 * 2.54 - 0.5,
        (7, _) => 19.1, (8, _) => 19.3, (9, _) => 22.9, (10, _) => 26.0, (12, _) => 31.8, (14, true) => 34.9, (14, _) => 37.0, (20, _) => 52.1,
        _ => n as f64 * 2.54 + 1.5,
    };
    let end = if gaps.is_empty() { String::new() } else { format!(",gaps={gaps:?}").replace(", ", ",") };
    if own.starts_with("CERDIP") {
        return Some(format!("cerdip(\"{full}\",{n},{}{})\n", join(&[w, 7.3, n as f64 * 2.54 + 0.1]), if own.contains("Socket") { ",3.0" } else { "" }));
    }
    if own.starts_with("SMDIP") {
        let is_cut = !own.contains("W9.53") && !own.contains("W11.48");
        if is_cut { return Some(format!("dip(\"{full}\",{n},{},\"cut\"{end})\n", join(&[w.min(25.2), bw, bl]))); }
        // Down beside the body, and out to the end of the pad.
        let down = if w > 10.0 { 9.9 } else { 8.0 };
        return Some(format!("dip(\"{full}\",{n},{},\"out\"{end},toe={})\n", join(&[down, bw, bl]), short(w / 2.0 + 0.3 - down / 2.0)));
    }
    if own.contains("Socket") { return Some(format!("dip_socket(\"{full}\",{n},{}{end})\n", join(&[w, bw, bl, w + 2.5]))); }
    Some(format!("dip(\"{full}\",{n},{}{end})\n", join(&[w, bw, bl])))
}

/// Name, kind, width, plastic, height, thickness, back to lead, metal, lead (width, thickness), its upper part (width, length), hole, its place, from
/// the holes to a lying body. Sizes: see `tab.rs` of `ecad-standard`, in the middle of what the sheets allow.
type Case = (&'static str, &'static str, [f64; 15]);
const CASES: [Case; 9] = [
    ("TO-220F", "plastic", [10.1, 9.2, 15.8, 4.7, 2.75, 0.0, 0.7, 0.5, 1.25, 3.0, 3.2, 12.8, 3.0, 0.0, 0.0]),
    ("TO-220", "tab", [10.1, 9.02, 15.5, 4.5, 2.6, 1.3, 0.8, 0.5, 1.3, 3.8, 3.7, 12.61, 4.05, 0.0, 0.0]),
    ("TO-247", "full", [15.9, 0.0, 20.9, 5.0, 2.4, 2.0, 1.2, 0.6, 2.0, 4.2, 3.6, 15.36, 4.5, 0.0, 0.0]),
    ("TO-264", "full", [19.9, 0.0, 26.0, 5.0, 2.8, 2.0, 1.2, 0.7, 2.5, 2.4, 3.3, 19.87, 5.2, 0.0, 0.0]),
    ("TO-218", "tab", [15.2, 12.4, 20.3, 4.8, 2.9, 1.9, 1.1, 0.6, 1.9, 4.0, 4.1, 16.2, 0.0, 0.0, 0.0]),
    ("TO-126", "full", [7.8, 0.0, 11.0, 2.7, 1.4, 0.5, 0.76, 0.5, 1.2, 2.2, 3.2, 7.3, 3.8, 0.0, 0.0]),
    ("TO-251", "tab", [6.6, 6.1, 7.1, 2.3, 1.1, 0.5, 0.7, 0.5, 0.9, 1.9, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("TO-262", "tab", [10.1, 9.0, 10.3, 4.5, 2.6, 1.3, 0.8, 0.45, 1.3, 3.6, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Multiwatt", "tab", [20.0, 10.7, 17.5, 5.0, 2.65, 1.6, 0.7, 0.5, 0.0, 0.0, 3.7, 14.7, 0.0, 0.0, 0.0]),
];

fn spots(pads: &[&Pad]) -> String {
    let all: Vec<String> = pads.iter().map(|p| format!("[{},{}]", short(p.x), short(p.y))).collect();
    format!("[{}]", all.join(","))
}

/// Legs through the board: power parts, TO-92 and metal cans.
fn through(library: &str, f: &Footprint) -> Option<String> {
    let name = f.name.trim_end_matches("_HandSolder");
    let full = format!("{library}/{}", model_name(&f.name));
    let mut pads: Vec<&Pad> = Vec::new();
    for p in &f.pads { if !p.number.is_empty() && pads.iter().all(|q| q.number != p.number) { pads.push(p); } }
    let feet = spots(&pads);
    let [low, high] = f.fab;
    let (xc, yc) = ((low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0);
    if name == "TO-3" { return Some(format!("to3(\"{full}\",{},{},{})\n", spots(&pads[..2]), short(pads[0].x - 1.69), short((pads[0].y + pads[1].y) / 2.0))); }
    if name.starts_with("TO-92") {
        let n = pads.len();
        let middle = (pads[0].x + pads[n - 1].x) / 2.0;
        let step = if n == 2 { 2.54 } else { 1.27 };
        let out: Vec<String> = (0..n).map(|i| short(middle + (i as f64 - (n - 1) as f64 / 2.0) * step)).collect();
        let way = if !name.contains("Horizontal") { "up" } else if yc < 0.0 { "front" } else { "back" };
        let more = if name == "TO-92S" { ",z0=1.5,thin=True" } else if way != "up" { "" } else if name.contains("Inline") || n == 2 { ",z0=1.8" } else { "" };
        return Some(format!("bean(\"{full}\",{feet},[{}],\"{way}\"{more})\n", out.join(",")));
    }
    let (kind, rest) = name.strip_prefix("TO-")?.split_once('-')?;
    let kind = format!("TO-{kind}");
    if let Some(case) = CASES.iter().find(|c| c.0 == kind) {
        let is_wide = high[0] - low[0] > 15.0 && kind == "TO-220";
        let (_, body, [w, hp, h, a, q, t, b, c, bw, wide, hole, hy, dist, ..]) = if is_wide { &CASES[8] } else { case };
        let way = if rest.contains("Down") { "down" } else if rest.contains("Up") { "over" } else { "up" };
        let (mut bw, mut wide, mut dist, mut stand) = (*bw, *wide, *dist, if *wide > 0.0 { *wide } else { 4.0 });
        if kind == "TO-247" && pads.len() == 4 { bw = 1.6; }
        let mut yb = 0.0;
        if rest.contains("Stagger") {
            (bw, wide) = (0.0, 0.0);
            let lead: f64 = rest.split("_Lead").nth(1)?.split("mm").next()?.parse().ok()?;
            dist = pads.iter().map(|p| p.y).fold(f64::MAX, f64::min) + lead;
            yb = dist + a - q;
            stand = if is_wide { 4.5 } else { 7.0 };
        }
        let end = match way { "up" => format!("z0={},yb={}", short(stand), short(yb)), _ => format!("dist={}", short(dist)) };
        let sizes = join(&[*w, *hp, *h, *a, *q, *t, *b, *c, bw, wide, *hole, *hy]);
        return Some(format!("power(\"{full}\",{feet},{},\"{body}\",{sizes},\"{way}\",{end})\n", short(xc)));
    }
    // Metal cans: flange, can, height.
    let (flange, can, tall, tab) = match kind.as_str() {
        "TO-18" => (5.5, 4.7, 4.9, [1.05, 1.0]), "TO-46" => (5.5, 4.7, 2.0, [1.05, 1.0]), "TO-52" => (5.5, 4.7, 3.5, [1.05, 1.0]), "TO-72" => (5.5, 4.7, 4.9, [1.05, 1.0]),
        "TO-5" => (9.1, 8.3, 6.3, [0.8, 0.9]), "TO-39" | "TO-12" | "TO-33" => (9.1, 8.2, 6.3, [0.8, 0.9]), _ => (9.1, 8.2, 4.4, [0.8, 0.9]),
    };
    let n: usize = rest.split('_').next()?.parse().ok()?;
    let circle = pads.iter().map(|p| p.x).fold(f64::MIN, f64::max);
    let middle = pads.iter().flat_map(|p| pads.iter().map(move |q| (p.x - q.x).hypot(p.y - q.y))).fold(0.0, f64::max) / 2.0;
    let _ = circle;
    // One step before lead 1, and lead 1 is at the left.
    let turn = 180.0 - if n == 10 { 36.0 } else { 45.0 };
    let top = if name.ends_with("Window") { ",\"Window\"" } else if name.ends_with("Lens") { ",\"Lens\"" } else { "" };
    Some(format!("metal_can(\"{full}\",{},{feet},{},{},{}{top})\n", join(&[flange, can, tall]), short(middle), join(&tab), short(turn)))
}

/// The number after this letter in a name: `L6.3mm`.
fn after(name: &str, letter: &str) -> Option<f64> {
    name.split('_').find_map(|p| p.strip_prefix(letter)?.strip_suffix("mm")?.parse().ok())
}

/// Parts with wires: resistors, diodes, capacitors, lights and coils.
fn wired(library: &str, f: &Footprint) -> Option<String> {
    let name = &model_name(&f.name);
    let full = format!("{library}/{name}");
    let mut pads: Vec<&Pad> = Vec::new();
    for p in &f.pads { if !p.number.is_empty() && pads.iter().all(|q| q.number != p.number) { pads.push(p); } }
    let legs = spots(&pads);
    let n = pads.len();
    let [low, high] = f.fab;
    let (x, y) = ((low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0);
    let p = pads[n - 1].x.hypot(pads[n - 1].y);
    let round = |l: f64, d: f64, wire: f64, kind: &str| {
        let sizes = join(&[p, l, d, wire]);
        Some(if name.contains("Vertical") {
            let down = if name.contains("CathodeUp") { ",down=False" } else { "" };
            format!("standing(\"{full}\",{sizes},\"{kind}\"{down})\n")
        } else { format!("lying(\"{full}\",{sizes},\"{kind}\")\n") })
    };
    let (l, d, w, h) = (after(name, "L"), after(name, "D"), after(name, "W"), after(name, "H"));
    let boxed = |tall: f64, wire: f64, stuff: &str, more: &str| Some(format!("boxed(\"{full}\",{legs},{},{},\"{stuff}\"{more})\n", join(&[low[0], low[1], high[0], high[1]]), join(&[tall, wire])));
    match library.split('_').next()? {
        "Resistor" => {
            if name.contains("DIN") { return round(l?, d?, if d? > 4.0 { 0.8 } else if d? > 2.0 { 0.6 } else { 0.5 }, if d? > 3.0 { "power" } else { "film" }); }
            if name.contains("SIP") { return Some(format!("slab(\"{full}\",{legs},{},\"epoxy\")\n", join(&[high[0] - low[0] - 0.3, 2.3, 5.0]))); }
            if name.contains("Shunt") { return boxed(8.0, 1.0, "white_plastic", ""); }
            if name.contains("Power") { return boxed(if l? > 12.0 { 25.0 } else { 20.0 }, 0.8, "alumina", ",corner=0.6,resin=\"alumina\""); }
            boxed(8.5, 0.6, "black_plastic", "")
        }
        "Diode" => {
            let kind = name.split('_').nth(1)?;
            // Length, thickness and wire, in the middle of what the makers' sheets allow.
            let (l, d, wire) = match kind {
                "A-405" => (5.2, 2.5, 0.55), "DO-15" => (6.5, 3.2, 0.8), "DO-201" | "DO-201AD" | "DO-201AE" => (9.0, 5.2, 1.25), "DO-34" => (2.9, 1.7, 0.5), "DO-35" => (3.9, 1.85, 0.5),
                "DO-41" => (4.7, 2.5, 0.8), "P600" => (8.9, 8.9, 1.25), "5KP" | "5W" => (8.9, 8.9, 1.25), "T-1" => (3.0, 2.4, 0.55),
                "Bridge" => {
                    let (tall, lift, wire, more) = if name.ends_with("GBU") { (18.5, 2.3, 1.2, ",hole=3.6") } else if name.ends_with("GBL") { (11.0, 2.3, 1.1, "") } else if name.ends_with("KBPM") { (11.5, 2.3, 0.8, "") } else if name.ends_with("KBPC1") { (6.3, 1.5, 0.9, ",hole=3.8,flat=True") } else { (6.3, 1.5, 1.0, ",flat=True") };
                    return Some(format!("bridge(\"{full}\",{legs},{}{more})\n", join(&[low[0], low[1], high[0], high[1], tall, lift, wire])));
                }
                _ => return None,
            };
            round(l, d, wire, if kind == "DO-34" || kind == "DO-35" { "glass" } else { "diode" })
        }
        "LED" => {
            let look = if name.contains("Clear") { "clear_epoxy" } else if name.contains("IRBlack") { "smoke_lens" } else if name.contains("IRGrey") { "grey_lens" } else if name.contains("RGB") { "white_lens" } else { "red_lens" };
            let flat = if name.contains("Flat") { "True" } else { "False" };
            let (shape, a, b, tall, rim) = if name.contains("Rectangular") { ("block", w?, h.or_else(|| after(name.split("-3").next()?, "H"))?, 7.0, 0.0) } else if name.contains("Oval") { ("oval", w?, h?, 7.0, 0.0) } else if let (Some(w), Some(h)) = (w, h) { ("block", w.max(3.3), h, 3.0, 0.0) } else {
                let d: f64 = name.split("_D").nth(1)?.split("mm").next()?.parse().ok()?;
                match d as u32 { 3 => ("round", 3.0, 3.7, 5.2, 1.0), 4 => ("round", 4.0, 4.8, 7.0, 1.0), 5 => ("round", 5.0, 5.8, 8.7, 1.1), 8 => ("round", 8.0, 9.2, 11.0, 2.0), 10 => ("round", 10.0, 11.0, 13.5, 2.0), _ => ("round", 20.0, 20.0, 27.0, 2.0) }
            };
            let middle = (pads[0].x + pads[n - 1].x) / 2.0;
            let back = pads.iter().map(|p| p.y).sum::<f64>() / n as f64;
            let mut end = String::new();
            if let (Some(o), Some(z)) = (after(name, "O"), after(name, "Z")) { end = format!(",out={},zl={}", short(o), short(z)); }
            Some(format!("lamp(\"{full}\",{legs},{},{},\"{shape}\",{},{flat},\"{look}\"{end})\n", short(middle), short(back), join(&[a, b, tall, rim])))
        }
        "Capacitor" => {
            if name.starts_with("CP_Axial") { return round(l?, d?, if d? > 9.0 { 0.8 } else { 0.6 }, "can"); }
            if name.starts_with("C_Axial") { return round(l?, d?, 0.5, "ceramic"); }
            if name.contains("Tantal") { let d = d?; return Some(format!("dipped(\"{full}\",{},0.5,\"yellow_epoxy\",polar=True)\n", join(&[p, d, d, d * 1.25 + 1.8]))); }
            if name.contains("Disc") {
                let (d, w) = (d?, w?);
                return Some(format!("dipped(\"{full}\",{},\"ochre\")\n", join(&[p, d, w, d, if d > 9.0 { 0.65 } else { 0.5 }])));
            }
            if name.contains("Radial") {
                let d = d?;
                let snap = name.contains("SnapIn");
                let tall = h.unwrap_or(if snap { if d > 34.0 { 45.0 } else if d > 28.0 { 40.0 } else { 30.0 } } else { match (d * 10.0) as u32 { 0..=40 => 7.0, 41..=65 => 11.0, 66..=80 => 11.5, 81..=100 => 16.0, 101..=130 => 21.0, 131..=160 => 25.0, _ => 35.5 } });
                let wire = if d > 9.0 { if d > 15.0 { 0.8 } else { 0.6 } } else if d > 4.5 { 0.5 } else { 0.45 };
                let more = if snap { ",legs=\"snap\"" } else if name.starts_with("C_") { ",polar=False" } else { "" };
                return Some(format!("can_up(\"{full}\",{}{more})\n", join(&[d, tall, p, wire])));
            }
            // Film: wide ones are higher, as in the tables of their makers.
            let w = w?;
            let tall = match p { p if p < 8.0 => 4.8 + 1.05 * w, p if p < 12.0 => 5.5 + 1.15 * w, p if p < 16.0 => 6.0 + 1.1 * w, _ => 9.0 + 1.15 * w };
            let stuff = if name.contains("MKT") { "blue_plastic" } else if name.contains("KS") || name.contains("KP") { "red_plastic" } else { "grey_plastic" };
            boxed(tall, if p < 12.0 { 0.6 } else { 0.8 }, stuff, "")
        }
        "Inductor" => {
            if name.starts_with("L_Axial") { return round(l?, d?, if name.contains("IHA") { 1.0 } else if d? > 5.0 { 0.8 } else { 0.55 }, if name.contains("IHA") { "sleeve" } else { "moulded" }); }
            if name.contains("Toroid_Horizontal") { let d = d?; return Some(format!("ring_lying(\"{full}\",{})\n", join(&[d, d * 0.45, p, if d > 30.0 { 1.3 } else { 0.8 }]))); }
            if name.contains("Toroid_Vertical") {
                let l = l?;
                return Some(format!("ring_up(\"{full}\",{})\n", join(&[l, w?, p, if name.contains("Bourns") { match l as u32 { 0..=14 => 0.51, 15..=17 => 0.64, 18..=20 => 0.51, 21..=24 => 0.82, _ => 1.6 } } else if l < 24.0 { 0.8 } else if l < 30.0 { 1.3 } else { 1.14 }])));
            }
            if name.starts_with("L_Radial") { let d = d?; return Some(format!("coil_up(\"{full}\",{})\n", join(&[d, if name.contains("IHB") { d * 0.95 } else if d < 10.0 { 9.5 } else { d * 0.75 }, p, if d > 15.0 { 1.1 } else { 0.8 }]))); }
            // Chokes in a box. The name ends with its size.
            let tall = ((high[0] - low[0]).min(high[1] - low[1]) * 0.95).clamp(14.0, 27.0);
            boxed(tall, 0.8, "black_plastic", ",corner=0.8")
        }
        _ => None,
    }
}

/// The first number between two words.
fn between(text: &str, from: &str, to: &str) -> Option<f64> { text.split(from).nth(1)?.split(to).next()?.trim().parse().ok() }

/// Crystals and clocks.
fn quartz(library: &str, f: &Footprint) -> Option<String> {
    let name = &model_name(&f.name);
    let full = format!("{library}/{name}");
    let [low, high] = f.fab;
    let (w, d) = (high[0] - low[0], high[1] - low[1]);
    let pads: Vec<String> = f.pads.iter().filter(|p| !p.number.is_empty()).map(|p| format!("[{}]", join(&[p.x, p.y, p.w, p.h]))).collect();
    let pads = format!("[{}]", pads.join(","));
    if name.contains("_HC") {
        // Width, depth, height, thickness of the wire.
        let (p, [w, d, h, wire]) = if name.contains("HC49-4H") { (4.88, [11.05, 4.65, 3.5, 0.43]) } else if name.contains("HC49") { (4.88, [11.05, 4.65, 13.46, 0.43]) }
            else if name.contains("HC50") { (4.88, [11.05, 4.65, 13.46, 0.8]) } else if name.contains("HC51") { (12.34, [18.4, 9.3, 19.7, 1.0]) } else { (3.76, [7.9, 3.2, between(name, "-", "mm").unwrap_or(8.0), 0.43]) };
        let way = if name.contains("Horizontal") { format!("\"lie\",gap={}", short(-low[1] - h)) } else if name.contains("3Pin") { "\"up\",pins=3".into() } else { "\"up\"".into() };
        return Some(format!("hc(\"{full}\",{},{way})\n", join(&[p, w, d, h, wire])));
    }
    if name.contains("_DS") || name.contains("Round") || name.contains("_C38") || name.contains("_C26") {
        let d = after(name, "D")?;
        let l = match (d * 10.0) as u32 { 0..=12 => 4.45, 13..=17 => 5.1, 18..=22 => 6.2, _ => 8.1 };
        let p = f.pads.iter().find(|p| p.number == "2")?.x;
        let way = if name.contains("Horizontal") { format!("\"lie\",gap={}", short((-low[1] - l).max(1.0))) } else { "\"up\"".into() };
        return Some(format!("tube(\"{full}\",{},{way})\n", join(&[p, d, l, if d < 1.2 { 0.18 } else if d < 1.7 { 0.2 } else { 0.25 }])));
    }
    if f.pads[0].number == "1" && name.contains("DIP-") {
        let pins: Vec<&Pad> = f.pads.iter().collect();
        return Some(format!("clock_can(\"{full}\",{},{},{},5.1,[-1,-1])\n", spots(&pins), join(&[(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0]), join(&[w, d])));
    }
    if name.contains("SG-8002D") {
        // A DIP chip whose legs in the middle are missing.
        let n = if name.ends_with("DC") { 4 } else { 7 };
        let gaps: Vec<String> = (1..=2 * n).filter(|i| !f.pads.iter().any(|p| p.number == i.to_string())).map(|i| i.to_string()).collect();
        return Some(format!("dip(\"{full}\",{n},7.62,6.35,{},gaps=[{}])\n", short(d - 0.2), gaps.join(",")));
    }
    let tall = match (w.max(d) * 10.0).round() as u32 { 0..=17 => 0.4, 18..=21 => 0.5, 22..=26 => 0.6, 27..=33 => 0.75, 34..=45 => 0.9, 46..=52 => 1.1, 53..=65 => 1.2, _ => 1.4 };
    let plastic = ["_MA", "_MC", "SG8002", "_SiT"].iter().any(|k| name.contains(k));
    if name.contains("Resonator") { return Some(format!("block(\"{full}\",{},{pads},\"ceramic\",jay=False)\n", join(&[w, d, 0.9]))); }
    if plastic {
        let h = if name.contains("_MA") { 4.0 } else if name.contains("8002JC") { 2.5 } else if name.contains("8002CA") { 1.4 } else if name.contains("_MC146") { 1.4 } else if name.contains("_MC") { 2.4 } else { 0.75 };
        let jay = if name.contains("_SiT") || name.contains("8002C") { ",jay=False" } else { "" };
        return Some(format!("block(\"{full}\",{},{pads}{jay})\n", join(&[w, d, h])));
    }
    Some(format!("tray(\"{full}\",{},{pads})\n", join(&[w, d, tall])))
}

/// DIP switches and push buttons.
fn switch(library: &str, f: &Footprint) -> Option<String> {
    let name = &model_name(&f.name);
    let full = format!("{library}/{name}");
    let [low, high] = f.fab;
    let hole = library.ends_with("THT");
    let (w, d, x, y) = (high[0] - low[0], high[1] - low[1], (low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0);
    let pads: Vec<&Pad> = f.pads.iter().filter(|p| !p.number.is_empty() && p.number != "SH" && !p.number.starts_with('M')).collect();
    // Places of the legs, and where they end.
    let feet: Vec<String> = pads.iter().map(|p| { let out = (p.x - x).abs() + p.w / 2.0 - 0.15; format!("[{}]", join(&[p.x, p.y, out])) }).collect();
    let feet = format!("[{}]", feet.join(","));
    let end = if hole { ",hole=True" } else { "" };
    if name.contains("SW_DIP") {
        let n: usize = name.split("SPSTx").nth(1)?.get(..2)?.parse().ok()?;
        let pitch = between(name, "_P", "mm").or_else(|| name.split("_P").last()?.split("mm").next()?.parse().ok())?;
        let sizes = f.size.unwrap_or([w, d]);
        let piano = name.contains("Piano");
        let h = if pitch < 1.1 { 1.3 } else if name.contains("CHS") { 2.5 } else if pitch < 2.0 { 1.6 } else if name.contains("LowProfile") || name.contains("A6S") { 3.1 } else if piano { 7.9 } else { 5.8 };
        // The buttons of CTS 206 stand 0.89 mm out.
        let out = if h == 5.8 { ",out=0.89" } else { "" };
        let colour = if name.contains("Copal") || name.contains("A6H") || name.contains("A6S") { ",colour=\"black_plastic\"" } else if name.contains("LowProfile") { ",colour=\"blue_plastic\"" } else { "" };
        return Some(format!("dips(\"{full}\",{},{n},{},{feet},{}{end}{}{colour}{out})\n", join(&[x, y]), join(&[pitch, if piano { sizes[0] - 1.1 } else { w }, d, h]), short(0.2 * pitch), if piano { ",piano=True" } else { "" }));
    }
    let pegs: Vec<String> = f.pads.iter().filter(|p| p.number.is_empty()).map(|p| format!("[{}]", join(&[p.x, p.y, p.w]))).collect();
    let pegs = if pegs.is_empty() { String::new() } else { format!(",pegs=[{}]", pegs.join(",")) };
    // Name, height, size of the button (0 across: round), width of a leg, and more.
    type Kind = (&'static str, [f64; 4], &'static str);
    const KINDS: &[Kind] = &[("KMR2", [1.9, 2.1, 1.6, 0.6], ""), ("KSC6", [3.5, 3.5, 0.0, 0.7], ""), ("KSC7", [5.2, 3.5, 0.0, 0.7], ""), ("KSC9", [7.7, 3.5, 0.0, 0.7], ""), ("PTS125", [4.3, 6.9, 0.0, 1.0], ""), ("B3U-1", [1.6, 1.5, 0.0, 1.2], ""),
        ("KXT3", [0.6, 1.2, 0.0, 0.8], ""), ("EVQP2_Middle", [2.5, 1.8, 0.0, 0.6], ""), ("EVQP2_Short", [2.1, 1.8, 0.0, 0.6], ""), ("EVQP2", [2.5, 1.8, 0.0, 0.6], ""), ("EVQQ2", [3.1, 3.2, 0.0, 0.7], ""), ("B3FS-100", [3.1, 3.5, 0.0, 0.7], ""),
        ("B3FS-101", [4.3, 3.5, 0.0, 0.7], ""), ("B3FS-105", [7.3, 3.5, 0.0, 0.7], ""), ("PTS645", [4.3, 3.5, 0.0, 0.7], ""), ("PTS810", [2.5, 2.1, 1.5, 0.5], ""), ("SKQG_WithStem", [1.5, 2.5, 0.0, 0.7], ",cap=\"white_plastic\""),
        ("SKQG_WithoutStem", [0.9, 2.0, 0.0, 0.7], ",cap=\"white_plastic\""), ("PTS636", [2.5, 2.4, 1.4, 0.6], ""), ("SW_PUSH-12", [7.3, 6.8, 0.0, 1.1], ""), ("B3F-102", [5.0, 3.5, 0.0, 0.7], ""), ("B3F-105", [7.3, 3.5, 0.0, 0.7], ""), ("B3F-106", [7.0, 3.5, 0.0, 0.7], ""), ("B3F-107", [9.5, 3.5, 0.0, 0.7], ""), ("B3F-1", [4.3, 3.5, 0.0, 0.7], ""), ("SW_PUSH_6", [4.3, 3.5, 0.0, 0.7], "")];
    if name.contains("Angled") {
        return Some(format!("push_side(\"{full}\",{},6,-1.25,2.2,{},7,3.5,3.5,{feet},0.7,hole=True)\n", short(x), short(low[1]))).map(|s| s.replace(",-1.25,2.2,", &format!(",{},{},", short(low[1] + 3.15 - 0.6), short(high[1] + 0.4))));
    }
    for (k, [h, yb, body_d, bw], lw) in [("EVQPU", [1.65, 0.0, 3.5, 2.0], 0.6), ("KMS", [1.4, 0.0, 2.8, 1.9], 0.6), ("EVQP7", [1.35, 0.0, 2.9, 1.7], 0.5), ("B3U-3", [1.6, 0.0, 2.5, 1.5], 1.2)] {
        if name.contains(k) {
            let _ = yb;
            let front = high[1] - body_d;
            // The button may look to the front or to the back.
            return Some(if high[1] + low[1] > 0.4 && k == "EVQPU" {
                format!("push_side(\"{full}\",{},{feet},{}{pegs})\n", join(&[x, w, low[1], low[1] + body_d, low[1] - 0.9, h, bw, 0.55 * h]), short(lw))
            } else { format!("push_side(\"{full}\",{},{feet},{}{pegs})\n", join(&[x, w, front, high[1], low[1], h, bw, 0.55 * h]), short(lw)) });
        }
    }
    let (_, [h, a, b, lw], more) = KINDS.iter().find(|k| name.contains(k.0))?;
    let h = name.split("mm_H").nth(1).and_then(|h| h.trim_end_matches("mm").parse().ok()).unwrap_or(*h);
    Some(format!("push(\"{full}\",{},{feet},{}{end}{more}{pegs})\n", join(&[x, y, w, d, h, *a, *b]), short(*lw)))
}

/// Relays, converters, buzzers, trimmers, varistors and holders for cells.
fn thing(library: &str, f: &Footprint) -> Option<String> {
    let name = &model_name(&f.name);
    let full = format!("{library}/{name}");
    let [low, high] = f.fab;
    let bounds = join(&[low[0], low[1], high[0], high[1]]);
    let (lugs, pads): (Vec<&Pad>, Vec<&Pad>) = f.pads.iter().partition(|p| p.number.is_empty() || p.number == "MP");
    let pins = spots(&pads);
    match library {
        "Varistor" => {
            let (d, w, p) = (after(name, "D")?, after(name, "W")?, pads[1].x);
            Some(format!("dipped(\"{full}\",{},\"blue_plastic\",dy={})\n", join(&[p, d, w, d, if d > 11.0 { 0.8 } else { 0.6 }]), short(pads[1].y)))
        }
        "Buzzer_Beeper" => Some(format!("buzzer(\"{full}\",{},{},{})\n", short(after(name, "D")?), short(after(name, "H")?), short(pads[1].x))),
        "Relay_THT" => {
            let h = [("40.", 15.7), ("34.51_H", 5.0), ("34.51", 15.0), ("FTR-F1", 16.5), ("HF115", 15.7), ("EC2", 9.4), ("G5V", 11.5), ("G6S", 9.4), ("_JW", 20.0), ("FTR-LY", 15.0), ("G5LE", 19.0), ("G2RL", 15.7)].iter().find(|k| name.contains(k.0))?.1;
            let small = f.pads[0].w < 2.2;
            let stuff = if name.contains("Finder") { ",stuff=\"blue_plastic\"" } else if name.contains("EC2") || name.contains("JW") || name.contains("FTR-L") { ",stuff=\"white_plastic\"" } else { "" };
            Some(format!("relay(\"{full}\",{pins},{bounds},{}{stuff})\n", join(&[h, if small { 0.5 } else { 0.9 }, if small { 0.25 } else { 0.4 }])))
        }
        "Converter_DCDC" => {
            if name.ends_with("_SMD") {
                let feet: Vec<String> = pads.iter().map(|p| format!("[{}]", join(&[p.x, p.y, p.x.abs() + p.w / 2.0 - 0.2]))).collect();
                return Some(format!("push(\"{full}\",0,0,{},8.5,0,0,[{}],0.6)\n", join(&[high[0] - low[0], high[1] - low[1]]), feet.join(",")).replace("push(", "smd_box(").replace(",8.5,0,0,", ",8.5,"));
            }
            let (w, d) = (high[0] - low[0], high[1] - low[1]);
            let large = w.min(d) > 15.0;
            let h = if large { 10.2 } else if name.contains("R-78") || name.contains("TSR-1") { 17.5 } else if name.contains("TRN3") || name.contains("TSR0.5") { 10.4 } else if name.contains("OKI") { if name.contains("Hor") { 8.6 } else { 16.5 } } else if name.contains("TMR") { 11.1 } else if name.contains("JTE") { 10.2 } else { 10.0 };
            let wire = if f.pads[0].w > 2.2 { 1.0 } else { 0.5 };
            Some(format!("converter(\"{full}\",{pins},{bounds},{}{})\n", join(&[h, wire]), if large && !name.contains("TMR") { ",metal=True" } else { "" }))
        }
        "Potentiometer_THT" => {
            if name.contains("PTA") { return Some(format!("slider(\"{full}\",{pins},{},{bounds},{})\n", spots(&lugs), name.split("PTA").nth(1)?.get(..2)?)); }
            let (x, y) = ((low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0);
            let is_3386 = name.contains("3386") || name.contains("T73");
            let (h, r) = if name.contains("3006") { (6.35, 1.1) } else if name.contains("3296") { if name.contains("Vertical") { (10.0, 1.1) } else { (9.53, 1.1) } } else if name.contains("3386P") || name.contains("YP") { (4.9, 1.9) } else { (9.53, 1.9) };
            let r = if is_3386 { 1.9 } else { r };
            let (side, at) = if name.contains("Vertical") { ("top", if is_3386 { [x, y, h] } else { [low[0] + 1.3, y, h] }) }
                else if name.contains("3006") { ("left", [low[0], y, 0.6 * h]) } else if name.contains("3296P") { ("left", [low[0], low[1] + 1.4, 0.5 * h]) } else if name.contains("3296") { ("left", [low[0], y, h - 1.4]) }
                else if high[0] - low[0] > high[1] - low[1] { ("front", [x, low[1], h / 2.0]) } else { ("right", [high[0], y, h / 2.0]) };
            Some(format!("trimmer(\"{full}\",{pins},{bounds},{},[{}],\"{side}\",{})\n", short(h), join(&at), short(r)))
        }
        "Battery" => {
            let px = pads.iter().map(|p| p.x.abs()).fold(0.0, f64::max);
            if name.contains("1058") || name.contains("1060") || name.contains("3034") { return Some(format!("cell_ring(\"{full}\",20,3.2,{},{})\n", join(&[high[0] - low[0], high[1] - low[1]]), short(px))); }
            let d: f64 = name.split("1x").nth(1)?.trim_end_matches("mm").parse().ok()?;
            let (d, t) = if d > 100.0 { ((d / 100.0).floor(), (d % 100.0) / 10.0) } else { (d, 2.5) };
            Some(format!("cell_clip(\"{full}\",{})\n", join(&[d, t, px])))
        }
        _ => None,
    }
}

/// Chips with balls: how they are built and how high they are, by their letters (JEDEC: L up to 1.7, T 1.2, V 1.0, W 0.8, U 0.65, X 0.5 mm).
fn grid(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let word = |w: &str| name.contains(w);
    if word("LFCSP") { return nolead(library, &Footprint { name: f.name.replace("LFCSP-VQ", "VQFN").replace("LFCSP-WD", "WDFN").replace("LFCSP", "WQFN"), pads: f.pads.clone(), holes: vec![], size: f.size, fab: f.fab }).map(|l| l.replacen(&l.split('"').nth(1).unwrap().to_owned(), &format!("{library}/{name}"), 1)); }
    let [[x0, y0], [x1, y1]] = f.fab;
    let (w, d) = (x1 - x0, y1 - y0);
    let steps = |v: Vec<f64>| -> Vec<f64> { let mut v = v; v.sort_by(f64::total_cmp); v.dedup_by(|a, b| (*a - *b).abs() < 0.02); v };
    let (xs, ys) = (steps(f.pads.iter().map(|p| p.x).collect()), steps(f.pads.iter().map(|p| p.y).collect()));
    let least = |v: &[f64]| v.windows(2).map(|w| w[1] - w[0]).fold(9.0, f64::min);
    let (px, py) = (least(&xs), least(&ys));
    let (nx, ny) = (((xs[xs.len() - 1] - xs[0]) / px).round() as usize + 1, ((ys[ys.len() - 1] - ys[0]) / py).round() as usize + 1);
    let there: BTreeSet<usize> = f.pads.iter().map(|p| ((ys[ys.len() - 1] - p.y) / py).round() as usize * nx + ((p.x - xs[0]) / px).round() as usize).collect();
    let missing: Vec<usize> = (0..nx * ny).filter(|i| !there.contains(i)).collect();
    if there.len() != f.pads.len() { eprintln!("{name}: {} of {} balls are on the grid", there.len(), f.pads.len()); }
    // From the pad to the ball: about a fourth larger.
    let pitch = px.hypot(0.0).min(py).max(if missing.len() * 3 > nx * ny { 0.35 } else { 0.0 });
    let ball = nearest(&[(0.35, 0.22), (0.4, 0.25), (0.5, 0.3), (0.65, 0.35), (0.75, 0.4), (0.8, 0.45), (1.0, 0.55), (1.27, 0.7)], if word("Stagger") { 0.4 } else { pitch });
    let bare_silicon = ["WLP", "WLCSP", "DSBGA", "PicoStar", "3.396", "4.496"].iter().any(|k| word(k));
    let (kind, a) = if bare_silicon { ("wafer", if word("PicoStar") { 0.4 } else if ball < 0.24 { 0.5 } else if ball < 0.3 { 0.55 } else { 0.62 }) }
        else if ["_FFG", "_FFV", "_FHG", "_FLG", "_RB", "_RF", "_RS", "FCG", "FCVG", "FCPBGA"].iter().any(|k| word(k)) { ("lidded", if ball > 0.5 { 3.1 } else { 2.75 }) }
        else if (word("_FBG") && !word("_FBGA")) || word("_SBG") || word("FB-BGA") { ("bare", if word("SBG") { 2.3 } else { 2.5 }) }
        else if word("Analog_BGA-28") { ("sawn", 2.22) } else if word("Analog_BGA-49") { ("sawn", 2.42) } else if word("Analog_BGA-77") { ("sawn", 5.01) } else if word("Analog") { ("sawn", 3.42) }
        else if word("_FGG") || (pitch > 0.95 && w > 18.9) { ("moulded", 2.25) }
        else if word("LFBGA") || word("_CSG") || word("_CLG") || word("_FTG") { ("sawn", 1.45) }
        else if word("UFBGA") || word("XFBGA") { ("sawn", if word("XFBGA") { 0.5f64 } else { 0.6 }.max(ball * 0.72 + 0.28)) }
        else if word("VFBGA") || word("csBGA") || word("UCBGA") || word("ucBGA") || word("CPGA") || pitch < 0.55 { ("sawn", 0.95) }
        else if pitch > 0.95 && w > 10.0 { ("sawn", 1.5) } else { ("sawn", 1.13) };
    let gaps = if missing.is_empty() { String::new() } else { format!(",missing={missing:?}").replace(", ", ",") };
    Some(format!("{kind}(\"{library}/{name}\",{},[{nx},{ny},{}]{gaps})\n", join(&[w, d, a, ball]), join(&[px, py, xs[0], ys[ys.len() - 1]])))
}

/// Chips with leads at four sides bent below them, and their sockets.
fn leaded(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let count = f.pads.iter().filter(|p| !p.number.is_empty()).count();
    let (nx, ny, w, d) = match count { 20 => (5, 5, 9.04, 9.04), 28 => (7, 7, 11.58, 11.58), 32 => (7, 9, 11.51, 14.05), 44 => (11, 11, 16.66, 16.66), 52 => (13, 13, 19.2, 19.2), 68 => (17, 17, 24.33, 24.33), 84 => (21, 21, 29.41, 29.41), _ => return None };
    if !name.contains("Socket") { return Some(format!("plcc(\"{library}/{name}\",{nx},{ny},{})\n", join(&[w, d]))); }
    let [[x0, y0], [x1, y1]] = f.fab;
    if name.contains("SMD") { return Some(format!("socket(\"{library}/{name}\",{nx},{ny},{})\n", join(&[w, d, x1 - x0, y1 - y0, 5.1]))); }
    // Contact 1 is at 0, 0 there.
    let (x, y) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let pins: Vec<String> = f.pads.iter().map(|p| format!("[{}]", join(&[p.x - x, p.y - y]))).collect();
    Some(format!("socket(\"{library}/{name}\",{nx},{ny},{},pins=[{}],x0={},y0={})\n", join(&[w, d, x1 - x0, y1 - y0, 8.6]), pins.join(","), short(x), short(y)))
}

/// Headers for cables: words of the name, how the housing looks, the pin, heights with the cable going up and along, the
/// colour and the wall.
struct Header { word: &'static str, style: &'static str, pin: f64, up: f64, flat: f64, colour: &'static str, wall: f64 }
const fn header(word: &'static str, style: &'static str, [pin, up, flat, wall]: [f64; 4], colour: &'static str) -> Header { Header { word, style, pin, up, flat, colour, wall } }
const HEADERS: &[Header] = &[
    header("-SV-L", "bridge", [0.2, 5.1, 4.4, 0.3], "black_plastic"), header("-SH-L", "bridge", [0.2, 5.1, 4.4, 0.3], "black_plastic"), header("_T1M", "lock", [0.2, 4.9, 3.85, 0.35], "black_plastic"), header("_LTMM", "lock", [0.5, 4.6, 7.0, 0.9], "black_plastic"), header("DF11", "lock", [0.5, 5.4, 5.0, 0.7], "nylon"),
    header("JST_XH", "xh", [0.64, 7.0, 6.1, 0.85], "nylon"), header("JST_EH", "eh", [0.64, 6.0, 4.1, 0.6], "nylon"),
    header("JST_PHD", "lock", [0.5, 7.4, 6.5, 0.6], "nylon"), header("JST_PH", "ph", [0.5, 6.0, 4.8, 0.6], "nylon"),
    header("JST_PUD", "bridge", [0.5, 10.3, 8.3, 0.8], "nylon"), header("JST_GH", "lock", [0.25, 4.05, 4.25, 0.4], "nylon"),
    header("JST_SHL", "lock", [0.2, 2.0, 2.0, 0.28], "nylon"), header("JST_SH", "lock", [0.2, 4.25, 2.95, 0.3], "nylon"), header("JST_SUR", "ph", [0.18, 2.6, 2.0, 0.25], "nylon"),
    header("VH-FB", "bridge", [1.14, 9.4, 9.4, 0.9], "nylon"), header("JST_VH", "wall", [1.14, 9.4, 8.5, 1.2], "nylon"),
    header("JST_XA", "bridge", [0.64, 8.2, 6.4, 0.8], "nylon"), header("JST_ZE", "bridge", [0.5, 7.6, 5.8, 0.6], "nylon"), header("JST_ZH", "ph", [0.5, 4.5, 3.5, 0.5], "nylon"),
    header("CLIK-Mate", "bridge", [0.4, 5.6, 5.1, 0.5], "nylon"), header("DuraClik", "bridge", [0.5, 6.2, 6.2, 0.7], "nylon"), header("KK-396", "wall", [1.14, 11.9, 9.0, 1.3], "nylon"),
    header("Mega-Fit", "cells", [1.3, 14.8, 12.6, 1.0], "black_plastic"), header("Micro-Fit", "cells", [0.64, 9.9, 6.9, 0.8], "black_plastic"), header("Nano-Fit", "cells", [0.6, 10.4, 6.0, 0.7], "black_plastic"),
    header("Micro-Latch", "ph", [0.5, 6.0, 4.5, 0.55], "nylon"), header("MicroClasp", "bridge", [0.5, 7.0, 6.7, 0.7], "nylon"), header("Pico-Clasp", "lock", [0.2, 4.25, 3.0, 0.3], "nylon"),
    header("PicoBlade", "ph", [0.32, 4.2, 3.2, 0.42], "nylon"), header("Molex_SL", "open", [0.64, 10.2, 6.6, 1.0], "black_plastic"), header("SPOX", "eh", [0.64, 6.9, 4.9, 0.8], "nylon"),
];

fn cable(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let kind = HEADERS.iter().find(|h| name.contains(h.word))?;
    let p = pitch(&name)?;
    let lies = name.contains("Horizontal");
    let (x0, y0, x1, y1) = (f.fab[0][0], f.fab[0][1], f.fab[1][0], f.fab[1][1]);
    let contacts: Vec<&Pad> = f.pads.iter().filter(|p| p.number.parse::<u32>().is_ok()).collect();
    let (xs, ys) = (span(contacts.iter().map(|p| p.x)), span(contacts.iter().map(|p| p.y)));
    let on_end = name.contains("Nano-Fit");
    // Where the cable leaves: at the side that the contacts are farthest from.
    let away = [ys[0] - y0, x1 - xs[1], y1 - ys[1], xs[0] - x0];
    let turn = if lies { if on_end { 1 } else if away[0] >= away[2] { 0 } else { 2 } } else if on_end { 1 } else { 0 };
    let back = |x: f64, y: f64| match turn { 1 => (y, -x), 2 => (-x, -y), 3 => (-y, x), _ => (x, y) };
    let (a, b) = (back(x0, y0), back(x1, y1));
    let area = [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)];
    let is_smd = name.contains("-1MP") || name.contains("43045-0415") || contacts.iter().all(|c| !c.drilled);
    let flat = |c: &Pad| { let (x, y) = back(c.x, c.y); let (w, h) = if turn % 2 == 1 { (c.h, c.w) } else { (c.w, c.h) }; [x, y, w, h] };
    let list = |v: Vec<Vec<f64>>| format!("[{}]", v.iter().map(|q| format!("[{}]", join(q))).collect::<Vec<_>>().join(","));
    let spots: Vec<[f64; 4]> = contacts.iter().map(|c| flat(c)).collect();
    let rows = if spots.iter().any(|s| (s[1] - spots[0][1]).abs() > 0.5) { 2 } else { 1 };
    // Seen from above, contacts on the surface stand in the middle of the housing, those of two rows a pitch apart.
    let middle = (area[1] + area[3]) / 2.0;
    let pins: Vec<Vec<f64>> = spots.iter().map(|s| vec![s[0], if !is_smd || (lies && !is_smd) { s[1] } else if rows == 2 { middle + if s[1] > middle { p / 2.0 } else { -p / 2.0 } } else { middle + 0.08 * (area[3] - area[1]) }]).collect();
    let (low, high) = (area[1], area[3]);
    let mean = spots.iter().map(|s| s[1]).sum::<f64>() / spots.len() as f64;
    // Plugs have their key at the side where there is more room.
    let key = if lies { 1 } else if mean - low >= high - mean { -1 } else { 1 };
    let mut pitch_of = p;
    if on_end { pitch_of = 2.5; }
    let one_row = lies && rows == 1 && matches!(kind.word, "Micro-Fit" | "Nano-Fit");
    let mut h = if lies { kind.flat } else { kind.up };
    if one_row { h = 0.66 * h; }
    if name.contains("PH-SM4") { h = if lies { 5.5 } else { 6.5 }; }
    let mut line = format!("{}(\"{library}/{name}\",{},[{}],{},{},\"{}\",\"{}\",t={}", if lies { "lying" } else { "upright" }, turn * 90, join(&area), list(pins), join(&[pitch_of, kind.pin, h]), kind.style, kind.colour, short(kind.wall));
    if is_smd { line += &format!(",pads={}", list(spots.iter().map(|s| s.to_vec()).collect())); }
    let metal: Vec<Vec<f64>> = f.pads.iter().filter(|p| p.number == "MP").map(|c| flat(c).to_vec()).collect();
    if !metal.is_empty() { line += &format!(",metal={}", list(metal)); }
    let holes: Vec<Vec<f64>> = f.holes.iter().map(|q| { let (x, y) = back(q[0], q[1]); vec![x, y, q[2]] }).collect();
    if !holes.is_empty() { line += &format!(",holes={}", list(holes)); }
    if key != if lies { 1 } else { -1 } { line += &format!(",key={key}"); }
    if lies && rows == 2 { line += ",rows=2"; }
    Some(line + ")\n")
}

fn span(v: impl Iterator<Item = f64>) -> [f64; 2] { v.fold([f64::MAX, f64::MIN], |a, x| [a[0].min(x), a[1].max(x)]) }

/// Phoenix Contact: headers for plugs, and terminals. Heights are those of the series.
fn phoenix(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let p = pitch(&name)?;
    let has = |w: &str| name.contains(w);
    let [[x0, y0], [x1, y1]] = f.fab;
    let n = f.pads.iter().filter_map(|p| p.number.parse::<usize>().ok()).max()?;
    let area = format!("[{}]", join(&[x0, y0, x1, y1]));
    let path = format!("\"{library}/{name}\"");
    if has("SPT_") {
        let big = has("SPT_5");
        let pins: Vec<String> = f.pads.iter().filter(|p| !p.number.is_empty()).map(|p| format!("[{}]", join(&[p.x, p.y]))).collect();
        let (h, up) = match (has("_Vertical"), big) { (false, false) => (13.5, ""), (true, false) => (15.0, ",up=True"), (false, true) => (19.6, ""), (true, true) => (23.2, ",up=True") };
        return Some(format!("spring({path},{n},{},{area},{},[{}],{},{}{up})\n", short(p), short(h), pins.join(","), short(if big { 1.5 } else { 0.8 }), short(if big { 4.6 } else { 2.5 })));
    }
    if has("TerminalBlock") {
        let (h, s, tail) = if has("MKDS-1,5") { (13.8, 0.9, 3.5) } else if has("MKDS-3") { (18.0, 0.9, 3.5) } else if has("MKDS-1-") { (8.5, 0.7, 3.5) } else if has("MPT") { (8.45, 0.6, 3.5) } else if has("3.5-H") { (8.6, 0.8, 3.5) } else { (10.4, 0.9, 3.5) };
        return Some(format!("clamp({path},{n},{},{area},{},{})\n", join(&[p, s]), short(h), join(&[tail, 0.0])));
    }
    // The plug of MC is 7.25 mm high, its header 9.2 mm deep; of MSTB 8.6 and 12 mm.
    let small = has("_MC_") || has("_MCV_");
    let (s, t, tail) = if small { (0.8, 0.8, 3.4) } else { (1.0, 1.0, 3.9) };
    let flange = has("-GF");
    // Without flanges the end is a wall, with them a block as wide as its nut.
    let e = if flange { if small { 2.1 } else { 2.9 } } else { (-x0 - t).max(0.35 * p) }.min(-x0 - 0.5);
    let (word, h) = if has("_Vertical") { ("plug_up", if small { 9.2 } else { 12.0 }) } else { ("plug_lying", if small { 7.25 } else { 8.6 }) };
    Some(format!("{word}({path},{n},{},{area},{}{})\n", join(&[p, s]), join(&[h, t, e, tail]), if flange { ",flange=True" } else { "" }))
}

/// The number right behind a word of the name.
fn value(name: &str, word: &str) -> Option<f64> {
    let rest = name.split_once(word)?.1;
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
    rest[..end].trim_end_matches('.').parse().ok()
}

fn points(v: impl Iterator<Item = [f64; 3]>, n: usize) -> String { format!("[{}]", v.map(|q| format!("[{}]", join(&q[..n]))).collect::<Vec<_>>().join(",")) }

/// Columns of a grid of `n` that have no contact, as their x.
fn gaps(xs: &[f64], n: usize, p: f64) -> String {
    let all = (0..n).map(|i| (i as f64 - (n as f64 - 1.0) / 2.0) * p);
    let left: Vec<f64> = all.filter(|x| !xs.iter().any(|y| (x - y).abs() < 0.1)).collect();
    if left.is_empty() { String::new() } else { format!(",gaps=[{}]", join(&left)) }
}

/// Connectors from board to board.
fn boards(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let has = |w: &str| name.contains(w);
    let path = format!("\"{library}/{name}\"");
    if has("_Edge") { return None; }
    let [[x0, y0], [x1, y1]] = f.fab;
    let p = pitch(&name)?;
    let contacts: Vec<&Pad> = f.pads.iter().filter(|p| p.number.parse::<u32>().is_ok()).collect();
    let (cx, cy) = (span(contacts.iter().map(|p| p.x)), span(contacts.iter().map(|p| p.y)));
    let n = ((cx[1] - cx[0]) / p).round() as usize + 1;
    let tip = contacts.iter().map(|p| p.y.abs() + p.h / 2.0).fold(0.0, f64::max);
    let all: Vec<f64> = { let mut v: Vec<f64> = contacts.iter().map(|c| c.x).collect(); v.sort_by(f64::total_cmp); v.dedup_by(|a, b| (*a - *b).abs() < 0.05); v };
    let holes = points(f.holes.iter().copied(), 3);
    if has("_HLE") {
        let (mx, my) = ((cx[0] + cx[1]) / 2.0, (cy[0] + cy[1]) / 2.0);
        let (kind, tip) = if has("DV-PE") { ("out", 3.81) } else if has("DV-TE") { ("in", 1.27) } else { ("smd", tip - 0.15) };
        let word = if has("-LC") { "clips" } else { "pegs" };
        return Some(format!("low_socket({path},{n},{},\"{kind}\",x0={},y0={},{word}={holes})\n", join(&[5.08, 3.76, tip]), short(mx), short(my)));
    }
    if has("HSEC8") {
        let slot = if has("-03-X") { 2.5 } else { 1.72 };
        let tabs = f.pads.iter().filter(|p| p.number.is_empty() && p.drilled && p.w > 2.0).map(|p| [p.x, p.y, 0.0]);
        let row = cy[1];
        let gap = gaps(&all, n, p);
        // Where contacts are missing in the middle there is the key.
        let key = if gap.is_empty() { String::new() } else { let g: Vec<f64> = gap[7..gap.len() - 1].split(',').filter_map(|v| v.parse().ok()).collect(); format!(",key=[{}]", short(g.iter().sum::<f64>() / g.len() as f64)) };
        // With locks the body is as wide as without, and they stand beside it.
        let wide = if has("-BL") { x1 - 3.33 } else { x1 };
        return Some(format!("edge({path},{n},{}{gap}{key},holes={holes},tabs={}{})\n", join(&[wide, y1, slot, 7.9, row]), points(tabs, 2), if has("-BL") { ",locks=True" } else { "" }));
    }
    if has("_ER") { return Some(format!("rugged({path},{n},{},{holes},{})\n", join(&[x1, y1, if has("ERF8") { 5.9 } else { 5.6 }, tip - 0.1]), if has("ERF8") { "True" } else { "False" })); }
    if has("FSI") {
        let h = if has("-03-X") { 3.0 } else { 6.0 };
        let (big, small): (Vec<[f64; 3]>, Vec<[f64; 3]>) = f.holes.iter().partition(|q| q[2] > 2.0);
        return Some(format!("press({path},{n},{},pegs={},threads={}{})\n", join(&[x1, y1, h, tip - 0.1]), points(small.into_iter(), 3), points(big.into_iter(), 2), gaps(&all, n, p)));
    }
    if has("UMP") {
        let tabs = f.pads.iter().filter(|p| p.number == "MP").map(|p| [p.x, p.y, 0.0]);
        return Some(format!("power({path},{n},{},{},tabs={})\n", join(&[x1, y1, if has("UMPT") { 7.0 } else { 5.4 }, tip - 0.1]), if has("UMPT") { "True" } else { "False" }, points(tabs, 2)));
    }
    let _ = (x0, y0);
    // The socket is a little lower than the boards are apart.
    let apart = value(&name, "(").unwrap_or(1.5);
    Some(format!("stack({path},{n},{})\n", join(&[x1, y1, apart - 0.08, tip - 0.08])))
}

/// Ribbon cables, D-sub, flat cables, USB, spacers.
fn more(library: &str, f: &Footprint) -> Option<String> {
    let name = model_name(&f.name);
    let has = |w: &str| name.contains(w);
    let path = format!("\"{library}/{name}\"");
    let [[x0, y0], [x1, y1]] = f.fab;
    let contacts: Vec<&Pad> = f.pads.iter().filter(|p| p.number.parse::<u32>().is_ok()).collect();
    if has("IDC") {
        let lever = if !has("Latch") { 0.0 } else { value(&name, "Latch").unwrap_or(5.0) };
        return Some(format!("box_header({path},{},{}{})\n", contacts.len() / 2, short(lever), if has("-1MP") { ",bolts=True" } else { "" }));
    }
    if has("DSUB") {
        let (flange, screws, pins, socket) = [(30.81, 24.99, 16.92, 16.33), (39.14, 33.32, 25.25, 24.66), (53.04, 47.04, 38.96, 38.38), (69.32, 63.5, 55.42, 54.84)].into_iter().find(|s| (s.0 - (x1 - x0)).abs() < 0.2)?;
        let is_socket = has("Socket");
        let m = (x0 + x1) / 2.0;
        let rows = if has("-HD") { 3.0 } else { 2.0 };
        let step = value(name.split("_P2.").nth(1)?, "x")?;
        // In the plug the rows are 2.84 or 1.98 mm apart.
        let face = if rows > 2.5 { 1.98 } else { 2.84 };
        let at = points(contacts.iter().map(|c| { let row = (-c.y / step).round(); [c.x - m, ((rows - 1.0) / 2.0 - row) * face, 0.0] }), 2);
        let feet = points(contacts.iter().map(|c| [c.x, c.y, 0.0]), 2);
        let sizes = join(&[flange, screws, if is_socket { socket } else { pins }]);
        let word = |b: bool| if b { "True" } else { "False" };
        if has("Vertical") { return Some(format!("dsub_up({path},{},{sizes},{at},{feet},{},{})\n", join(&[m, -(rows - 1.0) / 2.0 * step]), word(is_socket), word(has("Mounting")))); }
        let holes = points(f.pads.iter().filter(|p| p.number == "SH").map(|p| [p.x, p.y, 0.0]), 2);
        return Some(format!("dsub_lying({path},{},{sizes},{at},{feet},{},{},holes={holes})\n", join(&[m, y0 + 6.0, y1]), word(is_socket), word(has("Housed"))));
    }
    if has("FH26") {
        // The cable comes from the left there: turned by 270 degrees from the front.
        let back = |x: f64, y: f64| (-y, x);
        let side = |left: bool| points(contacts.iter().filter(|c| (c.x < 0.0) == left).map(|c| { let (x, y) = back(c.x, c.y); [x, y, 0.0] }), 2);
        let metal: Vec<String> = f.pads.iter().filter(|p| p.number == "MP").map(|p| { let (x, y) = back(p.x, p.y); format!("[{}]", join(&[x, y, p.h, p.w])) }).collect();
        return Some(format!("flap({path},[{}],1,270,{},{},0.2,[{}])\n", join(&[y0.min(-y1), x0, (-y0).max(y1), x1]), side(true), side(false), metal.join(",")));
    }
    if library.contains("FFC") {
        let tip = contacts[0].y + contacts[0].h / 2.0 - 0.15;
        let metal: Vec<String> = f.pads.iter().filter(|p| p.number == "MP").map(|p| format!("[{}]", join(&[p.x, p.y, p.w, p.h]))).collect();
        let xs = join(&contacts.iter().map(|c| c.x).collect::<Vec<_>>());
        let (h, b, cable, colour) = if has("1734839") { (2.0, 0.2, 0.3, "beige_plastic") } else { (2.6, 0.35, 0.3, "nylon") };
        return Some(format!("slide({path},[{}],{},[{xs}],{},[{}],{},\"{colour}\",{})\n", join(&[x0, y0, x1, y1]), short(h), join(&[b, tip]), metal.join(","), short(cable), if has("84952") { "False" } else { "True" }));
    }
    if has("USB_C") {
        let feet: Vec<&Pad> = f.pads.iter().filter(|p| p.number == "SH" && p.x > 0.0).collect();
        let flat = if feet.iter().any(|p| !p.drilled) { feet.iter().map(|p| p.x + p.w / 2.0 - 0.2).fold(0.0, f64::max) } else { 0.0 };
        let ends: Vec<String> = feet.iter().map(|p| format!("[{}]", join(&[p.y, if p.drilled { p.h - 1.0 } else { p.h - 0.4 }]))).collect();
        let mut tails: Vec<[f64; 3]> = f.pads.iter().filter(|p| p.number.starts_with(['A', 'B'])).map(|p| [p.x, (p.w - 0.1).max(0.2), 0.0]).collect();
        tails.sort_by(|a, b| a[0].total_cmp(&b[0]));
        tails.dedup_by(|a, b| (a[0] - b[0]).abs() < 0.05);
        let ns = if has("_6P") { "1,4,5,8,9,12" } else { "1,4,5,6,7,8,9,12" };
        return Some(format!("usb_c({path},[{}],[{ns}],{},dy={},pegged={},flat={})\n", ends.join(","), points(tails.into_iter(), 2), short(y0 + 3.675), if f.holes.is_empty() { "False" } else { "True" }, short(flat)));
    }
    if has("USB_A") { return Some(format!("usb_a({path})\n")); }
    if has("USB_B") { return Some(format!("usb_b({path},[{}],{},{})\n", join(&[x0, y0, x1, y1]), points(f.pads.iter().map(|p| [p.x, p.y, if p.number == "SH" { 1.0 } else { 0.0 }]), 3), if has("Vertical") { "True" } else { "False" })); }
    if has("USB_Micro") { return Some(format!("micro_b({path})\n")); }
    if has("SolderWire-") {
        let (bare, over) = (between(&name, "_D", "mm")?, between(&name, "_OD", "mm")?);
        let mut ys: Vec<f64> = f.pads.iter().map(|p| p.y).collect();
        ys.sort_by(f64::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 0.1);
        let mut xs: Vec<f64> = contacts.iter().map(|c| c.x).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 0.1);
        let run = if ys.len() > 1 { ys[1] - ys[0] } else { 0.0 };
        return Some(format!("wires({path},[{}],{},{})\n", join(&xs), join(&[bare, over, run]), ys.len() - 1));
    }
    if library == "Connector_Wire" { return None; }
    if library == "TestPoint" {
        // The wire is a little thinner than its holes.
        return has("Bridge").then(|| format!("bridge({path},{})\n", join(&[contacts.iter().map(|c| c.x).fold(0.0, f64::max), (value(&name, "Drill").unwrap_or(1.0) * 0.8)])));
    }
    // Spacers: the height is in the name, as is the thread.
    let h = value(&name, "_H")?;
    let d = x1 - x0;
    let hole = f.holes.first().map_or_else(|| f.pads.iter().filter(|p| p.drilled).map(|p| p.w).fold(0.0, f64::max), |q| q[2]);
    let (thread, step) = if has("M1.6") { (1.6, 0.35) } else if has("M2.5") { (2.5, 0.45) } else if has("M2_") { (2.0, 0.4) } else if has("M4") { (4.0, 0.7) } else { (3.0, 0.5) };
    if has("External") { return Some(format!("bolt({path},{},1,6)\n", join(&[d, h, thread, step]))); }
    let through = has("WA-SMST") || has("3.2mm") || has("3.3mm");
    let bore = if through { between(&name, "-", "mm").and(name.split('-').filter_map(|w| w.split("mm").next()?.parse::<f64>().ok()).next()).unwrap_or(3.3) } else { thread };
    let deep = value(&name, "ThreadDepth").unwrap_or(0.0);
    let (collar, pin) = if hole > 0.0 && hole < 1.05 { (0.0, hole) } else { (hole, 0.0) };
    Some(format!("spacer({path},{},collar={},deep={},pin={},through={})\n", join(&[d, h, bore, step]), short(collar), short(deep), short(pin), if through { "True" } else { "False" }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [standard, kern] = &args[..] else { return Err("lists STANDARD KERN".into()) };
    type Maker = fn(&str, &Footprint) -> Option<String>;
    const GULL: &str = "from gull import gull\n";
    const FLAT: &str = "from nolead import nolead\n";
    const PINS: &str = "from header import header, header_lying, header_smd, socket, socket_lying, socket_smd\n";
    const CHIP: &str = "from chip import resistor, capacitor, led, moulded\nfrom can import can\n";
    const THINGS: &str = "from things import relay, converter, buzzer, trimmer, slider, cell_clip, cell_ring, smd_box\n";
    let libraries: &[(&str, &str, Maker)] = &[("Connector_Samtec_HLE_SMD", "from boards import low_socket, edge, rugged, press, power, stack\n", boards),
        ("Connector_Samtec_HLE_THT", "from boards import low_socket, edge, rugged, press, power, stack\n", boards),
        ("Connector_Samtec_HSEC8", "from boards import low_socket, edge, rugged, press, power, stack\n", boards),
        ("Connector_Samtec_EdgeRate", "from boards import low_socket, edge, rugged, press, power, stack\n", boards),
        ("Connector_Samtec_FSI", "from boards import low_socket, edge, rugged, press, power, stack\n", boards),
        ("Connector_Samtec_MicroPower", "from boards import low_socket, edge, rugged, press, power, stack\n", boards),
        ("Connector_Hirose_DF40", "from boards import low_socket, edge, rugged, press, power, stack\n", boards),
        ("Connector_Samtec_MicroMate", "from cable import upright, lying\n", cable),
        ("Connector_Samtec_LTMM", "from cable import upright, lying\n", cable),
        ("Connector_Hirose", "from cable import upright, lying\n", cable),
        ("Connector_IDC", "from ribbon import box_header\n", more),
        ("Connector_Dsub", "from dsub import dsub_up, dsub_lying\n", more),
        ("Connector_FFC-FPC", "from flex import slide, flap\n", more),
        ("Connector_USB", "from usb_c import usb_c\nfrom usb import usb_a, usb_b, micro_b\n", more),
        ("Connector_Wire", "from wire import wires\n", more), ("TestPoint", "from wire import bridge\n", more),
        ("Mounting_Wuerth", "from spacer import spacer, bolt\n", more),
        ("Connector_Phoenix_MC", "from phoenix import plug_up, plug_lying, clamp, spring\n", phoenix), ("Connector_Phoenix_MC_HighVoltage", "from phoenix import plug_up, plug_lying, clamp, spring\n", phoenix), ("Connector_Phoenix_MSTB", "from phoenix import plug_up, plug_lying, clamp, spring\n", phoenix), ("Connector_Phoenix_GMSTB", "from phoenix import plug_up, plug_lying, clamp, spring\n", phoenix), ("Connector_Phoenix_SPT", "from phoenix import plug_up, plug_lying, clamp, spring\n", phoenix), ("TerminalBlock_Phoenix", "from phoenix import plug_up, plug_lying, clamp, spring\n", phoenix), 
        ("Connector_JST", "from cable import upright, lying\n", cable), ("Connector_Molex", "from cable import upright, lying\n", cable),
        ("Package_BGA", "from bga import sawn, moulded, lidded, bare, wafer\n", grid), ("Package_CSP", "from bga import sawn, moulded, lidded, bare, wafer\nfrom nolead import nolead\n", grid), ("Package_LCC", "from lcc import plcc, socket\n", leaded),
        ("Package_SO", "from gull import gull\nfrom jay import jay\n", gull), ("Package_QFP", GULL, gull),
        ("Package_DFN_QFN", FLAT, nolead), ("Package_SON", FLAT, nolead), ("Resistor_SMD", CHIP, chip), ("Capacitor_SMD", CHIP, chip),
        ("Capacitor_Tantalum_SMD", CHIP, chip), ("Inductor_SMD", "from chip import capacitor\nfrom coil import pressed, drum, shielded, air, wound\n", coil), ("LED_SMD", CHIP, chip), ("Diode_SMD", CHIP, chip), ("Fuse", CHIP, chip), ("Package_DIP", "from dip import dip, dip_socket, cerdip\n", dual),
        ("Package_TO_SOT_THT", "from power import power, bean, metal_can, to3\n", through),
        ("Resistor_THT", "from wired import lying, standing, can_up, dipped, boxed, slab, bridge, lamp, coil_up, ring_lying, ring_up\n", wired),
        ("Diode_THT", "from wired import lying, standing, can_up, dipped, boxed, slab, bridge, lamp, coil_up, ring_lying, ring_up\n", wired),
        ("LED_THT", "from wired import lying, standing, can_up, dipped, boxed, slab, bridge, lamp, coil_up, ring_lying, ring_up\n", wired),
        ("Capacitor_THT", "from wired import lying, standing, can_up, dipped, boxed, slab, bridge, lamp, coil_up, ring_lying, ring_up\n", wired),
        ("Inductor_THT", "from wired import lying, standing, can_up, dipped, boxed, slab, bridge, lamp, coil_up, ring_lying, ring_up\n", wired),
        ("Crystal", "from quartz import hc, tube, tray, block, clock_can\nfrom dip import dip\n", quartz), ("Oscillator", "from quartz import hc, tube, tray, block, clock_can\nfrom dip import dip\n", quartz),
        ("Button_Switch_SMD", "from switch import dips, push, push_side\n", switch), ("Button_Switch_THT", "from switch import dips, push, push_side\n", switch),
        ("Varistor", "from wired import dipped\n", thing), ("Relay_THT", THINGS, thing), ("Converter_DCDC", THINGS, thing), ("Potentiometer_THT", THINGS, thing), ("Battery", THINGS, thing), ("Buzzer_Beeper", THINGS, thing),
        ("Connector_PinHeader_2.54mm", PINS, strip), ("Connector_PinHeader_2.00mm", PINS, strip), ("Connector_PinHeader_1.27mm", PINS, strip), ("Connector_PinHeader_1.00mm", PINS, strip),
        ("Connector_PinSocket_2.54mm", PINS, strip), ("Connector_PinSocket_2.00mm", PINS, strip), ("Connector_PinSocket_1.27mm", PINS, strip), ("Connector_PinSocket_1.00mm", PINS, strip)];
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
