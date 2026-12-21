//! pack, list, unpack and verify

use crate::{folder, s, write, x4pack};
use std::fs;
use std::path::Path;

#[test]
fn pack_and_unpack() {
    let root = folder("pack");
    let (source, cat, out) = (root.join("in"), root.join("01.cat"), root.join("out"));
    for (path, text) in [("libraries/wares.xml", "<wares/>"), ("a b/ä.xml", "x"), ("empty.xml", ""), ("ui/menu.lua", "-- lua"), (".git/config", "secret")] {
        write(&source, path, text);
    }
    x4pack(&["pack", s(&source), s(&cat)]).unwrap();
    assert!(x4pack(&["pack", s(&source), s(&cat)]).unwrap_err().contains("--force"));
    x4pack(&["verify", s(&cat)]).unwrap();
    let list = x4pack(&["list", s(&cat)]).unwrap();
    assert_eq!(list.lines().count(), 4, "{list}");

    assert!(x4pack(&["unpack", s(&cat), s(&out)]).unwrap().contains("4 files written"));
    for path in ["libraries/wares.xml", "a b/ä.xml", "empty.xml", "ui/menu.lua"] {
        let (old, new) = (source.join(path), out.join("01").join(path));
        assert_eq!(fs::read(&old).unwrap(), fs::read(&new).unwrap(), "{path}");
        let seconds = |p: &Path| fs::metadata(p).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        assert_eq!(seconds(&old), seconds(&new), "{path}");
    }
    // only what is different
    write(&out, "01/ui/menu.lua", "changed here");
    assert!(x4pack(&["unpack", s(&cat), s(&out)]).unwrap().contains("1 files written (0.0 kB), 3 unchanged"));
    assert_eq!(fs::read_to_string(out.join("01/ui/menu.lua")).unwrap(), "-- lua");
    // old files, but nothing outside of the folder of the archive
    write(&out, "01/old/gone.xml", "");
    write(&out, "mine.txt", "");
    assert!(x4pack(&["unpack", s(&cat), s(&out), "--prune", "--only", "*.lua"]).unwrap().contains("1 old files removed"));
    assert!(!out.join("01/old").exists() && out.join("mine.txt").exists() && out.join("01/libraries/wares.xml").exists());
}

#[test]
fn damaged_archive() {
    let root = folder("damaged");
    write(&root, "in/a.xml", "12345678");
    let cat = root.join("01.cat");
    x4pack(&["pack", s(&root.join("in")), s(&cat)]).unwrap();
    fs::write(root.join("01.dat"), "1234x678").unwrap();
    assert!(x4pack(&["unpack", s(&cat), s(&root.join("out"))]).unwrap_err().contains("hash"));
    assert!(!root.join("out/01/a.xml").exists());
    fs::write(root.join("01.dat"), "123").unwrap();
    assert!(x4pack(&["verify", s(&cat)]).unwrap_err().contains("expects 8"));
}

