use std::{
    io::{Read, Seek, SeekFrom},
    process::{Command, Stdio},
    time::Duration,
};
use wait_timeout::ChildExt;

const MAXIMUM_OUTPUT_BYTES: u64 = 262_144;
const ERROR_OUTPUT_CHARACTERS: usize = 400;

pub fn output(program: &str, arguments: &[String], timeout: Duration) -> Result<String, String> {
    output_with_environment(
        program,
        arguments,
        timeout,
        &std::collections::BTreeMap::new(),
    )
}
pub fn output_with_environment(
    program: &str,
    arguments: &[String],
    timeout: Duration,
    environment: &std::collections::BTreeMap<String, String>,
) -> Result<String, String> {
    let mut standard_output = tempfile::tempfile().map_err(|error| error.to_string())?;
    let mut standard_error = tempfile::tempfile().map_err(|error| error.to_string())?;
    let mut child = Command::new(program)
        .args(arguments)
        .envs(environment)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(
            standard_output
                .try_clone()
                .map_err(|error| error.to_string())?,
        )
        .stderr(
            standard_error
                .try_clone()
                .map_err(|error| error.to_string())?,
        )
        .spawn()
        .map_err(|error| format!("{program} unavailable: {error}"))?;
    let status = match child
        .wait_timeout(timeout)
        .map_err(|error| error.to_string())?
    {
        Some(status) => status,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{program} exceeded its time limit"));
        }
    };
    if standard_output
        .metadata()
        .map_err(|error| error.to_string())?
        .len()
        > MAXIMUM_OUTPUT_BYTES
    {
        return Err(format!("{program} returned too much output"));
    }
    standard_output
        .seek(SeekFrom::Start(0))
        .map_err(|error| error.to_string())?;
    let mut result = String::new();
    standard_output
        .take(MAXIMUM_OUTPUT_BYTES)
        .read_to_string(&mut result)
        .map_err(|error| error.to_string())?;
    if !status.success() {
        standard_error
            .seek(SeekFrom::Start(0))
            .map_err(|error| error.to_string())?;
        let mut errors = String::new();
        standard_error
            .take(MAXIMUM_OUTPUT_BYTES)
            .read_to_string(&mut errors)
            .map_err(|error| error.to_string())?;
        return Err(format!(
            "{program} exited with {status}: {}",
            errors
                .chars()
                .take(ERROR_OUTPUT_CHARACTERS)
                .collect::<String>()
        ));
    }
    Ok(result)
}
