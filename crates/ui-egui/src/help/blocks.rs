//! Drawing a topic: its blocks (headings, paragraphs, lists, notes, code, tables, picture captions) and the inlines of their text (design §4.1). What a click
//! asks for is collected as an [`Action`], and the pane does it after the frame is drawn.

use diacraft_help::{Block, List, Span, Target, Topic};
use egui::{CornerRadius, EventFilter, Frame, Grid, Id, Label, Margin, Rect, RichText, Stroke, Ui, WidgetText, accesskit, vec2};

use super::{About, Place, links};
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};

/// The room between two blocks.
const BLOCK_GAP: f32 = 7.0;

/// What a click in the pane asks for.
pub(super) enum Action {
    Go(Place),
    /// Show where the ribbon control with this id is.
    Show(String),
    /// A web address of an allowed site.
    Web(String),
    /// Run `app.feedback`, as the report link of the help home does.
    Feedback,
    Copy(String),
    Retry,
}

/// What a frame of the pane drew, to be put with the window's once it is drawn.
#[derive(Default)]
pub(super) struct Out {
    pub(super) actions: Vec<Action>,
    pub(super) notes: Vec<(String, Rect, bool)>,
    pub(super) focus: Vec<Id>,
    links: usize,
    copies: usize,
    tables: usize,
}

/// What drawing a topic needs.
pub(super) struct Page<'a> {
    pub(super) t: &'a Tokens,
    pub(super) ctx: egui::Context,
    pub(super) web: bool,
    /// What the help home says of the program.
    pub(super) about: About,
    /// The id of the topic being drawn, where a `#anchor` link goes.
    pub(super) topic: String,
    /// The heading to scroll to.
    pub(super) anchor: Option<String>,
    /// The help file a master names of its own, said above its topic.
    pub(super) master_help: Option<String>,
    pub(super) out: Out,
}

/// How a run of text is drawn.
#[derive(Clone, Copy, Default)]
struct Style {
    strong: bool,
    em: bool,
    dim: bool,
}

