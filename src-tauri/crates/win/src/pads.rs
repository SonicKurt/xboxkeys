//! One virtual controller.

use std::sync::Arc;

use vigem_client::{Client, Error, TargetId, XButtons, XGamepad, Xbox360Wired};
use xboxkeys_core::mapper::PadState;

pub struct Pad {
    target: Xbox360Wired<Arc<Client>>,
    sent: Option<PadState>,
    /// The place that games see the controller in, from 0 to 3.
    pub slot: Option<u32>,
}

impl Pad {
    /// Plugs in a controller. It is unplugged when the pad is dropped.
    pub fn plug(client: &Arc<Client>) -> Result<Self, Error> {
        let mut target = Xbox360Wired::new(Arc::clone(client), TargetId::XBOX360_WIRED);
        target.plugin()?;
        // Waiting keeps the controllers in the order of the players. Old drivers cannot wait,
        // and then `send` tries again until the controller is ready.
        let _ = target.wait_ready();
        Ok(Self {
            target,
            sent: None,
            slot: None,
        })
    }

    pub fn send(&mut self, state: PadState) -> Result<(), Error> {
        if self.sent == Some(state) {
            return Ok(());
        }
        let gamepad = XGamepad {
            buttons: XButtons { raw: state.buttons },
            left_trigger: state.left_trigger,
            right_trigger: state.right_trigger,
            thumb_lx: state.left_x,
            thumb_ly: state.left_y,
            thumb_rx: state.right_x,
            thumb_ry: state.right_y,
        };
        match self.target.update(&gamepad) {
            Ok(()) => self.sent = Some(state),
            Err(Error::TargetNotReady) => {}
            Err(error) => return Err(error),
        }
        Ok(())
    }

    /// What games see.
    pub fn state(&self) -> PadState {
        self.sent.unwrap_or_default()
    }

    /// Whether the controller was not ready for its first state yet.
    pub fn is_behind(&self) -> bool {
        self.sent.is_none()
    }

    /// Asks which place Windows gave the controller. Gives true when it becomes known.
    pub fn find_slot(&mut self) -> bool {
        if self.slot.is_none() {
            self.slot = self.target.get_user_index().ok().filter(|slot| *slot < 4);
            return self.slot.is_some();
        }
        false
    }
}
