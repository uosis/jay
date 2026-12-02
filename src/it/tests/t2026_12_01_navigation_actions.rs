use crate::it::test_client::TestClientExt;
use crate::it::test_error::TestResult;
use crate::it::test_utils::test_window::TestWindow;
use crate::it::testrun::TestRun;
use crate::tree::Direction;
use crate::tree::NodeBase;
use jay_config::Axis;
use std::rc::Rc;

testcase!();

/// Tests focus-child, relative and previous workspaces, and toggling marks.
async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    let seat = &ds.seat;
    let client = run.create_client()?;

    // Workspaces are visited in display (alphabetical) order and wrap around.
    let mut windows = vec![];
    for name in ["1", "2", "3"] {
        run.cfg.show_workspace(seat.id(), name)?;
        let win = client.create_window().await?;
        win.map2().await?;
        client.sync().await;
        windows.push(win);
    }
    let current = || {
        seat.get_keyboard_workspace()
            .map(|ws| ws.name().to_string())
    };
    tassert_eq!(current(), Some("3".to_string()));
    seat.show_relative_workspace(true, false);
    client.sync().await;
    tassert_eq!(current(), Some("1".to_string()));
    seat.show_relative_workspace(false, false);
    client.sync().await;
    tassert_eq!(current(), Some("3".to_string()));
    seat.show_relative_workspace(false, false);
    client.sync().await;
    tassert_eq!(current(), Some("2".to_string()));

    // The previously shown workspace
    seat.show_previous_workspace(false);
    client.sync().await;
    tassert_eq!(current(), Some("3".to_string()));
    seat.show_previous_workspace(false);
    client.sync().await;
    tassert_eq!(current(), Some("2".to_string()));

    // The window comes along
    seat.show_relative_workspace(true, true);
    client.sync().await;
    tassert_eq!(current(), Some("3".to_string()));
    tassert_eq!(windows[1].workspace_id(), windows[2].workspace_id());
    tassert_eq!(
        seat.get_keyboard_node().node_id(),
        windows[1].surface.server.node_id()
    );

    // Workspace 2 is empty now and gone, so there is no previous workspace to go back to
    seat.show_previous_workspace(false);
    client.sync().await;
    tassert_eq!(current(), Some("3".to_string()));

    // Moving back to the workspace shown before
    run.cfg.show_workspace(seat.id(), "1")?;
    client.sync().await;
    run.cfg.show_workspace(seat.id(), "3")?;
    client.sync().await;
    seat.show_previous_workspace(true);
    client.sync().await;
    tassert_eq!(current(), Some("1".to_string()));
    tassert_eq!(windows[1].workspace_id(), windows[0].workspace_id());

    // focus-child undoes focus-parent
    run.cfg.show_workspace(seat.id(), "3")?;
    client.sync().await;
    let w3b = client.create_window().await?;
    w3b.map2().await?;
    client.sync().await;
    let w3c = client.create_window().await?;
    w3c.map2().await?;
    client.sync().await;
    w3b.tl.server.node_do_focus(seat, Direction::Unspecified);
    run.cfg.create_split(seat.id(), Axis::Vertical)?;
    client.sync().await;
    let w3d = client.create_window().await?;
    w3d.map2().await?;
    client.sync().await;
    let nested = w3d.tl.container_parent()?;
    let kb = || seat.get_keyboard_node().node_id();
    tassert_eq!(kb(), w3d.surface.server.node_id());
    seat.focus_parent();
    tassert_eq!(kb(), nested.node_id());
    seat.focus_child();
    tassert_eq!(kb(), w3d.surface.server.node_id());
    // The most recently focused child is the target, not the first one
    w3b.tl.server.node_do_focus(seat, Direction::Unspecified);
    seat.focus_parent();
    tassert_eq!(kb(), nested.node_id());
    seat.focus_child();
    tassert_eq!(kb(), w3b.surface.server.node_id());

    // A mark toggles between the marked window and the previous one
    let a: &TestWindow = &w3b;
    let b: &TestWindow = &w3c;
    let key = kbvm::Keycode::from_evdev(30);
    a.tl.server.node_do_focus(seat, Direction::Unspecified);
    seat.create_mark(key);
    b.tl.server.node_do_focus(seat, Direction::Unspecified);
    seat.jump_to_mark_toggle(key);
    tassert_eq!(kb(), a.surface.server.node_id());
    seat.jump_to_mark_toggle(key);
    tassert_eq!(kb(), b.surface.server.node_id());
    Ok(())
}