#[test]
fn merged() {
    let root = folder("merged");
    let game = root.join("game");
    for (name, path, text) in [("01", "md/a.xml", "old"), ("02", "MD/A.xml", "new"), ("01", "md/gone.xml", "x"), ("02", "t/b.xml", "b"),
                               ("extensions/ego_dlc_x/ext_01", "md/a.xml", "dlc"), ("extensions/a_mod/ext_01", "md/m.xml", "mod")] {
        write(&root, &format!("src/{name}/{path}"), text);
    }
    for name in ["01", "02", "extensions/ego_dlc_x/ext_01", "extensions/a_mod/ext_01"] {
        let cat = game.join(format!("{name}.cat"));
        fs::create_dir_all(cat.parent().unwrap()).unwrap();
        x4pack(&["pack", s(&root.join("src").join(name)), s(&cat)]).unwrap();
    }
    // 02 deletes a file of 01
    let cat = game.join("02.cat");
    let text = fs::read_to_string(&cat).unwrap() + "md/gone.xml 0 0 00000000000000000000000000000000\n";
    fs::write(&cat, text).unwrap();
    let out = root.join("out");
    x4pack(&["unpack", s(&game), s(&out), "--merged"]).unwrap();
    assert_eq!(fs::read_to_string(out.join("md/A.xml")).unwrap(), "new");
    assert_eq!(fs::read_to_string(out.join("extensions/ego_dlc_x/md/a.xml")).unwrap(), "dlc");
    assert!(out.join("t/b.xml").exists() && !out.join("md/gone.xml").exists() && !out.join("extensions/a_mod").exists());
    let list = x4pack(&["list", s(&game), "--merged", "--all-extensions"]).unwrap();
    assert!(list.contains("extensions/a_mod/md/m.xml") && list.lines().count() == 4, "{list}");

    // parts of the game
    let archives = |from: &str| x4pack(&["archives", s(&game), "--from", from]).map(|text| text.lines().map(|l| l.split(' ').next().unwrap().to_string()).collect::<Vec<_>>().join(" "));
    assert_eq!(archives("base").unwrap(), "01 02");
    assert_eq!(archives("X").unwrap(), "extensions/ego_dlc_x/ext_01");
    assert_eq!(archives("02, ego_dlc_x, a_mod").unwrap(), "02 extensions/a_mod/ext_01 extensions/ego_dlc_x/ext_01");
    assert!(archives("base,y").unwrap_err().contains("there is no y. Possible: base, a_mod, x"));
    let part = root.join("part");
    x4pack(&["unpack", s(&game), s(&part), "--from", "02,x", "--threads", "2"]).unwrap();
    assert!(part.join("02/t/b.xml").exists() && part.join("extensions/ego_dlc_x/ext_01/md/a.xml").exists() && !part.join("01").exists());
}

#[test]
fn single_files() {
    let root = folder("single");
    let game = root.join("game");
    for (name, path) in [("01", "md/a.xml"), ("01", "md/b, c.xml"), ("02", "md/a.xml"), ("02", "other/md/a.xml"), ("extensions/ego_dlc_x/ext_01", "md/a.xml")] {
        write(&root, &format!("src/{name}/{path}"), name);
    }
    for name in ["01", "02", "extensions/ego_dlc_x/ext_01"] {
        let cat = game.join(format!("{name}.cat"));
        fs::create_dir_all(cat.parent().unwrap()).unwrap();
        x4pack(&["pack", s(&root.join("src").join(name)), s(&cat)]).unwrap();
    }
    let list = |more: &[&str]| {
        x4pack(&[&["list", s(&game)], more].concat()).map(|text| text.lines().map(|l| l[14..].to_string()).collect::<Vec<_>>().join(" | "))
    };
    // the path in the archives: each archive that has it
    assert_eq!(list(&["--file", "MD\\a.xml"]).unwrap(), "01/md/a.xml | 02/md/a.xml | extensions/ego_dlc_x/ext_01/md/a.xml");
    assert_eq!(list(&["--file", "md/a.xml", "--from", "02"]).unwrap(), "02/md/a.xml");
    // the path that list shows: exactly one
    assert_eq!(list(&["--file", "02/md/a.xml"]).unwrap(), "02/md/a.xml");
    assert_eq!(list(&["--file", "md/a.xml", "--merged"]).unwrap(), "md/a.xml");
    assert_eq!(list(&["--file", "extensions/ego_dlc_x/md/a.xml", "--file", "md/b, c.xml", "--merged"]).unwrap(), "md/b, c.xml | extensions/ego_dlc_x/md/a.xml");
    assert!(list(&["--file", "a.xml"]).unwrap_err().contains("there is no a.xml"));
    assert!(list(&["--file", "md/a.xml", "--file", "md/x.xml"]).unwrap_err().contains("there is no md/x.xml"));

    let out = root.join("out");
    assert!(x4pack(&["unpack", s(&game), s(&out), "--merged", "--file", "md/a.xml"]).unwrap().contains(" 1 files written"));
    assert_eq!(fs::read_to_string(out.join("md/a.xml")).unwrap(), "02");
    assert!(x4pack(&["verify", s(&game), "--file", "01/md/a.xml"]).unwrap().contains(" 1 files correct"));
}

