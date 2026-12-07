//! The setup popup (F7.9) over the dimmed window: the game Culm found and the CurseForge key, or
//! the key alone. One button at the bottom, "Skip for now" until a key is accepted, then "Done".

use crate::icons;
use crate::state::{Intent, KeyState, Setup, SetupMode, State, dispatch};
use crate::theme::{StyleExt, SurfaceExt, pal, t};
use crate::ui::{self, Kind};
use addon_core::providers::curseforge::KEY_PAGE;
use rune::{Cursor, El, Tx, col, el, icon, row, text};

const W: f32 = 448.0;
const PAD: f32 = 24.0;
/// One of the three pictures: three across the dialog, 12 pt apart.
const PIC_W: f32 = (W - 2.0 * PAD - 24.0) / 3.0;

/// The popup layer, when it is open: a dimmed full-window ground with the dialog in its middle.
pub fn layer(s: &State) -> Option<El> {
    let setup = s.setup.as_ref()?;
    let p = pal();
    let title = match setup.mode {
        SetupMode::FirstRun => "Set up Culm",
        SetupMode::KeyOnly => "Add CurseForge key",
    };
    let mut dialog = col()
        .key("setup")
        .role("dialog")
        .label(title)
        .w(W)
        .padding(PAD)
        .gap(20.0)
        .skin(&t().skin.menu)
        .modal_tx(false, |s: &mut State, tx: &mut Tx| {
            dispatch(s, Intent::CloseSetup, tx)
        })
        .on_drop_files(|s: &mut State, files, tx: &mut Tx| {
            if let Some(path) = files.first() {
                dispatch(s, Intent::AddInstallationPath(path.clone()), tx)
            }
        })
        .child(
            text(title)
                .key("setup/title")
                .role("heading")
                .font(t().ty.title)
                .color(p.heading),
        );
    if setup.mode == SetupMode::FirstRun {
        dialog = dialog.child(game(s));
    }
    dialog = dialog.child(key(s, setup)).child(footer(setup));
    Some(
        el().key("setup/scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(p.bg.alpha(0.72))
            .center()
            .child(dialog),
    )
}

/// A small heading over a part of the dialog.
fn part(label: &str) -> El {
    text(label).font(t().ty.label).color(pal().text_dim)
}

fn game(s: &State) -> El {
    let p = pal();
    let mut part_ = col().key("setup/game").gap(8.0).child(part("Game"));
    match s.installations.as_slice() {
        [] => {
            part_ = part_.child(
                row()
                    .key("setup/game/none")
                    .gap(12.0)
                    .center_y()
                    .child(ui::badge(&icons::FOLDER, ui::Mark::Muted))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text("Not found yet").font(t().ty.body).color(p.text))
                            .child(
                                text("Choose the game folder, or drop it here.")
                                    .font(t().ty.small)
                                    .color(p.text_muted),
                            ),
                    )
                    .child(ui::button(
                        "setup/game/choose",
                        "Choose folder",
                        Kind::Secondary,
                        None,
                        true,
                        |s, tx| dispatch(s, Intent::AddInstallation, tx),
                    )),
            );
        }
        [inst] => {
            part_ = part_.child(
                game_row(s, inst, false).child(
                    ui::button(
                        "setup/game/change",
                        "Change",
                        Kind::Ghost,
                        None,
                        true,
                        |s, tx| dispatch(s, Intent::AddInstallation, tx),
                    )
                    .h(28.0)
                    .help("Choose another game folder"),
                ),
            );
        }
        several => {
            let mut list = col().key("setup/game/list").role("radiogroup").gap(2.0);
            for inst in several {
                let id = inst.id.clone();
                list = list.child(
                    game_row(s, inst, true)
                        .role("radio")
                        .checked(s.current.as_deref() == Some(&inst.id))
                        .focusable(true)
                        .hover(p.hover)
                        .cursor(Cursor::Pointer)
                        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                            dispatch(s, Intent::SelectInstallation(id.clone()), tx)
                        }),
                );
            }
            part_ = part_.child(list);
        }
    }
    part_
}

/// An installation: a check when it is the one in use, its name and version; the path in the help.
fn game_row(s: &State, inst: &addon_core::Installation, pick: bool) -> El {
    let p = pal();
    let on = s.current.as_deref() == Some(&inst.id);
    let mark = if on || !pick {
        ui::badge(&icons::CHECK, ui::Mark::Good)
    } else {
        el().size(28.0, 28.0).radius(14.0).border(1.0, p.border)
    };
    let mut meta = vec![];
    if let Some(v) = &inst.version {
        meta.push(v.clone());
    }
    if let Some(prefix) = addon_core::wow::prefix_name(&inst.root) {
        meta.push(prefix);
    }
    row()
        .key(format!("setup/game/{}", inst.id))
        .label(s.inst_name(inst))
        .help(inst.root.display().to_string())
        .w_full()
        .py(4.0)
        .px(if pick { 6.0 } else { 0.0 })
        .radius(6.0)
        .gap(12.0)
        .center_y()
        .child(mark)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(s.inst_name(inst)).font(t().ty.body).color(p.text))
                .child(
                    text(meta.join(" · "))
                        .font(t().ty.small)
                        .color(p.text_muted),
                ),
        )
}

