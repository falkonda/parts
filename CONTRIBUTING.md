# Add a part

## What can go in

- Parts that you drew yourself, or made with a program from the sizes and pins in a data sheet.
- Parts from KiCad's libraries that you changed, as they have the same licence. Say so in the pull request.

## What can't

- Files from part sites (SnapEDA, Ultra Librarian, SamacSys and others) or from a maker, unless their licence
  clearly allows to hand them on. Most don't.
- Data sheets, or pictures and text from them. The address of the data sheet is enough.

## How

Files as in the [README](README.md#folders). Every symbol needs these fields:

| Field | Such as |
| --- | --- |
| Reference | `U` |
| Value | the name of the part, the same as the symbol |
| Footprint | `Maker_Name:FOOTPRINT`, or one from KiCad's libraries |
| Datasheet | the address at the maker |
| Description | what it is, in a few words: `Step-down converter, 3 A, 4.5 to 28 V, SOT-23-6` |
| Manufacturer | the maker |

3D files are named `${FALKONDA_PARTS}/Maker_Name.3dshapes/PACKAGE.step` in the footprint, and are smaller than 5 MB.

Falkonda's command does all of this for you, and checks it as GitHub will:

```sh
ecad parts collect my-part.zip --to . --maker "Maker Name"
ecad parts check .
```

## Every part is looked at before it goes in

Nothing goes in by itself. The automatic check finds missing fields, pads and files, but it can't know whether pin 3
really is the output. So somebody of Falkonda compares each part with its data sheet, and only then merges it. That holds
for everybody, and for parts that a program made too.

## Look at somebody's part

1. Open the data sheet at the maker's page.
2. Compare every line of the table of pins: number, name, and whether it is an input, output or supply.
3. Compare the footprint with the land pattern: number of pads, distance between them, and where pin 1 is.
