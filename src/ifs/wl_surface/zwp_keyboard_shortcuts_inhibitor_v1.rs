use crate::client::Client;
use crate::ifs::wl_seat::WlSeatGlobal;
use crate::ifs::wl_surface::WlSurface;
use crate::leaks::Tracker;
use crate::object::BreakLoops;
use crate::object::Version;
use crate::wire::ZwpKeyboardShortcutsInhibitorV1Id;
use crate::wire::zwp_keyboard_shortcuts_inhibitor_v1::*;
use jay_proc::Object;
use std::cell::Cell;
use std::rc::Rc;

/// Asks the compositor to leave the shortcuts to the surface while it has the keyboard
/// focus of the seat.
///
/// The inhibitor is active exactly as long as the surface has the keyboard focus of the
/// seat. The client is told when that changes. Only clients with the
/// `shortcuts-inhibit` capability get the global that creates inhibitors.
#[derive(Object)]
#[break_loops]
pub struct ZwpKeyboardShortcutsInhibitorV1 {
    pub id: ZwpKeyboardShortcutsInhibitorV1Id,
    pub client: Rc<Client>,
    pub seat: Rc<WlSeatGlobal>,
    pub surface: Rc<WlSurface>,
    pub active: Cell<bool>,
    pub tracker: Tracker<Self>,
    pub version: Version,
}

impl ZwpKeyboardShortcutsInhibitorV1RequestHandler for ZwpKeyboardShortcutsInhibitorV1 {
    type Error = !;

    fn destroy(&self, _req: Destroy, _slf: &Rc<Self>) -> Result<(), Self::Error> {
        self.detach();
        self.client.remove_obj(self);
        Ok(())
    }
}

impl ZwpKeyboardShortcutsInhibitorV1 {
    pub fn install(self: &Rc<Self>) {
        self.surface
            .shortcuts_inhibitors
            .insert(self.seat.id(), self.clone());
        if self.seat.keyboard_node_is_surface(&self.surface) {
            self.activate();
        }
    }

    /// The surface got the keyboard focus of the seat.
    pub fn activate(self: &Rc<Self>) {
        if self.active.replace(true) {
            return;
        }
        self.seat.shortcuts_inhibitor.set(Some(self.clone()));
        self.client.event(Active { self_id: self.id });
    }

    /// The surface lost the keyboard focus of the seat, or is gone.
    pub fn deactivate(&self) {
        if !self.active.replace(false) {
            return;
        }
        self.seat.shortcuts_inhibitor.take();
        self.client.event(Inactive { self_id: self.id });
    }

    fn detach(&self) {
        // the client asked for this: it knows that the shortcuts are back
        if self.active.replace(false) {
            self.seat.shortcuts_inhibitor.take();
        }
        self.surface.shortcuts_inhibitors.remove(&self.seat.id());
    }
}

impl BreakLoops for ZwpKeyboardShortcutsInhibitorV1 {
    fn break_loops(self: Rc<Self>) {
        self.detach();
    }
}
