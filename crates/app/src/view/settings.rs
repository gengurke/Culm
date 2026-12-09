//! Settings: CurseForge key, default channel, installations, about (F7, F1).

use super::{band, band_note, window_buttons};
use crate::backend::WindowButtons;
use crate::brand;
use crate::icons;
use crate::state::{AppUpdate, Intent, SetupMode, State, dispatch};
use crate::theme::{self, StyleExt, SurfaceExt, ThemeId, pal, t};
use crate::ui::{self, Kind, Themed};
use addon_core::providers::curseforge::KEY_PAGE;
use rune::{Cursor, El, Key, KeyEvent, TextHighlight, Tx, col, el, icon, row, text};

pub fn page(s: &State) -> El {
    let p = pal();
    let saved = s.settings.curseforge_key.clone().unwrap_or_default();
    let dirty = s.api_key.text.trim() != saved;
    let reveal = ui::icon_button(
        "settings/api-key/reveal",
        if s.api_key_revealed {
            "Hide key"
        } else {
            "Show key"
        },
        if s.api_key_revealed {
            &icons::EYE_OFF
        } else {
            &icons::EYE
        },
        |s, _| s.api_key_revealed = !s.api_key_revealed,
    );
    let key_field = ui::field(
        "settings/api-key",
        &s.api_key,
        "Paste your CurseForge API key",
        Some(&icons::KEY),
        |s: &mut State| &mut s.api_key,
    )
    .secure(s.api_key_revealed)
    .mono()
    .trailing(reveal)
    .on_submit(|s, tx| dispatch(s, Intent::SaveApiKey, tx))
    .build()
    .w(340.0);
    let key_links = row()
        .gap(8.0)
        .center_y()
        .child(ui::link(
            "settings/api-key/get",
            "Get a free key",
            true,
            |s, tx| dispatch(s, Intent::OpenUrl(KEY_PAGE.into()), tx),
        ))
        .child(text("·").font(t().ty.small).color(p.text_muted))
        .child(ui::link("settings/api-key/how", "How?", false, |s, tx| {
            dispatch(s, Intent::OpenSetup(SetupMode::KeyOnly), tx)
        }));
    let find = Finder::new(&s.settings_query.text);
    let curseforge = Section::new("CurseForge", &find).setting(
        "API key",
        "For search and updates from CurseForge. Stays on this computer.",
        &["token"],
        col()
            .gap(8.0)
            .child(
                row().gap(8.0).center_y().child(key_field).child(
                    ui::button(
                        "settings/api-key/save",
                        "Save",
                        Kind::Primary,
                        None,
                        dirty,
                        |s, tx| dispatch(s, Intent::SaveApiKey, tx),
                    )
                    .help("Store the key on this computer and turn on CurseForge"),
                ),
            )
            .child(key_links),
    );

    let defaults = Section::new("Updates", &find).setting(
        "Default channel",
        "Release channel for newly installed addons. Beta also accepts stable files, Alpha accepts everything.",
        &["stable", "beta", "alpha"],
        ui::segmented(
            "settings/channel",
            &ui::CHANNELS,
            s.settings.default_channel,
            true,
            |s: &mut State, c, tx: &mut Tx| dispatch(s, Intent::SetDefaultChannel(c), tx),
        ),
    );

    let mut installs = Section::new("Installations", &find);
    if s.installations.is_empty() {
        installs = installs.row(
            &[
                "No World of Warcraft: Forever installation yet",
                "game folder",
            ],
            text("No World of Warcraft: Forever installation yet.")
                .font(t().ty.note)
                .color(p.text_muted)
                .py(12.0),
        );
    }
    for inst in &s.installations {
        let on = s.current.as_deref() == Some(&inst.id);
        let id = inst.id.clone();
        let name = s.inst_name(inst);
        let version = inst.version.clone().unwrap_or_default();
        let trailing = if on {
            ui::tag("In use", ui::Mark::Busy)
        } else {
            ui::button(
                format!("settings/installation/{}/use", inst.id),
                "Use",
                Kind::Secondary,
                None,
                true,
                move |s, tx| dispatch(s, Intent::SelectInstallation(id.clone()), tx),
            )
            .help("Manage this installation's addons")
            .h(28.0)
        };
        installs = installs.row(
            &[
                &name,
                &version,
                "game folder",
                if on { "In use" } else { "Use" },
            ],
            row()
                .key(format!("settings/installation/{}", inst.id))
                .w_full()
                .py(14.0)
                .gap(14.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], p.divider)
                .child(ui::glyph_tile(&icons::DRIVE, 36.0))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(
                            row()
                                .gap(10.0)
                                .center_y()
                                .child(text(name.clone()).font(t().ty.body).color(p.text))
                                .child(
                                    text(version.clone())
                                        .font(t().ty.mono.size_of(11.0))
                                        .color(p.text_muted),
                                ),
                        )
                        .child(
                            text(inst.root.display().to_string())
                                .font(t().ty.mono.size_of(11.5))
                                .color(p.text_muted)
                                .truncate(),
                        ),
                )
                .child(trailing),
        );
    }
    let installs = installs.row(
        &["Add installation", "Import from WowUp", "game folder"],
        row()
            .pt(14.0)
            .gap(8.0)
            .child(
                ui::button(
                    "settings/add-installation",
                    "Add installation…",
                    Kind::Secondary,
                    Some(&icons::PLUS),
                    true,
                    |s, tx| dispatch(s, Intent::AddInstallation, tx),
                )
                .help("Pick another World of Warcraft: Forever folder"),
            )
            .child(
                ui::button(
                    "settings/import-wowup",
                    "Import from WowUp",
                    Kind::Ghost,
                    Some(&icons::DOWNLOAD),
                    s.installation().is_some(),
                    |s, tx| dispatch(s, Intent::ImportWowUp, tx),
                )
                .help("Take over which addons WowUp installed and where it got them from"),
            ),
    );

    let update_note = match &s.app_update {
        AppUpdate::UpToDate => "You have the newest version.".to_string(),
        AppUpdate::Failed { error, .. } => format!("The last update failed: {error}"),
        AppUpdate::Ready(_) => "The new version starts with the next start.".to_string(),
        _ if s.backend.checks_app_updates() => {
            "Checks GitHub for a new version when it starts.".to_string()
        }
        _ => "This copy updates by hand: the check finds the new version for you.".to_string(),
    };
    let update_control = crate::view::app_update(s, "settings/app-update").unwrap_or_else(|| {
        let checking = s.app_update == AppUpdate::Checking;
        ui::button(
            "settings/check-app-update",
            if checking {
                "Checking…"
            } else {
                "Check for updates"
            },
            Kind::Secondary,
            Some(&icons::REFRESH),
            !checking,
            |s, tx| dispatch(s, Intent::CheckAppUpdate, tx),
        )
        .help("Ask GitHub whether a newer version is out (sends nothing about you)")
    });
    let version = brand::version_label();
    let about = Section::new("About", &find).setting(
        brand::APP_NAME,
        "An addon manager for World of Warcraft: Forever. Free software under the GNU GPL v3 or later.",
        &["version", &version, "licences", "licenses"],
        row()
            .gap(16.0)
            .center_y()
            .child(
                text(version.clone())
                    .key("settings/version")
                    .font(t().ty.mono)
                    .color(p.text_dim),
            )
            .child(
                ui::button(
                    "settings/licences",
                    "Licences",
                    Kind::Ghost,
                    None,
                    true,
                    |s, tx| dispatch(s, Intent::OpenUrl(brand::licences_url()), tx),
                )
                .help("Open the licences of the code and fonts Culm is built from"),
            ),
    )
    .setting("Updates", &update_note, &["check for updates", "new version"], update_control)
    .setting(
        "Privacy",
        "No telemetry. Culm only contacts the addon sites you use, and GitHub for its own updates.",
        &["What Culm sends", "telemetry"],
        ui::button(
            "settings/privacy",
            "What Culm sends",
            Kind::Ghost,
            None,
            true,
            |s, tx| dispatch(s, Intent::OpenUrl(brand::PRIVACY_URL.into()), tx),
        )
        .help("Open the privacy note: which services Culm talks to and what it sends"),
    )
    .setting(
        "Report a problem",
        "Copy details that help fix it, then paste them into your bug report.",
        &["Copy debug info", "Report a bug"],
        row()
            .gap(8.0)
            .child(
                ui::button(
                    "settings/copy-debug-info",
                    "Copy debug info",
                    Kind::Ghost,
                    None,
                    true,
                    |s, tx| dispatch(s, Intent::CopyDebugInfo, tx),
                )
                .help(
                    "Copy Culm's version, your system, your game folders and the last errors as text. \
                     Your user name and CurseForge key are left out.",
                ),
            )
            .child(
                ui::button(
                    "settings/report-bug",
                    "Report a bug",
                    Kind::Ghost,
                    None,
                    true,
                    |s, tx| {
                        let url = format!("https://github.com/{}/issues/new?template=bug.yml", brand::REPO);
                        dispatch(s, Intent::OpenUrl(url), tx)
                    },
                )
                .help("Open the bug report form on GitHub (needs a GitHub account)"),
            ),
    )
    .row(
        &["Disclaimer", brand::DISCLAIMER],
        text(brand::DISCLAIMER)
            .key("settings/disclaimer")
            .font(t().ty.small)
            .color(p.text_muted)
            .pt(10.0),
    );

    let mut themes = row()
        .key("settings/theme")
        .role("radiogroup")
        .w_full()
        .pt(14.0)
        .gap(12.0)
        .flex_wrap()
        .focus_group();
    let mut theme_words = vec!["Theme", "look", "colours", "colors"];
    for id in ThemeId::ALL {
        themes = themes.child(theme_card(s, *id));
        theme_words.extend([id.theme().name, id.theme().blurb]);
    }
    let mut appearance = Section::new("Appearance", &find).row(&theme_words, themes);
    if WindowButtons::OFFERED {
        appearance = appearance.row(
            &[
                "Title bar buttons",
                "Minimize, maximize and close: drawn by your system, or by Culm to match your theme.",
                "System",
                "Culm",
                "Window buttons",
                "minimize",
                "maximize",
                "close",
                "title bar",
                "frame",
            ],
            window_buttons_row(s),
        );
    }

    let sections: Vec<El> = [curseforge, defaults, appearance, installs, about]
        .into_iter()
        .filter_map(Section::build)
        .collect();
    let mut content = col()
        .key("settings")
        .w_full()
        .max_w(880.0)
        .px(theme::PAD)
        .pb(40.0);
    let empty = sections.is_empty();
    content = content.children(sections);
    if empty {
        content = content.child(
            col()
                .w_full()
                .py(48.0)
                .gap(14.0)
                .items_center()
                .child(
                    ui::empty(
                        "settings/search/empty",
                        format!("No settings match \"{}\"", s.settings_query.text.trim()),
                        "Try another word, or press Esc to clear the search.",
                    )
                    .items_center(),
                )
                .child(ui::button(
                    "settings/search/empty/clear",
                    "Clear search",
                    Kind::Secondary,
                    None,
                    true,
                    |s, _| s.settings_query.replace_text(""),
                )),
        );
    }

    col()
        .w_full()
        .h_full()
        .child(band(
            "Settings",
            || vec![band_note("Providers, defaults and your game installations")],
            vec![search_field(s).w(240.0)],
        ))
        .child(ui::scroll(
            col()
                .key("settings/scroll")
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .child(content),
        ))
}

