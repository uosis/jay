use crate::cli::GlobalArgs;
use crate::tools::tool_client::Handle;
use crate::tools::tool_client::ToolClient;
use crate::tools::tool_client::with_tool_client;
use crate::wire::jay_command;
use crate::wire::jay_compositor;
use clap::Args;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Args, Debug)]
pub struct CommandArgs {
    /// The command.
    ///
    /// The configuration decides what commands mean. The toml configuration accepts
    /// anything that is valid as an action, in the same form as in the config file, for
    /// example `focus-left` or `{ type = "show-workspace", name = "2" }`.
    ///
    /// Several arguments are joined with spaces.
    #[clap(required = true)]
    command: Vec<String>,
}

pub fn main(_global: GlobalArgs, args: CommandArgs) {
    with_tool_client(async move |tc| {
        let command = Command { tc: tc.clone() };
        command.run(args).await;
    });
}

struct Command {
    tc: Rc<ToolClient>,
}

impl Command {
    async fn run(self, args: CommandArgs) {
        let tc = &self.tc;
        let comp = tc.jay_compositor().await;
        let id = tc.id();
        let command = args.command.join(" ");
        tc.send(jay_compositor::RunCommand {
            self_id: comp,
            id,
            command: &command,
        });
        let result = Rc::new(Cell::new(None));
        jay_command::Done::handle(tc, id, result.clone(), |result, _| {
            result.set(Some(Ok(())));
        });
        jay_command::Failed::handle(tc, id, result.clone(), |result, ev| {
            result.set(Some(Err(ev.msg.to_string())));
        });
        // The configuration answers before the compositor handles the round trip.
        tc.round_trip().await;
        match result.take() {
            Some(Ok(())) => {}
            Some(Err(msg)) => fatal!("{}", msg),
            None => fatal!("The compositor did not report a result"),
        }
    }
}
