# Example Mod

This is a small mod for X4: Foundations. It shows a message when a game starts or loads.

It is also a template for a mod repository that uses [x4pack](https://github.com/AndreasBrostrom/x4pack). GitHub packs the mod automatically.

## Files

| File | Function | In the packed mod |
|---|---|---|
| `content.xml` | The id, the name and the version of the mod | Normal file |
| `README.md`, `CHANGELOG.md` | Information for players | Normal files |
| `md/example_mod.xml` | The script that shows the message | In `ext_01` |
| `t/0001.xml` | The texts. The game uses this file for all languages that do not have their own file. | In `ext_01` |
| `docs/` | Information for developers | No |
| `x4pack.toml` | The configuration of x4pack | No |
| `.github/workflows/pack.yml` | Packs the mod on GitHub | No |

## Make your own mod

1. Copy the contents of this folder into a new repository. Also copy the hidden files.
2. In `content.xml`, change the id, the name, the description and the author.
3. Change the name of `md/example_mod.xml`, and the name of the script in this file.
4. In `t/0001.xml`, change the page id. Change it also in the script.
5. Change this README and the changelog.

## Pack the mod on your computer

```
x4pack release . dist --zip --force
```

The result is `dist/example_mod` and `dist/example_mod.zip`. To test the mod, copy the folder `dist/example_mod` into the folder `extensions` of the game.

## Pack the mod on GitHub

The workflow packs the mod after each push to `main` and for each pull request. To download the result, open the workflow run and select the artifact `mod`.

To make a release:

1. Change the version in `content.xml`. For the game, `100` is version 1.00.
2. Add the changes to `CHANGELOG.md`.
3. Commit and push the changes.
4. Push a tag:

   ```
   git tag v1.00
   git push origin v1.00
   ```

GitHub then makes a release with the `.zip` file.

The workflow uses a fixed version of x4pack. To use a newer version, change `X4PACK_VERSION` in `.github/workflows/pack.yml`.
