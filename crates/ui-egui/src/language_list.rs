//! The list a person picks a language from, for the Text dialog's Language box and the Define Shape Data dialog's (one list for the whole
//! program, every tag of `lang::known` by its English name, none left out). The box shows the language's name; its list opens with a box that narrows it by a name or a tag.

use diacraft_engine::doc::lang;
use diacraft_sort::SharedSort as _;
use egui::{RichText, Ui, vec2};

use crate::theme::{self, size};

/// Every language a person can pick, `(tag, English name)`, by name: each tag of `lang::known`. The table is the program's own, so the list is no longer than it.
pub(crate) fn languages() -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> =
        lang::known().iter().filter_map(|tag| lang::parse(tag).ok()).map(|tag| (tag.to_string(), lang::english_name(&tag))).collect();
    list.shared_sort_by(|a, b| a.1.cmp(&b.1));
    list
}

/// One Language box: what it shows and offers, and the names its parts are noted under.
pub(crate) struct LanguageBox<'a> {
    /// The names of the parts: `<name>` the box, `<name>.filter` the box that narrows the list and `<name>.item.<tag>` an entry.
    pub name: &'static str,
    /// The languages offered, as [`languages`] gives them.
    pub languages: &'a [(String, String)],
    /// Texts offered ahead of the list and shown as they are, each when the list does not hold it: what a file holds that is none of the list's.
    pub kept: [Option<&'a str>; 2],
    /// What is chosen: the empty text is no language, `None` shows nothing.
    pub chosen: Option<&'a str>,
    /// A box that does not apply is shown greyed.
    pub enabled: bool,
    pub width: f32,
}

/// Draws the box and, while it is open, its list. → the tag picked in this frame. `filter` is what is typed in the list's find box.
pub(crate) fn language_box(ui: &mut Ui, this: &LanguageBox<'_>, filter: &mut String, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<String> {
    let shown = match this.chosen {
        Some("") => "(no language)".to_owned(),
        Some(tag) => this.languages.iter().find(|(t, _)| t == tag).map_or_else(|| tag.to_owned(), |(_, name)| name.clone()),
        None => String::new(),
    };
    let button = ui.add_enabled(
        this.enabled,
        egui::Button::new(RichText::new(format!("{shown} \u{25be}")).font(theme::font(size::LABEL))).min_size(vec2(this.width, 20.0)).truncate(),
    );
    button.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, this.enabled, "Language");
        info.current_text_value = Some(shown.clone());
        info
    });
    seen.push((this.name.to_owned(), button.rect, this.enabled));
    let opened = button.clicked();
    let mut picked = None;
    egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(240.0);
        let r = ui.add(egui::TextEdit::singleline(filter).desired_width(230.0).hint_text("Find a language").font(theme::font(size::LABEL)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Find a language"));
        seen.push((format!("{}.filter", this.name), r.rect, true));
        if opened {
            r.request_focus();
        }
        let needle = filter.trim().to_lowercase();
        let mut own: Vec<&str> = Vec::new();
        for text in this.kept.iter().flatten().copied() {
            if !text.is_empty() && !own.contains(&text) && !this.languages.iter().any(|(tag, _)| tag == text) {
                own.push(text);
            }
        }
        egui::ScrollArea::vertical().id_salt((this.name, "list")).max_height(220.0).show(ui, |ui| {
            let entries = own
                .iter()
                .map(|text| (*text, (*text).to_owned()))
                .chain(this.languages.iter().map(|(tag, name)| (tag.as_str(), format!("{name} ({tag})"))))
                .filter(|(tag, words)| needle.is_empty() || words.to_lowercase().contains(&needle) || tag.to_lowercase().contains(&needle));
            for (tag, words) in entries {
                let r = ui.add(
                    egui::Button::selectable(this.chosen == Some(tag), RichText::new(words).font(theme::font(size::LABEL)))
                        .min_size(vec2(230.0, 18.0)),
                );
                seen.push((format!("{}.item.{tag}", this.name), r.rect, true));
                if r.clicked() {
                    picked = Some(tag.to_owned());
                }
            }
        });
        if picked.is_some() {
            filter.clear();
            ui.close();
        }
    });
    picked
}
