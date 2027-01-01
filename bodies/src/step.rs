//! Writes coloured STEP files in which a body that is there many times, such as a leg, is written once.
use crate::material::Material;
use occt_topo::{Builder, Shape};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Where a copy stands: x, y and how far it is turned around z, in degrees.
pub type Place = [f64; 3];

/// Solids that belong together, with their materials, and where they are. Without places they are once at their own.
pub struct Group<'a> { pub name: &'static str, pub solids: Vec<(Shape, &'a Material)>, pub places: Vec<Place> }

struct Product { definition: u64, shapes: u64, zero: u64, context: u64 }

struct File { text: String, last: u64, styles: BTreeMap<&'static str, u64> }

impl File {
    fn add(&mut self, record: &str) -> u64 { self.last += 1; writeln!(self.text, "#{}={record};", self.last).expect("text grows"); self.last }

    fn style(&mut self, m: &Material) -> u64 {
        if let Some(s) = self.styles.get(m.name) { return *s; }
        let [r, g, b] = m.color;
        let kind = if m.metal { "metal" } else { "no metal" };
        let c = self.add(&format!("COLOUR_RGB('{}, {kind}, roughness {}',{r:?},{g:?},{b:?})", m.name, m.roughness));
        let fill = self.add(&format!("FILL_AREA_STYLE_COLOUR('',#{c})"));
        let fill = self.add(&format!("FILL_AREA_STYLE('',(#{fill}))"));
        let mut sides = format!("#{}", self.add(&format!("SURFACE_STYLE_FILL_AREA(#{fill})")));
        if m.opacity < 1.0 {
            let clear = self.add(&format!("SURFACE_STYLE_TRANSPARENT({:?})", 1.0 - m.opacity));
            let shown = self.add(&format!("SURFACE_STYLE_RENDERING_WITH_PROPERTIES(.NORMAL_SHADING.,#{c},(#{clear}))"));
            write!(sides, ",#{shown}").expect("text grows");
        }
        let side = self.add(&format!("SURFACE_SIDE_STYLE('',({sides}))"));
        let usage = self.add(&format!("SURFACE_STYLE_USAGE(.BOTH.,#{side})"));
        let s = self.add(&format!("PRESENTATION_STYLE_ASSIGNMENT((#{usage}))"));
        self.styles.insert(m.name, s);
        s
    }

    /// Takes in the kernel's file of these solids, with new numbers.
    fn take(&mut self, name: &str, solids: &[(Shape, &Material)]) -> Result<Product, String> {
        let c = Builder.make_compound();
        for (s, _) in solids { Builder.add(c.as_shape(), s).map_err(|e| e.to_string())?; }
        let file = occt_io::write_step(&c.into_shape(), name).map_err(|e| e.to_string())?;
        let from = self.last;
        let (mut breps, mut definition, mut shapes, mut context) = (vec![], None, None, None);
        let mut zero = None;
        for line in file.lines().filter(|l| l.starts_with('#')) {
            let (n, record) = line.split_once('=').ok_or("a record without a number")?;
            let n = from + n[1..].trim().parse::<u64>().map_err(|e| e.to_string())?;
            let record = record.trim_start();
            if record.starts_with("MANIFOLD_SOLID_BREP(") || record.starts_with("BREP_WITH_VOIDS(") { breps.push(n); }
            if record.starts_with("PRODUCT_DEFINITION(") { definition = Some(n); }
            if record.starts_with("ADVANCED_BREP_SHAPE_REPRESENTATION(") {
                shapes = Some(n);
                let first = record.split_once("(#").and_then(|(_, r)| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|d| d.parse::<u64>().ok());
                zero = first.map(|z| z + from);
            }
            if record.contains("GEOMETRIC_REPRESENTATION_CONTEXT(3)") { context = Some(n); }
            self.last = self.last.max(n);
            write!(self.text, "#{n}=").expect("text grows");
            shift(record, from, &mut self.text);
            self.text.push('\n');
        }
        if breps.len() != solids.len() { return Err(format!("{name}: the file has {} solids, the script {}", breps.len(), solids.len())); }
        let all = (definition.zip(shapes)).zip(zero.zip(context)).ok_or("the kernel's file has another form")?;
        let ((definition, shapes), (zero, context)) = all;
        let mut styled = vec![];
        for (b, (_, m)) in breps.iter().zip(solids) {
            let style = self.style(m);
            styled.push(format!("#{}", self.add(&format!("STYLED_ITEM('color',(#{style}),#{b})"))));
        }
        self.add(&format!("MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('',({}),#{context})", styled.join(",")));
        Ok(Product { definition, shapes, zero, context })
    }

    fn axes(&mut self, [x, y, turn]: Place) -> u64 {
        // Quarter turns are exact.
        let (sin, cos) = match turn.rem_euclid(360.0) { 0.0 => (0.0, 1.0), 90.0 => (1.0, 0.0), 180.0 => (0.0, -1.0), 270.0 => (-1.0, 0.0), t => t.to_radians().sin_cos() };
        let p = self.add(&format!("CARTESIAN_POINT('',({},{},0.))", real(x), real(y)));
        let z = self.add("DIRECTION('',(0.,0.,1.))");
        let d = self.add(&format!("DIRECTION('',({},{},0.))", real(cos), real(sin)));
        self.add(&format!("AXIS2_PLACEMENT_3D('',#{p},#{z},#{d})"))
    }
}

fn real(x: f64) -> String { let x = (x * 1e9).round() / 1e9; format!("{:?}", if x == 0.0 { 0.0 } else { x }) }

/// Adds `by` to every `#123` outside of texts.
fn shift(record: &str, by: u64, out: &mut String) {
    let mut quoted = false;
    let mut rest = record;
    while let Some(i) = rest.find(['#', '\'']) {
        out.push_str(&rest[..i]);
        let is_text = rest.as_bytes()[i] == b'\'';
        rest = &rest[i + 1..];
        if is_text { quoted = !quoted; out.push('\''); continue; }
        out.push('#');
        if quoted { continue; }
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        if let Ok(n) = rest[..end].parse::<u64>() { write!(out, "{}", n + by).expect("text grows"); rest = &rest[end..]; }
    }
    out.push_str(rest);
}

pub fn write(name: &str, groups: &[Group]) -> Result<String, String> {
    let mut f = File { text: String::new(), last: 0, styles: BTreeMap::new() };
    let only = matches!(groups, [g] if g.places.is_empty());
    if only { f.take(name, &groups[0].solids)?; } else {
        let parts = groups.iter().map(|g| f.take(g.name, &g.solids)).collect::<Result<Vec<_>, _>>()?;
        let context = parts.first().ok_or("there is nothing in it")?.context;
        let zero = f.axes([0.0; 3]);
        let mut places = vec![];
        for g in groups {
            places.push(if g.places.is_empty() { vec![zero] } else { g.places.iter().map(|p| f.axes(*p)).collect() });
        }
        let application = f.add("APPLICATION_CONTEXT('automotive_design')");
        f.add(&format!("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#{application})"));
        let about = f.add(&format!("PRODUCT_CONTEXT('',#{application},'mechanical')"));
        let stage = f.add(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{application},'design')"));
        let product = f.add(&format!("PRODUCT('{name}','{name}','',(#{about}))"));
        let formed = f.add(&format!("PRODUCT_DEFINITION_FORMATION('','',#{product})"));
        let whole = f.add(&format!("PRODUCT_DEFINITION('design','',#{formed},#{stage})"));
        let property = f.add(&format!("PRODUCT_DEFINITION_SHAPE('','',#{whole})"));
        let all: Vec<String> = std::iter::once(zero).chain(places.iter().flatten().copied().filter(|p| *p != zero)).map(|p| format!("#{p}")).collect();
        let shapes = f.add(&format!("SHAPE_REPRESENTATION('{name}',({}),#{context})", all.join(",")));
        f.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{property},#{shapes})"));
        let mut count = 0;
        for ((g, part), places) in groups.iter().zip(&parts).zip(&places) {
            for (i, at) in places.iter().enumerate() {
                count += 1;
                let own = if places.len() > 1 { format!("{}_{}", g.name, i + 1) } else { g.name.to_string() };
                let way = f.add(&format!("ITEM_DEFINED_TRANSFORMATION('','',#{},#{at})", part.zero));
                let relation = f.add(&format!("(REPRESENTATION_RELATIONSHIP('','',#{},#{shapes}) REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{way}) SHAPE_REPRESENTATION_RELATIONSHIP())", part.shapes));
                let usage = f.add(&format!("NEXT_ASSEMBLY_USAGE_OCCURRENCE('{count}','{own}','',#{whole},#{},$)", part.definition));
                let property = f.add(&format!("PRODUCT_DEFINITION_SHAPE('Placement','Placement of an item',#{usage})"));
                f.add(&format!("CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{relation},#{property})"));
            }
        }
    }
    Ok(format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Part model, drawn from standards and data sheets'),'2;1');\nFILE_NAME('{name}.step','2027-01-01T00:00:00',('Falkonda'),(''),'PartScript','Falkonda','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n", f.text))
}