impl Page<'_> {
    fn rich(&self, text: &str, style: Style) -> RichText {
        let font = if style.strong { theme::font_strong(size::LABEL) } else { theme::font(size::LABEL) };
        let colour = if style.dim { self.t.text_dim } else { self.t.text };
        let rich = RichText::new(text).font(font).color(colour);
        if style.em { rich.italics() } else { rich }
    }

    /// What the pane says above the topic of a master that names a help file of its own: the file is not opened.
    pub(super) fn master_help_line(&mut self, ui: &mut Ui) {
        let Some(named) = self.master_help.take() else { return };
        let words =
            format!("This master names a help file of its own (\u{201C}{named}\u{201D}). DiaCraft does not open help files that drawings name.");
        let t = self.t;
        let shown = Frame::new().fill(t.accent_soft).inner_margin(Margin::same(8)).corner_radius(CornerRadius::same(4)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Label::new(self.rich(&words, Style::default())).wrap());
        });
        self.out.notes.push(("help.masterFile".to_owned(), shown.response.rect, true));
        ui.add_space(BLOCK_GAP);
    }

    /// A link, underlined in the accent colour, that asks for `action`. It is named `help.link.<n>` in the order of the pane's links, or `name`.
    pub(super) fn link(&mut self, ui: &mut Ui, text: &str, name: Option<String>, action: Action) -> egui::Response {
        let rich = RichText::new(text).font(theme::font(size::LABEL)).color(self.t.accent).underline();
        let response = ui.link(rich);
        let name = name.unwrap_or_else(|| format!("help.link.{}", self.out.links));
        self.out.links += 1;
        self.out.notes.push((name, response.rect, true));
        self.focusable(ui, &response);
        if response.clicked() {
            self.out.actions.push(action);
        }
        response
    }

    /// A widget the keyboard can be on: the pane's keys are its own while it has them, so the arrows scroll and do not move the focus.
    pub(super) fn focusable(&mut self, ui: &mut Ui, response: &egui::Response) {
        self.out.focus.push(response.id);
        if response.has_focus() {
            let filter = EventFilter { vertical_arrows: true, ..EventFilter::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
        }
    }

    /// The text of `spans` as the pane reads it: a link to a control or a command reads as its label and key, a key as the platform writes it.
    pub(super) fn plain(&self, spans: &[Span]) -> String {
        let mut out = String::new();
        self.plain_into(spans, &mut out);
        out
    }

    fn plain_into(&self, spans: &[Span], out: &mut String) {
        for span in spans {
            match span {
                Span::Text(text) | Span::Code(text) => out.push_str(text),
                Span::Strong(inner) | Span::Em(inner) => self.plain_into(inner, out),
                Span::Link { target, text } => match target {
                    Target::Key(chord) => out.push_str(&links::key_text(&self.ctx, &chord.canonical())),
                    Target::Control(id) => match links::control(id) {
                        Some(found) => out.push_str(&links::control_text(&self.ctx, self.web, found.ctl)),
                        None => self.plain_into(text, out),
                    },
                    Target::Command(id) => match links::command_text(&self.ctx, self.web, id) {
                        Some(words) => out.push_str(&words),
                        None => self.plain_into(text, out),
                    },
                    _ => self.plain_into(text, out),
                },
            }
        }
    }

    /// A run of text with its emphasis, code and links, wrapped to the width there is.
    fn inlines(&mut self, ui: &mut Ui, spans: &[Span], style: Style) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            self.spans(ui, spans, style);
        });
    }

    fn spans(&mut self, ui: &mut Ui, spans: &[Span], style: Style) {
        for span in spans {
            match span {
                Span::Text(text) => {
                    ui.add(Label::new(self.rich(text, style)).wrap());
                }
                Span::Strong(inner) => self.spans(ui, inner, Style { strong: true, ..style }),
                Span::Em(inner) => self.spans(ui, inner, Style { em: true, ..style }),
                Span::Code(text) => {
                    let rich = RichText::new(text).monospace().color(self.t.text).background_color(self.t.input_fill);
                    ui.add(Label::new(rich).wrap());
                }
                Span::Link { target, text } => self.target(ui, target, text, style),
            }
        }
    }

    fn target(&mut self, ui: &mut Ui, target: &Target, text: &[Span], style: Style) {
        match target {
            Target::Topic { id, anchor } => {
                let words = self.plain(text);
                self.link(ui, &words, None, Action::Go(Place::Topic { id: id.clone(), anchor: anchor.clone() }));
            }
            Target::Anchor(anchor) => {
                let words = self.plain(text);
                self.link(ui, &words, None, Action::Go(Place::Topic { id: self.topic.clone(), anchor: Some(anchor.clone()) }));
            }
            Target::Control(id) => match links::control(id) {
                Some(found) => {
                    let words = links::control_text(&self.ctx, self.web, found.ctl);
                    let response = self.link(ui, &words, None, Action::Show(id.clone()));
                    response.screen_tip(format!("Show where {} is", found.ctl.label));
                }
                None => self.spans(ui, text, style),
            },
            // A command no control reaches has no place to show: it reads as its name and key, and a click does nothing.
            Target::Command(id) => match links::command_text(&self.ctx, self.web, id) {
                Some(words) => {
                    ui.add(Label::new(self.rich(&words, Style { strong: true, ..style })).wrap());
                }
                None => self.spans(ui, text, style),
            },
            Target::Key(chord) => {
                let rich =
                    RichText::new(links::key_text(&self.ctx, &chord.canonical())).monospace().color(self.t.text).background_color(self.t.input_fill);
                ui.add(Label::new(rich).wrap());
            }
            Target::Web(url) => {
                let words = self.plain(text);
                let response = self.link(ui, &words, None, Action::Web(url.clone()));
                response.screen_tip(url);
            }
        }
    }

    /// A heading, of level 1 (the topic's title), 2 or 3, named `help.heading.<anchor>`: what a screen reader steps through.
    pub(super) fn heading(&mut self, ui: &mut Ui, words: &str, level: u8, anchor: &str) {
        let points = match level {
            1 => size::LABEL + 5.0,
            2 => size::LABEL + 2.0,
            _ => size::LABEL,
        };
        let rich = RichText::new(words).font(theme::font_strong(points)).color(self.t.text);
        let response = ui.add(Label::new(WidgetText::from(rich)).wrap());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(accesskit::Role::Heading);
            node.set_level(usize::from(level));
            node.set_label(words);
        });
        if level == 1 {
            self.out.notes.push(("help.title".to_owned(), response.rect, true));
        } else {
            self.out.notes.push((format!("help.heading.{anchor}"), response.rect, true));
        }
        if self.anchor.as_deref() == Some(anchor) && level != 1 {
            ui.scroll_to_rect_animation(response.rect, Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
        }
    }

    /// The blocks of a topic.
    pub(super) fn blocks(&mut self, ui: &mut Ui, topic: &Topic) {
        for block in &topic.doc.blocks {
            ui.add_space(BLOCK_GAP);
            self.block(ui, block);
        }
        if topic.doc.cut_short {
            ui.add_space(BLOCK_GAP);
            let response = ui.label(self.rich("This topic is cut short", Style { dim: true, ..Style::default() }));
            self.out.notes.push(("help.cutshort".to_owned(), response.rect, true));
        }
    }

    fn block(&mut self, ui: &mut Ui, block: &Block) {
        match block {
            Block::Heading { level, text, anchor } => {
                let words = self.plain(&text.spans);
                self.heading(ui, &words, *level, anchor);
            }
            Block::Para(text) => self.inlines(ui, &text.spans, Style::default()),
            Block::List(list) => self.list(ui, list, 0),
            Block::Note(text) => {
                let t = self.t;
                let shown = Frame::new().fill(t.accent_soft).inner_margin(Margin::same(8)).corner_radius(CornerRadius::same(4)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.inlines(ui, &text.spans, Style::default());
                });
                self.out.notes.push(("help.note".to_owned(), shown.response.rect, true));
            }
            Block::Code { text, .. } => self.code(ui, text),
            Block::Table { header, rows } => {
                let columns = header.len().max(1);
                let width = ((ui.available_width() - 8.0 * columns as f32) / columns as f32).max(40.0);
                let id = self.out.tables;
                self.out.tables += 1;
                Grid::new(("help_table", id)).striped(true).num_columns(columns).max_col_width(width).spacing(vec2(8.0, 4.0)).show(ui, |ui| {
                    for cell in header {
                        ui.vertical(|ui| {
                            ui.set_max_width(width);
                            self.inlines(ui, &cell.spans, Style { strong: true, ..Style::default() });
                        });
                    }
                    ui.end_row();
                    for row in rows {
                        for cell in row {
                            ui.vertical(|ui| {
                                ui.set_max_width(width);
                                self.inlines(ui, &cell.spans, Style::default());
                            });
                        }
                        ui.end_row();
                    }
                });
            }
            // No picture in the first version: its alt text is a caption.
            Block::Picture { alt, .. } => {
                let response = ui.add(Label::new(self.rich(alt, Style { em: true, dim: true, ..Style::default() })).wrap());
                self.out.notes.push(("help.caption".to_owned(), response.rect, true));
            }
        }
    }

    fn list(&mut self, ui: &mut Ui, list: &List, depth: usize) {
        for (n, item) in list.items.iter().enumerate() {
            let marker = if list.ordered { format!("{}.", n + 1) } else { "\u{2022}".to_owned() };
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.add_space(4.0 + 12.0 * depth as f32);
                ui.label(self.rich(&marker, Style { dim: true, ..Style::default() }));
                ui.vertical(|ui| {
                    self.inlines(ui, &item.text.spans, Style::default());
                    // A list of the format has two levels: deeper items were flattened when the topic was read.
                    if let Some(sub) = &item.sub
                        && depth == 0
                    {
                        self.list(ui, sub, depth + 1);
                    }
                });
            });
        }
    }

    /// A code block, in the monospace face, with its **Copy** button.
    fn code(&mut self, ui: &mut Ui, text: &str) {
        let n = self.out.copies;
        self.out.copies += 1;
        let t = self.t;
        let frame = Frame::new()
            .fill(t.input_fill)
            .stroke(Stroke::new(1.0, t.input_border))
            .inner_margin(Margin::same(6))
            .corner_radius(CornerRadius::same(4));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                let response = ui.small_button("Copy");
                self.out.notes.push((format!("help.copy.{n}"), response.rect, true));
                self.focusable(ui, &response);
                if response.clicked() {
                    self.out.actions.push(Action::Copy(text.to_owned()));
                }
            });
            ui.add(Label::new(RichText::new(text).monospace().color(t.text)).wrap());
        });
    }
}
