# Parts that follow from standards

9100 footprints of our own. Nothing is taken from KiCad's files.

| Library | What is in it | Sizes from |
| --- | --- | --- |
| `MountingHole`, `Fiducial`, `NetTie` | 517: screw holes (M1.6 to M10), tooling holes, fiducials, net ties | ISO 273, ISO 7380, DIN 965, ISO 14580, ISO 7089 |
| `Connector_PinHeader_1.00mm`, `_1.27mm`, `_2.00mm`, `_2.54mm` | 912: headers upright, angled, and for the surface; 2.00 mm and 2.54 mm are complete | data sheets of GCT, Adam Tech, Harwin, Würth, Connfly, TE |
| `Connector_PinSocket_1.00mm`, `_1.27mm`, `_2.00mm`, `_2.54mm` | 870: sockets upright, angled, and for the surface; 1.00 mm and 2.54 mm are complete | data sheets of GCT, Connfly, Sullins, Platan, Würth |
| `Connector_JST` | 487: XH, PH, EH, ZH, VH, XA, ZE, PHD, PUD, GH, SH, SUR, SHL | the sheet of each series |
| `Connector_Molex` | 338: PicoBlade, Micro-Fit, KK 396, SPOX, DuraClik, Nano-Fit, SL and others | drawings of Molex |
| `Connector_IDC` | 122: box headers, with and without levers, with holes for bolts | data sheets of four makers |
| `Connector_Phoenix_…` (5), `TerminalBlock_Phoenix` | 680: headers MC, MCV, MSTB, GMSTB, terminals with springs SPT, screw terminals MKDS, PT, MPT | drilling plans of Phoenix Contact |
| `Connector_Samtec_…` (8), `Connector_Hirose_DF40` | 821: connectors from board to board, HLE, HSEC8, T1M, FSI, ERF8, ERM8, UMPT, LTMM, DF40 | drawings of the makers |
| `Connector_Hirose` | 15: DF11 | catalogue of Hirose |
| `Connector_USB` | 12: sockets of type A, B, C and Micro-B | drawings of GCT, Samtec, TE, On Shore |
| `Connector_FFC-FPC` | 120: for flat cables | catalogues of TE and Hirose |
| `Connector_Dsub` | 64: straight and over the edge, 2 and 3 rows | data sheets of seven makers |
| `Connector_Wire` | 330: places to solder wires to | copper and insulation |
| `TestPoint` | 45: pads, holes, bent wires | plain geometry |
| `Resistor_SMD`, `Capacitor_SMD` | 131: 01005 to 2816 and 01005 to 2225, also for soldering by hand; MELF; electrolytic 4 to 10 mm; resistor arrays, shunts | data sheets of two makers each |
| `Capacitor_Tantalum_SMD` | 38: cases A to F, H, I, P, R to Y, also for soldering by hand | data sheets of Kemet, Kyocera AVX, Vishay |
| `Capacitor_THT`, `Resistor_THT`, `Diode_THT` | 439: parts with wires, lying and standing, bridge rectifiers, shunts | data sheets, JEDEC DO-204 |
| `Package_TO_SOT_THT` | 124: TO-220, TO-220F, TO-247, TO-264, TO-218, TO-126, TO-251, TO-262, TO-92, TO-3, metal cans | data sheets, MIL-HDBK-6100 |
| `LED_THT` | 74: LEDs with legs, upright and lying | data sheets |
| `Crystal`, `Oscillator` | 99: for the surface, in round cans, HC-49 to HC-52, clock oscillators | data sheets of Micro Crystal, Seiko Epson, Abracon, SiTime and others |
| `Relay_THT` | 22 | data sheets of Hongfa, Omron, Finder, Fujitsu, Kemet, Panasonic |
| `Converter_DCDC` | 44 | data sheets of Traco, Recom, Murata, XP Power |
| `Potentiometer_THT` | 19: trimmers and sliders | data sheets of Bourns, Vishay |
| `Buzzer_Beeper`, `Battery` | 15: buzzers, holders for button cells | data sheet of TDK, table of Keystone |
| `Button_Switch_SMD`, `Button_Switch_THT` | 174: DIP switches, push buttons, slide switches | data sheets of CTS, Omron, C&K, Panasonic, Alps and others |
| `Mounting_Wuerth` | 190: steel spacers | drawings of Würth |
| `Inductor_SMD` | 564: power inductors of 14 makers, inductors and ferrite beads 0402 to 1812 | data sheets of the makers |
| `Inductor_THT` | 99: inductors with wires, ring cores, chokes for the mains | data sheets of five makers |
| `Varistor` | 95: discs of 5 to 20 mm | data sheet of EPCOS |
| `Jumper`, `Panelization` | 56: jumpers to solder, holes to break boards apart | plain geometry |
| `Fuse` | 14: 0402 to 2920, melting and resettable, also for soldering by hand | data sheets of two makers |
| `LED_SMD` | 8: 0402 to 1206, also for soldering by hand | data sheets of two makers |
| `Diode_SMD` | 24: SMA, SMB, SMC, SMF, SOD-123, SOD-323, SOD-523, SOD-923, MELF, MiniMELF, chips 0603 to 3220 | data sheets of two makers each |
| `Package_TO_SOT_SMD` | 47: SOT-23, TSOT-23, SC-70, SOT-89, SOT-223, SOT-143, SOT-523, SOT-563, SOT-963, TO-252, TO-263 | data sheets of two makers each, JEDEC |
| `Package_BGA`, `Package_CSP` | 264: pitch of 0.35 to 1.27 mm, also Xilinx and others by the names of their makers | NXP AN10778 and AN3846, IPC-7351, UG475, UG865 |
| `Package_DIP` | 216: 4 to 64 leads, also ceramic, in sockets, and bent for the surface | JEDEC MS-001, MS-011, data sheets |
| `Package_SO` | 275: SOIC, SO, SOP, SOJ, TSSOP, MSOP, QSOP, SSOP, TSOP, also with metal below | JEDEC MS-012, MS-013, MO-153, MO-187, MO-137, MO-150, MO-118, JEITA, data sheets |
| `Package_QFP` | 100: LQFP, TQFP and PQFP, also with metal below | JEDEC MS-026, MS-022, MS-029, MO-112 |
| `Package_LCC` | 24: PLCC and their sockets | JEDEC MO-047, MO-052, data sheets |
| `Package_DFN_QFN`, `Package_SON` | 612: contacts under two or four edges, with metal below, with and without vias | JEDEC MO-220, MO-229 |

- **Falkonda** has them built in from the version after 0.7.0, in place of KiCad's. There is nothing to do.
- **KiCad:** add a folder as a library. `MountingHole`, `Fiducial` and `NetTie` hold everything that KiCad's have, so
  they can take their names. The others are not complete yet: give them a name of their own, such as `Our_SO`, or KiCad's
  library of that name would be hidden.

A program writes these files, so don't change them here: a change would be lost with the next version. The
[source](https://github.com/falkonda/falkonda/tree/main/ecad/crates/standard) is in the main repository. Did you find a
mistake? [Tell us](../../../issues/new?template=mistake.yml).

Every footprint was compared with KiCad's of the same name, and opened in KiCad 11.
