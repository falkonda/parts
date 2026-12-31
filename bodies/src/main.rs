//! `bodies OUT SCRIPT.kern [NAME]`: runs a script of `kern/` and writes its models as `OUT/LIBRARY.3dshapes/NAME.step`.
//!
//! A script has two words more than PartScript: `model("LIBRARY/NAME")` starts a model, and `paint(body, "tin")` puts a
//! body or a list of them into it. With `NAME`, only models are written whose name holds that text.
mod material;
mod step;

use kern_occt::{Body, Occt};
use kern_script::world::{Call, Datum, Given, Refusal, Thing};
use kern_script::{Limits, Options, Runner, Words, World};
use material::{MATERIALS, Material};
use occt_topo::{Explorer, ShapeEnum};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

static WORDS: LazyLock<Words> = LazyLock::new(|| Words::new(&[], "\nmodel(name:str) +none\npaint(what:body|list,material:str) +none\n"));

struct Model { name: String, bodies: Vec<(Given, &'static Material)> }

/// `only`: text in the names of the models that are wanted.
struct Shop { models: Vec<Model>, only: String }

fn all(d: Datum, out: &mut Vec<Given>) -> Result<(), Refusal> {
    match d {
        Datum::Body(g) => out.push(g),
        Datum::List(l) => for d in l { all(d, out)?; },
        _ => return Err(("only bodies can be painted".into(), "extrude a shape first".into())),
    }
    Ok(())
}

impl World for Shop {
    fn words(&self) -> &'static Words { &WORDS }
    fn call(&mut self, mut c: Call) -> Result<Datum, Refusal> {
        let word = c.word().to_string();
        let mut text = |name| if let Some(Datum::Text(t)) = c.take(name) { t.to_string() } else { String::new() };
        if word == "model" {
            let name = text("name");
            if name.split('/').count() != 2 { return Err((format!("{name} has no library"), "write \"LIBRARY/NAME\"".into())); }
            if self.models.iter().any(|m| m.name == name) { return Err((format!("{name} is there twice"), "remove one".into())); }
            self.models.push(Model { name, bodies: vec![] });
            return Ok(Datum::None);
        }
        let wanted = text("material");
        let Some(m) = MATERIALS.iter().find(|m| m.name == wanted) else {
            return Err((format!("there is no material {wanted}"), format!("take one of {}", MATERIALS.iter().map(|m| m.name).collect::<Vec<_>>().join(", "))));
        };
        let model = self.models.last_mut().ok_or(("there is no model yet".to_string(), "write model(\"LIBRARY/NAME\") first".to_string()))?;
        let mut found = vec![];
        all(c.take("what").unwrap_or(Datum::None), &mut found)?;
        if model.name.contains(&self.only) { model.bodies.extend(found.into_iter().map(|g| (g, m))); }
        Ok(Datum::None)
    }
    fn show(&mut self, _: Thing, _: bool) -> String { String::new() }
}

/// The scripts beside this one, for `from ... import`.
fn inputs(script: &Path) -> BTreeMap<String, Arc<[u8]>> {
    let folder = script.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::read_dir(folder).into_iter().flatten().flatten()
        .filter(|f| f.path().is_file())
        .filter_map(|f| Some((f.file_name().into_string().ok()?, std::fs::read(f.path()).ok()?.into())))
        .collect()
}

fn write(m: &Model, given: &BTreeMap<u32, Arc<Vec<Body>>>, out: &Path) -> Result<String, String> {
    let (library, name) = m.name.split_once('/').expect("checked when it was made");
    let (mut shapes, mut each) = (vec![], vec![]);
    for (g, material) in &m.bodies {
        for b in given.get(&g.id).ok_or("a body is missing")?.iter() {
            let mut solids = Explorer::find(&b.shape, ShapeEnum::Solid);
            while solids.more() { shapes.push(solids.current().clone()); each.push(*material); solids.next(); }
        }
    }
    let whole = compound(shapes)?;
    let file = step::paint(&occt_io::write_step(&whole, name).map_err(|e| e.to_string())?, &each)?;
    let folder = out.join(format!("{library}.3dshapes"));
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let path = folder.join(format!("{name}.step"));
    std::fs::write(&path, &file).map_err(|e| e.to_string())?;
    Ok(format!("{}: {} solids, {} kB", m.name, each.len(), file.len() / 1000))
}

fn compound(shapes: Vec<occt_topo::Shape>) -> Result<occt_topo::Shape, String> {
    let c = occt_topo::Builder.make_compound();
    for s in &shapes { occt_topo::Builder.add(c.as_shape(), s).map_err(|e| e.to_string())?; }
    Ok(c.into_shape())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [out, script, rest @ ..] = &args[..] else { return Err("bodies OUT SCRIPT.kern [NAME]".into()) };
    // Deep recursion in the kernel needs more than the usual 2 MB.
    rayon::ThreadPoolBuilder::new().stack_size(64 << 20).build_global().map_err(|e| e.to_string())?;
    kern_occt::set_threads(0);
    let (out, script) = (PathBuf::from(out), PathBuf::from(script));
    let source = std::fs::read_to_string(&script).map_err(|e| format!("{}: {e}", script.display()))?;
    let mut shop = Shop { models: vec![], only: rest.first().cloned().unwrap_or_default() };
    let limits = Limits { ops: 5_000_000, items: 500_000_000, steps: 500_000_000, body_bytes: 10 << 30, ..Limits::default() };
    let r = Runner::new(Occt).run_in(&mut shop, &source, &Options { limits, inputs: inputs(&script), ..Options::default() });
    println!("{r}");
    let done: Vec<Result<String, String>> = shop.models.par_iter().filter(|m| !m.bodies.is_empty())
        .map(|m| write(m, &r.given, &out).map_err(|e| format!("{}: {e}", m.name))).collect();
    let mut bad = r.errors.len();
    for d in done { match d { Ok(s) => println!("{s}"), Err(e) => { bad += 1; eprintln!("{e}"); } } }
    if bad > 0 { Err(format!("{bad} mistakes")) } else { Ok(()) }
}
