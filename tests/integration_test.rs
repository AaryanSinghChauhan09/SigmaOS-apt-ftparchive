// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!(
        "sigmaos-apt-ftparchive-it-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn cli_help_prints_usage_and_succeeds() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_apt-ftparchive");

    // Act
    let out = Command::new(bin).arg("--help").output().expect("help");

    // Assert
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("packages"), "stdout={stdout}");
    assert!(stdout.contains("release"), "stdout={stdout}");
}

#[test]
fn cli_packages_and_release_generate_sigmaos_index() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_apt-ftparchive");
    let dir = temp_dir("index");

    // Act
    let pkgs = Command::new(bin)
        .args(["packages", dir.to_str().unwrap()])
        .output()
        .expect("packages");
    let rel = Command::new(bin)
        .args(["release", dir.to_str().unwrap()])
        .output()
        .expect("release");

    // Assert
    assert!(
        pkgs.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&pkgs.stderr)
    );
    assert!(dir.join("Packages").is_file());
    assert!(
        rel.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&rel.stderr)
    );
    let release_txt = std::fs::read_to_string(dir.join("Release")).expect("read Release");
    assert!(
        release_txt.contains("Origin: SigmaOS"),
        "Release={release_txt}"
    );
    assert!(release_txt.contains("Packages"), "Release={release_txt}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_missing_command_exits_with_code_2() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_apt-ftparchive");

    // Act
    let out = Command::new(bin).output().expect("no args");

    // Assert
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn cli_release_overrides_json_dry_run_and_version_aaa() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_apt-ftparchive");
    let dir = temp_dir("opts");
    std::fs::write(dir.join("Packages"), "").unwrap();

    // Act
    let ver = Command::new(bin).arg("--version").output().unwrap();
    let dry = Command::new(bin)
        .args([
            "release",
            dir.to_str().unwrap(),
            "--suite",
            "trixie-sigmaos",
            "--codename",
            "trixie-sigmaos",
            "--dry-run",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(dry.status.success());
    assert!(String::from_utf8_lossy(&dry.stdout).contains("\"dry_run\":true"));
    assert!(!dir.join("Release").exists());
    let rel = Command::new(bin)
        .args([
            "release",
            dir.to_str().unwrap(),
            "--suite",
            "trixie-sigmaos",
            "--codename",
            "trixie-sigmaos",
            "--json",
        ])
        .output()
        .unwrap();

    // Assert
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("sigmaos-apt-ftparchive"));
    assert!(rel.status.success());
    let release_txt = std::fs::read_to_string(dir.join("Release")).unwrap();
    assert!(release_txt.contains("Suite: trixie-sigmaos"));
    let _ = std::fs::remove_dir_all(&dir);
}
