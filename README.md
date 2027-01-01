<p align="center">
  <a href="https://github.com/falkonda/falkonda"><picture>
    <source media="(prefers-reduced-motion: reduce)" srcset=".github/pictures/find-a-part-still.webp">
    <img src=".github/pictures/find-a-part.webp" width="100%" alt="A film of Falkonda's window: somebody types SGM722, the amplifier from this collection is found, put on the schematic, and Falkonda draws the two capacitors that belong to it">
  </picture></a>
</p>

# Falkonda parts

Symbols, footprints and 3D files of electronic parts, collected by the people who use them.
[Falkonda](https://github.com/falkonda/falkonda) finds these parts when you search, and loads one when you pick
it. KiCad can open the same folders.

## Use a part

- **Falkonda:** press `A` and type the name of the part. There is nothing to set up. A part that you used is kept with
  your project, so it also opens without a network.
- **KiCad 10 or newer:** clone this repository. In *Preferences → Configure Paths*, add `FALKONDA_PARTS` with its folder.
  Then add the `.kicad_symdir` and `.pretty` folders that you need as libraries.

## Add a part

**You don't need Git.** Make the part in Falkonda, from its data sheet for example. Then choose
*Schematic → Give a part to everyone*. Falkonda looks for mistakes, saves a small zip and opens the
[form](../../issues/new?template=new-part.yml). Drop the zip there. Everything else happens by itself, and a person looks
at the part before it goes in.

**With Git**, add the files below and open a pull request. See [CONTRIBUTING](CONTRIBUTING.md).

## What is checked

A program checks every part: all pins have pads, no two pads touch by mistake, wires can reach all pins, and the
name, maker and data sheet are there. It can't know if a pin has the right **name**. So a person compares the
table of pins with the data sheet before the part goes in.

The first parts, of SG Micro, were made by Falkonda from the data sheets, and no person compared each one. A pin went in
only where the drawing and the table of pins say the same.

Still, compare a part with its data sheet before you order boards. Nobody gives a warranty. Did you find a mistake?
[Tell us](../../issues/new?template=mistake.yml).

## Folders

Each maker has its own library, and each part has its own file:

```text
Maker_Name.kicad_symdir/PART.kicad_sym
Maker_Name.pretty/FOOTPRINT.kicad_mod
Maker_Name.3dshapes/PACKAGE.step
```

The folder [standard](standard) is apart from these. It has all the symbols of Falkonda, and footprints for screw holes, pin headers, test points,
resistors, capacitors, inductors, fuses, LEDs, diodes, transistor packages, DIP, SO, QFP, QFN and DFN chips, whose sizes come from standards.

The folder [bodies](bodies) has the scripts that draw a detailed 3D model for each of them.

## Licence

[CC-BY-SA 4.0 with an exception for designs](LICENSE.md), the same as KiCad's libraries. What you design with these
parts is yours, without conditions. Only who hands on a collection of the parts has to name its source and keep the
licence.
