//! Tools for configuring workspaces.

use serde::Deserialize;
use serde::Serialize;

/// How workspaces should be ordered in the UI.
#[derive(Serialize, Deserialize, Copy, Clone, Debug, Hash, Eq, PartialEq)]
pub enum WorkspaceDisplayOrder {
    /// Workspaces are not sorted and can be manually dragged.
    Manual,
    /// Workspaces are sorted alphabetically and cannot be manually dragged.
    Sorted,
}

/// Sets how workspaces should be ordered in the UI.
///
/// The default is `WorkspaceDisplayOrder::Manual`.
pub fn set_workspace_display_order(order: WorkspaceDisplayOrder) {
    get!().set_workspace_display_order(order);
}

/// The kind of a [`WorkspaceEvent`].
#[derive(Serialize, Deserialize, Copy, Clone, Debug, Hash, Eq, PartialEq)]
pub enum WorkspaceEventKind {
    /// The workspace was created.
    Created,
    /// The workspace was destroyed.
    Destroyed,
    /// The workspace was renamed. [`WorkspaceEvent::old_name`] is set.
    Renamed,
    /// The workspace became visible on an output.
    Shown,
    /// The workspace stopped being visible.
    Hidden,
}

/// An event in the lifecycle of a workspace.
#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceEvent {
    /// What happened.
    pub kind: WorkspaceEventKind,
    /// The name of the workspace. For renames, the new name.
    pub name: String,
    /// For renames, the previous name.
    pub old_name: Option<String>,
}

/// Registers a callback that is invoked for workspace lifecycle events.
///
/// The callback runs in the config process while the compositor continues. It may spawn
/// processes, query the compositor, etc.
pub fn on_workspace_event<F: FnMut(WorkspaceEvent) + 'static>(f: F) {
    get!().on_workspace_event(f)
}

/// Registers a hook that is invoked for every command that is about to be spawned.
///
/// The hook receives the name of the workspace that has the keyboard focus of the first
/// seat (if any) and may modify the command, e.g. to prepend a wrapper program. The hook is
/// not invoked for commands that have file descriptors attached (such as status commands).
pub fn on_spawn<F: FnMut(Option<&str>, &mut crate::exec::Command) + 'static>(f: F) {
    get!().on_spawn(f)
}
