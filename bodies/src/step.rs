//! Gives the solids of a STEP file their materials.
use crate::material::Material;
use std::collections::BTreeMap;
use std::fmt::Write;

/// `each` has the material of every solid, in the order of the file.
pub fn paint(file: &str, each: &[&Material]) -> Result<String, String> {
    let number = |line: &str| line.strip_prefix('#').and_then(|l| l.split_once('=')).and_then(|(n, _)| n.trim().parse::<u64>().ok());
    let is = |line: &str, record: &str| line.split_once('=').is_some_and(|(_, r)| r.trim_start().starts_with(record));
    let (mut solids, mut context, mut last) = (vec![], None, 0);
    for line in file.lines() {
        let Some(n) = number(line) else { continue };
        last = last.max(n);
        if is(line, "MANIFOLD_SOLID_BREP(") || is(line, "BREP_WITH_VOIDS(") { solids.push(n); }
        if line.contains("GEOMETRIC_REPRESENTATION_CONTEXT(3)") { context = Some(n); }
    }
    if solids.len() != each.len() { return Err(format!("the file has {} solids, the script {}", solids.len(), each.len())); }
    let context = context.ok_or("the file has no units")?;
    let mut out = String::new();
    let mut add = |record: String| { last += 1; writeln!(out, "#{last}={record};").expect("text grows"); last };
    let (mut styles, mut styled) = (BTreeMap::new(), vec![]);
    for (solid, m) in solids.iter().zip(each) {
        let style = *styles.entry(m.name).or_insert_with(|| {
            let [r, g, b] = m.color;
            let kind = if m.metal { "metal" } else { "no metal" };
            let c = add(format!("COLOUR_RGB('{}, {kind}, roughness {}',{r:?},{g:?},{b:?})", m.name, m.roughness));
            let fill = add(format!("FILL_AREA_STYLE_COLOUR('',#{c})"));
            let fill = add(format!("FILL_AREA_STYLE('',(#{fill}))"));
            let mut sides = format!("#{}", add(format!("SURFACE_STYLE_FILL_AREA(#{fill})")));
            if m.opacity < 1.0 {
                let clear = add(format!("SURFACE_STYLE_TRANSPARENT({:?})", 1.0 - m.opacity));
                write!(sides, ",#{}", add(format!("SURFACE_STYLE_RENDERING_WITH_PROPERTIES(.NORMAL_SHADING.,#{c},(#{clear}))"))).expect("text grows");
            }
            let side = add(format!("SURFACE_SIDE_STYLE('',({sides}))"));
            let usage = add(format!("SURFACE_STYLE_USAGE(.BOTH.,#{side})"));
            add(format!("PRESENTATION_STYLE_ASSIGNMENT((#{usage}))"))
        });
        styled.push(format!("#{}", add(format!("STYLED_ITEM('color',(#{style}),#{solid})"))));
    }
    add(format!("MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('',({}),#{context})", styled.join(",")));
    let end = file.rfind("ENDSEC;").ok_or("the file has no end")?;
    Ok(format!("{}{out}{}", &file[..end], &file[end..]))
}
