//! release, x4pack.toml and .zip files

use crate::{folder, s, write, x4pack};
use std::fs;
use std::path::Path;

#[test]
fn release() {
    let root = folder("release");
    let source = root.join("a folder with another name");
    for path in ["README.md", "md/a.xml", "ui.xml", "ui/a.lua", "tests/run.py", "tools/gen.py", ".github/x.yml"] {
        write(&source, path, "x");
    }
    write(&source, "content.xml", "<?xml version=\"1.0\"?>\n<content id=\"lm_test\" version=\"100\">\n</content>");
    let names = |out: &Path| {
        let mut names: Vec<_> = fs::read_dir(out.join("lm_test")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names.join(" ")
    };
    // the UI is not packed
    let out = root.join("out");
    x4pack(&["release", s(&source), s(&out)]).unwrap();
    assert_eq!(names(&out), "README.md content.xml ext_01.cat ext_01.dat ui ui.xml");
    assert!(out.join("lm_test/ui/a.lua").exists());
    let list = x4pack(&["list", s(&out.join("lm_test/ext_01.cat"))]).unwrap();
    assert!(list.ends_with("ext_01/md/a.xml\n") && list.lines().count() == 1, "{list}");
    // --skip also applies to the UI, --only does not
    let part = root.join("part");
    x4pack(&["release", s(&source), s(&part), "--only", "md/**", "--skip", "*.lua"]).unwrap();
    assert_eq!(names(&part), "README.md content.xml ext_01.cat ext_01.dat ui.xml");
    // only a UI: no archive
    fs::remove_dir_all(source.join("md")).unwrap();
    let ui = root.join("ui_only");
    x4pack(&["release", s(&source), s(&ui)]).unwrap();
    assert_eq!(names(&ui), "README.md content.xml ui ui.xml");
    assert!(x4pack(&["release", s(&source), s(&out), "--force"]).unwrap_err().contains("no files to pack"));
    // an id can contain spaces, but it must not leave the output folder
    write(&source, "content.xml", "<content id=\"My Mod\" version=\"100\"/>");
    x4pack(&["release", s(&source), s(&out)]).unwrap();
    assert!(out.join("My Mod/content.xml").exists());
    write(&source, "content.xml", "<content id=\"../evil\" version=\"100\"/>");
    assert!(x4pack(&["release", s(&source), s(&out)]).unwrap_err().contains("the id \"../evil\" cannot be the name of a folder"));
    assert!(!root.join("evil").exists());
}

#[test]
fn zip() {
    let root = folder("zip");
    let source = root.join("in");
    for path in ["README.md", "md/a.xml", "ui.xml", "ui/ä.lua"] {
        write(&source, path, path);
    }
    write(&source, "content.xml", "<content id=\"My Mod 1.0\"/>");
    // the output folder is in the mod
    let out = source.join("dist");
    let zip = out.join("My Mod 1.0.zip");
    x4pack(&["release", s(&source), s(&out)]).unwrap();
    assert!(!zip.exists());
    write(&out, "My Mod 1.0/ui/old.lua", "a file of an older release");
    assert!(x4pack(&["release", s(&source), s(&out), "--zip", "--force"]).unwrap().contains("6 files"));
    let mut archive = ::zip::ZipArchive::new(fs::File::open(&zip).unwrap()).unwrap();
    let mut names: Vec<String> = archive.file_names().map(|name| name.unwrap().into_owned()).collect();
    names.sort();
    assert_eq!(names.join(" | "), "My Mod 1.0/README.md | My Mod 1.0/content.xml | My Mod 1.0/ext_01.cat | My Mod 1.0/ext_01.dat | My Mod 1.0/ui.xml | My Mod 1.0/ui/ä.lua");
    for name in names {
        let mut data = Vec::new();
        std::io::copy(&mut archive.by_name(&name).unwrap(), &mut data).unwrap();
        assert_eq!(data, fs::read(out.join(&name)).unwrap(), "{name}");
    }
    // nothing of the earlier release is in the new one
    let list = x4pack(&["list", s(&out.join("My Mod 1.0/ext_01.cat"))]).unwrap();
    assert_eq!(list.lines().count(), 1, "{list}");
    // an existing .zip file stops the release before it changes something
    fs::remove_file(out.join("My Mod 1.0/ext_01.cat")).unwrap();
    fs::remove_file(out.join("My Mod 1.0/ext_01.dat")).unwrap();
    assert!(x4pack(&["release", s(&source), s(&out), "--zip"]).unwrap_err().contains(".zip exists already"));
    assert!(!out.join("My Mod 1.0/ext_01.cat").exists() && !out.join("My Mod 1.0.zip.tmp").exists());
}

#[test]
fn config() {
    let root = folder("config");
    let source = root.join("in");
    for path in ["README.md", "CHANGELOG.md", "md/a.xml", "md/a.psd", "docs/x/plan.txt", "ui.xml", "ui/a.lua", "ui/draft.lua", "a,b.xml"] {
        write(&source, path, "x");
    }
    write(&source, "content.xml", "<content id=\"lm_test\"/>");
    write(&source, "x4pack.toml", "# comment\nignore = [\"docs/\", \"*.PSD\", \"ui/draft.lua\", \"a,b.xml\", \"content.xml\"]\nloose = [\"changelog.md\"]\n");
    let out = root.join("out");
    x4pack(&["release", s(&source), s(&out)]).unwrap();
    let target = out.join("lm_test");
    for path in ["README.md", "CHANGELOG.md", "content.xml", "ui.xml", "ui/a.lua"] {
        assert!(target.join(path).exists(), "{path}");
    }
    for path in ["x4pack.toml", "docs", "ui/draft.lua"] {
        assert!(!target.join(path).exists(), "{path}");
    }
    let packed = |cat: &Path| x4pack(&["list", s(cat)]).unwrap().lines().map(|l| l[14..].to_string()).collect::<Vec<_>>().join(" ");
    assert_eq!(packed(&target.join("ext_01.cat")), "ext_01/md/a.xml");
    // pack uses ignore, and has no normal files
    let cat = root.join("all.cat");
    x4pack(&["pack", s(&source), s(&cat), "--skip", "*.lua"]).unwrap();
    assert_eq!(packed(&cat), "all/CHANGELOG.md all/md/a.xml all/README.md all/ui.xml");

    for (text, message) in [("ignored = []", "unknown field"), ("ignore = \"docs\"", "expected a sequence"), ("ignore = [", "x4pack.toml")] {
        write(&source, "x4pack.toml", text);
        let error = x4pack(&["release", s(&source), s(&root.join("wrong"))]).unwrap_err();
        assert!(error.contains(message), "{error}");
    }
    assert!(!root.join("wrong").exists());

    // --config replaces x4pack.toml, also if that is wrong. It is not packed, whatever its name is
    write(&source, "other.toml", "ignore = [\"*.psd\", \"docs/\", \"a,b.xml\"]");
    write(&root, "outside.toml", "ignore = [\"md/\"]\nloose = [\"docs/\"]");
    let (other, outside) = (source.join("other.toml"), root.join("outside.toml"));
    x4pack(&["release", s(&source), s(&root.join("other")), "--config", s(&other)]).unwrap();
    assert_eq!(packed(&root.join("other/lm_test/ext_01.cat")), "ext_01/CHANGELOG.md ext_01/md/a.xml");
    x4pack(&["release", s(&source), s(&root.join("outside")), "--config", s(&outside)]).unwrap();
    assert!(root.join("outside/lm_test/docs/x/plan.txt").exists());
    let cat = root.join("config.cat");
    x4pack(&["pack", s(&source), s(&cat), "--config", s(&other), "--only", "*.toml,md/"]).unwrap();
    assert_eq!(packed(&cat), "config/md/a.xml");
    assert!(x4pack(&["release", s(&source), s(&root.join("wrong")), "--config", "missing.toml"]).unwrap_err().contains("missing.toml"));
    assert!(x4pack(&["list", s(&cat), "--config", s(&other)]).unwrap_err().contains("not an option"));
}

/// The template in this repository must work with this version
#[test]
fn example_mod() {
    let out = folder("example_mod");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("example_mod");
    x4pack(&["release", s(&source), s(&out), "--zip"]).unwrap();
    let mut names: Vec<_> = fs::read_dir(out.join("example_mod")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    assert_eq!(names.join(" "), "CHANGELOG.md README.md content.xml ext_01.cat ext_01.dat");
    let list = x4pack(&["list", s(&out.join("example_mod"))]).unwrap();
    assert!(list.contains("ext_01/md/example_mod.xml") && list.contains("ext_01/t/0001.xml") && list.lines().count() == 2, "{list}");
    assert!(out.join("example_mod.zip").exists());
}
