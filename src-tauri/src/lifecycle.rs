//! Return from an emptied launcher workspace using Sway's window lifecycle,
//! not launcher-process lifetime (Steam launchers commonly hand off and exit).
use std::{collections::HashMap, thread, time::Duration};
use swayipc::{Connection, Event, EventType, Node, NodeType, WindowChange};

const GAMING_WORKSPACES: [&str; 3] = ["2:steam-1", "3:steam-2", "4:emulators"];

#[derive(Default)]
struct Snapshot {
    windows: HashMap<i64, String>,
    shell: Option<i64>,
}
impl Snapshot {
    fn read(tree: &Node) -> Self {
        fn visit(node: &Node, workspace: Option<&str>, snapshot: &mut Snapshot) {
            let workspace = if node.node_type == NodeType::Workspace {
                node.name.as_deref()
            } else {
                workspace
            };
            // PID/window identify even views with no app_id or X11 properties.
            if node.app_id.is_some()
                || node.window.is_some()
                || node.pid.is_some()
                || node.window_properties.is_some()
            {
                if let Some(workspace) = workspace {
                    snapshot.windows.insert(node.id, workspace.into());
                }
            }
            for child in node.nodes.iter().chain(&node.floating_nodes) {
                visit(child, workspace, snapshot);
            }
        }
        let mut snapshot = Self {
            shell: crate::sway::shell_id(tree),
            ..Self::default()
        };
        visit(tree, None, &mut snapshot);
        snapshot
    }
    fn return_target(&self, before: &Self, closed: i64, focused_workspace: &str) -> Option<i64> {
        let origin = before.windows.get(&closed)?;
        if !GAMING_WORKSPACES.contains(&origin.as_str()) || origin != focused_workspace {
            return None;
        }
        // A game, transient Steam dialog, terminal, or replacement window keeps
        // this workspace in use. Never switch away while any view remains.
        if self.windows.values().any(|workspace| workspace == origin) {
            return None;
        }
        self.shell
    }
}

fn watch() -> Result<(), String> {
    // Subscribe before the first snapshot so closes during initialization are queued.
    let events = Connection::new()
        .map_err(|e| e.to_string())?
        .subscribe([EventType::Window])
        .map_err(|e| e.to_string())?;
    let mut ipc = Connection::new().map_err(|e| e.to_string())?;
    let mut before = Snapshot::read(&ipc.get_tree().map_err(|e| e.to_string())?);
    for event in events {
        let Event::Window(event) = event.map_err(|e| e.to_string())? else {
            continue;
        };
        let closing = event.change == WindowChange::Close;
        if closing {
            // Steam may replace its window during mode changes. Re-query after
            // that transition; queued close events never decide from stale IDs.
            thread::sleep(Duration::from_millis(250));
        }
        let current = Snapshot::read(&ipc.get_tree().map_err(|e| e.to_string())?);
        if closing {
            // Use the focused workspace rather than merely a visible output.
            let workspaces = ipc.get_workspaces().map_err(|e| e.to_string())?;
            if let Some(focused) = workspaces.iter().find(|workspace| workspace.focused) {
                if let Some(id) = current.return_target(&before, event.container.id, &focused.name)
                {
                    for outcome in ipc
                        .run_command(format!("[con_id={id}] focus"))
                        .map_err(|e| e.to_string())?
                    {
                        outcome.map_err(|e| e.to_string())?;
                    }
                    log::info!("Launcher workspace emptied; returned to Gaming Console");
                }
            }
        }
        // Several closes can already be reflected in the latest tree while
        // their events are queued. Retain their workspace until each close is
        // consumed, rather than losing the last window's origin.
        before.windows.extend(current.windows);
        before.shell = current.shell;
        if closing {
            before.windows.remove(&event.container.id);
        }
    }
    Err("Sway event stream ended".into())
}

pub fn start() {
    if std::env::var_os("SWAYSOCK").is_none() {
        return;
    }
    thread::spawn(|| loop {
        if let Err(error) = watch() {
            log::warn!("Sway application lifecycle: {error}; reconnecting");
        }
        thread::sleep(Duration::from_secs(2));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(windows: &[(i64, &str)]) -> Snapshot {
        Snapshot {
            windows: windows
                .iter()
                .map(|(id, workspace)| (*id, (*workspace).into()))
                .collect(),
            shell: Some(5),
        }
    }
    #[test]
    fn closing_last_steam_window_returns_to_shell() {
        let before = snapshot(&[(10, "2:steam-1"), (5, "1:console")]);
        let after = snapshot(&[(5, "1:console")]);
        assert_eq!(after.return_target(&before, 10, "2:steam-1"), Some(5));
    }
    #[test]
    fn game_or_replacement_window_prevents_return() {
        let before = snapshot(&[(10, "3:steam-2"), (5, "1:console")]);
        let after = snapshot(&[(22, "3:steam-2"), (5, "1:console")]);
        assert_eq!(after.return_target(&before, 10, "3:steam-2"), None);
    }
    #[test]
    fn background_exit_does_not_steal_focus() {
        let before = snapshot(&[(10, "2:steam-1")]);
        let after = snapshot(&[]);
        for focused in ["1:console", "3:steam-2", "4:terminal"] {
            assert_eq!(after.return_target(&before, 10, focused), None);
        }
    }
    #[test]
    fn unrelated_or_unknown_close_never_returns() {
        let before = snapshot(&[(10, "4:terminal")]);
        let after = snapshot(&[]);
        assert_eq!(after.return_target(&before, 10, "2:steam-1"), None);
        assert_eq!(after.return_target(&before, 77, "2:steam-1"), None);
    }
    #[test]
    fn missing_shell_does_not_focus_arbitrary_window() {
        let before = snapshot(&[(10, "2:steam-1")]);
        let mut after = snapshot(&[]);
        after.shell = None;
        assert_eq!(after.return_target(&before, 10, "2:steam-1"), None);
    }
}