#[test]
fn mod_folder() {
    let root = folder("mod_folder");
    let folder = root.join("my_mod");
    for (name, path) in [("subst_01", "md/a.xml"), ("subst_01", "md/s.xml"), ("ext_01", "md/a.xml"), ("ext_02", "md/b.xml")] {
        write(&root, &format!("src/{name}/{path}"), name);
    }
    write(&folder, "content.xml", "<content id=\"my_mod\"/>");
    for name in ["subst_01", "ext_01", "ext_02"] {
        x4pack(&["pack", s(&root.join("src").join(name)), s(&folder.join(format!("{name}.cat")))]).unwrap();
    }
    let (out, merged) = (root.join("out"), root.join("merged"));
    assert!(x4pack(&["unpack", s(&folder), s(&out)]).unwrap().contains("3 archives, 4 files written"));
    assert_eq!(fs::read_to_string(out.join("subst_01/md/a.xml")).unwrap(), "subst_01");
    assert_eq!(fs::read_to_string(out.join("ext_02/md/b.xml")).unwrap(), "ext_02");
    x4pack(&["unpack", s(&folder), s(&merged), "--merged"]).unwrap();
    assert_eq!(fs::read_to_string(merged.join("md/a.xml")).unwrap(), "ext_01");
    assert!(merged.join("md/s.xml").exists() && merged.join("md/b.xml").exists());
    assert_eq!(x4pack(&["list", s(&folder), "--from", "ext_02"]).unwrap().lines().count(), 1);
}

#[test]
fn textures_as_dds() {
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;
    let gzip = |data: &[u8]| {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    };
    let root = folder("dds");
    let (source, cat, out) = (root.join("in"), root.join("01.cat"), root.join("out"));
    write(&source, "t/a_diff.gz", "");
    fs::write(source.join("t/a_diff.gz"), gzip(b"DDS image")).unwrap();
    fs::write(source.join("t/other.gz"), gzip(b"not a texture")).unwrap();
    fs::write(source.join("t/broken.gz"), b"not gzip").unwrap();
    // the archive has its own .dds file: it stays
    fs::write(source.join("t/own.gz"), gzip(b"DDS from gz")).unwrap();
    fs::write(source.join("t/own.dds"), b"DDS own").unwrap();
    x4pack(&["pack", s(&source), s(&cat)]).unwrap();

    let text = x4pack(&["unpack", s(&cat), s(&out), "--dds"]).unwrap();
    assert!(text.contains("5 files written") && text.contains("1 textures written as .dds"), "{text}");
    assert_eq!(fs::read(out.join("01/t/a_diff.dds")).unwrap(), b"DDS image");
    assert_eq!(fs::read(out.join("01/t/own.dds")).unwrap(), b"DDS own");
    assert!(out.join("01/t/a_diff.gz").exists() && !out.join("01/t/other.dds").exists() && !out.join("01/t/broken.dds").exists());
    let time = |p: &Path| fs::metadata(p).unwrap().modified().unwrap();
    assert_eq!(time(&out.join("01/t/a_diff.dds")), time(&out.join("01/t/a_diff.gz")));

    assert!(x4pack(&["unpack", s(&cat), s(&out), "--dds"]).unwrap().contains("0 textures"));
    // a missing .dds file is written again, the .gz file is unchanged
    fs::remove_file(out.join("01/t/a_diff.dds")).unwrap();
    let text = x4pack(&["unpack", s(&cat), s(&out), "--dds"]).unwrap();
    assert!(text.contains("0 files written") && text.contains("1 textures written"), "{text}");
    // without --dds, no .dds files
    assert!(!x4pack(&["unpack", s(&cat), s(&root.join("plain"))]).unwrap().contains("textures"));
    assert!(!root.join("plain/01/t/a_diff.dds").exists());

    // --prune keeps the .dds file of a texture, but not of one that is gone
    write(&out, "01/t/gone.dds", "DDS old");
    assert!(x4pack(&["unpack", s(&cat), s(&out), "--prune"]).unwrap().contains("1 old files removed"));
    assert!(out.join("01/t/a_diff.dds").exists() && !out.join("01/t/gone.dds").exists());
}
