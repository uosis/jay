use crate::it::test_client::TestClientExt;
use crate::it::test_error::TestResult;
use crate::it::testrun::TestRun;
use crate::tree::Node;
use jay_config::keyboard::syms::SYM_a;
use std::rc::Rc;

testcase!();

const KEY_A: u32 = 30;

async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    let seat = &ds.seat;
    run.cfg.add_shortcut(seat.id(), SYM_a)?;

    let client = run.create_client()?;
    let tseat = client.get_default_seat().await?;
    let win = client.create_window().await?;
    win.map2().await?;
    let other = client.create_window().await?;
    other.map2().await?;
    seat.focus_node(win.surface.server.clone() as Rc<dyn Node>);
    client.sync().await;

    let invoked = || {
        run.cfg
            .invoked_shortcuts
            .contains(&(seat.id(), SYM_a.into()))
    };

    // without an inhibitor, the shortcut works
    run.cfg.invoked_shortcuts.clear();
    ds.kb.press(KEY_A);
    client.sync().await;
    tassert!(invoked());

    // the inhibitor is active at once, as its surface has the focus
    let inhibitor = client.inhibit_shortcuts(&win.surface, &tseat.seat);
    let active = inhibitor.active.expect()?;
    client.sync().await;
    active.next()?;
    tassert!(seat.shortcuts_inhibitor.is_some());
    run.cfg.invoked_shortcuts.clear();
    ds.kb.press(KEY_A);
    client.sync().await;
    tassert!(!invoked());

    // it ends when the focus moves to another window, and starts again when it returns
    let inactive = inhibitor.inactive.expect()?;
    seat.focus_node(other.surface.server.clone() as Rc<dyn Node>);
    client.sync().await;
    inactive.next()?;
    tassert!(seat.shortcuts_inhibitor.is_none());
    ds.kb.press(KEY_A);
    client.sync().await;
    tassert!(invoked());
    seat.focus_node(win.surface.server.clone() as Rc<dyn Node>);
    client.sync().await;
    active.next()?;
    tassert!(seat.shortcuts_inhibitor.is_some());

    // and when the client lets go of it
    inhibitor.destroy();
    client.sync().await;
    tassert!(seat.shortcuts_inhibitor.is_none());
    run.cfg.invoked_shortcuts.clear();
    ds.kb.press(KEY_A);
    client.sync().await;
    tassert!(invoked());

    Ok(())
}
