# The 3D models of the folder `standard`

Every model is a short script in [PartScript](https://github.com/falkonda/partscript): sizes in, an exact STEP file out. Nothing here
is made from KiCad's models. The sizes are those of the standards and data sheets that the footprints in `standard` are drawn from.

| | |
| --- | --- |
| `kern/gull.kern`, `dip.kern`, `cable.kern` ... | How a kind of part is drawn, one function for each kind |
| `kern/package_so.kern`, `connector_jst.kern` ... | One line for each part: written by `lists` from the footprints, don't edit them |
| `src/main.rs` | Runs a script and writes its models |
| `src/material.rs` | The materials: colour, metal or not, how rough |
| `src/bin/lists.rs` | Which function with which sizes belongs to which footprint |
| `src/bin/sizes.rs` | Prints what a footprint says: outline, pads, holes |

```sh
git clone https://github.com/falkonda/partscript ../../partscript && ../../partscript/kernel/setup.sh   # once
cargo build --release
./target/release/lists ../standard kern              # after a change of footprints or of lists.rs
./target/release/bodies OUT kern/package_so.kern     # all models of one list
./target/release/bodies OUT kern/package_so.kern SOIC-8_3.9x4.9mm_P1.27mm
```

Two words are added to the language: `model("LIBRARY/NAME")` begins a model, and `paint(body, "tin", at=[[x,y],...])` adds a body of a
material to it, at several places if wanted. Origin, directions and names are those of the footprint. The board's upper side is at 0.

Falkonda has all of them inside: in `ecad` there, `cargo run --release -p xtask --features pack -- own-models OUT`.

**What is exact and what is not.** Pins, pitch, outline and most heights come from the tables behind the footprints. Heights of
connectors and the shape of details that no table names (latches, ribs, marks of the mould) were drawn from general knowledge of the part, so
check the data sheet before you design a tight case. Did you find a wrong one? [Tell us](../../../issues/new?template=mistake.yml).
