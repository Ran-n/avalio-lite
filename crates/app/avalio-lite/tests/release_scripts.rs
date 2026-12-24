/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/26 16:43:15.193171
+ Revised: 	2026/12/24 01:59:04.346171
*/

//! The release scripts run in Windows PowerShell 5.1, as the maintainer runs them: every script parses.

use std::path::PathBuf;
use std::process::Command;

/// The repository's root, where scripts/ and packaging/ sit.
fn root() -> PathBuf {
    PathBuf::from(env!("AVALIO_LITE_REPO"))
}

/// Runs `script` in Windows PowerShell; returns whether it succeeded, what it printed and its error
/// output.
fn powershell(script: &str) -> (bool, String, String) {
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .output()
        .expect("Windows PowerShell runs");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn every_release_script_parses() {
    let scripts = ["scripts", "packaging/windows"]
        .iter()
        .flat_map(|folder| std::fs::read_dir(root().join(folder)).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "ps1"))
        .collect::<Vec<_>>();
    assert!(scripts.len() >= 7, "found {scripts:?}");
    for script in scripts {
        let (ok, out, err) = powershell(&format!(
            "$errors = $null; [void][System.Management.Automation.Language.Parser]::ParseFile('{}', [ref]$null, [ref]$errors); \
             @($errors | ForEach-Object {{ $_.Message }}) -join '; '",
            script.display()
        ));
        assert!(ok && out.is_empty(), "{}: {out}{err}", script.display());
    }
}