/// The search field (F7.10): a `/` keycap while empty, a clear button once something is typed.
fn search_field(s: &State) -> El {
    let trailing = if s.settings_query.text.is_empty() {
        ui::kbd("/")
    } else {
        ui::icon_button(
            "settings/search/clear",
            "Clear search",
            &icons::CLOSE,
            |s, _| {
                s.settings_query.replace_text("");
                s.settings_query.focused = true;
            },
        )
    };
    ui::field(
        "settings/search",
        &s.settings_query,
        "Search settings",
        Some(&icons::SEARCH),
        |s: &mut State| &mut s.settings_query,
    )
    .trailing(trailing)
    .build()
    // Esc in the field empties it first (the field's own Esc would only blur it), as in VS Code
    // and the browsers' settings; an empty field then lets Esc blur as usual.
    .on_key_preview(|s: &mut State, ev: &KeyEvent, _: &mut Tx| {
        if ev.key != Key::Escape || s.settings_query.text.is_empty() || s.menu.is_some() {
            return false;
        }
        s.settings_query.replace_text("");
        true
    })
}

/// The settings search (F7.10): the typed words, lowercased. A row shows when every word occurs in
/// its own texts or its section's heading, so a heading's name shows the whole section.
pub struct Finder {
    words: Vec<String>,
}

