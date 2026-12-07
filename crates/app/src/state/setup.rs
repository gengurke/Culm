//! The setup popup (F7.9): once on the first start, with the game it found and the CurseForge
//! key; later, from the "no key" hints and Settings, with the key alone. Never blocks: closing
//! it any way is "skip", and only a key CurseForge did not reject is kept.

use super::{State, Tone};
use crate::backend::KeyCheck;
use rune::TextEdit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupMode {
    /// The first start: the game, then the key.
    FirstRun,
    /// From a hint or Settings: the key alone.
    KeyOnly,
}

/// What CurseForge said about the key in the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Empty,
    Checking,
    Valid,
    Rejected,
    /// No answer: the key is kept and simply used once Culm is online.
    Offline,
}

#[derive(Debug, Clone)]
pub struct Setup {
    pub mode: SetupMode,
    pub check: KeyState,
    /// "Change" on an accepted key: show the field again.
    pub changing: bool,
}

impl Setup {
    pub fn new(mode: SetupMode) -> Setup {
        Setup {
            mode,
            check: KeyState::Empty,
            changing: false,
        }
    }

    /// Whether closing now keeps the key: one CurseForge accepted, or could not be asked about.
    pub fn keeps_key(&self) -> bool {
        matches!(self.check, KeyState::Valid | KeyState::Offline)
    }
}

impl State {
    pub(super) fn open_setup(&mut self, mode: SetupMode) {
        self.menu = None;
        self.setup = Some(Setup::new(mode));
        self.setup_key = TextEdit::new("").secure();
        self.setup_key.focused = true;
    }

    /// The setup popup's key as it would be saved.
    pub fn setup_key_text(&self) -> &str {
        self.setup_key.text.trim()
    }

    /// The key field changed: ask CurseForge about it once typing pauses.
    pub(super) fn setup_key_edited(&mut self) {
        let key = self.setup_key_text().to_string();
        let Some(setup) = &mut self.setup else {
            return;
        };
        setup.changing = true;
        if key.is_empty() {
            setup.check = KeyState::Empty;
            self.key_check.cancel();
            return;
        }
        setup.check = KeyState::Checking;
        let b = self.backend.clone();
        self.key_check.request(key, move |key| {
            let answer = b.check_curseforge_key(&key);
            (key, answer)
        });
    }

    /// Lands the newest key check, if it is about the key still in the field.
    pub fn take_key_check(&mut self) -> bool {
        let Some((key, answer)) = self.key_check.take() else {
            return false;
        };
        if self.setup_key_text() != key {
            return false;
        }
        let Some(setup) = &mut self.setup else {
            return false;
        };
        setup.check = match answer {
            KeyCheck::Valid => KeyState::Valid,
            KeyCheck::Rejected => KeyState::Rejected,
            KeyCheck::Unreachable => KeyState::Offline,
        };
        setup.changing = setup.check != KeyState::Valid;
        true
    }

    /// Closes the popup (Done, Skip, Escape). It won't open on its own again; a kept key is saved
    /// the way Settings saves one, so the rescan that turns CurseForge on runs as it does there.
    pub(super) fn close_setup(&mut self) {
        let Some(setup) = self.setup.take() else {
            return;
        };
        self.key_check.cancel();
        self.settings.setup_done = true;
        if setup.keeps_key() {
            let key = self.setup_key_text().to_string();
            self.api_key.replace_text(key);
            self.save_api_key();
        } else {
            self.save_settings();
        }
    }

    /// Copies the key page's address for a browser elsewhere.
    pub(super) fn copied_key_page(&mut self) {
        self.toast(
            Tone::Success,
            "Link copied",
            "Open it in your browser to get a key",
        );
    }
}
