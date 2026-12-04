use {
    crate::{
        ifs::zwlr_layer_shell_v1::TOP,
        it::{
            test_client::TestClientExt,
            test_error::TestResult,
            test_ifs::test_layer_surface::{ANCHOR_LEFT, ANCHOR_TOP, TestLayerShellExt},
            testrun::TestRun,
        },
        tree::{ContainerSplit, NodeBase, ToplevelNodeBase},
    },
    std::rc::Rc,
};

testcase!();

const KI_EXCLUSIVE: u32 = 1;

/// Commands run by `jay command` act on the focused window even while a launcher-like
/// layer surface holds the keyboard, whereas actions triggered otherwise find nothing
/// to act on.
async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    let seat = &ds.seat;
    seat.set_focus_follows_mouse(false);

    let client = run.create_client()?;
    run.cfg.show_workspace(seat.id(), "1")?;
    let w1 = client.create_window().await?;
    w1.map2().await?;
    let w2 = client.create_window().await?;
    w2.map2().await?;
    client.sync().await;
    seat.focus_toplevel(w1.tl.server.clone());
    client.sync().await;

    let surface = client.create_surface_ext().await?;
    let ls = client.create_layer_surface(surface.id, TOP, "launcher");
    ls.set_anchor(ANCHOR_TOP | ANCHOR_LEFT);
    ls.set_size(50, 20);
    ls.set_keyboard_interactivity(KI_EXCLUSIVE);
    surface.commit();
    client.sync().await;
    let Some(configure) = ls.configure.get() else {
        bail!("layer surface was not configured");
    };
    ls.ack_configure(configure.serial);
    surface.map(50, 20).await?;
    client.sync().await;
    tassert_eq!(seat.get_keyboard_node().node_id(), surface.server.node_id());

    let parent = || w1.tl.server.tl_data().parent.get().map(|p| p.node_id());
    let before = parent();

    // not a command: the keyboard focus is not part of the tree
    seat.create_split(ContainerSplit::Vertical);
    client.sync().await;
    tassert_eq!(parent(), before);

    // a command acts on the window that had the focus
    run.state.running_command.set(true);
    seat.create_split(ContainerSplit::Vertical);
    run.state.running_command.set(false);
    client.sync().await;
    tassert_ne!(parent(), before);

    // the layer surface still has the keyboard
    tassert_eq!(seat.get_keyboard_node().node_id(), surface.server.node_id());

    // focus changes by commands are not lost either: they apply once the keyboard is free
    run.state.running_command.set(true);
    seat.focus_last();
    run.state.running_command.set(false);
    client.sync().await;
    tassert_eq!(seat.get_keyboard_node().node_id(), surface.server.node_id());
    ls.set_keyboard_interactivity(0);
    surface.commit();
    client.sync().await;
    tassert_eq!(seat.get_keyboard_node().node_id(), w2.surface.server.node_id());
    Ok(())
}
