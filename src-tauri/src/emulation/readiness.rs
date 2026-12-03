use super::{catalog, configuration::Configuration, discovery, tool};
use serde::Serialize;
use std::time::Duration;

const VERSION_TIMEOUT_SECONDS: u64 = 3;
const MAXIMUM_VERSION_CHARACTERS: usize = 240;

#[derive(Serialize)]
pub struct Report {
    pub platform: String,
    pub label: String,
    pub program: String,
    pub enabled: bool,
    pub executable: bool,
    pub missing_requirements: Vec<String>,
    pub version: Option<String>,
    pub version_error: Option<String>,
    pub experimental: bool,
}
pub fn reports(configuration: &Configuration) -> Vec<Report> {
    catalog::PLATFORMS
        .iter()
        .map(|platform| {
            let engine = configuration.engine(platform);
            let executable = discovery::executable_exists(&engine.program, &engine.environment);
            let version = engine
                .version_arguments
                .as_ref()
                .filter(|_| executable && engine.enabled)
                .map(|arguments| {
                    tool::output(
                        &engine.program,
                        arguments,
                        Duration::from_secs(VERSION_TIMEOUT_SECONDS),
                    )
                });
            Report {
                platform: platform.id.into(),
                label: platform.label.into(),
                program: engine.program.clone(),
                enabled: engine.enabled,
                executable,
                missing_requirements: engine
                    .requires
                    .iter()
                    .filter(|path| !path.is_file())
                    .map(|path| path.display().to_string())
                    .collect(),
                version: version
                    .as_ref()
                    .and_then(|result| result.as_ref().ok())
                    .map(|output| {
                        output
                            .chars()
                            .filter(|character| !character.is_control() || *character == '\n')
                            .take(MAXIMUM_VERSION_CHARACTERS)
                            .collect()
                    }),
                version_error: version.and_then(Result::err),
                experimental: platform.experimental || engine.experimental,
            }
        })
        .collect()
}