impl Finder {
    pub fn new(query: &str) -> Finder {
        Finder {
            words: query.split_whitespace().map(str::to_lowercase).collect(),
        }
    }

    pub fn active(&self) -> bool {
        !self.words.is_empty()
    }

    /// Whether every word occurs somewhere in `texts`.
    pub fn hits(&self, texts: &[&str]) -> bool {
        let hay = texts.join("\n").to_lowercase();
        self.words.iter().all(|w| hay.contains(w.as_str()))
    }

    /// Where the words occur in `text`, as highlights, overlaps merged so no spot is painted twice.
    /// ASCII-lowercased, so byte offsets stay `text`'s.
    fn marks(&self, text: &str) -> Vec<TextHighlight> {
        let lower = text.to_ascii_lowercase();
        let mut found: Vec<_> = self
            .words
            .iter()
            .flat_map(|w| {
                lower
                    .match_indices(w.as_str())
                    .map(|(at, m)| at..at + m.len())
            })
            .collect();
        found.sort_by_key(|r| r.start);
        let mut merged: Vec<std::ops::Range<usize>> = vec![];
        for r in found {
            match merged.last_mut() {
                Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
                _ => merged.push(r),
            }
        }
        let color = pal().accent.alpha(0.32);
        merged
            .into_iter()
            .map(|r| TextHighlight::new(r, color).pad(0.0))
            .collect()
    }

