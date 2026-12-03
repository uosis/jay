use {
    crate::it::{test_client::TestClientExt, test_error::TestResult, testrun::TestRun},
    crate::tree::NodeBase,
    std::rc::Rc,
};

testcase!();

/// `focus_last` switches between the last two windows, where `focus_prev` walks back
/// through the history.
async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    let seat = &ds.seat;
    let focus = || seat.get_keyboard_node().node_id();
    seat.set_focus_follows_mouse(false);

    let client = run.create_client()?;
    run.cfg.show_workspace(seat.id(), "1")?;
    let w1 = client.create_window().await?;
    w1.map2().await?;
    let w2 = client.create_window().await?;
    w2.map2().await?;
    let w3 = client.create_window().await?;
    w3.map2().await?;
    client.sync().await;
    let s1 = w1.surface.server.node_id();
    let s2 = w2.surface.server.node_id();
    let s3 = w3.surface.server.node_id();
    tassert_eq!(focus(), s3);

    for _ in 0..3 {
        seat.focus_last();
        client.sync().await;
        tassert_eq!(focus(), s2);
        seat.focus_last();
        client.sync().await;
        tassert_eq!(focus(), s3);
    }

    // after focusing something else, the window before that is the last one
    seat.focus_toplevel(w1.tl.server.clone());
    client.sync().await;
    tassert_eq!(focus(), s1);
    seat.focus_last();
    client.sync().await;
    tassert_eq!(focus(), s3);
    seat.focus_last();
    client.sync().await;
    tassert_eq!(focus(), s1);

    // after walking through the history, the last window is the one that was left
    seat.focus_prev();
    client.sync().await;
    seat.focus_prev();
    client.sync().await;
    let walked = focus();
    seat.focus_last();
    client.sync().await;
    tassert_ne!(focus(), walked);
    seat.focus_last();
    client.sync().await;
    tassert_eq!(focus(), walked);

    Ok(())
}
