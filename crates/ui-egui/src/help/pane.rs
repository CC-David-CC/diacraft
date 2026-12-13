//! The Help pane as drawn (design §4.1): a bar with **Back**, **Forward**, **Home**, the box **Search help** and **Open on diacraft.dev**,
//! then the topic, the help home or the results of a search, scrolling.

use diacraft_help::{MAX_QUERY_CHARS, Topic, host};
use egui::{Id, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};

use super::blocks::{Action, Out, Page};
use super::{HOME, Place, Read, Scroll, Standing, Topics};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, paint_button_bg};

/// The id of the pane's search box.
pub(super) const SEARCH_ID: &str = "help.search";

/// The height of the bar.
const BAR_H: f32 = 34.0;
/// The side of a button of the bar.
const BUTTON: f32 = 22.0;
/// How far Up and Down scroll.
const LINE: f32 = 18.0;

/// What a button of the bar draws.
#[derive(Clone, Copy)]
enum Glyph {
    Back,
    Forward,
    Home,
    Open,
}

impl DiacraftApp {
    /// The body of the Help pane in `body`.
    pub(crate) fn help_pane_body(&mut self, ui: &mut Ui, t: &Tokens, body: Rect) {
        let ctx = ui.ctx().clone();
        let standing = self.help_standing(&ctx);
        let place = self.help_place();
        let mut out = Out::default();
        let bar = Rect::from_min_size(body.min, vec2(body.width(), BAR_H));
        self.help_bar(ui, t, bar, &standing, &place, &mut out);
        let rest = Rect::from_min_max(pos2(body.left(), bar.bottom()), body.max);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(rest));
        inner.set_clip_rect(rest);
        // The pane is a named region whose topic headings are headings.
        ui.ctx().accesskit_node_builder(inner.unique_id(), |node| {
            node.set_role(egui::accesskit::Role::Region);
            node.set_label("Help");
        });
        let scroll = match standing {
            // The scroll that waits is for the topic that is coming.
            Standing::Loading | Standing::Failed(_) => None,
            Standing::Ready(_) => self.ui.help.scroll.take(),
        };
        // Done before the scroll area borrows the window: what the program makes, and what a search found.
        let prepared = self.help_prepare(&ctx, &standing, &place);
        let (web, about) = (self.in_browser(), self.help_about());
        let master_help = self.ui.help.master_help.clone();
        egui::ScrollArea::vertical().id_salt("help_scroll").auto_shrink([false, false]).show(&mut inner, |ui| {
            egui::Frame::new().inner_margin(egui::Margin { left: 10, right: 8, top: 6, bottom: 10 }).show(ui, |ui| {
                ui.set_width((rest.width() - 30.0).max(60.0));
                let anchor = match &scroll {
                    Some(Scroll::Anchor(anchor)) => Some(anchor.clone()),
                    _ => None,
                };
                if matches!(scroll, Some(Scroll::Top | Scroll::Anchor(_))) {
                    ui.scroll_to_cursor_animation(Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
                }
                let page = rest.height().max(LINE) - LINE;
                let delta = match scroll {
                    Some(Scroll::Lines(n)) => Some(n * LINE),
                    Some(Scroll::Pages(n)) => Some(n * page),
                    _ => None,
                };
                if let Some(delta) = delta {
                    ui.scroll_with_delta_animation(vec2(0.0, -delta), egui::style::ScrollAnimation::none());
                }
                let (about, master_help, out_so_far) = (about.clone(), master_help.clone(), std::mem::take(&mut out));
                let mut page = Page { t, ctx: ctx.clone(), web, about, topic: HOME.to_owned(), anchor, master_help, out: out_so_far };
                prepared.draw(ui, &mut page);
                out = page.out;
            });
        });
        for (name, rect, enabled) in out.notes {
            self.note(name, rect, enabled);
        }
        self.ui.help.focus_ids = out.focus;
        let did = !out.actions.is_empty();
        for action in out.actions {
            self.help_do(&ctx, action);
        }
        if did {
            ctx.request_repaint();
        }
    }

