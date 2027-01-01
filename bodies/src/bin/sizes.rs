//! What a list needs to know of footprints: `sizes LIBRARY.pretty [PART OF A NAME]`, one line each.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut files: Vec<_> = std::fs::read_dir(&args[0]).unwrap().flatten().map(|f| f.path()).collect();
    files.sort();
    for f in files {
        let name = f.file_stem().unwrap().to_string_lossy().into_owned();
        if args.get(1).is_some_and(|a| !name.contains(a.as_str())) { continue; }
        let text = std::fs::read_to_string(&f).unwrap();
        let n = |t: &str, w: &str| -> Vec<f64> { t.split(w).nth(1).map(|t| t[..t.find(')').unwrap_or(0)].split_whitespace().filter_map(|n| n.parse().ok()).collect()).unwrap_or_default() };
        let (mut l, mut h) = ([f64::MAX; 2], [f64::MIN; 2]);
        for s in text.split("\n\t(").filter(|s| s.contains("\"F.Fab\"") && s.starts_with("fp_") && !s.starts_with("fp_text")) {
            let c = n(s, "(center ");
            let mut add = |x: f64, y: f64| { l = [l[0].min(x), l[1].min(-y)]; h = [h[0].max(x), h[1].max(-y)]; };
            if let ([x, y], [a, b]) = (&c[..], &n(s, "(end ")[..]) { let r = (x - a).hypot(y - b); add(x - r, y - r); add(x + r, y + r); continue; }
            for w in ["(start ", "(mid ", "(end "] { if let [x, y] = n(s, w)[..] { add(x, y); } }
            for p in s.split("(xy ").skip(1) { let v: Vec<f64> = p[..p.find(')').unwrap()].split_whitespace().filter_map(|n| n.parse().ok()).collect(); if let [x, y] = v[..] { add(x, y); } }
        }
        let pads: Vec<String> = text.split("(pad \"").skip(1).map(|p| { let (a, s, d) = (n(p, "(at "), n(p, "(size "), n(p, "(drill ")); format!("{}@{},{}:{}x{}{}", p.split('"').next().unwrap(), a[0], -a[1], s[0], s[1], d.first().map_or(String::new(), |d| format!("d{d}"))) }).collect();
        let about = text.split("(descr \"").nth(1).and_then(|t| t.split('"').next()).unwrap_or("");
        let more = if pads.len() > 6 { format!(" ..{}", pads.len()) } else { String::new() };
        println!("{name} | {about} | {:.2},{:.2}..{:.2},{:.2} | {}{more}", l[0], l[1], h[0], h[1], pads[..pads.len().min(6)].join(" "));
    }
}
