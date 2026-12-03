use crate::ifs::jay_tree_query::TREE_TY_WORKSPACE;
use crate::ifs::jay_tree_query::TREE_TY_XDG_TOPLEVEL;
use crate::it::test_client::TestClientExt;
use crate::it::test_error::TestResult;
use crate::it::testrun::TestRun;
use std::rc::Rc;

testcase!();

/// A tree query says which nodes have the keyboard focus: the window, and the
/// workspace it is on, or the workspace alone while that has no windows.
async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    let seat_id = ds.seat.id();
    let client = run.create_client()?;
    let query = client.create_tree_query();

    run.cfg.show_workspace(seat_id, "with-window")?;
    let window = client.create_window().await?;
    window.map2().await?;
    client.sync().await;

    query.set_root_display();
    query.set_recursive(true);
    query.execute();
    client.sync().await;
    tassert!(query.done.get());
    let focused = query.focused.borrow().clone();
    let windows = focused
        .iter()
        .filter(|(ty, _)| *ty == TREE_TY_XDG_TOPLEVEL)
        .count();
    let workspaces: Vec<_> = focused
        .iter()
        .filter(|(ty, _)| *ty == TREE_TY_WORKSPACE)
        .map(|(_, name)| name.as_deref())
        .collect();
    tassert_eq!(windows, 1);
    tassert_eq!(workspaces, [Some("with-window")]);

    run.cfg.show_workspace(seat_id, "empty")?;
    client.sync().await;
    query.execute();
    client.sync().await;
    tassert!(query.done.get());
    let focused = query.focused.borrow().clone();
    let windows = focused
        .iter()
        .filter(|(ty, _)| *ty == TREE_TY_XDG_TOPLEVEL)
        .count();
    let workspaces: Vec<_> = focused
        .iter()
        .filter(|(ty, _)| *ty == TREE_TY_WORKSPACE)
        .map(|(_, name)| name.as_deref())
        .collect();
    tassert_eq!(windows, 0);
    tassert_eq!(workspaces, [Some("empty")]);

    Ok(())
}