    fn help_do(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::Go(place) => self.help_go(place),
            Action::Show(control) => self.help_show_control(&control),
            // Only the web sites the help may link: the parser refused every other address.
            Action::Web(url) => {
                if diacraft_help::url::allowed(&url) {
                    self.click_opens(ctx, &url);
                }
            }
            Action::Copy(text) => ctx.copy_text(text),
            Action::Retry => self.help_retry(),
            Action::Feedback => {
                if let Err(e) = self.execute(super::feedback::ID, &serde_json::json!({})) {
                    self.set_notice(&e.to_string());
                }
            }
        }
    }

    /// What the body shows, worked out before it is drawn.
    fn help_prepare(&mut self, ctx: &egui::Context, standing: &Standing, place: &Place) -> Prepared {
        let topics = match standing {
            Standing::Loading => return Prepared::Loading,
            Standing::Failed(why) => return Prepared::Failed(why.clone()),
            Standing::Ready(topics) => topics.clone(),
        };
        let made: Vec<_> = host::GENERATED_TOPICS.iter().filter_map(|id| self.help_generated(ctx, id)).collect();
        match place {
            Place::Search(words) => {
                let found = self.help_search(ctx, &topics, words);
                Prepared::Results { topics, made, found: found.as_ref().clone() }
            }
            Place::Topic { id, .. } => Prepared::Topic { topics, made, id: id.clone() },
        }
    }

    /// The bar over the topic.
    fn help_bar(&mut self, ui: &mut Ui, t: &Tokens, bar: Rect, standing: &Standing, place: &Place, out: &mut Out) {
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, t.separator));
        let y = bar.center().y;
        let at = |x: f32| Rect::from_min_size(pos2(x, y - BUTTON / 2.0), vec2(BUTTON, BUTTON));
        let left = bar.left() + 6.0;
        let back = at(left);
        let forward = at(left + BUTTON + 2.0);
        let home = at(left + 2.0 * (BUTTON + 2.0));
        let (can_back, can_forward) = (self.ui.help.history.can_back(), self.ui.help.history.can_forward());
        if self.help_button(ui, t, back, Glyph::Back, "Back", "help.back", can_back, out) {
            self.help_back();
        }
        if self.help_button(ui, t, forward, Glyph::Forward, "Forward", "help.forward", can_forward, out) {
            self.help_forward();
        }
        if self.help_button(ui, t, home, Glyph::Home, "Home", "help.home", true, out) {
            self.help_go(Place::Topic { id: HOME.to_owned(), anchor: None });
        }
        let url = self.help_site_url(standing, place);
        let right = if url.is_some() { bar.right() - 6.0 - BUTTON - 4.0 } else { bar.right() - 6.0 };
        let field = Rect::from_min_max(pos2(home.right() + 6.0, y - 11.0), pos2(right.max(home.right() + 20.0), y + 11.0));
        let mut words = self.ui.help.query.clone();
        let edit = egui::TextEdit::singleline(&mut words)
            .id(Id::unique(SEARCH_ID))
            .hint_text("Search help")
            .char_limit(MAX_QUERY_CHARS)
            .desired_width(field.width())
            .font(theme::font(size::LABEL));
        let response = ui.put(field, edit);
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_label("Search help"));
        out.notes.push((SEARCH_ID.to_owned(), response.rect, true));
        out.focus.push(response.id);
        if response.changed() {
            self.help_typed(words);
        } else if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.help_open_first();
        }
        if let Some(url) = url {
            let open = Rect::from_min_size(pos2(bar.right() - 6.0 - BUTTON, y - BUTTON / 2.0), vec2(BUTTON, BUTTON));
            if self.help_button(ui, t, open, Glyph::Open, "Open on diacraft.dev", "help.open_site", true, out) {
                let ctx = ui.ctx().clone();
                self.click_opens(&ctx, &url);
            }
        }
    }

    /// Enter in the search box opens the first result.
    fn help_open_first(&mut self) {
        let first = match (&self.ui.help.results, self.ui.help.history.current()) {
            (Some((words, found)), Some(Place::Search(shown))) if words == shown => found.first().cloned(),
            _ => None,
        };
        if let Some(id) = first {
            self.help_go(Place::Topic { id, anchor: None });
        }
    }

    /// The page of the topic on the website, for a topic that is published.
    fn help_site_url(&self, standing: &Standing, place: &Place) -> Option<String> {
        let (Standing::Ready(topics), Place::Topic { id, .. }) = (standing, place) else { return None };
        let Read::Topic(topic) = topics.read(id) else { return None };
        if !topic.header.site.publish {
            return None;
        }
        let path = if id == HOME { "help/".to_owned() } else { topic.header.site.path_or_default(id) };
        let site = host::WEB_PREFIXES.first()?;
        let url = format!("{site}/{path}");
        diacraft_help::url::allowed(&url).then_some(url)
    }

    #[allow(clippy::too_many_arguments)]
    fn help_button(&mut self, ui: &mut Ui, t: &Tokens, rect: Rect, glyph: Glyph, words: &str, name: &str, enabled: bool, out: &mut Out) -> bool {
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let response = ui.interact(rect, ui.scope_id().with(name), sense);
        widgets::name_button(&response, enabled, words);
        paint_button_bg(ui, rect, &response, enabled, false, t, 3);
        paint_glyph(ui, rect, glyph, if enabled { t.text } else { t.text_disabled });
        out.notes.push((name.to_owned(), rect, enabled));
        if enabled {
            out.focus.push(response.id);
        }
        response.screen_tip(words).clicked() && enabled
    }
}

