//! End-to-end feature specs for the setup popup (F7.9): the real UI and core over a temp Forever
//! tree and a fake CurseForge (see `common`).

mod common;
use addon_app::state::{KeyState, SetupMode, Status};
use common::*;
use rune::Key;
use rune::prefs::Prefs;

fn accept_keys(world: &World, status: u16) {
    world.server.respond(
        "GET",
        "/v1/games/1",
        status,
        "application/json",
        r#"{"data":{"id":1}}"#,
    );
}

fn check_is(app: &mut App, want: KeyState) {
    app.wait_for("the key check", |s| {
        s.setup.as_ref().is_some_and(|x| x.check == want)
    });
}

fn setup_done(world: &World) -> bool {
    Prefs::at(world.prefs_path())
        .get::<bool>("setup_done")
        .unwrap_or(false)
}

#[test]
fn f7_9_the_first_start_offers_setup_once_and_one_click_skips_it() {
    let world = World::new().first_start();
    let mut app = world.app();
    app.wait_idle();
    assert!(app.has("setup") && app.shows("Set up Culm"));
    assert_eq!(
        app.state().setup.as_ref().unwrap().mode,
        SetupMode::FirstRun
    );
    let found = app.state().installations[0].id.clone();
    assert!(
        app.has(&format!("setup/game/{found}")),
        "shows the game it found"
    );
    assert!(app.shows("Without a key, WowUp Hub and GitHub still work."));
    assert!(
        app.state().setup_key.focused,
        "the key field has focus: Ctrl+V is enough"
    );

    app.tap("setup/close");
    assert!(!app.has("setup"));
    app.wait_until("setup remembered", |_| setup_done(&world));
    assert_eq!(app.state().settings.curseforge_key, None);

    let mut again = world.app();
    again.wait_idle();
    assert!(!again.has("setup"), "never opens on its own again");
}

#[test]
fn f7_9_escape_skips_too() {
    let world = World::new().first_start();
    let mut app = world.app();
    app.wait_idle();
    app.press(Key::Escape);
    assert!(!app.has("setup"));
    app.wait_until("setup remembered", |_| setup_done(&world));
}

#[test]
fn f7_9_an_accepted_key_turns_curseforge_on_when_done() {
    let world = World::new().first_start();
    accept_keys(&world, 200);
    let mut app = world.app();
    app.wait_idle();
    app.type_text(" my-key\n");
    check_is(&mut app, KeyState::Valid);
    let asked = world.server.requests_to("/v1/games/1");
    assert_eq!(asked.last().unwrap().header("x-api-key"), Some("my-key"));
    assert!(app.has("setup/key/connected") && app.shows("Done"));
    assert_eq!(
        app.state().settings.curseforge_key,
        None,
        "nothing saved before closing"
    );

    app.tap("setup/close");
    assert!(!app.has("setup"));
    app.wait_until("key and setup saved", |_| {
        setup_done(&world)
            && std::fs::read_to_string(world.prefs_path()).is_ok_and(|p| p.contains("my-key"))
    });
    app.wait_idle();
    assert_eq!(
        app.status("Ace"),
        Status::UpdateAvailable,
        "saving the key checks CurseForge, as in Settings"
    );
}

#[test]
fn f7_9_a_rejected_key_says_why_and_is_not_kept() {
    let world = World::new().first_start();
    accept_keys(&world, 403);
    let mut app = world.app();
    app.wait_idle();
    app.type_text("half-a-key");
    check_is(&mut app, KeyState::Rejected);
    assert!(app.shows("CurseForge didn't accept this key. Check that you copied all of it."));
    assert!(app.shows("Skip for now"), "never blocks");

    app.tap("setup/close");
    app.wait_until("setup remembered", |_| setup_done(&world));
    assert_eq!(app.state().settings.curseforge_key, None);
}

#[test]
fn f7_9_offline_the_key_is_kept_unchecked() {
    // Nothing answers /v1/games/1: no word from CurseForge either way.
    let world = World::new().first_start();
    let mut app = world.app();
    app.wait_idle();
    app.type_text("my-key");
    check_is(&mut app, KeyState::Offline);
    assert!(app.shows("Saved. Culm checks it once you're online."));
    app.press(Key::Enter);
    assert!(!app.has("setup"), "Enter works like the button");
    assert_eq!(
        app.state().settings.curseforge_key.as_deref(),
        Some("my-key")
    );
}

#[test]
fn f7_9_settings_how_opens_the_key_alone() {
    let world = World::new();
    let mut app = world.app();
    app.wait_idle();
    assert!(!app.has("setup"), "past the first start");
    app.tap("nav/settings");
    app.tap("settings/api-key/how");
    assert!(app.has("setup") && app.shows("Add CurseForge key"));
    assert!(!app.has("setup/game"), "no game part");
    app.press(Key::Escape);
    assert!(!app.has("setup"));
}

#[test]
fn f7_9_without_a_game_the_key_still_works() {
    let world = World::new().first_start();
    accept_keys(&world, 200);
    let mut config = world.config();
    config.search_roots.clear();
    let mut app = world.app_with(config);
    app.wait_idle();
    assert!(app.has("setup/game/none") && app.shows("Not found yet"));
    app.type_text("my-key");
    check_is(&mut app, KeyState::Valid);
    app.tap("setup/close");
    assert_eq!(
        app.state().settings.curseforge_key.as_deref(),
        Some("my-key")
    );
    assert!(
        app.has("onboarding"),
        "the welcome page stays the way to add the game"
    );
}

#[test]
fn f7_9_someone_who_used_an_older_version_is_not_asked() {
    let world = World::new().first_start();
    Prefs::at(world.prefs_path())
        .set("theme", "moonlit")
        .unwrap();
    let mut app = world.app();
    app.wait_idle();
    assert!(!app.has("setup"));
}
