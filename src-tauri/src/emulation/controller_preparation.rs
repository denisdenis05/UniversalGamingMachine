use std::{path::Path, process::Command};

const CONTROLLER_PREPARATION_HELPER: &str = "/usr/local/libexec/gaming-console-emulator-input";

pub fn command(program: &str, arguments: &[String]) -> Command {
    let helper = Path::new(CONTROLLER_PREPARATION_HELPER);
    prepared_command(program, arguments, helper.is_file().then_some(helper))
}

fn prepared_command(program: &str, arguments: &[String], helper: Option<&Path>) -> Command {
    let mut command = Command::new(helper.unwrap_or_else(|| Path::new(program)));
    if helper.is_some() {
        command.arg(program);
    }
    command.args(arguments);
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preparation_keeps_configured_program_and_arguments_literal() {
        let program = "/emulators/custom engine";
        let arguments = vec![
            "--fullscreen".into(),
            "/games/a;$(touch unwanted).iso".into(),
        ];
        let helper = Path::new("/console/input-helper");
        let command = prepared_command(program, &arguments, Some(helper));
        assert_eq!(command.get_program(), helper);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [program, &arguments[0], &arguments[1]]
        );
        let direct = prepared_command(program, &arguments, None);
        assert_eq!(direct.get_program(), program);
        assert_eq!(
            direct.get_args().collect::<Vec<_>>(),
            [arguments[0].as_str(), arguments[1].as_str()]
        );
    }
}
