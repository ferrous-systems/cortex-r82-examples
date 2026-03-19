//! Snapshot tests for `aarch64-cpu` examples
//!
//! This test suite assumes that the FVP binary (see `RUNNER`) has already been
//! installed and it's available in `$PATH`.
//!
//! It also assumes that `criticalup install` has already been run

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

type TestResult<T> = Result<T, Box<dyn Error>>;

const TARGET: &str = "aarch64r82-unknown-none";
const FVPS: &[Fvp] = &[Fvp::Aem, Fvp::R82];

// there is no example auto-discovery; one unit test needs to be written for
// each example
#[test]
fn hello() -> TestResult<()> {
    let stdout = cargo_run("hello")?;
    insta::assert_snapshot!(stdout);
    Ok(())
}

fn cargo_run(bin_name: &str) -> TestResult<String> {
    let uppercase_target = TARGET.replace("-", "_").to_ascii_uppercase();
    let mut stdout = None::<String>;
    for fvp in FVPS {
        if !fvp.exists() {
            continue;
        }

        let runner_key = format!("CARGO_TARGET_{uppercase_target}_RUNNER");
        let examples_cargo_toml = examples_dir().join("Cargo.toml");
        let output = Command::new("criticalup")
            .args([
                "run",
                "cargo",
                "run",
                "--manifest-path",
                &examples_cargo_toml.display().to_string(),
                "--target",
                TARGET,
                "--bin",
                bin_name,
            ])
            .env(runner_key, fvp.runner())
            // run from run to _not_ pick up the `.cargo/config.toml`
            // we want to avoid `-Z build-std` and use our own Cargo runner
            .current_dir(manifest_dir())
            .output()?;
        assert!(
            output.status.success(),
            "Cargo command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let new_stdout = String::from_utf8(output.stdout)?;
        if let Some(old_stdout) = &stdout {
            pretty_assertions::assert_eq!(
                *old_stdout,
                new_stdout,
                "output from FVPs does not exactly match"
            );
        } else {
            stdout = Some(new_stdout);
        }
    }

    Ok(stdout.ok_or("no FVP was found in $PATH")?)
}

enum Fvp {
    Aem,
    R82,
}

impl Fvp {
    fn as_str(&self) -> &'static str {
        match self {
            Fvp::Aem => "FVP_BaseR_AEMv8R",
            Fvp::R82 => "FVP_BaseR_Cortex-R82",
        }
    }

    fn exists(&self) -> bool {
        let Ok(status) = Command::new(self.as_str())
            .arg("--version")
            .stdout(Stdio::null())
            .status()
        else {
            // not in $PATH
            return false;
        };
        status.success()
    }

    fn runner(&self) -> String {
        let fvp = self.as_str();
        format!("{fvp} -f {fvp}.cfg")
    }
}

fn examples_dir() -> PathBuf {
    manifest_dir()
        .join("aarch64-cpu")
        .join("examples")
        .join("armv8-r")
}

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
