use crate::it::test_client::TestClientExt;
use crate::it::test_error::TestResult;
use crate::it::testrun::TestRun;
use crate::tree::NodeBase;
use crate::tree::TreeTimeline::LiveTL;
use std::rc::Rc;

testcase!();

/// Test that the first container of a workspace starts in mono mode if asked to.
async fn test(run: Rc<TestRun>) -> TestResult {
    let _ds = run.create_default_setup().await?;
    run.cfg.set_workspace_mono(true)?;

    let client = run.create_client()?;

    let win1 = client.create_window().await?;
    win1.map2().await?;
    let win2 = client.create_window().await?;
    win2.map2().await?;
    client.sync().await;

    let container = win1.tl.container_parent()?;
    tassert_eq!(container.node_id(), win2.tl.container_parent()?.node_id());
    tassert_eq!(container.node_state[LiveTL].num_children.get(), 2);
    tassert!(container.node_state[LiveTL].mono_child.is_some());

    Ok(())
}
