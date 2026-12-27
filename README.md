# x4pack

x4pack unpacks and packs the `.cat` and `.dat` archives of X4: Foundations. It can also make font files from the letters of the game, and `.dds` images from its textures. It operates on Windows and Linux. It is one file. It does not need other programs.

Egosoft did not make this program.

## Speed

In our tests, x4pack was approximately 6 to 8 times faster than the X Catalog Tool of Egosoft.

**The full game with all DLCs (515,111 files, 27.7 GB):**

| Program | Test 1 | Test 2 | Test 3 | Average |
|---|---|---|---|---|
| x4pack | 1 minute 30 seconds | 1 minute 32 seconds | 1 minute 16 seconds | 1 minute 26 seconds |
| X Catalog Tool 1.11 (`XRCatTool.exe`) | 9 minutes 11 seconds | - | - | - |

**The vanilla game without DLCs (463,435 files, 19.1 GB):**

| Program | Test 1 | Test 2 | Test 3 | Average |
|---|---|---|---|---|
| x4pack (`--from base`) | 32 seconds | 36 seconds | 37 seconds | 35 seconds |
| X Catalog Tool 1.11 (`XRCatTool.exe`) | 4 minutes 35 seconds | - | - | - |

The files from the two programs were the same. The computer had an AMD Ryzen 7 9700X CPU, an NVMe SSD and Linux. The speed of the SSD is the limit for x4pack, thus its times can be different in each test. Before the three tests of the full game, the SSD had already written a lot of data, and this can make it slower. X Catalog Tool is a Windows program, thus it ran with Wine. On a different computer or on Windows, the times can be different.

## Installation

### Windows

