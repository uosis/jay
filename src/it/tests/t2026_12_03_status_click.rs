use crate::ifs::wl_seat::BTN_LEFT;
use crate::ifs::wl_seat::BTN_RIGHT;
use crate::it::test_error::TestResult;
use crate::it::testrun::DefaultSetup;
use crate::it::testrun::TestRun;
use crate::tree::TreeTimeline::LiveTL;
use jay_config::_private::ipc::StatusTarget;
use std::rc::Rc;

testcase!();

/// A click on the status text reaches the status command as an event for the component
/// under the pointer.
async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;

    // two components of the same width, as the markup of an i3bar status command
    run.state.status_targets.set(Rc::new(vec![
        StatusTarget {
            start: 0,
            end: 8,
            name: Some("volume".to_string()),
            instance: Some("1".to_string()),
        },
        StatusTarget {
            start: 8,
            end: 16,
            name: Some("time".to_string()),
            instance: None,
        },
    ]));
    run.state.set_status("MMMMMMMMWWWWWWWW");
    for _ in 0..20 {
        run.state.idle().await;
        let rd = ds.output.render_data.borrow();
        if rd.status.as_ref().is_some_and(|s| s.tex.texture().is_some()) {
            break;
        }
    }
    let (x1, x2, y) = {
        let rd = ds.output.render_data.borrow();
        let Some(status) = &rd.status else {
            bail!("there is no status");
        };
        let Some(texture) = status.tex.texture() else {
            bail!("the status was not rendered");
        };
        let scale = ds.output.node_state[LiveTL].scale.get().to_f64();
        let width = (texture.size().0 as f64 / scale).round() as i32;
        let bar = ds.output.node_state[LiveTL].rects.bar_rel.get();
        (status.tex_x, status.tex_x + width, bar.y1() + 1)
    };
    // the status reaches the end of the bar: the padding is a part of its markup, so that
    // the background of the last component covers it
    let bar = ds.output.node_state[LiveTL].rects.bar_rel.get();
    tassert_eq!(bar.x2(), x2);

    let width = x2 - x1;
    click(&run, &ds, x1 + width / 4, y, BTN_LEFT).await;
    click(&run, &ds, x1 + width * 3 / 4, y, BTN_RIGHT).await;
    let clicks = run.cfg.status_clicks.borrow().clone();
    if clicks.len() != 2 {
        bail!("clicks: {clicks:?}");
    }
    tassert!(clicks[0].contains(r#""name":"volume""#) && clicks[0].contains(r#""instance":"1""#));
    tassert!(clicks[0].contains(r#""button":1"#));
    tassert!(clicks[1].contains(r#""name":"time""#) && clicks[1].contains(r#""button":3"#));
    for click in &clicks {
        if serde_json::from_str::<serde_json::Value>(click).is_err() {
            bail!("not json: {click}");
        }
    }

    // scrolling is button 4 and 5, and does not switch workspaces
    ds.mouse.abs(&ds.connector, (x1 + width / 4) as f64, y as f64);
    run.sync().await;
    ds.mouse.scroll(-1);
    run.state.idle().await;
    ds.mouse.scroll(1);
    run.state.idle().await;
    let clicks = run.cfg.status_clicks.borrow().clone();
    if clicks.len() != 4 || !clicks[2].contains(r#""button":4"#) || !clicks[3].contains(r#""button":5"#) {
        bail!("clicks: {clicks:?}");
    }

    // clicks next to the status are not for the command
    click(&run, &ds, x1 - 10, y, BTN_LEFT).await;
    tassert_eq!(run.cfg.status_clicks.borrow().len(), 4);
    Ok(())
}

async fn click(run: &TestRun, ds: &DefaultSetup, x: i32, y: i32, button: u32) {
    ds.mouse.abs(&ds.connector, x as f64, y as f64);
    run.sync().await;
    drop(ds.mouse.click(button));
    run.state.idle().await;
}
