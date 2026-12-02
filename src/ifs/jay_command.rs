use crate::client::Client;
use crate::leaks::Tracker;
use crate::object::Version;
use crate::wire::JayCommandId;
use crate::wire::jay_command::*;
use jay_proc::Object;
use std::rc::Rc;

/// The result of a command sent to the configuration.
#[derive(Object)]
pub struct JayCommand {
    pub id: JayCommandId,
    pub client: Rc<Client>,
    pub tracker: Tracker<Self>,
    pub version: Version,
    /// The key under which this command waits in `State::config_commands`.
    pub command_id: u64,
}

impl JayCommand {
    pub fn send_done(&self) {
        self.client.event(Done { self_id: self.id });
    }

    pub fn send_failed(&self, msg: &str) {
        self.client.event(Failed {
            self_id: self.id,
            msg,
        });
    }
}

impl JayCommandRequestHandler for JayCommand {
    type Error = !;

    fn destroy(&self, _req: Destroy, _slf: &Rc<Self>) -> Result<(), Self::Error> {
        // A result that arrives later is dropped.
        self.client.state.config_commands.remove(&self.command_id);
        self.client.remove_obj(self);
        Ok(())
    }
}