    /// `el` with the words marked on every text it shows (none while nothing is typed).
    fn mark(&self, el: El) -> El {
        if self.active() {
            el.highlight_texts(|t| self.marks(t))
        } else {
            el
        }
    }
}

/// A section of the page: its heading and the rows the search lets through. It drops out
/// when none are left.
struct Section<'a> {
    title: &'static str,
    find: &'a Finder,
    rows: Vec<El>,
}

impl<'a> Section<'a> {
    fn new(title: &'static str, find: &'a Finder) -> Self {
        Section {
            title,
            find,
            rows: vec![],
        }
    }

    /// Whether a row found by `words` shows.
    fn shows(&self, words: &[&str]) -> bool {
        let mut hay = words.to_vec();
        hay.push(self.title);
        self.find.hits(&hay)
    }

    /// A row of any shape, found by `words` (what it shows, plus synonyms), its texts marked.
    fn row(mut self, words: &[&str], el: El) -> Self {
        if self.shows(words) {
            self.rows.push(self.find.mark(el));
        }
        self
    }

    /// A `setting_row`, found by its label, its description and `extra` words; only its label and
    /// description are marked, not the control's texts.
    fn setting(mut self, label: &str, description: &str, extra: &[&str], control: El) -> Self {
        let mut words = vec![label, description];
        words.extend_from_slice(extra);
        if self.shows(&words) {
            let texts = self.find.mark(setting_texts(label, description));
            self.rows.push(setting_layout(texts, control));
        }
        self
    }

    fn build(self) -> Option<El> {
        if self.rows.is_empty() {
            return None;
        }
        Some(self.find.mark(section(self.title)).children(self.rows))
    }
}

/// Who draws minimize, maximize and close (F7.8), with a restart offer while the choice waits for one.
fn window_buttons_row(s: &State) -> El {
    const CHOICES: [(WindowButtons, &str, &str); 2] = [
        (
            WindowButtons::System,
            "System",
            "Your system's own buttons, with its extras such as the snap layouts of Windows 11",
        ),
        (
            WindowButtons::Culm,
            "Culm",
            "Drawn by Culm to match your theme. On KDE and other desktops that draw their own frame, the window gets a plain frame without a shadow for now",
        ),
    ];
    let choice = ui::segmented(
        "settings/window-buttons",
        &CHOICES,
        s.settings.window_buttons,
        true,
        |s: &mut State, c, tx: &mut Tx| dispatch(s, Intent::SetWindowButtons(c), tx),
    );
    let setting = setting_row(
        "Title bar buttons",
        "Minimize, maximize and close: drawn by your system, or by Culm to match your theme.",
        choice,
    );
    if !window_buttons::restart_pending() {
        return setting;
    }
    let notice = ui::notice(
        row()
            .key("settings/window-buttons/restart-notice")
            .gap(12.0)
            .center_y()
            .child(
                text("Restart Culm to use its own title bar and buttons.")
                    .font(t().ty.note)
                    .color(pal().text)
                    .grow(1.0)
                    .wrap(),
            )
            .child(
                ui::button(
                    "settings/window-buttons/restart",
                    "Restart",
                    Kind::Secondary,
                    None,
                    true,
                    |s, tx| dispatch(s, Intent::Relaunch, tx),
                )
                .help("Close Culm and open it again with its own title bar and buttons"),
            ),
        ui::Mark::Update,
    );
    col().w_full().child(setting).child(notice.mt(4.0).mb(10.0))
}

