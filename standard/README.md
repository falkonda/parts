# Parts that follow from standards

6291 footprints of our own. Nothing is taken from KiCad's files.

| Library | What is in it | Sizes from |
| --- | --- | --- |
| `MountingHole`, `Fiducial`, `NetTie` | 517: screw holes (M1.6 to M10), tooling holes, fiducials, net ties | ISO 273, ISO 7380, DIN 965, ISO 14580, ISO 7089 |
| `Connector_PinHeader_1.00mm`, `_1.27mm`, `_2.00mm`, `_2.54mm` | 834: headers upright, angled, and for the surface; 2.00 mm is complete | data sheets of GCT, Adam Tech, Harwin, Würth, Connfly, TE |
| `Connector_PinSocket_2.54mm`, `_1.27mm` | 120: sockets upright, 1 to 40 rows | data sheets of two makers each |
| `Connector_JST` | 375: XH, PH, EH, ZH, VH, XA, ZE, PHD, PUD, GH, SH | the sheet of each series |
| `Connector_Molex` | 300: PicoBlade, Micro-Fit, KK 396, SPOX, DuraClik and others | drawings of Molex |
| `Connector_IDC` | 70: box headers, with and without levers | data sheets of three makers |
| `Connector_Phoenix_…` (4), `TerminalBlock_Phoenix` | 610: headers MC, MCV, MSTB, GMSTB, screw terminals MKDS, PT, MPT | drilling plans of Phoenix Contact |
| `Connector_Samtec_HLE_SMD` | 290: sockets for the surface | the land pattern of Samtec |
| `Connector_Wire` | 330: places to solder wires to | copper and insulation |
| `TestPoint` | 45: pads, holes, bent wires | plain geometry |
| `Resistor_SMD`, `Capacitor_SMD` | 99: 01005 to 2512 and 01005 to 2225, also for soldering by hand; MELF; electrolytic 4 to 10 mm | data sheets of two makers each |
| `Capacitor_Tantalum_SMD` | 24: cases A to E, S to Y, also for soldering by hand | data sheets of two makers |
| `Capacitor_THT`, `Resistor_THT`, `Diode_THT` | 439: parts with wires, lying and standing, bridge rectifiers, shunts | data sheets, JEDEC DO-204 |
| `Package_TO_SOT_THT` | 90: TO-220, TO-220F, TO-247, TO-126, TO-251, TO-262, TO-92, TO-3, metal cans | data sheets, MIL-HDBK-6100 |
| `LED_THT` | 74: LEDs with legs, upright and lying | data sheets |
| `Crystal` | 75: for the surface, in round cans, HC-49 to HC-52 | data sheets of Micro Crystal, Seiko Epson, Abracon and others |
| `Button_Switch_SMD` | 56: DIP switches | data sheets of CTS, Omron, Nidec Copal |
| `Mounting_Wuerth` | 190: steel spacers | drawings of Würth |
| `Inductor_SMD` | 484: power inductors of 13 makers, inductors and ferrite beads 0402 to 1812 | data sheets of the makers |
| `Inductor_THT` | 98: inductors with wires, ring cores, chokes for the mains | data sheets of five makers |
| `Varistor` | 95: discs of 5 to 20 mm | data sheet of EPCOS |
| `Jumper`, `Panelization` | 56: jumpers to solder, holes to break boards apart | plain geometry |
| `Fuse` | 10: resettable fuses 0805 to 2920, also for soldering by hand | data sheets of two makers |
| `LED_SMD` | 6: 0603 to 1206, also for soldering by hand | data sheets of two makers |
| `Diode_SMD` | 10: SMA, SMB, SMC, SMF, SOD-123, SOD-323, SOD-523, SOD-923, MELF, MiniMELF | data sheets of two makers each |
| `Package_TO_SOT_SMD` | 19: SOT-23, TSOT-23, SC-70, SOT-89, SOT-223, TO-252, TO-263 | data sheets of two makers each, JEDEC |
| `Package_BGA` | 69: pitch of 0.4 to 1 mm | NXP AN10778, IPC-7351 |
| `Package_DIP` | 216: 4 to 64 leads, also ceramic, in sockets, and bent for the surface | JEDEC MS-001, MS-011, data sheets |
| `Package_SO` | 186: SOIC, SO, SOP, SOJ, TSSOP, MSOP, QSOP, SSOP, TSOP, also with metal below | JEDEC MS-012, MS-013, MO-153, MO-187, MO-137, MO-150, MO-118, JEITA, data sheets |
| `Package_QFP` | 43: LQFP and TQFP | JEDEC MS-026 |
| `Package_DFN_QFN`, `Package_SON` | 461: contacts under two or four edges, with metal below, with and without vias | JEDEC MO-220, MO-229 |

- **Falkonda** has them built in from the version after 0.7.0, in place of KiCad's. There is nothing to do.
- **KiCad:** add a folder as a library. `MountingHole`, `Fiducial` and `NetTie` hold everything that KiCad's have, so
  they can take their names. The others are not complete yet: give them a name of their own, such as `Our_SO`, or KiCad's
  library of that name would be hidden.

A program writes these files, so don't change them here: a change would be lost with the next version. The
[source](https://github.com/falkonda/falkonda/tree/main/ecad/crates/standard) is in the main repository. Did you find a
mistake? [Tell us](../../../issues/new?template=mistake.yml).

Every footprint was compared with KiCad's of the same name, and opened in KiCad 11.
