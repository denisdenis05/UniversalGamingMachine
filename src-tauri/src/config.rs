use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WindowMatch {
    pub app_id: Option<String>,
    pub class: Option<String>,
    pub title: Option<String>,
    pub workspace: Option<String>,
}
/// A trusted, administrator/user-configured close operation scoped to one environment.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ForceClose {
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Launcher {
    pub name: String,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    pub window: Option<WindowMatch>,
    pub force_close: Option<ForceClose>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub steam: [Launcher; 2],
}
impl Default for Config {
    fn default() -> Self {
        Self {
            steam: ["1", "2"].map(|n| Launcher {
                name: n.into(),
                program: if n == "1" {
                    "steam"
                } else {
                    "/usr/local/libexec/gaming-console-steam-profile"
                }
                .into(),
                args: if n == "1" {
                    vec!["-bigpicture".into()]
                } else {
                    vec!["2".into()]
                },
                env: BTreeMap::new(),
                window: None,
                force_close: Some(ForceClose {
                    program: "/usr/local/libexec/gaming-console-close-steam".into(),
                    args: vec![n.into()],
                }),
            }),
        }
    }
}
impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        let c: Self = toml::from_str(text).map_err(|e| format!("Invalid config: {e}"))?;
        for launcher in &c.steam {
            if launcher.name.trim().is_empty()
                || launcher.name.chars().count() > 24
                || launcher.name.chars().any(char::is_control)
            {
                return Err("Steam names must contain 1–24 readable characters".into());
            }
            if launcher.program.trim().is_empty() {
                return Err("Launcher program cannot be empty".into());
            }
            if let Some(close) = &launcher.force_close {
                if close.program.trim().is_empty()
                    || close.program.contains('\0')
                    || close.args.iter().any(|arg| arg.contains('\0'))
                {
                    return Err(
                        "Force-close program and arguments must be valid executable strings".into(),
                    );
                }
            }
            for (key, value) in &launcher.env {
                if key.is_empty() || key.contains(['=', '\0']) || value.contains('\0') {
                    return Err("Invalid launcher environment variable".into());
                }
            }
            if let Some(w) = &launcher.window {
                if w.app_id.is_none() && w.class.is_none() && w.title.is_none() {
                    return Err("Window matching requires app_id, class or title; workspace alone is unsafe".into());
                }
                if [&w.app_id, &w.class, &w.title, &w.workspace]
                    .iter()
                    .any(|x| x.as_ref().is_some_and(|s| s.is_empty()))
                {
                    return Err("Window match fields cannot be empty".into());
                }
            }
        }
        if c.steam[0].window.is_some() && c.steam[0].window == c.steam[1].window {
            return Err("Both launchers have the same window matcher. Add distinct workspaces or unique metadata".into());
        }
        Ok(c)
    }
    pub fn launcher(&self, index: usize) -> Result<&Launcher, String> {
        let launcher = self.steam.get(index).ok_or("Unknown launcher")?;
        if index == 1
            && launcher.program == self.steam[0].program
            && launcher.args == self.steam[0].args
            && launcher.env == self.steam[0].env
        {
            return Err("Steam 2 has the same launcher as Steam 1. Configure a separate environment or run setup-steam-profile.sh 2 and use gaming-console-steam-profile with argument 2".into());
        }
        Ok(launcher)
    }
    pub fn load() -> Result<Self, String> {
        let path = path()?;
        match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("Cannot read {}: {e}", path.display())),
        }
    }
}
pub fn path() -> Result<PathBuf, String> {
    let root = dirs::config_dir().ok_or("No XDG configuration directory available")?;
    if !root.is_absolute() {
        return Err("XDG_CONFIG_HOME must be absolute".into());
    }
    Ok(root.join("gaming-console/config.toml"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_is_valid() {
        let c = Config::parse(include_str!("../../config/config.toml")).unwrap();
        assert_eq!(c.steam[0].name, "1");
    }
    #[test]
    fn second_default_is_separate_and_duplicate_is_rejected() {
        let mut c = Config::default();
        assert_ne!(
            c.launcher(0).unwrap().program,
            c.launcher(1).unwrap().program
        );
        c.steam[1] = c.steam[0].clone();
        assert!(c.launcher(0).is_ok());
        assert!(c.launcher(1).is_err());
        assert!(c.launcher(2).is_err());
    }
    #[test]
    fn gpu_environment_roundtrips_and_invalid_keys_are_rejected() {
        let mut c = Config::default();
        c.steam[0]
            .env
            .insert("DRI_PRIME".into(), "pci-0000_03_00_0!".into());
        let parsed = Config::parse(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(
            parsed.launcher(0).unwrap().env["DRI_PRIME"],
            "pci-0000_03_00_0!"
        );
        c.steam[0].env.insert("BAD=KEY".into(), "x".into());
        assert!(Config::parse(&toml::to_string(&c).unwrap()).is_err());
    }
    #[test]
    fn force_close_is_optional_and_validated() {
        let mut c = Config::default();
        c.steam[0].force_close = None;
        let parsed = Config::parse(&toml::to_string(&c).unwrap()).unwrap();
        assert!(parsed.steam[0].force_close.is_none());
        c.steam[1].force_close.as_mut().unwrap().program = " ".into();
        assert!(Config::parse(&toml::to_string(&c).unwrap()).is_err());
    }
    #[test]
    fn rejects_bad_config() {
        assert!(Config::parse("steam = []").is_err());
        let mut c = Config::default();
        c.steam[0].name = "".into();
        assert!(Config::parse(&toml::to_string(&c).unwrap()).is_err());
    }
    #[test]
    fn rejects_ambiguous_matchers() {
        let mut c = Config::default();
        let w = WindowMatch {
            app_id: Some("steam".into()),
            class: None,
            title: None,
            workspace: None,
        };
        c.steam[0].window = Some(w.clone());
        c.steam[1].window = Some(w);
        assert!(Config::parse(&toml::to_string(&c).unwrap()).is_err());
    }
}
