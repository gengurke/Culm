//! F7.8 Window buttons: the System/Culm choice in Settings, Culm's own minimize, maximize and close
//! on the band, and the restart a desktop-drawn frame waits for. macOS keeps its traffic lights and
//! offers no choice.

mod common;

use addon_app::backend::WindowButtons;
use addon_app::theme::{BAND_H, ThemeId, contrast};
use addon_app::{State, loaded};
use common::App;
use rune::ChromeInsets;

/// What a window whose band is the titlebar reports: Rune replaced the frame (`height`), and no
/// system buttons take room (`Titlebar::controls(false)`).
fn band_is_titlebar(app: &mut App) {
    let mut insets = ChromeInsets::default();
    insets.height = BAND_H;
    app.rt.set_chrome_insets(insets);
    settle(app);
}

fn themed(s: &mut State) {
    loaded(s);
    s.settings.window_buttons = WindowButtons::Culm;
}

/// Lets fades finish.
fn settle(app: &mut App) {
    for _ in 0..60 {
        app.frame();
    }
}

fn shown(app: &App, key: &str) -> bool {
    app.rt
        .elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

/// Where Culm offers the choice: Windows and Linux.
#[cfg(not(target_os = "macos"))]
mod drawn {
    use super::*;
    use common::World;
    use rune::prefs::Prefs;
    use rune::{WindowActions, WindowManagerState};

    const BUTTONS: [&str; 3] = ["window/minimize", "window/maximize", "window/close"];

    fn element(app: &App, key: &str) -> Option<rune::ElementInfo> {
        app.rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
    }

    #[test]
    fn f7_8_window_buttons_choice_applies_and_survives_restart() {
        let world = World::new();
        let mut app = world.app();
        app.wait_idle();
        band_is_titlebar(&mut app);
        assert_eq!(app.state().settings.window_buttons, WindowButtons::System);
        assert!(
            !shown(&app, "window/close"),
            "System leaves the buttons to the system"
        );

        app.tap("nav/settings");
        app.tap("settings/window-buttons/culm");
        assert_eq!(app.state().settings.window_buttons, WindowButtons::Culm);
        // Where the band is already the titlebar (Windows, GNOME) Culm's buttons come at once.
        band_is_titlebar(&mut app);
        for key in BUTTONS {
            assert!(shown(&app, key), "{key} on the band");
        }
        assert!(!shown(&app, "settings/window-buttons/restart-notice"));
        app.wait_until("choice written", |_| {
            Prefs::at(world.prefs_path()).get::<String>("window_buttons") == Some("theme".into())
        });

        // Read before the first frame, so a restart never flashes the system's buttons first.
        let again = world.app();
        assert_eq!(again.state().settings.window_buttons, WindowButtons::Culm);
        let mut again = again;
        again.wait_idle();

        again.tap("nav/settings");
        again.tap("settings/window-buttons/system");
        band_is_titlebar(&mut again);
        assert!(
            !shown(&again, "window/close"),
            "back to the system's buttons"
        );
    }

    #[test]
    fn f7_8_culm_buttons_sit_at_the_bands_right_end() {
        let mut app = App::mock(themed);
        band_is_titlebar(&mut app);
        let band = element(&app, "band").expect("the band").target;
        let update_all = element(&app, "my-addons/update-all")
            .expect("Update all")
            .target;
        let rects: Vec<[f32; 4]> = BUTTONS
            .iter()
            .map(|k| element(&app, k).unwrap_or_else(|| panic!("{k}")).target)
            .collect();
        // Minimize, maximize, close from left to right, after the page's actions, inside the band.
        assert!(rects[0][0] > update_all[0] + update_all[2]);
        assert!(rects[0][0] < rects[1][0] && rects[1][0] < rects[2][0]);
        let close = rects[2];
        assert!(close[0] + close[2] <= band[0] + band[2]);
        assert!(
            band[0] + band[2] - (close[0] + close[2]) <= 20.0,
            "close sits near the edge"
        );
        for r in &rects {
            assert!(
                r[1] >= band[1] && r[1] + r[3] <= band[1] + band[3],
                "inside the band"
            );
        }
        // Pressing a button doesn't move the window, nor does the gap between two.
        let (x, y) = app.rt.find("window/close").unwrap();
        app.rt.pointer_move(x, y);
        app.rt.pointer_down(x, y);
        app.rt.pointer_move(x + 10.0, y);
        assert_eq!(app.rt.take_titlebar_action(), None);
        app.rt.pointer_up(x + 10.0, y);
        let gap = (
            rects[0][0] + rects[0][2] + 1.0,
            rects[0][1] + rects[0][3] / 2.0,
        );
        app.rt.pointer_move(gap.0, gap.1);
        app.rt.pointer_down(gap.0, gap.1);
        app.rt.pointer_move(gap.0 + 10.0, gap.1);
        assert_eq!(app.rt.take_titlebar_action(), None);
        app.rt.pointer_up(gap.0 + 10.0, gap.1);
    }

    #[test]
    fn f7_8_culm_buttons_wait_for_the_systems_to_leave() {
        // Switching from System: the system's buttons still take room until the new titlebar lands.
        let mut app = App::mock(loaded);
        let mut insets = ChromeInsets::default();
        (insets.trailing, insets.height) = (138.0, BAND_H);
        app.rt.set_chrome_insets(insets);
        settle(&mut app);
        app.tap("nav/settings");
        app.tap("settings/window-buttons/culm");
        assert!(!shown(&app, "window/close"), "never both sets at once");
        assert!(!shown(&app, "settings/window-buttons/restart-notice"));
        band_is_titlebar(&mut app);
        assert!(shown(&app, "window/close"));
        // Settings' band holds the search (F7.10): one hairline after the title, one before the buttons.
        let band = app
            .rt
            .elements()
            .into_iter()
            .position(|e| e.key.as_deref() == Some("band"))
            .unwrap();
        let els = app.rt.elements();
        let lines = els
            .iter()
            .filter(|e| e.parent == Some(band) && e.target[2] == 1.0)
            .count();
        assert_eq!(
            lines, 2,
            "the hairlines after the title and before the buttons"
        );
    }

    #[test]
    fn f7_8_buttons_follow_the_window_and_explain_themselves() {
        let mut app = App::mock(themed);
        band_is_titlebar(&mut app);
        let names: Vec<_> = BUTTONS
            .iter()
            .map(|k| element(&app, k).and_then(|e| e.label).unwrap())
            .collect();
        assert_eq!(names, ["Minimize", "Maximize", "Close"]);
        for key in BUTTONS {
            let e = element(&app, key).unwrap();
            assert_eq!(e.role, "button");
            assert!(
                !e.focusable,
                "{key} stays out of the tab order, as the system's buttons do"
            );
            assert!(e.help.is_some(), "{key} has a tooltip");
        }

        // Maximized: the middle button restores.
        app.rt.set_maximized(true);
        app.frame();
        let max = element(&app, "window/maximize").unwrap();
        assert_eq!(max.label.as_deref(), Some("Restore"));

        // A window manager that forbids maximizing dims the button and says why.
        let actions = WindowActions::default().with_maximize(Some(false));
        app.rt
            .set_window_manager_state(WindowManagerState::default().with_actions(actions));
        settle(&mut app);
        let max = element(&app, "window/maximize").unwrap();
        assert!(max.opacity < 0.5, "dimmed");
        assert!(max.help.unwrap().contains("doesn't allow"));
        assert_eq!(element(&app, "window/minimize").unwrap().opacity, 1.0);

        // Full screen has no titlebar buttons.
        app.rt.set_full_screen(true);
        app.frame();
        assert!(!shown(&app, "window/close"));
    }

    #[test]
    fn f7_8_a_desktop_drawn_frame_waits_for_a_restart() {
        // KDE and X11 open with the desktop's frame unless the saved choice asked for Rune's: the band
        // isn't the titlebar (`height` 0), so Culm draws nothing and Settings offers a restart.
        let mut app = App::mock(themed);
        app.rt.set_chrome_insets(ChromeInsets::default());
        app.frame();
        assert!(
            !shown(&app, "window/close"),
            "no buttons beside the desktop's own"
        );
        app.tap("nav/settings");
        assert!(shown(&app, "settings/window-buttons/restart-notice"));
        assert!(shown(&app, "settings/window-buttons/restart"));

        app.tap("settings/window-buttons/system");
        assert!(
            !shown(&app, "settings/window-buttons/restart-notice"),
            "System needs no restart"
        );
    }
}

#[test]
fn f7_8_every_theme_draws_readable_window_buttons() {
    for id in ThemeId::ALL {
        // The buttons sit on the band, which takes a frame theme's frame look.
        let th = id.theme().frame_look();
        // The band over the window, then each button's own face over that.
        let ground = th
            .skin
            .window
            .fill
            .mix(th.skin.band.fill.alpha(1.0), th.skin.band.fill.a);
        for (slot, sk) in [
            ("caption", &th.skin.caption),
            ("caption_close", &th.skin.caption_close),
        ] {
            let c = contrast(sk.ink, sk.fill, ground);
            assert!(c >= 3.0, "{}: {slot} glyph at {c:.2}:1 on the band", th.id);
        }
    }
}

#[test]
#[cfg(target_os = "macos")]
fn f7_8_macos_keeps_its_traffic_lights() {
    let mut app = App::mock(themed);
    band_is_titlebar(&mut app);
    assert!(
        !shown(&app, "window/close"),
        "a stored Culm choice draws nothing"
    );
    app.tap("nav/settings");
    assert!(!shown(&app, "settings/window-buttons"), "no choice offered");
}