/// The buttons' pictures, drawn in code.
fn paint_glyph(ui: &Ui, rect: Rect, glyph: Glyph, colour: egui::Color32) {
    let (c, s) = (rect.center(), Stroke::new(1.4, colour));
    let p = ui.painter();
    let line = |a: [f32; 2], b: [f32; 2]| {
        p.line_segment([c + vec2(a[0], a[1]), c + vec2(b[0], b[1])], s);
    };
    match glyph {
        Glyph::Back => {
            line([2.5, -5.0], [-3.0, 0.0]);
            line([-3.0, 0.0], [2.5, 5.0]);
        }
        Glyph::Forward => {
            line([-2.5, -5.0], [3.0, 0.0]);
            line([3.0, 0.0], [-2.5, 5.0]);
        }
        Glyph::Home => {
            line([-6.0, 0.0], [0.0, -6.0]);
            line([0.0, -6.0], [6.0, 0.0]);
            line([-4.0, -1.0], [-4.0, 6.0]);
            line([-4.0, 6.0], [4.0, 6.0]);
            line([4.0, 6.0], [4.0, -1.0]);
        }
        Glyph::Open => {
            line([-1.0, -4.0], [-5.0, -4.0]);
            line([-5.0, -4.0], [-5.0, 5.0]);
            line([-5.0, 5.0], [4.0, 5.0]);
            line([4.0, 5.0], [4.0, 1.0]);
            line([0.0, 0.0], [6.0, -6.0]);
            line([1.0, -6.0], [6.0, -6.0]);
            line([6.0, -6.0], [6.0, -1.0]);
        }
    }
}

/// What the body of the pane is to show.
enum Prepared {
    Loading,
    Failed(String),
    Topic { topics: Topics, made: Vec<std::sync::Arc<Topic>>, id: String },
    Results { topics: Topics, made: Vec<std::sync::Arc<Topic>>, found: Vec<String> },
}

/// The topic `id`, made by the program or read from `topics`.
fn find<'a>(topics: &'a Topics, made: &'a [std::sync::Arc<Topic>], id: &str) -> Read<'a> {
    match made.iter().find(|t| t.header.id == id) {
        Some(topic) => Read::Topic(topic),
        None => topics.read(id),
    }
}

impl Prepared {
    fn draw(&self, ui: &mut Ui, page: &mut Page<'_>) {
        match self {
            Prepared::Loading => {
                let response = ui.label("Loading help...");
                page.out.notes.push(("help.loading".to_owned(), response.rect, true));
            }
            Prepared::Failed(why) => {
                let response = ui.add(egui::Label::new(format!("Help could not be loaded: {why}.")).wrap());
                page.out.notes.push(("help.failed".to_owned(), response.rect, true));
                ui.add_space(6.0);
                let again = ui.button("Try again");
                page.out.notes.push(("help.retry".to_owned(), again.rect, true));
                page.focusable(ui, &again);
                if again.clicked() {
                    page.out.actions.push(Action::Retry);
                }
            }
            Prepared::Topic { topics, made, id } => topic(ui, page, topics, made, id),
            Prepared::Results { topics, made, found } => results(ui, page, topics, made, found),
        }
    }
}

