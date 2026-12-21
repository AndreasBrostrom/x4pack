# Changelog

## v0.2.0

- New command `font`: makes TrueType fonts (`.ttf`) from the fonts of the game. For example `x4pack font "<game folder>" x4_fonts`.
- New option `--dds` for `unpack`: also writes each texture (`.gz`) as a `.dds` file next to it. Image programs can open these files.
- `--prune` does not delete the `.dds` file of a texture that is still in the archive.

## v0.1.0

- First version
