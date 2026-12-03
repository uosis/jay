use crate::it::test_client::TestClientExt;
use crate::it::test_error::TestResult;
use crate::it::testrun::TestRun;
use crate::tree::ToplevelNodeBase;
use jay_config::Axis;
use std::rc::Rc;

testcase!();

/// Test that containers can have title formats, which `%title` of is the generated title.
async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    let client = run.create_client()?;

    let win1 = client.create_window().await?;
    win1.map2().await?;
    run.cfg.create_split(ds.seat.id(), Axis::Vertical)?;
    client.sync().await;

    let container = win1.tl.container_parent()?;
    container.tl_data().set_title_format(Some("named: %title".to_string()));
    container.update_title();
    tassert!(container.tl_data().title.borrow().starts_with("named: V["));

    // changes of the children keep the format
    let win2 = client.create_window().await?;
    win2.map2().await?;
    client.sync().await;
    tassert!(container.tl_data().title.borrow().starts_with("named: "));

    container.tl_data().set_title_format(None);
    container.update_title();
    tassert!(!container.tl_data().title.borrow().starts_with("named: "));

    Ok(())
}
