//! `lists STANDARD KERN`: reads the footprints and writes lists of the models they need, one call of a script per line.
//!
//! What a footprint says, its name and its pads, decides on the body, the number of legs, which are missing and the metal below.
//! Heights, spans and the legs themselves come from the tables in here, by the outline standards (JEDEC MO-153, MS-012, MS-026 and so on).
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone)]
struct Pad { number: String, x: f64, y: f64, w: f64, h: f64 }

#[derive(Debug)]
struct Footprint {
    name: String,
    pads: Vec<Pad>,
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
        Some(Pad { number: p.split('"').next()?.to_owned(), x: *at.first()?, y: -*at.get(1)?, w: *w, h: *h })
    }).collect();
    let about = text.split("(descr \"").nth(1).and_then(|t| t.split('"').next()).unwrap_or("");
    let size = about.split(", ").find_map(|p| {
        let (x, y) = p.strip_suffix(" mm")?.split_once(" x ")?;
        Some([x.parse().ok()?, y.parse().ok()?])
    });
    Some(Footprint { name: path.file_stem()?.to_str()?.to_owned(), pads, size, fab: drawn(&text) })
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
    ("MSS1583", 8.3), ("SRR1208", 8.0), ("WE-PD-Typ", 4.5), ("WE-PD2", 5.4), ("WE-PDF", 6.4), ("PA4340", 3.0), ("PA4341", 5.0), ("MWSA1204", 4.0), ("MWSA1205", 5.0),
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
        let outer = f.pads.iter().map(|p| p.x + p.w / 2.0).fold(0.0, f64::max);
        let is_cut = !own.contains("W9.53") && !own.contains("W11.48");
        if is_cut { return Some(format!("dip(\"{full}\",{n},{},\"cut\"{end})\n", join(&[w.min(25.2), bw, bl]))); }
        // Down beside the body, and out to the end of the pad.
        let down = if w > 10.0 { 9.9 } else { 8.0 };
        return Some(format!("dip(\"{full}\",{n},{},\"out\"{end},toe={})\n", join(&[down, bw, bl]), short(outer - 0.35 - down / 2.0)));
    }
    if own.contains("Socket") { return Some(format!("dip_socket(\"{full}\",{n},{}{end})\n", join(&[w, bw, bl, w + 2.5]))); }
    Some(format!("dip(\"{full}\",{n},{}{end})\n", join(&[w, bw, bl])))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [standard, kern] = &args[..] else { return Err("lists STANDARD KERN".into()) };
    type Maker = fn(&str, &Footprint) -> Option<String>;
    const GULL: &str = "from gull import gull\n";
    const FLAT: &str = "from nolead import nolead\n";
    const PINS: &str = "from header import header, header_lying, header_smd, socket, socket_lying, socket_smd\n";
    const CHIP: &str = "from chip import resistor, capacitor, led, moulded\nfrom can import can\n";
    let libraries: &[(&str, &str, Maker)] = &[("Package_SO", "from gull import gull\nfrom jay import jay\n", gull), ("Package_QFP", GULL, gull),
        ("Package_DFN_QFN", FLAT, nolead), ("Package_SON", FLAT, nolead), ("Resistor_SMD", CHIP, chip), ("Capacitor_SMD", CHIP, chip),
        ("Capacitor_Tantalum_SMD", CHIP, chip), ("Inductor_SMD", "from chip import capacitor\nfrom coil import pressed, drum, shielded, air, wound\n", coil), ("LED_SMD", CHIP, chip), ("Diode_SMD", CHIP, chip), ("Fuse", CHIP, chip), ("Package_DIP", "from dip import dip, dip_socket, cerdip\n", dual),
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
