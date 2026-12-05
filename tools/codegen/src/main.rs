mod endpoints;
pub(crate) mod meta;
mod models;
mod refresh;

use serde_json::Value;
use std::{
    error::Error,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn pretty(value: &Value) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    use serde::Serialize;
    value.serialize(&mut serializer)?;
    out.push(b'\n');
    Ok(out)
}
fn formatted(source: String) -> Result<String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().ok_or("rustfmt stdin unavailable")?;
    // Write concurrently: generated output exceeds pipe capacity.
    let writer = std::thread::spawn(move || stdin.write_all(source.as_bytes()));
    let output = child.wait_with_output()?;
    writer.join().map_err(|_| "rustfmt writer panicked")??;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
fn output(path: &Path, bytes: &[u8], check: bool) -> Result<()> {
    if check {
        if fs::read(path)? != bytes {
            return Err(format!(
                "{} is stale; regenerate with cargo run -p torn-sdk-codegen -- generate",
                path.display()
            )
            .into());
        }
    } else {
        fs::write(path, bytes)?;
    }
    Ok(())
}
fn main() -> Result<()> {
    let mut command = "generate".to_string();
    let mut check = false;
    let mut spec_path = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "generate" | "refresh" => command = arg,
            "--check" => check = true,
            "--spec" => {
                spec_path = Some(PathBuf::from(args.next().ok_or("--spec requires a path")?))
            }
            "--help" | "-h" => {
                println!(
                    "torn-sdk-codegen [generate|refresh] [--spec FILE] [--check]\nGenerate uses the pinned snapshot; refresh fetches live unless --spec is supplied."
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {arg}").into()),
        }
    }
    if command == "refresh" {
        refresh::run(&root(), spec_path.as_deref(), check)?;
    } else {
        let spec =
            json(&spec_path.unwrap_or_else(|| root().join("spec/torn-openapi-current.json")))?;
        output(
            &root().join("spec/capabilities.json"),
            &pretty(&refresh::generate(
                &spec,
                &json(&root().join("spec/capability-overrides.json"))?,
            ))?,
            check,
        )?;
        output(
            &root().join("src/models/generated/openapi.rs"),
            formatted(models::generate(
                &spec,
                &models::parse_overrides(&json(&root().join("spec/shared/spec-overrides.json"))?)?,
                &models::parse_aliases(&json(&root().join("spec/deprecated-aliases.json"))?)?,
            )?)?
            .as_bytes(),
            check,
        )?;
        output(
            &root().join("src/wrapper/generated.rs"),
            formatted(endpoints::generate(&spec)?)?.as_bytes(),
            check,
        )?;
        output(
            &root().join("src/generated/error_codes.rs"),
            formatted(meta::error_codes(&json(
                &root().join("spec/shared/error-codes.json"),
            )?)?)?
            .as_bytes(),
            check,
        )?;
        output(
            &root().join("src/generated/operations.rs"),
            formatted(meta::operations(
                &spec,
                &json(&root().join("spec/shared/access-levels.json"))?,
                &json(&root().join("spec/metadata.json"))?,
            )?)?
            .as_bytes(),
            check,
        )?;
        println!(
            "Pinned capabilities, models and endpoints {}.",
            if check { "verified" } else { "generated" }
        );
    }
    Ok(())
}
