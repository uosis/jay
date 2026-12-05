use crate::it::test_client::TestClientExt;
use crate::it::test_error::TestResult;
use crate::it::testrun::TestRun;
use crate::tree::TreeTimeline::LiveTL;
use std::rc::Rc;

testcase!();

async fn test(run: Rc<TestRun>) -> TestResult {
    let ds = run.create_default_setup().await?;
    let output = &ds.output;
    run.cfg.show_workspace(ds.seat.id(), "1")?;
    let client = run.create_client()?;
    let window = client.create_window().await?;
    window.map().await?;
    run.cfg.show_workspace(ds.seat.id(), "2")?;
    run.state.set_status("status text");
    run.state.idle().await;
    {
        let rd = output.render_data.borrow();
        let Some(status) = &rd.status else {
            bail!("Output has no status render data");
        };
        let Some(tex) = status.tex.texture() else {
            bail!("Status has no texture");
        };
        let (width, _) = tex.size();
        // the status reaches the end of the bar: the padding of an i3bar status command is a
        // part of its markup, so that the background of its last component covers it
        let bar = output.node_state[LiveTL].rects.bar_rel.get();
        tassert_eq!(status.tex_x + width, bar.width());
    }
    // spaces and backgrounds without ink are a part of the status: the padding of an i3bar
    // status command is in the text of its components
    let mut widths = vec![];
    for text in [
        r##"<span bgcolor="#ff0000">padding</span>"##,
        r##"<span bgcolor="#ff0000"> padding </span>"##,
    ] {
        run.state.set_status(text);
        run.state.idle().await;
        let rd = output.render_data.borrow();
        let Some(tex) = rd.status.as_ref().and_then(|s| s.tex.texture()) else {
            bail!("Status has no texture");
        };
        widths.push(tex.size().0);
    }
    tassert!(widths[1] > widths[0]);
    run.cfg.set_scale(output, 1.5)?;
    run.state.idle().await;

    let bar = output.node_state[LiveTL].rects.bar_rel.get();
    {
        let rd = output.render_data.borrow();
        tassert_eq!(rd.titles.len(), 2);
        let mut prev_x2 = 0;
        for title in &rd.titles {
            tassert!(title.x1 >= prev_x2);
            tassert!(title.tex_x > title.x1);
            let (width, _) = title.tex.size();
            let logical = (width as f64 / 1.5).round() as i32;
            prev_x2 = title.tex_x + logical;
        }
        let Some(status) = &rd.status else {
            bail!("Output has no status render data");
        };
        let Some(tex) = status.tex.texture() else {
            bail!("Status has no texture");
        };
        let (width, _) = tex.size();
        let logical = (width as f64 / 1.5).round() as i32;
        tassert!(logical > 0);
        tassert!(status.tex_x > prev_x2);
        tassert_eq!(status.tex_x + logical, bar.width());
    }

    run.cfg.show_workspace(ds.seat.id(), "1")?;
    run.cfg.set_fullscreen(ds.seat.id(), true)?;
    tassert!(output.has_fullscreen(LiveTL));
    run.state.set_status("fullscreen status");
    run.state.idle().await;
    run.cfg.set_fullscreen(ds.seat.id(), false)?;
    run.state.idle().await;
    tassert!(!output.has_fullscreen(LiveTL));

    run.cfg.set_show_bar(false)?;
    run.state.idle().await;
    {
        let rd = output.render_data.borrow();
        tassert!(rd.titles.is_empty());
        tassert!(rd.active_workspace.is_none());
        tassert!(rd.inactive_workspaces.is_empty());
    }
    tassert!(output.node_state[LiveTL].rects.bar_rel.get().is_empty());

    run.cfg.set_show_bar(true)?;
    run.state.idle().await;
    tassert_eq!(output.render_data.borrow().titles.len(), 1);

    Ok(())
}