/// A picker card: a miniature window painted in that theme's own skin, its name and a line.
fn theme_card(s: &State, id: ThemeId) -> El {
    let (th, p) = (id.theme(), pal());
    let fr = th.frame_look();
    let on = s.settings.theme == id;
    let sk = &th.skin;
    // The window in miniature, as the app draws it: the sidebar with the brand mark and the
    // active nav row, the slim band with its title, buttons on the page.
    let nav_line = |on: bool| {
        let line = el().w(18.0).h(3.0).radius(1.5);
        if on {
            line.fill(fr.pal.accent)
        } else {
            line.fill(fr.pal.text_muted.alpha(0.5))
        }
    };
    let preview = row()
        .w_full()
        .h(80.0)
        .clip_rounded(0.0)
        .skin(&sk.window)
        .child(
            col()
                .w(36.0)
                .h_full()
                .pt(6.0)
                .gap(6.0)
                .items_center()
                .skin(&fr.skin.sidebar)
                .child(icon(&icons::EMBLEM, 14.0).color(fr.pal.accent))
                .child(nav_line(true))
                .child(nav_line(false))
                .child(nav_line(false)),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .child(
                    row()
                        .w_full()
                        .h(26.0)
                        .px(8.0)
                        .gap(6.0)
                        .center_y()
                        .skin(&fr.skin.band)
                        .child(
                            text(th.name)
                                .font(th.ty.hero.size_of(11.0).lh(14.0).tracking(0.0))
                                .color(fr.pal.heading),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .grow(1.0)
                        .px(10.0)
                        .gap(6.0)
                        .center_y()
                        .child(el().w(30.0).h(14.0).skin(&sk.primary))
                        .child(el().w(22.0).h(14.0).skin(&sk.secondary))
                        .child(el().w(8.0).h(8.0).radius(4.0).fill(th.pal.success.ink)),
                ),
        );
    let mut card = col()
        .key(format!("settings/theme/{}", th.id))
        .role("radio")
        .label(th.name)
        .checked(on)
        .focusable(true)
        .w(140.0)
        .grow(1.0)
        .padding(12.0)
        .gap(10.0)
        .skin(&t().skin.panel)
        .hover(p.hover)
        .cursor(Cursor::Pointer)
        .on_press_tx(move |s: &mut State, tx: &mut Tx| dispatch(s, Intent::SetTheme(id), tx))
        .child(preview);
    if on {
        card = card.selected();
    }
    card.child(
        row()
            .w_full()
            .gap(8.0)
            .px(4.0)
            .center_y()
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .child(text(th.name).font(t().ty.body).color(p.text))
                    .child(
                        text(th.blurb)
                            .font(t().ty.small)
                            .color(p.text_muted)
                            .wrap()
                            .max_lines(2),
                    ),
            )
            .child(icon(&icons::CHECK, 16.0).color(if on {
                p.accent
            } else {
                p.accent.alpha(0.0)
            })),
    )
}

fn section(title: &str) -> El {
    let p = pal();
    col().w_full().pt(28.0).child(
        text(title.to_string())
            .font(t().ty.heading)
            .color(p.heading)
            .pb(4.0),
    )
}

fn setting_row(label: &str, description: &str, control: El) -> El {
    setting_layout(setting_texts(label, description), control)
}

/// A setting's label over its description.
fn setting_texts(label: &str, description: &str) -> El {
    let p = pal();
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(3.0)
        .child(text(label.to_string()).font(t().ty.body).color(p.text))
        .child(
            text(description.to_string())
                .font(t().ty.note)
                .color(p.text_muted)
                .wrap(),
        )
}

/// A settings row: the texts at the left, the control at the right, a hairline below.
fn setting_layout(texts: El, control: El) -> El {
    row()
        .w_full()
        .py(14.0)
        .gap(24.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], pal().divider)
        .child(texts)
        .child(control)
}

#[cfg(test)]
mod tests {
    use super::Finder;

    #[test]
    fn every_word_must_match_somewhere_ignoring_case() {
        let f = Finder::new("  Default  CHAN ");
        assert!(f.active());
        assert!(f.hits(&["Default channel", "Release channel", "Updates"]));
        assert!(!f.hits(&["API key", "Updates"]));
        // Words may match different texts, the heading included.
        assert!(Finder::new("updates channel").hits(&["Default channel", "Updates"]));
        assert!(!Finder::new("").active());
        assert!(Finder::new("").hits(&["anything"]));
    }

    #[test]
    fn marks_are_byte_ranges_of_the_shown_text() {
        let f = Finder::new("upd");
        let r: Vec<_> = f
            .marks("Updates, updated")
            .iter()
            .map(|h| (h.start, h.end))
            .collect();
        assert_eq!(r, [(0, 3), (9, 12)]);
        // Overlapping words paint once.
        let f = Finder::new("date up update");
        let r: Vec<_> = f
            .marks("Updates")
            .iter()
            .map(|h| (h.start, h.end))
            .collect();
        assert_eq!(r, [(0, 6)]);
    }
}