fn topic(ui: &mut Ui, page: &mut Page<'_>, topics: &Topics, made: &[std::sync::Arc<Topic>], id: &str) {
    match find(topics, made, id) {
        Read::Topic(found) => {
            page.topic = found.header.id.clone();
            // The help home starts with the program that is running.
            if id == HOME {
                this_program(ui, page);
                ui.add_space(8.0);
            }
            page.master_help_line(ui);
            page.heading(ui, &found.header.title, 1, "");
            page.blocks(ui, found);
            if id == HOME {
                sections(ui, page, topics, made);
            }
        }
        Read::Unreadable => {
            let response = ui.label("This topic cannot be shown");
            page.out.notes.push(("help.cannot".to_owned(), response.rect, true));
        }
        // A link or a command that names a topic that is not there opens the home, and says so.
        Read::Missing => {
            let words = format!("The topic \u{201C}{}\u{201D} was not found.", diacraft_engine::shown(id, 64));
            let response = ui.add(egui::Label::new(words).wrap());
            page.out.notes.push(("help.notfound".to_owned(), response.rect, true));
            ui.add_space(8.0);
            if id == HOME {
                sections(ui, page, topics, made);
            } else {
                topic(ui, page, topics, made, HOME);
            }
        }
    }
}

/// The top of the help home: the version in use, and links to the repository and to a report.
fn this_program(ui: &mut Ui, page: &mut Page<'_>) {
    let about = page.about.clone();
    let line = egui::RichText::new(&about.line).font(theme::font(size::LABEL)).color(page.t.text_dim);
    let version = ui.add(egui::Label::new(line).wrap());
    page.out.notes.push(("help.version".to_owned(), version.rect, true));
    let repository = about.repository;
    page.link(ui, "DiaCraft on GitHub", Some("help.repository".to_owned()), Action::Web(repository.clone())).screen_tip(repository);
    page.link(ui, "Report a problem or suggest a feature", Some("help.report".to_owned()), Action::Feedback).screen_tip(about.report);
}

/// The sections of the help home, with their topics.
fn sections(ui: &mut Ui, page: &mut Page<'_>, topics: &Topics, made: &[std::sync::Arc<Topic>]) {
    let title_of = |id: &str| match find(topics, made, id) {
        Read::Topic(t) => Some(t.header.title.clone()),
        _ => None,
    };
    for section in diacraft_help::embedded().sections().sections() {
        let found: Vec<(&String, String)> = section.topics.iter().filter_map(|id| title_of(id).map(|title| (id, title))).collect();
        if found.is_empty() {
            continue;
        }
        ui.add_space(9.0);
        page.heading(ui, &section.title, 2, &diacraft_help::md::slug(&section.title));
        for (id, title) in found {
            page.link(ui, &title, Some(format!("help.topic.{id}")), Action::Go(Place::Topic { id: id.clone(), anchor: None }));
        }
    }
}

fn results(ui: &mut Ui, page: &mut Page<'_>, topics: &Topics, made: &[std::sync::Arc<Topic>], found: &[String]) {
    if found.is_empty() {
        let response = ui.label("No topic matches.");
        page.out.notes.push(("help.noresult".to_owned(), response.rect, true));
        ui.add_space(6.0);
        let home = Place::Topic { id: HOME.to_owned(), anchor: None };
        page.link(ui, "Go to the help home", Some("help.result.home".to_owned()), Action::Go(home));
        return;
    }
    for (n, id) in found.iter().enumerate() {
        let Read::Topic(t) = find(topics, made, id) else { continue };
        page.link(ui, &t.header.title, Some(format!("help.result.{n}")), Action::Go(Place::Topic { id: id.clone(), anchor: None }));
        let summary = egui::RichText::new(&t.header.summary).font(theme::font(size::LABEL)).color(page.t.text_dim);
        ui.add(egui::Label::new(summary).wrap());
        ui.add_space(8.0);
    }
}