1. Download [`x4pack-windows-x86_64.exe`](https://github.com/AndreasBrostrom/x4pack/releases/latest/download/x4pack-windows-x86_64.exe) from the [latest release](https://github.com/AndreasBrostrom/x4pack/releases/latest).
2. Open PowerShell in the download folder.
3. Make a folder for the program and move the program into it:

   ```powershell
   mkdir "$env:LOCALAPPDATA\Programs\x4pack"
   move x4pack-windows-x86_64.exe "$env:LOCALAPPDATA\Programs\x4pack\x4pack.exe"
   ```

4. Add the folder `%LOCALAPPDATA%\Programs\x4pack` to your `Path`:
   1. Open the Start menu and search for "environment variables".
   2. Select "Edit environment variables for your account".
   3. Select `Path`, then select "Edit".
   4. Select "New", enter the folder, and select "OK" in each window.
5. Open a new PowerShell window.
6. To make sure that the program operates, run `x4pack --help`.

### Linux

1. Download [`x4pack-linux-x86_64`](https://github.com/AndreasBrostrom/x4pack/releases/latest/download/x4pack-linux-x86_64) from the [latest release](https://github.com/AndreasBrostrom/x4pack/releases/latest).
2. Open a terminal in the download folder.
3. Install the program:

   ```
   install -D -m 755 x4pack-linux-x86_64 ~/.local/bin/x4pack
   ```

4. Make sure that `~/.local/bin` is in your `PATH`.
5. To make sure that the program operates, run `x4pack --help`.

## Usage

### Quick unpack

To unpack everything, copy and paste one of these commands. They unpack the game, all DLCs and all mods, one folder for each archive, and also write each texture as a `.dds` file. You need approximately 42 GB of disk space.

Linux:

```
x4pack unpack ~/.steam/steam/steamapps/common/"X4 Foundations" x4_unpacked --all-extensions --dds
```

Windows (PowerShell):

```
x4pack unpack "C:\Program Files (x86)\Steam\steamapps\common\X4 Foundations" x4_unpacked --all-extensions --dds
```

The folder `x4_unpacked` is then in the current folder. After an update of the game, run the same command again: the program writes only the files that are new or different.

### Examples

The usual game folder of Steam is:

- Windows: `C:\Program Files (x86)\Steam\steamapps\common\X4 Foundations`
- Linux: `~/.steam/steam/steamapps/common/X4 Foundations`

In these examples, replace `<game folder>` with your game folder, and `my_mod` with the name of your mod.

**Unpack all files of the game and the DLCs:**

```
x4pack unpack "<game folder>" x4_unpacked --merged
```

The folder `x4_unpacked` then contains the newest version of each file. You need approximately 27 GB of disk space.

**Unpack one file of the game:**

```
x4pack unpack "<game folder>" x4_unpacked --merged --file "libraries/wares.xml"
```

The file is then `x4_unpacked/libraries/wares.xml`.

**Unpack the textures as .dds images:**

```
x4pack unpack "<game folder>" x4_unpacked --merged --only "assets/**" --dds
```

Each texture `.gz` file then has a `.dds` file next to it. For more information, refer to [Textures as .dds files](#textures-as-dds-files).

**Unpack a mod:**

```
x4pack unpack "<mod folder>" my_mod_unpacked
```

The mod folder is the folder that contains `content.xml` and the `.cat` files. It can be in any location:

- A mod that you downloaded: the folder of the mod, for example `Downloads/my_mod`
- A mod in the game: `<game folder>/extensions/my_mod`
- A mod from the Steam Workshop: `steamapps/workshop/content/392160/<number>` in your Steam library. The number is at the end of the Workshop address of the mod.

Each archive gets its own folder, for example `my_mod_unpacked/ext_01` and `my_mod_unpacked/subst_01`.

To get one folder tree, add `--merged`. If a file is in a `subst_` archive and also in an `ext_` archive, you get the file from the `ext_` archive.

x4pack unpacks only the files in the archives. If you need `content.xml` and other normal files of the mod, copy them from the mod folder.

**Unpack one file of a mod:**

```
x4pack unpack "<mod folder>" my_mod_unpacked --merged --file "md/my_mod.xml"
```

The file is then `my_mod_unpacked/md/my_mod.xml`. To find the path of a file, run `x4pack list "<mod folder>" --merged`.

**Pack a mod:**

```
x4pack release my_mod release --zip
```

For example, the mod folder contains these files:

```
my_mod/
  content.xml
  README.md
  CHANGELOG.md
  x4pack.toml
  ui.xml
  docs/plan.txt
  libraries/wares.xml
  md/my_mod.xml
  ui/my_menu.lua
```

The file `x4pack.toml` is optional. In this example, it contains:

```toml
ignore = ["docs/"]
loose = ["CHANGELOG.md"]
```

If the id in `content.xml` is `my_mod`, the result is:

```
release/
  my_mod.zip
  my_mod/
    content.xml
    README.md
    CHANGELOG.md
    ui.xml
    ui/my_menu.lua
    ext_01.cat
    ext_01.dat
```

- `ext_01` contains `libraries/wares.xml` and `md/my_mod.xml`.
- `my_mod.zip` contains the folder `my_mod`. Use this file to give the mod to other persons.

To install the mod, copy the folder `release/my_mod` into the folder `extensions` of the game.

**Make font files from the letters of the game:**

```
x4pack font "<game folder>" x4_fonts
```

The folder `x4_fonts` then contains a `.ttf` file for each font, for example `X4 Zekton.ttf`. For more information, refer to [Make fonts](#make-fonts).

### Commands

```
x4pack unpack   <input> <output folder>          Unpacks the archives
x4pack list     <input>                          Shows the size and the path of each file
x4pack archives <input>                          Shows the names of all archives
x4pack verify   <input>                          Compares each file with its hash. It does not write files.
x4pack pack     <folder> <name.cat>              Makes an archive of a folder
x4pack release  <mod folder> <output folder>     Makes a packed mod
x4pack font     <input> <output folder>          Makes TrueType fonts from the fonts of the game
x4pack --help                                    Shows all commands and options
x4pack --version                                 Shows the version of the program
```

`<input>` is the game folder, the folder of a mod, or one `.cat` file.

### Options

| Option | Commands | Function |
|---|---|---|
| `--from <names>` | `unpack`, `list`, `archives`, `verify`, `font` | Uses only these parts of the game |
| `--file <path>` | `unpack`, `list`, `verify`, `font` | Uses only this file. You can use this option more than once. |
| `--only <patterns>` | `unpack`, `list`, `verify`, `pack`, `release`, `font` | Uses only these files |
| `--skip <patterns>` | `unpack`, `list`, `verify`, `pack`, `release`, `font` | Does not use these files |
| `--all-extensions` | `unpack`, `list`, `archives`, `verify`, `font` | Also uses the archives of mods |
| `--merged` | `unpack`, `list` | Makes one folder tree with the newest version of each file |
| `--prune` | `unpack` | Deletes the files that are not in the archives anymore |
| `--dds` | `unpack` | Also writes each texture (`.gz`) as a `.dds` file |
| `--threads <number>` | `unpack`, `verify` | Sets the number of files that the program reads at the same time |
| `--config <file>` | `pack`, `release` | Reads this [configuration file](#configuration-file) and not `x4pack.toml` in the mod folder |
| `--zip` | `release` | Also makes a `.zip` file of the packed mod |
| `--force` | `unpack` | Also writes the files that did not change |
| `--force` | `pack`, `release` | Replaces an archive or a `.zip` file that is already there |
| `--force` | `font` | Replaces a font that is already there |

### Unpack the game

Run this command:

```
x4pack unpack "<game folder>" core_unpacked
```

The program makes one folder for each archive. Examples are `core_unpacked/08` and `core_unpacked/extensions/ego_dlc_split/ext_01`.

After an update of the game, run the same command again. The program writes only the files that are new or different. To find these files, it compares the size and the date.

The program compares each file that it writes with the hash in the archive. If they do not agree, it shows an error.

To remove the files that are not in the archives anymore, add `--prune`.

**CAUTION:** `--prune` deletes files. In the folders of the selected archives, it deletes all files that are not in the archive. This includes files that you added. Do not keep your own files in these folders.

#### Select the files

| Option | Example | Result |
|---|---|---|
| `--from` | `--from "base,split,terran"` | The game without DLCs, and two DLCs |
| `--from` | `--from 08` | One archive |
| `--file` | `--file "libraries/wares.xml"` | One file, from each archive that contains it |
| `--file` | `--file "08/libraries/wares.xml"` | One file, from one archive |
| `--only` | `--only "*.xml,*.xsd,*.lua"` | Only these types of file. This is approximately 0.6 GB of 27 GB. |
| `--only` | `--only "libraries/**"` | Only this folder |
| `--skip` | `--skip "*.ogg"` | All files, but not this type |

You can use these options together.

To see the names of all archives, run `x4pack archives "<game folder>"`.

You can use these symbols in a pattern:

| Symbol | Meaning |
|---|---|
| `*` | All characters, but not `/` |
| `**` | All characters, and also `/` |
| `?` | One character, but not `/` |
| `/` at the end | All files in this folder, for example `docs/` |

- If a pattern does not contain `/`, it applies to the name of the file in all folders.
- Uppercase and lowercase letters are the same.
- Always put patterns in double quotes.

#### Select one file

To unpack one file, use `--file` with the full path of the file:

```
x4pack unpack "<game folder>" x4_unpacked --merged --file "libraries/wares.xml"
```

With `--merged`, you get the newest version of the file. Without `--merged`, you get the file from each archive that contains it.

To get the file from one archive only, put the name of the archive before the path, for example `--file "08/libraries/wares.xml"`. Do not use `--merged` in this case.

- To find the path of a file, run `x4pack list "<game folder>"`. You can use each path that this command shows.
- To select more than one file, use `--file` again for each file.
- If a file is not there, the program shows an error and does not write files.

Use `--file` if you know the path of the file. Use `--only` to select a group of files with a pattern. If no file agrees with the pattern of `--only`, the program does not show an error.

#### Make one folder tree

To get one folder tree, add `--merged`. The tree contains the newest version of each file, as the game sees it. The files of a DLC are in `extensions/<DLC>`. If an update removed a file, the file is not in the tree.

You cannot use `--merged` and `--prune` together.

#### Textures as .dds files

The textures of the game are `.dds` images in gzip, with the extension `.gz`. Image programs cannot open them. To also get each texture as a `.dds` file, add `--dds`:

```
x4pack unpack "<game folder>" x4_unpacked --merged --only "assets/**" --dds
```

The program then writes `a_diff.dds` next to `a_diff.gz`, with the same date. The `.gz` files stay. For the full game, the textures are approximately 6.5 GB, and the `.dds` files need approximately 14 GB more.

- If the archive already contains a `.dds` file with the same name, the program does not replace it.
- If a `.dds` file is already there with the same date, the program does not write it again.
- `--prune` does not delete the `.dds` file of a texture that is still in the archive.

#### Number of threads

The program unpacks more than one file at the same time. The default is the number of CPU threads, with a maximum of 8. To change the number, use `--threads <number>`.

In a test with 5 DLCs, this was 2 times faster than one file at a time. More than 4 to 8 threads did not help, because the disk was the limit.

### Make fonts

Run this command:

```
x4pack font "<game folder>" x4_fonts
```

The game does not have normal font files. It has a texture with all letters of a font, and an `.abc` file with the position of each letter. The program makes outlines from each texture and writes a TrueType font (`.ttf`). You can install it, or use it in other programs, for example to make images for a mod.

| Fonts | Letters |
|---|---|
| `X4 Zekton`, `X4 Zekton Bold` | Latin, Greek and Cyrillic. This is the usual font of the game. |
| `X4 Boki`, `X4 Boki Bold` | The letters of the Boron, for A to Z and a to z |
| `X4 Terrakana`, `X4 Terrakana Bold` | The letters of the Terrans, for A to Z and a to z |
| `X4 Stars` | The symbols ★ and ☆ |
| `X4 jfont`, `X4 csfont`, `X4 ctfont`, `X4 kofont`, and their `Bold` fonts | Japanese, Chinese (simplified), Chinese (traditional) and Korean |

To make only one font, use `--only` with the name of its `.abc` file:

```
x4pack font "<game folder>" x4_fonts --only "Zekton_32.abc"
```

- The names of the fonts start with `X4`, thus they can be installed together with the original fonts.
- The fonts of a DLC are in `extensions/<DLC>` in the output folder. To also make the fonts of mods, add `--all-extensions`.
- If a font is already there, the program stops. To replace it, add `--force`.
- The letters in the textures are only approximately 40 pixels high. Thus small details are not as sharp as in the original fonts.
- Some accents are not complete in the textures of the game. They are also not complete in the fonts.
- The program cannot convert `dejavu sans mono outlined`, because its texture has a different format.

**CAUTION:** The fonts belong to Egosoft or to the designers of the fonts. The license of x4pack does not apply to them. Before you give a font to other persons, or put it in a mod, make sure that you have permission.

### Pack a mod

Run this command:

```
x4pack release <mod folder> <output folder>
```

The program makes a folder in the output folder. The name of the new folder is the id of the mod in `content.xml`. The id can contain spaces, but not characters that are not permitted in the name of a folder, for example `/` or `:`. The new folder contains:

- `content.xml`, the README and the license. These are normal files, because the game reads `content.xml` before it opens an archive.
- `ui.xml` and the folder `ui`, if the mod has them. These are also normal files.
- `ext_01.cat` and `ext_01.dat`. These contain all other files of the mod. If there are no other files, the program does not make an archive.

The program does not include these items:

- The folders `tests` and `tools`
- Hidden files and folders, for example `.git`
- `.cat` and `.dat` files
- The files that you ignore in [`x4pack.toml`](#configuration-file)

To also make a `.zip` file, add `--zip`. The name of the file is the id of the mod, for example `my_mod.zip`. It is in the output folder, and it contains only the files of this release.

If the archive or the `.zip` file is already there, the program stops. To replace them, add `--force`.

To make an archive of a different folder, run `x4pack pack <folder> <name.cat>`.

**Signatures:** The game has `_sig` files. Only Egosoft has the key for these signatures. x4pack cannot make `_sig` files, and mods do not need them.

#### Configuration file

You can put a file with the name `x4pack.toml` in the mod folder, adjacent to `content.xml`. This file is optional. The commands `release` and `pack` read it.

```toml
# These files are not in the result
ignore = [
  "docs/",
  "*.psd",
  "ui/draft.lua",
]

# These files are not in the archive. The program copies them as normal files.
loose = ["CHANGELOG.md"]
```

| Key | Commands | Function |
|---|---|---|
| `ignore` | `release`, `pack` | Does not use these files. This is the same as `--skip`. |
| `loose` | `release` | Copies these files as normal files |

To use a different file, add `--config`:

```
x4pack release my_mod release --config "my_config.toml"
```

The file can have any name and can be in any folder. The program then does not read `x4pack.toml` in the mod folder. If the file is not there, the program shows an error and stops.

- The two keys use the same patterns as `--only` and `--skip`.
- If a file agrees with `ignore` and also with `loose`, the program ignores the file.
- If you also use `--skip`, the program uses the patterns of the two lists.
- `release` always copies `content.xml`. You cannot ignore it.
- The configuration file is not in the result.
- If the file contains an error or an unknown key, the program shows an error and stops.

#### Pack a mod on GitHub

The folder [`example_mod`](example_mod) is a small mod that you can use as a template for your own repository. It contains a GitHub workflow that packs the mod after each push. If you push a tag, the workflow also makes a release with the `.zip` file. For more information, refer to the [README of the example mod](example_mod/README.md).

## Build from source

1. Install [Rust](https://rustup.rs) 1.100 or newer.
2. Download or clone this repository.
3. Open a terminal in the folder of the repository.
4. Run `cargo install --path .`

Cargo builds the program and installs it in its `bin` folder. Usually, this is `%USERPROFILE%\.cargo\bin` on Windows and `~/.cargo/bin` on Linux.

To build the program but not install it, run `cargo build --release`. The program is then in `target/release`.

## Development

To run the tests, use `cargo test`. The tests do not need the game.

To make a release:

1. Change `version` in `Cargo.toml`, and run `cargo build` to update `Cargo.lock`.
2. In `CHANGELOG.md`, add a section for the version, for example `## v0.2.0`, with the changes.
3. Commit and push the changes.
4. Push a tag with the same version, for example `v0.2.0`.

GitHub then tests the program, builds it for Windows and Linux, and makes the release. The section of `CHANGELOG.md` is the text of the release. If the tag does not agree with the version in `Cargo.toml`, or `CHANGELOG.md` does not have a section for the version, the build stops.

### Source files

`main.rs` gives the arguments to `cli.rs`. Then `commands.rs` starts the command, and the command uses the other files.

| File | Function |
|---|---|
| **Program** | |
| `src/main.rs` | Starts the program and shows errors |
| `src/cli.rs` | Reads the arguments, and contains the options of each command |
| `src/help.txt` | The text of `--help` |
| `src/commands.rs` | Contains one function for each command, and shows the results |
| **Read archives** | |
| `src/catalog.rs` | Reads the `.cat` and `.dat` files |
| `src/find.rs` | Finds the archives of the game or of a mod, and selects them for `--from` |
| `src/plan.rs` | Selects the files and their paths in the output folder, also for `--merged` and `--file` |
| `src/unpack.rs` | Writes the files, or only compares them with their hashes. Also writes the textures as `.dds` files for `--dds` |
| `src/prune.rs` | Removes old files for `--prune` |
| **Make archives** | |
| `src/pack.rs` | Makes the `.cat` and `.dat` files |
| `src/release.rs` | Makes a packed mod |
| `src/manifest.rs` | Reads the id of the mod from `content.xml` |
| `src/config.rs` | Reads the configuration file |
| `src/zip.rs` | Makes the `.zip` file of a packed mod |
| **Make fonts** | |
| `src/font.rs` | Finds the fonts and converts them |
| `src/atlas.rs` | Reads the `.abc` files and the textures of the fonts |
| `src/outline.rs` | Makes outlines with lines and curves from a texture |
| `src/ttf.rs` | Writes the TrueType files |
| **Other** | |
| `src/glob.rs` | Compares paths with patterns |
| `CHANGELOG.md` | The changes in each version, and the text of the releases |
| `example_mod/` | A small mod with a GitHub workflow, as a template for other repositories |
| `tests/cli/` | Runs the program and examines the results |
| `.github/workflows/build.yml` | Tests and builds the program on GitHub |
| `.github/notes.sh` | Gets the text of a release from `CHANGELOG.md` |

To add an option:

1. Add the option to `Command::rules` and to `parse` in `src/cli.rs`.
2. Add the option to `src/help.txt`. If you do not do this, a test fails.
3. Use the option in `src/commands.rs`.
4. Add a test in `tests/cli/`.
5. Add the option to the table in this README.

### Archive format

A `.cat` file has one line for each file:

```
<path> <size> <timestamp> <md5>
```

The `.dat` file contains the data of these files, one after the other, in the same sequence.

If the size, the timestamp and the hash are all 0, the line removes a file of an earlier archive.

### Font format

The start of `src/atlas.rs` describes the `.abc` format. The texture does not contain an image of the letters. Each pixel contains the distance to the edge of the letter: 0.5 is the edge, and less is inside. Thus the program can find the edge more accurately than one pixel.

## License

x4pack has the [MIT license](LICENSE). This license does not apply to the files of the game or to the mods that you pack.
