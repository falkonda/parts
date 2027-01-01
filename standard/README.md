# Parts that follow from standards

22,994 symbols and 9,626 footprints of our own. Nothing is taken from KiCad's files.

## Footprints

| Library | What is in it | Sizes from |
| --- | --- | --- |
| `MountingHole`, `Fiducial`, `NetTie` | 517: screw holes (M1.6 to M10), tooling holes, fiducials, net ties | ISO 273, ISO 7380, DIN 965, ISO 14580, ISO 7089 |
| `Connector_PinHeader_1.00mm`, `_1.27mm`, `_2.00mm`, `_2.54mm` | 992: headers upright, angled, and for the surface; 2.00 mm and 2.54 mm are complete | data sheets of GCT, Adam Tech, Harwin, Würth, Connfly, TE |
| `Connector_PinSocket_1.00mm`, `_1.27mm`, `_2.00mm`, `_2.54mm` | 870: sockets upright, angled, and for the surface; 1.00 mm and 2.54 mm are complete | data sheets of GCT, Connfly, Sullins, Platan, Würth |
| `Connector_JST` | 487: XH, PH, EH, ZH, VH, XA, ZE, PHD, PUD, GH, SH, SUR, SHL | the sheet of each series |
| `Connector_Molex`, `_Milligrid` | 393: PicoBlade, Micro-Fit, KK 396, SPOX, Milli-Grid, DuraClik, Nano-Fit, SL and others | drawings of Molex |
| `Connector_IDC` | 122: box headers, with and without levers, with holes for bolts | data sheets of four makers |
| `Connector_Phoenix_…` (5), `TerminalBlock_Phoenix` | 680: headers MC, MCV, MSTB, GMSTB, terminals with springs SPT, screw terminals MKDS, PT, MPT | drilling plans of Phoenix Contact |
| `Connector_Samtec_…` (8), `Connector_Hirose_DF40` | 821: connectors from board to board, HLE, HSEC8, T1M, FSI, ERF8, ERM8, UMPT, LTMM, DF40 | drawings of the makers |
| `Connector_Hirose` | 15: DF11 | catalogue of Hirose |
| `Connector_JAE` | 21: for flat cables and memory | drawings of JAE |
| `Connector_Pin` | 13: single pins | data sheets |
| `OptoDevice` | 10: light sensors and lights with a receiver | data sheets |
| `Connector_USB` | 12: sockets of type A, B, C and Micro-B | drawings of GCT, Samtec, TE, On Shore |
| `Connector_FFC-FPC` | 120: for flat cables | catalogues of TE and Hirose |
| `Connector_Dsub` | 64: straight and over the edge, 2 and 3 rows | data sheets of seven makers |
| `Connector_Wire` | 330: places to solder wires to | copper and insulation |
| `TestPoint` | 45: pads, holes, bent wires | plain geometry |
| `Resistor_SMD`, `Capacitor_SMD` | 131: 01005 to 2816 and 01005 to 2225, also for soldering by hand; MELF; electrolytic 4 to 10 mm; resistor arrays, shunts | data sheets of two makers each |
| `Capacitor_Tantalum_SMD` | 38: cases A to F, H, I, P, R to Y, also for soldering by hand | data sheets of Kemet, Kyocera AVX, Vishay |
| `Capacitor_THT`, `Resistor_THT`, `Diode_THT` | 530: parts with wires, lying and standing, bridge rectifiers, shunts | data sheets, JEDEC DO-204 |
| `Package_TO_SOT_THT` | 137: TO-220, TO-220F, TO-247, TO-264, TO-218, TO-126, TO-251, TO-262, TO-92, TO-3, metal cans | data sheets, MIL-HDBK-6100 |
| `LED_THT` | 74: LEDs with legs, upright and lying | data sheets |
| `Crystal`, `Oscillator` | 99: for the surface, in round cans, HC-49 to HC-52, clock oscillators | data sheets of Micro Crystal, Seiko Epson, Abracon, SiTime and others |
| `Relay_THT` | 22 | data sheets of Hongfa, Omron, Finder, Fujitsu, Kemet, Panasonic |
| `Converter_DCDC` | 44 | data sheets of Traco, Recom, Murata, XP Power |
| `Potentiometer_THT` | 19: trimmers and sliders | data sheets of Bourns, Vishay |
| `Buzzer_Beeper`, `Battery` | 15: buzzers, holders for button cells | data sheet of TDK, table of Keystone |
| `Button_Switch_SMD`, `Button_Switch_THT` | 174: DIP switches, push buttons, slide switches | data sheets of CTS, Omron, C&K, Panasonic, Alps and others |
| `Mounting_Wuerth` | 190: steel spacers | drawings of Würth |
| `Inductor_SMD` | 582: power inductors of 14 makers, inductors and ferrite beads 0402 to 1812 | data sheets of the makers |
| `Inductor_THT` | 134: inductors with wires, ring cores, chokes for the mains | data sheets of five makers |
| `Varistor` | 95: discs of 5 to 20 mm | data sheet of EPCOS |
| `Jumper`, `Panelization` | 56: jumpers to solder, holes to break boards apart | plain geometry |
| `Fuse` | 72: 0402 to 2920, melting and resettable, also for soldering by hand | data sheets of two makers |
| `LED_SMD` | 10: 0402 to 1206, also for soldering by hand | data sheets of two makers |
| `Diode_SMD` | 38: SMA, SMB, SMC, SMF, SOD-123, SOD-323, SOD-523, SOD-923, MELF, MiniMELF, chips 0603 to 3220 | data sheets of two makers each |
| `Package_TO_SOT_SMD` | 59: SOT-23, TSOT-23, SC-70, SOT-89, SOT-223, SOT-143, SOT-523, SOT-563, SOT-963, TO-252, TO-263 | data sheets of two makers each, JEDEC |
| `Package_BGA`, `Package_CSP` | 265: pitch of 0.35 to 1.27 mm, also Xilinx and others by the names of their makers | NXP AN10778 and AN3846, IPC-7351, UG475, UG865 |
| `Package_DIP` | 216: 4 to 64 leads, also ceramic, in sockets, and bent for the surface | JEDEC MS-001, MS-011, data sheets |
| `Package_SO` | 297: SOIC, SO, SOP, SOJ, TSSOP, MSOP, QSOP, SSOP, TSOP, also with metal below | JEDEC MS-012, MS-013, MO-153, MO-187, MO-137, MO-150, MO-118, JEITA, data sheets |
| `Package_QFP` | 100: LQFP, TQFP and PQFP, also with metal below | JEDEC MS-026, MS-022, MS-029, MO-112 |
| `Package_LCC` | 24: PLCC and their sockets | JEDEC MO-047, MO-052, data sheets |
| `Package_DFN_QFN`, `Package_SON` | 693: contacts under two or four edges, with metal below, with and without vias | JEDEC MO-220, MO-229 |

