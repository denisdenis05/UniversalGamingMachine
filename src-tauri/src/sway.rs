use crate::config::WindowMatch;
use swayipc::{Connection, Node};

fn matches(node: &Node, w: &WindowMatch, workspace: Option<&str>) -> bool {
    w.app_id
        .as_ref()
        .is_none_or(|s| node.app_id.as_ref() == Some(s))
        && w.class.as_ref().is_none_or(|s| {
            node.window_properties
                .as_ref()
                .and_then(|p| p.class.as_ref())
                == Some(s)
        })
        && w.title
            .as_ref()
            .is_none_or(|s| node.name.as_ref() == Some(s))
        && w.workspace.as_deref().is_none_or(|s| workspace == Some(s))
}
fn collect(node: &Node, w: &WindowMatch, parent_workspace: Option<&str>, ids: &mut Vec<i64>) {
    let workspace = if node.node_type == swayipc::NodeType::Workspace {
        node.name.as_deref()
    } else {
        parent_workspace
    };
    if (node.app_id.is_some() || node.window_properties.is_some()) && matches(node, w, workspace) {
        ids.push(node.id);
    }
    for child in node.nodes.iter().chain(&node.floating_nodes) {
        collect(child, w, workspace, ids);
    }
}
pub fn restore(w: &WindowMatch) -> Result<bool, String> {
    if std::env::var_os("SWAYSOCK").is_none() {
        return Ok(false);
    }
    let mut ipc = Connection::new().map_err(|e| format!("Sway IPC: {e}"))?;
    let tree = ipc.get_tree().map_err(|e| e.to_string())?;
    let mut ids = Vec::new();
    collect(&tree, w, None, &mut ids);
    match ids.as_slice() {
        [] => Ok(false),
        [id] => {
            for outcome in ipc.run_command(format!("[con_id={id}] focus")).map_err(|e| e.to_string())? {
                outcome.map_err(|e| e.to_string())?;
            }
            Ok(true)
        }
        _ => Err("Multiple windows match this launcher. Configure unique metadata or a workspace before restoring".into()),
    }
}

pub fn workspace(index: usize) -> Result<(), String> {
    if std::env::var_os("SWAYSOCK").is_none() {
        return Ok(());
    }
    let destination = if index == 0 { "2:steam-1" } else { "3:steam-2" };
    let mut ipc = Connection::new().map_err(|e| format!("Sway IPC: {e}"))?;
    for result in ipc
        .run_command(format!("workspace {destination}"))
        .map_err(|e| e.to_string())?
    {
        result.map_err(|e| e.to_string())?;
    }
    Ok(())
}
/// Native Wayland app IDs vary with GTK/Tauri; XWayland exposes a class instead.
pub(crate) fn is_shell(node: &Node) -> bool {
    matches!(
        node.app_id.as_deref(),
        Some("gaming-console" | "org.gamingconsole.shell")
    ) || matches!(
        node.window_properties
            .as_ref()
            .and_then(|p| p.class.as_deref()),
        Some("gaming-console" | "org.gamingconsole.shell")
    )
}

pub(crate) fn shell_id(tree: &Node) -> Option<i64> {
    fn collect_shell(node: &Node, ids: &mut Vec<i64>) {
        if is_shell(node) {
            ids.push(node.id);
        }
        for child in node.nodes.iter().chain(&node.floating_nodes) {
            collect_shell(child, ids);
        }
    }
    let mut ids = Vec::new();
    collect_shell(tree, &mut ids);
    // Avoid focusing an arbitrary instance when identification is ambiguous.
    if ids.len() == 1 {
        Some(ids[0])
    } else {
        None
    }
}

pub fn home() {
    if let Ok(mut ipc) = Connection::new() {
        if let Ok(tree) = ipc.get_tree() {
            if let Some(id) = shell_id(&tree) {
                let _ = ipc.run_command(format!("[con_id={id}] focus"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(id: i64, name: &str, kind: &str) -> serde_json::Value {
        serde_json::json!({"id":id,"name":name,"type":kind,"border":"none","current_border_width":0,"layout":"splith","orientation":"none","rect":{"x":0,"y":0,"width":1920,"height":1080},"window_rect":{"x":0,"y":0,"width":1920,"height":1080},"deco_rect":{"x":0,"y":0,"width":0,"height":0},"geometry":{"x":0,"y":0,"width":1920,"height":1080},"urgent":false,"focused":false,"focus":[],"nodes":[],"floating_nodes":[],"sticky":false})
    }
    #[test]
    fn home_recognizes_wayland_ids_and_x11_class() {
        let mut shell = node(5, "Gaming Console", "con");
        for app_id in ["gaming-console", "org.gamingconsole.shell"] {
            shell["app_id"] = app_id.into();
            let parsed: Node = serde_json::from_value(shell.clone()).unwrap();
            assert_eq!(shell_id(&parsed), Some(5));
        }
        shell["app_id"] = serde_json::Value::Null;
        shell["window_properties"] = serde_json::json!({"class":"gaming-console"});
        let parsed: Node = serde_json::from_value(shell.clone()).unwrap();
        assert_eq!(shell_id(&parsed), Some(5));
        shell["window_properties"] = serde_json::json!({"class":"Steam"});
        let parsed: Node = serde_json::from_value(shell).unwrap();
        assert_eq!(shell_id(&parsed), None);
    }
    #[test]
    fn duplicate_shell_ids_are_not_focused_arbitrarily() {
        let mut shell = node(5, "Gaming Console", "con");
        shell["app_id"] = "gaming-console".into();
        let mut other = shell.clone();
        other["id"] = 6.into();
        let mut root = node(0, "root", "root");
        root["nodes"] = serde_json::json!([shell, other]);
        let parsed: Node = serde_json::from_value(root).unwrap();
        assert_eq!(shell_id(&parsed), None);
    }
    #[test]
    fn exact_metadata_and_workspace_select_one_account() {
        let mut a = node(10, "Steam", "con");
        a["window_properties"] = serde_json::json!({"class":"Steam"});
        let mut b = a.clone();
        b["id"] = 20.into();
        let mut wa = node(1, "2:steam-1", "workspace");
        wa["nodes"] = serde_json::json!([a]);
        let mut wb = node(2, "3:steam-2", "workspace");
        wb["floating_nodes"] = serde_json::json!([b]);
        let mut root = node(0, "root", "root");
        root["nodes"] = serde_json::json!([wa, wb]);
        let tree: Node = serde_json::from_value(root).unwrap();
        let mut matcher = WindowMatch {
            app_id: None,
            class: Some("Steam".into()),
            title: None,
            workspace: Some("3:steam-2".into()),
        };
        let mut ids = vec![];
        collect(&tree, &matcher, None, &mut ids);
        assert_eq!(ids, vec![20]);
        matcher.workspace = None;
        ids.clear();
        collect(&tree, &matcher, None, &mut ids);
        assert_eq!(ids.len(), 2);
        matcher.class = Some("Ste.*".into());
        ids.clear();
        collect(&tree, &matcher, None, &mut ids);
        assert!(ids.is_empty());
    }
}

pub fn emulator_workspace() -> Result<(), String> {
    if std::env::var_os("SWAYSOCK").is_none() {
        return Ok(());
    }
    let mut connection = Connection::new().map_err(|error| error.to_string())?;
    for result in connection
        .run_command("workspace 4:emulators")
        .map_err(|error| error.to_string())?
    {
        result.map_err(|error| error.to_string())?;
    }
    Ok(())
}
