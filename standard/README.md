# Parts that follow from standards

Screw holes (M1.6 to M10), tooling holes, fiducials and net ties: 517 footprints of our own. Their sizes come from
ISO 273, ISO 7380, DIN 965, ISO 14580 and ISO 7089, and nothing is taken from KiCad's files.

- **Falkonda** has them built in from the version after 0.7.0, in place of KiCad's. There is nothing to do.
- **KiCad:** add a folder as a library. They have KiCad's names for all footprints that KiCad has too, so with the same
  library name (`MountingHole` for example) your boards find them.

A program writes these files, so don't change them here: a change would be lost with the next version. The
[source](https://github.com/falkonda/falkonda/tree/main/ecad/crates/standard) is in the main repository. Did you find a
mistake? [Tell us](../../../issues/new?template=mistake.yml).

Every footprint was compared with KiCad's of the same name, and opened in KiCad 11.