## Symbols

One library for each of KiCad's, 223 in all, with the same names, pins and places, so schematics made with KiCad's find them.

| Library | How many | What is in it |
| --- | --- | --- |
| `MCU_…`, `CPU`, `DSP_…` | 5,503 | processors, each pin with everything that it can be |
| `FPGA_…`, `CPLD_…` | 335 | programmable logic |
| `Memory_…` | 315 | RAM, Flash, EEPROM |
| `74xx`, `74xGxx`, `4xxx`, `Logic_…` | 863 | logic, also drawn by IEC 60617 |
| `Regulator_…`, `Converter_…`, `Reference_…` | 4,873 | regulators, converters, references |
| `Power_…`, `Battery_…`, `power` | 785 | protection, supervision, chargers, signs of supplies |
| `Transistor_…`, `Diode…`, `Triac_Thyristor`, `LED`, `Valve` | 2,250 | transistors, diodes, lights, tubes |
| `Amplifier_…`, `Comparator`, `Analog_…` | 1,372 | amplifiers, comparators, converters, analog switches |
| `Sensor_…` | 760 | sensors |
| `Interface_…`, `Driver_…`, `Isolator…` | 1,669 | interfaces, drivers, isolators |
| `RF_…`, `Filter`, `Oscillator`, `Timer_…` | 966 | radio, filters, clocks |
| `Connector_…` | 1,637 | plugs and sockets |
| `Relay_…`, `Transformer`, `Switch`, `Potentiometer_…` | 642 | relays, transformers, switches, digital potentiometers |
| `Device`, `Simulation_SPICE`, `Jumper`, `Mechanical` | 603 | resistors, coils and other basic parts, sources for simulations |
| `Audio`, `Display_…`, `Video`, `Graphic`, `Motor` and others | 421 | everything else |

Many diodes and some transistors carry the figures of their data sheet in the hidden field `Figures`, with sheet and page.
Falkonda simulates with them. Where that field is missing, nobody has read the sheet for it yet.

## Use them

- **Falkonda** has them built in, in place of KiCad's: all symbols from the version after 0.8.0. There is nothing to do.
- **KiCad:** add a folder as a library. `MountingHole`, `Fiducial` and `NetTie` hold everything that KiCad's have, so
  they can take their names, and so can all symbols. The other footprints are not complete yet: give them a name of their own, such as `Our_SO`, or KiCad's
  library of that name would be hidden.

A program writes these files, so don't change them here: a change would be lost with the next version. The
[source](https://github.com/falkonda/falkonda/tree/main/ecad/crates/standard) is in the main repository. Did you find a
mistake? [Tell us](../../../issues/new?template=mistake.yml).

Every symbol and footprint was compared with KiCad's of the same name, and opened in KiCad 11. Where KiCad's was wrong, ours
follows the data sheet: [the list](https://github.com/falkonda/falkonda/blob/main/ecad/docs/notes/part-symbols.md).
