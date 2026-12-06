//! The window's minimize, maximize and close buttons when Culm draws them (F7.8), and the titlebar
//! that leaves them to Culm or to the system. Every choice about the window's frame is made here.

use crate::backend::WindowButtons;
use crate::icons;
use crate::state::State;
use crate::theme::{self, t};
use crate::ui;
use rune::labels::label;
use rune::{Cx, El, Label, Titlebar, WindowActions, row};
use std::cell::Cell;

/// The titlebar for `choice`: the header band, with the system's buttons over it (Rune's where the
/// system draws none), or bare for Culm's own. `own_frame` asks Rune for its frame where the desktop
/// would draw one (KDE, X11), so the band is the only bar there too; Rune reads it only when the
/// window opens, so a change of it waits for a restart ([`restart_pending`]).
pub fn titlebar(choice: WindowButtons) -> Titlebar {
    let culm = choice.drawn_by_culm();
    Titlebar::new(theme::BAND_H).controls(!culm).own_frame(culm)
}

/// What the buttons need of the window, set by [`begin`] for this view run.
#[derive(Clone, Copy, Default)]
struct Window {
    /// Culm draws the buttons: chosen, and the band is the window's titlebar (not in full screen).
    drawn: bool,
    /// Chosen, but the window opened with the desktop's frame, whose own buttons stay until a restart.
    restart: bool,
    maximized: bool,
    actions: WindowActions,
}

thread_local! {
    static WINDOW: Cell<Window> = Cell::new(Window::default());
}

/// Starts a view run: hands Rune the titlebar for the stored choice (Windows, macOS and GNOME switch
/// at once) and notes what the buttons need. Call before building the band.
pub fn begin(s: &State, cx: &mut Cx<State>) {
    let choice = s.settings.window_buttons;
    cx.set_titlebar(titlebar(choice));
    let chosen = choice.drawn_by_culm() && !cx.is_full_screen();
    let insets = cx.chrome_insets();
    // A zero-height titlebar means the desktop's frame stays (opened with System, or `RUNE_LINUX_FRAME=0`).
    let band_is_titlebar = insets.height > 0.0;
    // `set_titlebar` lands after this run: until the system's buttons have left (no room taken), Culm
    // draws none, so the two sets never show at once.
    let system_gone = insets.leading == 0.0 && insets.trailing == 0.0;
    WINDOW.with(|w| {
        w.set(Window {
            drawn: chosen && band_is_titlebar && system_gone,
            restart: chosen && !band_is_titlebar,
            maximized: cx.is_maximized(),
            actions: cx.window_actions(),
        })
    });
}

/// Whether the choice waits for a restart to take effect (KDE and X11 pick the frame at start).
pub fn restart_pending() -> bool {
    WINDOW.with(Cell::get).restart
}

/// Culm's buttons for the band's right end, when it draws them: minimize, maximize (restore while
/// maximized) and close, in the skin's `caption` and `caption_close`. One the desktop forbids is dimmed.
pub fn buttons() -> Option<El> {
    let w = WINDOW.with(Cell::get);
    if !w.drawn {
        return None;
    }
    let skin = &t().skin;
    // Unknown (`None`) counts as allowed, as the system's buttons do.
    let allowed = |a: Option<bool>| a != Some(false);
    let (can_min, can_max) = (allowed(w.actions.minimize), allowed(w.actions.maximize));
    let (max_label, max_glyph) = if w.maximized {
        (Label::Restore, &icons::WINDOW_RESTORE)
    } else {
        (Label::Maximize, &icons::WINDOW_MAXIMIZE)
    };
    let why_not = "Your desktop doesn't allow this for Culm's window";
    let minimize = ui::caption_button(
        "window/minimize",
        label(Label::Minimize),
        if can_min { "Minimize" } else { why_not },
        &icons::WINDOW_MINIMIZE,
        &skin.caption,
        can_min,
        |_, tx| tx.minimize(),
    );
    let max_help = if !can_max {
        why_not
    } else if w.maximized {
        "Restore the window's size"
    } else {
        "Maximize"
    };
    let maximize = ui::caption_button(
        "window/maximize",
        label(max_label),
        max_help,
        max_glyph,
        &skin.caption,
        can_max,
        // shortcut: no Windows 11 snap layouts over it; only Rune's own caption button is the system's maximize
        // target (`HTMAXBUTTON`). Upgrade once Rune lets an app-drawn element be that target.
        |_, tx| tx.toggle_maximized(),
    );
    let close = ui::caption_button(
        "window/close",
        label(Label::Close),
        "Close Culm",
        &icons::WINDOW_CLOSE,
        &skin.caption_close,
        true,
        // shortcut: Rune's own close button asks `App::on_close_request` first (`Tx::request_user_close`,
        // crate-private); Culm has no close request hook, so closing outright is the same today. Upgrade if
        // Culm adds one or Rune makes the user close public.
        |_, tx| tx.close_window(),
    );
    // shortcut: always minimize, maximize, close at the right; GNOME's `button-layout` (Rune reads it, crate-private)
    // isn't followed. Upgrade once Rune exposes the desktop's button layout.
    Some(
        row()
            .key("window-buttons")
            .gap(theme::CAPTION_GAP)
            .center_y()
            // The gaps between the buttons neither move nor maximize the window.
            .no_window_drag()
            .child(minimize)
            .child(maximize)
            .child(close),
    )
}
