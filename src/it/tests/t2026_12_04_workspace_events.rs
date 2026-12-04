use crate::it::test_client::TestClientExt;
use crate::it::test_error::TestResult;
use crate::it::testrun::TestRun;
use jay_config::workspace::WorkspaceEvent;
use jay_config::workspace::WorkspaceEventKind::*;
use std::rc::Rc;

testcase!();

fn ev(
    kind: jay_config::workspace::WorkspaceEventKind,
    name: &str,
    old: Option<&str>,
) -> WorkspaceEvent {
    WorkspaceEvent {
        kind,
        name: name.to_string(),
        old_name: old.map(|s| s.to_string()),
    }
}

fn has(events: &[WorkspaceEvent], e: &WorkspaceEvent) -> bool {
    events.contains(e)
}

async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    run.cfg.take_workspace_events();

    // Creating and showing a workspace.
    run.cfg.show_workspace(ds.seat.id(), "u@a")?;
    let events = run.cfg.take_workspace_events();
    tassert!(has(&events, &ev(Created, "u@a", None)));
    tassert!(has(&events, &ev(Shown, "u@a", None)));

    // The focused workspace name is reported.
    tassert_eq!(
        run.cfg.get_seat_keyboard_workspace_name(ds.seat.id())?,
        Some("u@a".to_string())
    );

    // Renaming.
    let client = run.create_client()?;
    let win = client.create_window().await?;
    win.map().await?;
    run.cfg.take_workspace_events();
    run.cfg.rename_workspace("u@a", "u@b")?;
    let events = run.cfg.take_workspace_events();
    tassert!(has(&events, &ev(Renamed, "u@b", Some("u@a"))));
    tassert_eq!(
        run.cfg.get_seat_keyboard_workspace_name(ds.seat.id())?,
        Some("u@b".to_string())
    );

    // Switching away hides the workspace; it survives because it has a window.
    run.cfg.show_workspace(ds.seat.id(), "other")?;
    let events = run.cfg.take_workspace_events();
    tassert!(has(&events, &ev(Hidden, "u@b", None)));
    tassert!(has(&events, &ev(Shown, "other", None)));
    tassert!(!events.iter().any(|e| e.kind == Destroyed));

    // The empty workspace "other" is destroyed when it is left.
    run.cfg.show_workspace(ds.seat.id(), "u@b")?;
    let events = run.cfg.take_workspace_events();
    tassert!(has(&events, &ev(Destroyed, "other", None)));
    tassert!(has(&events, &ev(Shown, "u@b", None)));

    Ok(())
}
