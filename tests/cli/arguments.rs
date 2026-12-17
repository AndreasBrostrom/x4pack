//! --version and wrong arguments

use crate::x4pack;

#[test]
fn version() {
    for flag in ["--version", "-V"] {
        assert_eq!(x4pack(&[flag]).unwrap(), format!("x4pack {}\n", env!("CARGO_PKG_VERSION")));
    }
}

#[test]
fn wrong_arguments() {
    assert!(x4pack(&["unpack", "x"]).unwrap_err().contains("2 path"));
    assert!(x4pack(&["list", "x", "--prune"]).unwrap_err().contains("not an option"));
    assert!(x4pack(&["verify", "x", "--threads", "0"]).unwrap_err().contains("1 to 256"));
    assert!(x4pack(&["list", "does_not_exist"]).unwrap_err().contains("no catalogs"));
}
