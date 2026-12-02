//! Execute only a launcher-specific close operation from trusted runtime config.
use crate::config::Launcher;
use std::{
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub fn run(launcher: &Launcher) -> Result<String, String> {
    run_with_timeout(launcher, Duration::from_secs(15))
}

fn run_with_timeout(launcher: &Launcher, timeout: Duration) -> Result<String, String> {
    let close = launcher.force_close.as_ref().ok_or_else(|| format!(
        "No safe force-close operation is configured for Steam {}. Add this launcher's force_close program and arguments to config.toml.", launcher.name
    ))?;
    let mut child = Command::new(&close.program)
        .args(&close.args)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .current_dir(dirs::home_dir().unwrap_or_else(|| "/".into()))
        .spawn()
        .map_err(|error| format!("Could not force close Steam {}: {error}", launcher.name))?;
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Steam {} close operation timed out. Check its configured command.",
                    launcher.name
                ));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Could not wait for Steam {} close operation: {error}",
                    launcher.name
                ));
            }
        }
    };
    if !status.success() {
        return Err(format!(
            "Steam {} close operation failed ({status}). Check the session log.",
            launcher.name
        ));
    }
    Ok(format!("Closed Steam {}", launcher.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, ForceClose};
    #[test]
    fn unconfigured_custom_launcher_cannot_kill_anything() {
        let mut launcher = Config::default().steam[0].clone();
        launcher.force_close = None;
        assert!(run(&launcher).unwrap_err().contains("No safe force-close"));
    }
    #[test]
    fn hung_close_operation_is_stopped_and_reported() {
        let mut launcher = Config::default().steam[0].clone();
        launcher.force_close = Some(ForceClose {
            program: "/bin/sleep".into(),
            args: vec!["2".into()],
        });
        let start = Instant::now();
        let result = run_with_timeout(&launcher, Duration::from_millis(10));
        assert!(result.unwrap_err().contains("timed out"));
        assert!(start.elapsed() < Duration::from_secs(1));
    }
    #[test]
    fn executes_only_configured_literal_arguments() {
        let mut launcher = Config::default().steam[0].clone();
        launcher.force_close = Some(ForceClose {
            program: "/bin/test".into(),
            args: vec!["$(exit 1)".into(), "=".into(), "$(exit 1)".into()],
        });
        assert!(run(&launcher).is_ok());
        launcher.force_close.as_mut().unwrap().args = vec!["a".into(), "=".into(), "b".into()];
        assert!(run(&launcher).unwrap_err().contains("failed"));
    }
}
