//! Checks that span every utility: the version flags and the version line
//! of each utility's synopsis in `README.md`.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Every installed utility with its compiled binary.
const UTILITIES: [(&str, &str); 27] = [
    ("attune", env!("CARGO_BIN_EXE_attune")),
    ("bak", env!("CARGO_BIN_EXE_bak")),
    ("brew-update", env!("CARGO_BIN_EXE_brew-update")),
    ("cash5", env!("CARGO_BIN_EXE_cash5")),
    ("certgen", env!("CARGO_BIN_EXE_certgen")),
    ("certls", env!("CARGO_BIN_EXE_certls")),
    ("days", env!("CARGO_BIN_EXE_days")),
    ("decolor", env!("CARGO_BIN_EXE_decolor")),
    ("dl", env!("CARGO_BIN_EXE_dl")),
    ("dos2unix", env!("CARGO_BIN_EXE_dos2unix")),
    ("fr", env!("CARGO_BIN_EXE_fr")),
    ("jy", env!("CARGO_BIN_EXE_jy")),
    ("mdview", env!("CARGO_BIN_EXE_mdview")),
    ("pgen", env!("CARGO_BIN_EXE_pgen")),
    ("pman", env!("CARGO_BIN_EXE_pman")),
    ("repoctl", env!("CARGO_BIN_EXE_repoctl")),
    ("retotal", env!("CARGO_BIN_EXE_retotal")),
    ("rn", env!("CARGO_BIN_EXE_rn")),
    ("rncap", env!("CARGO_BIN_EXE_rncap")),
    ("rnlower", env!("CARGO_BIN_EXE_rnlower")),
    ("sms", env!("CARGO_BIN_EXE_sms")),
    ("swatch", env!("CARGO_BIN_EXE_swatch")),
    ("tree", env!("CARGO_BIN_EXE_tree")),
    ("vdrop", env!("CARGO_BIN_EXE_vdrop")),
    ("vjoin", env!("CARGO_BIN_EXE_vjoin")),
    ("vkeep", env!("CARGO_BIN_EXE_vkeep")),
    ("web", env!("CARGO_BIN_EXE_web")),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Returns the program version literal declared in `src/bin/<name>.rs`.
///
/// The build refuses a version declaration outside a binary, so the
/// declaration's text is assembled here rather than written out.
fn declared_version(name: &str) -> String {
    let prefix = format!("const {}_{}: &str = \"", "PROGRAM", "VERSION");
    let source = fs::read_to_string(root().join("src/bin").join(format!("{name}.rs"))).unwrap();
    let line = source
        .lines()
        .find(|line| line.starts_with(&prefix))
        .unwrap_or_else(|| panic!("{name}: no program version"));
    line.split('"').nth(1).unwrap().to_owned()
}

#[test]
fn utility_list_matches_cargo_binaries() {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let mut declared: Vec<&str> = manifest
        .split("[[bin]]")
        .skip(1)
        .map(|table| {
            let line = table
                .lines()
                .find(|line| line.starts_with("name = \""))
                .unwrap();
            line.split('"').nth(1).unwrap()
        })
        .collect();
    declared.sort_unstable();
    let listed: Vec<&str> = UTILITIES.iter().map(|(name, _)| *name).collect();
    assert_eq!(listed, declared);
}

#[test]
fn version_flags_print_the_declared_v_form() {
    for (name, binary) in UTILITIES {
        let want = format!("{name} v{}\n", declared_version(name));
        for flag in ["-v", "--version"] {
            let output = Command::new(binary).arg(flag).output().unwrap();
            assert!(output.status.success(), "{name} {flag}");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                want,
                "{name} {flag}"
            );
            assert!(output.stderr.is_empty(), "{name} {flag}");
        }
    }
}

#[test]
fn readme_synopsis_names_the_current_version() {
    let readme = fs::read_to_string(root().join("README.md")).unwrap();
    for (name, _) in UTILITIES {
        // attune's section has no version-headed synopsis.
        if name == "attune" {
            continue;
        }
        let heading = format!("\n### {name}\n");
        let section = readme
            .split_once(&heading)
            .unwrap_or_else(|| panic!("README.md has no ### {name}"))
            .1;
        let block = section
            .split_once("```text\n")
            .unwrap_or_else(|| panic!("### {name} has no text block"))
            .1;
        let first = block.lines().next().unwrap();
        assert_eq!(
            first,
            format!("{name} v{}", declared_version(name)),
            "{name}"
        );
    }
}