fn key(s: &State, setup: &Setup) -> El {
    let p = pal();
    if setup.check == KeyState::Valid && !setup.changing {
        return row()
            .key("setup/key/connected")
            .gap(12.0)
            .center_y()
            .child(ui::badge(&icons::CHECK, ui::Mark::Good))
            .child(
                text("CurseForge key")
                    .font(t().ty.body)
                    .color(p.text)
                    .grow(1.0),
            )
            .child(ui::tag("Connected", ui::Mark::Good))
            .child(
                ui::button(
                    "setup/key/change",
                    "Change",
                    Kind::Ghost,
                    None,
                    true,
                    |s, _| {
                        if let Some(setup) = &mut s.setup {
                            setup.changing = true;
                        }
                        s.setup_key.focused = true;
                    },
                )
                .h(28.0),
            );
    }
    let mut part_ = col().key("setup/key").gap(12.0);
    if setup.mode == SetupMode::FirstRun {
        part_ = part_.child(part("CurseForge key"));
    }
    let field = ui::field(
        "setup/key/field",
        &s.setup_key,
        "Paste key",
        Some(&icons::KEY),
        |s: &mut State| &mut s.setup_key,
    )
    .secure(false)
    .mono()
    .on_change(|s, tx| dispatch(s, Intent::SetupKeyEdited, tx))
    .on_submit(|s, tx| {
        if s.setup
            .as_ref()
            .is_some_and(|x| x.check != KeyState::Checking)
        {
            dispatch(s, Intent::CloseSetup, tx)
        }
    });
    let field = match setup.check {
        KeyState::Checking => field.trailing(
            ui::spinner(14.0, p.text_muted)
                .key("setup/key/checking")
                .pr(8.0),
        ),
        _ => field,
    };
    let (note, note_key) = match setup.check {
        KeyState::Rejected => (
            ui::error_line(
                "CurseForge didn't accept this key. Check that you copied all of it.",
                t().ty.small,
            ),
            "setup/key/rejected",
        ),
        KeyState::Offline => (
            muted("Saved. Culm checks it once you're online."),
            "setup/key/offline",
        ),
        _ => (
            muted("Without a key, WowUp Hub and GitHub still work."),
            "setup/key/without",
        ),
    };
    part_
        .child(pictures())
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(ui::button(
                    "setup/key/console",
                    "Open CurseForge console",
                    Kind::Secondary,
                    Some(&icons::EXTERNAL),
                    true,
                    |s, tx| dispatch(s, Intent::OpenUrl(KEY_PAGE.into()), tx),
                ))
                .child(
                    text("console.curseforge.com")
                        .font(t().ty.small)
                        .color(p.text_muted)
                        .shrink(),
                )
                .child(ui::icon_button(
                    "setup/key/copy-link",
                    "Copy link",
                    &icons::COPY,
                    |s, tx| dispatch(s, Intent::CopyKeyPage, tx),
                )),
        )
        .child(
            col()
                .gap(8.0)
                .child(field.build().w_full())
                .child(note.key(note_key)),
        )
}

fn muted(line: &str) -> El {
    text(line).font(t().ty.small).color(pal().text_muted).wrap()
}

/// Three small grey pictures: sign in, copy the key, paste it below.
fn pictures() -> El {
    let p = pal();
    let r = t().skin.input.radius.min(4.0);
    // 1: a browser window with a button in it.
    let browser = col()
        .w(76.0)
        .h(44.0)
        .radius(r)
        .fill(p.panel)
        .border(1.0, p.border_strong)
        .child(el().w_full().h(8.0).fill(p.track))
        .child(
            el().grow(1.0)
                .center()
                .child(el().w(36.0).h(10.0).radius(r).fill(p.border_strong)),
        );
    // 2: a key on a line, with the copy glyph.
    let copy = row()
        .gap(6.0)
        .center_y()
        .child(
            row()
                .h(18.0)
                .px(8.0)
                .radius(r)
                .fill(p.panel)
                .border(1.0, p.border_strong)
                .center_y()
                .child(text("••••••").font(t().ty.caption).color(p.text_dim)),
        )
        .child(icon(&icons::COPY, 14.0).color(p.text_dim));
    // 3: a text field with the caret in it, the one warm mark.
    let paste = row()
        .w(76.0)
        .h(20.0)
        .px(6.0)
        .gap(4.0)
        .radius(r)
        .fill(p.panel)
        .border(1.0, p.border_strong)
        .center_y()
        .child(icon(&icons::KEY, 10.0).color(p.text_muted))
        .child(el().w(1.5).h(11.0).fill(p.accent));
    row()
        .key("setup/key/pictures")
        .gap(12.0)
        .a11y_hidden()
        .child(picture(1, "Sign in", browser))
        .child(picture(2, "Copy your key", copy))
        .child(picture(3, "Paste it below", paste))
}

fn picture(n: u8, caption: &str, art: El) -> El {
    let p = pal();
    col()
        .w(PIC_W)
        .gap(6.0)
        .child(
            el().w_full()
                .h(64.0)
                .radius(t().skin.tile.radius)
                .fill(p.chip)
                .center()
                .child(art),
        )
        .child(
            row()
                .gap(6.0)
                .child(
                    text(n.to_string())
                        .font(t().ty.small.weight_of(600.0))
                        .color(p.text_dim),
                )
                .child(text(caption).font(t().ty.small).color(p.text_dim)),
        )
}

fn footer(setup: &Setup) -> El {
    let (label, kind) = if setup.keeps_key() {
        ("Done", Kind::Primary)
    } else {
        ("Skip for now", Kind::Ghost)
    };
    row().w_full().child(el().grow(1.0)).child(ui::button(
        "setup/close",
        label,
        kind,
        None,
        true,
        |s, tx| dispatch(s, Intent::CloseSetup, tx),
    ))
}
