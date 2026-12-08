use crate::client::Client;
use crate::it::test_client::TestClient;
use crate::it::test_error::TestErrorError;
use crate::it::test_ifs::test_seat::TestSeat;
use crate::it::test_ifs::test_surface::TestSurface;
use crate::it::test_utils::test_expected_event::TEEH;
use crate::wire::ZwpKeyboardShortcutsInhibitorV1Id;
use crate::wire::zwp_keyboard_shortcuts_inhibitor_v1::*;
use std::rc::Rc;

pub struct TestKeyboardShortcutsInhibitor {
    pub id: ZwpKeyboardShortcutsInhibitorV1Id,
    pub client: Rc<Client>,
    pub active: TEEH<Active>,
    pub inactive: TEEH<Inactive>,
}

impl TestKeyboardShortcutsInhibitor {
    pub fn destroy(&self) {
        self.client
            .send_zwp_keyboard_shortcuts_inhibitor_v1_destroy(self.id);
    }
}

synthetic_event_handler!(TestKeyboardShortcutsInhibitor);

impl ZwpKeyboardShortcutsInhibitorV1EventHandler for TestKeyboardShortcutsInhibitor {
    type Error = TestErrorError;

    fn active(&self, ev: Active, _slf: &Rc<Self>) -> Result<(), Self::Error> {
        self.active.push(ev);
        Ok(())
    }

    fn inactive(&self, ev: Inactive, _slf: &Rc<Self>) -> Result<(), Self::Error> {
        self.inactive.push(ev);
        Ok(())
    }
}

impl TestClient {
    pub fn inhibit_shortcuts(
        &self,
        surface: &TestSurface,
        seat: &TestSeat,
    ) -> Rc<TestKeyboardShortcutsInhibitor> {
        let client = &self.client;
        let id = client
            .send_zwp_keyboard_shortcuts_inhibit_manager_v1_inhibit_shortcuts(surface.id, seat.id);
        let inhibitor = Rc::new(TestKeyboardShortcutsInhibitor {
            id,
            client: client.clone(),
            active: Default::default(),
            inactive: Default::default(),
        });
        client.set_synthetic_event_handler(id, &inhibitor);
        inhibitor
    }
}
