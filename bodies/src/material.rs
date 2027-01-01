//! What parts are made of. The colour goes into the STEP file as usual; the rest stands in the colour's name, which
//! other programs ignore: `tin, metal, roughness 0.42`.

pub struct Material { pub name: &'static str, pub color: [f64; 3], pub metal: bool, pub roughness: f64, pub opacity: f64 }

const fn m(name: &'static str, color: [f64; 3], metal: bool, roughness: f64) -> Material { Material { name, color, metal, roughness, opacity: 1.0 } }

pub const MATERIALS: &[Material] = &[
    // Bodies of chips: epoxy with fine glass balls, from the mould and from the saw.
    m("epoxy", [0.150, 0.150, 0.155], false, 0.72),
    m("sawn_epoxy", [0.185, 0.185, 0.190], false, 0.85),
    m("polished_epoxy", [0.130, 0.130, 0.135], false, 0.45),
    m("tin", [0.800, 0.795, 0.780], true, 0.42),
    m("bright_tin", [0.840, 0.835, 0.825], true, 0.25),
    m("solder", [0.780, 0.780, 0.790], true, 0.27),
    m("nickel", [0.700, 0.690, 0.670], true, 0.20),
    m("steel", [0.640, 0.640, 0.645], true, 0.26),
    m("aluminium", [0.830, 0.835, 0.840], true, 0.38),
    m("copper", [0.850, 0.560, 0.400], true, 0.38),
    m("brass", [0.860, 0.720, 0.420], true, 0.33),
    m("gold", [0.930, 0.740, 0.420], true, 0.25),
    m("silver", [0.880, 0.875, 0.860], true, 0.30),
    m("alumina", [0.930, 0.925, 0.900], false, 0.45),
    m("glaze", [0.085, 0.085, 0.095], false, 0.22),
    m("green_glaze", [0.090, 0.260, 0.170], false, 0.25),
    m("ink", [0.900, 0.900, 0.880], false, 0.60),
    m("laser", [0.640, 0.635, 0.610], false, 0.90),
    m("ceramic", [0.640, 0.520, 0.390], false, 0.38),
    m("light_ceramic", [0.800, 0.740, 0.640], false, 0.40),
    m("grey_ceramic", [0.500, 0.480, 0.450], false, 0.42),
    m("iron_powder", [0.235, 0.235, 0.245], false, 0.62),
    m("grey_resin", [0.290, 0.290, 0.300], false, 0.80),
    m("enamel", [0.720, 0.330, 0.160], true, 0.28),
    m("ferrite", [0.190, 0.185, 0.185], false, 0.65),
    m("black_plastic", [0.060, 0.060, 0.062], false, 0.48),
    m("white_plastic", [0.900, 0.895, 0.870], false, 0.45),
    m("grey_plastic", [0.420, 0.425, 0.430], false, 0.50),
    m("green_plastic", [0.120, 0.420, 0.220], false, 0.45),
    m("blue_plastic", [0.060, 0.220, 0.560], false, 0.45),
    m("orange_plastic", [0.850, 0.420, 0.100], false, 0.50),
    m("yellow_epoxy", [0.880, 0.640, 0.180], false, 0.40),
    m("phosphor", [0.930, 0.830, 0.250], false, 0.40),
    m("fr4", [0.560, 0.560, 0.340], false, 0.60),
    m("rubber", [0.100, 0.100, 0.100], false, 0.90),
    Material { name: "glass", color: [0.880, 0.920, 0.920], metal: false, roughness: 0.08, opacity: 0.25 },
    Material { name: "clear_epoxy", color: [0.940, 0.940, 0.900], metal: false, roughness: 0.12, opacity: 0.35 },
];
