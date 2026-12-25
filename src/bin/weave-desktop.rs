#![windows_subsystem = "windows"]
use eframe::egui::*;
use std::{collections::HashSet, fs, io::Write};
use weave_rs::{combine, parse, Link};

use catppuccin_egui::MOCHA;
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as icons;
const INK: Color32 = MOCHA.base;
const SIDE: Color32 = MOCHA.mantle;
const CARD: Color32 = MOCHA.surface0;
const LINE: Color32 = MOCHA.surface1;
const WHITE: Color32 = MOCHA.text;
const DIM: Color32 = MOCHA.subtext0;
const LIME: Color32 = MOCHA.green;
const LILAC: Color32 = MOCHA.mauve;
fn mark(ui: &mut Ui, n: usize, color: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(28., 30.), Sense::hover());
    let c = r.center();
    for i in 0..3 {
        let offset = vec2((i as f32 - 1.) * 6., if i == 1 { -3. } else { 2. });
        ui.painter().line_segment(
            [c + offset + vec2(-2., 6.), c + offset + vec2(2., -6.)],
            Stroke::new(n as f32, color),
        );
    }
}
fn card() -> Frame {
    Frame::NONE
        .fill(CARD)
        .corner_radius(10)
        .inner_margin(15)
        .stroke(Stroke::new(1.0_f32, LINE))
}
fn txt(s: impl Into<String>, n: f32, c: Color32) -> RichText {
    RichText::new(s).size(n).color(c)
}
fn btn(ui: &mut Ui, s: &str, w: f32, bg: Color32, fg: Color32) -> bool {
    ui.add_sized(
        [w, 33.],
        Button::new(txt(s, 14., fg))
            .fill(bg)
            .stroke(Stroke::NONE)
            .corner_radius(7),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
    .clicked()
}
#[derive(Default)]
struct Source {
    name: String,
    links: Vec<Link>,
    skip: usize,
}
impl Source {
    fn new(name: String, data: &str) -> Result<Self, String> {
        let (links, skip) = parse(data)?;
        if links.is_empty() {
            return Err("No HTTP or HTTPS bookmarks found.".into());
        }
        Ok(Self { name, links, skip })
    }
}
#[derive(Default)]
struct Desk {
    files: [Source; 2],
    mode: usize,
    rows: Vec<(String, Link)>,
    message: String,
    query: String,
    demo: bool,
    shot: u8,
    selected: usize,
    copied: bool,
}
impl Desk {
    fn sample(&mut self) {
        let page = |names: &[&str]| {
            format!(
                "<DL><DT><H3>Studio</H3><DL>{}</DL></DL>",
                names
                    .iter()
                    .map(|s| format!(
                        "<DT><A HREF='https://example.org/{}'>{s}</A>",
                        s.replace(' ', "-").to_lowercase()
                    ))
                    .collect::<String>()
            )
        };
        self.files = [
            Source::new(
                "Today.html".into(),
                &page(&["Design systems", "City walks", "Maps"]),
            )
            .unwrap(),
            Source::new(
                "Last summer.html".into(),
                &page(&[
                    "Design systems",
                    "A guide to typography",
                    "Color palettes",
                    "Maps",
                    "Field recordings",
                    "A guide to typography",
                    "Studio reading list",
                    "Trail maps",
                ]),
            )
            .unwrap(),
        ];
        self.demo = true;
        self.refresh()
    }
    fn ready(&self) -> bool {
        self.files.iter().all(|s| !s.links.is_empty())
    }
    fn refresh(&mut self) {
        self.query.clear();
        self.selected = 0;
        self.copied = false;
        self.rows.clear();
        self.message.clear();
        if !self.ready() {
            return;
        }
        let [a, b] = &self.files;
        if self.mode == 2 {
            for (left, right, label) in [(a, b, "Current only"), (b, a, "Backup only")] {
                let mut seen: HashSet<_> = right.links.iter().map(|l| &l.href).collect();
                for l in &left.links {
                    if seen.insert(&l.href) {
                        self.rows.push((label.into(), l.clone()))
                    }
                }
            }
        } else {
            let (current, input) = if self.mode == 0 {
                (Some(a.links.clone()), b.links.clone())
            } else {
                (None, [a.links.clone(), b.links.clone()].concat())
            };
            let total = input.len();
            let (html, count, existing) = combine(current, input);
            self.message = format!(
                "{} already present    /    Duplicates removed: {}",
                existing,
                total - count - existing
            );
            for l in parse(&html).unwrap().0 {
                self.rows.push((l.path.join(" / "), l))
            }
        }
    }
    fn save_file(&mut self) {
        let name = ["recovered.html", "merged.html", "differences.html"][self.mode];
        if let Some(mut path) = rfd::FileDialog::new()
            .add_filter("Bookmarks", &["html"])
            .set_file_name(name)
            .save_file()
        {
            path.set_extension("html");
            let links = self
                .rows
                .iter()
                .map(|(label, l)| {
                    let mut x = l.clone();
                    if self.mode == 2 {
                        x.path.insert(0, label.clone())
                    }
                    x
                })
                .collect();
            let html = combine(None, links).0;
            self.message = match fs::File::create_new(path).and_then(|mut f| {
                f.write_all(html.as_bytes())?;
                f.sync_all()
            }) {
                Ok(()) => "Saved. Import the HTML into your browser.".into(),
                Err(e) => format!("Save failed. Choose a new name. {e}"),
            };
        }
    }
}
impl eframe::App for Desk {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx)
    }
}
impl Desk {
    fn draw(&mut self, ctx: &Context) {
        if self.shot > 0 {
            if self.shot == 3 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()))
            }
            self.shot = self.shot.saturating_add(1);
            ctx.request_repaint();
            ctx.input(|i| {
                for event in &i.events {
                    if let Event::Screenshot { image, .. } = event {
                        let mut out = std::io::Cursor::new(Vec::new());
                        image::DynamicImage::ImageRgba8(
                            image::RgbaImage::from_raw(
                                image.width() as _,
                                image.height() as _,
                                image.pixels.iter().flat_map(|p| p.to_array()).collect(),
                            )
                            .unwrap(),
                        )
                        .write_to(&mut out, image::ImageFormat::Png)
                        .unwrap();
                        if let Ok(mut file) = fs::File::create_new("preview.png") {
                            let _ = file.write_all(out.get_ref());
                        }
                        std::process::exit(0)
                    }
                }
            });
        }

        let wide = ctx.screen_rect().width() >= 1040.;
        let search = ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F));
        SidePanel::left("nav")
            .exact_width(186.)
            .resizable(false)
            .frame(Frame::NONE.fill(SIDE).inner_margin(14))
            .show(ctx, |ui| {
                ui.add_space(5.);
                ui.horizontal(|ui| {
                    mark(ui, 4, LILAC);
                    ui.label(txt("Weave RS", 20., WHITE).strong());
                });
                ui.add_space(30.);
                ui.label(txt("   Workspace", 13., DIM));
                ui.add_space(6.);
                for (i, title) in ["Recover", "Merge", "Compare"].iter().enumerate() {
                    let icon = [icons::CLOCK, icons::ARROWS_MERGE, icons::ARROWS_LEFT_RIGHT][i];
                    let active = self.mode == i;
                    if ui
                        .add_sized(
                            [158., 39.],
                            SelectableLabel::new(
                                active,
                                txt(
                                    format!("  {icon}    {title}"),
                                    16.,
                                    if active { WHITE } else { DIM },
                                ),
                            ),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.mode = i;
                        self.refresh()
                    }
                }
                ui.add_space(18.);
                ui.separator();
                ui.add_space(14.);
                ui.label(txt("   Quick start", 13., DIM));
                ui.add_space(6.);
                if btn(ui, "Try sample files", 158., CARD, WHITE) {
                    self.sample()
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.label(txt("   Weave RS  /  0.3.0", 12., DIM));
                    ui.add_space(6.);
                    ui.label(txt("   Offline mode", 14., LIME));
                    ui.add_space(10.);
                    ui.separator();
                });
            });
        let q = self.query.to_lowercase();
        let visible: Vec<_> = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(i, (label, l))| {
                (q.is_empty()
                    || [label, &l.title, &l.href]
                        .iter()
                        .any(|v| v.to_lowercase().contains(&q)))
                .then_some(i)
            })
            .collect();
        if !visible.contains(&self.selected) {
            self.selected = visible.first().copied().unwrap_or(0);
            self.copied = false;
        }
        if wide && self.ready() {
            SidePanel::right("details")
                .exact_width(245.)
                .resizable(false)
                .frame(Frame::NONE.fill(SIDE).inner_margin(20))
                .show(ctx, |ui| {
                    ui.add_space(9.);
                    ui.label(txt("Bookmark details", 16., WHITE).strong());
                    ui.add_space(19.);
                    ui.separator();
                    ui.add_space(18.);
                    if visible.is_empty() {
                        ui.label(txt("No bookmark selected", 14., DIM));
                        return;
                    }
                    let (label, l) = &self.rows[self.selected];
                    ScrollArea::vertical().id_salt("inspector").show(ui, |ui| {
                        ui.label(txt(&l.title, 19., WHITE).strong());
                        ui.add_space(19.);
                        for (heading, value) in
                            [("Folder", l.path.join(" / ")), ("URL", l.href.clone())]
                        {
                            ui.label(txt(heading, 13., DIM));
                            ui.add_space(4.);
                            ui.add(
                                Label::new(txt(
                                    if value.is_empty() {
                                        "Root".into()
                                    } else {
                                        value
                                    },
                                    14.,
                                    WHITE,
                                ))
                                .wrap(),
                            );
                            ui.add_space(18.);
                        }
                        if btn(
                            ui,
                            if self.copied { "Copied!" } else { "Copy URL" },
                            ui.available_width(),
                            LINE,
                            WHITE,
                        ) {
                            ctx.copy_text(l.href.clone());
                            self.copied = true
                        }
                        ui.add_space(18.);
                        ui.separator();
                        ui.add_space(14.);
                        ui.label(txt("Result", 13., DIM));
                        ui.add_space(4.);
                        ui.label(txt(
                            match self.mode {
                                0 => "Missing from current export",
                                1 => "Included in merge",
                                _ => label,
                            },
                            14.,
                            LIME,
                        ));
                    });
                });
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(INK).inner_margin(24))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(txt("Bookmarks   /", 14., DIM));
                    ui.label(txt(["Recover", "Merge", "Compare"][self.mode], 14., WHITE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if btn(ui, "Reset", 68., CARD, WHITE) {
                            let mode = self.mode;
                            *self = Self {
                                mode,
                                ..Default::default()
                            };
                            ctx.request_repaint()
                        }
                        if self.demo {
                            ui.label(txt("Sample data", 13., LIME));
                        }
                    });
                });
                ui.add_space(13.);
                ui.label(
                    txt(
                        [
                            "Recover missing links",
                            "Merge bookmarks",
                            "Compare exports",
                        ][self.mode],
                        26.,
                        WHITE,
                    )
                    .strong(),
                );
                ui.label(txt(
                    [
                        "Keep only backup links missing from your current export.",
                        "Combine both exports and remove duplicate links within each folder.",
                        "Find URLs unique to either file, ignoring folder changes.",
                    ][self.mode],
                    14.,
                    DIM,
                ));
                ui.add_space(16.);
                ui.columns(2, |cols| {
                    for (i, u) in cols.iter_mut().enumerate() {
                        card().show(u, |ui| {
                            ui.set_min_width(ui.available_width());
                            let name = self.files[i].name.clone();
                            ui.label(txt(
                                format!(
                                    "{}   {}",
                                    icons::FILE_HTML,
                                    ["Current export", "Backup export"][i]
                                ),
                                14.,
                                if i == 0 { LILAC } else { LIME },
                            ));
                            ui.add_space(5.);
                            ui.add(
                                Label::new(txt(
                                    if name.is_empty() {
                                        "Bookmark HTML"
                                    } else {
                                        &name
                                    },
                                    17.,
                                    WHITE,
                                ))
                                .truncate(),
                            )
                            .on_hover_text(&name);
                            ui.add_space(8.);
                            ui.horizontal(|ui| {
                                if btn(
                                    ui,
                                    if name.is_empty() {
                                        "Browse..."
                                    } else {
                                        "Replace"
                                    },
                                    90.,
                                    LINE,
                                    WHITE,
                                ) {
                                    if let Some(p) = rfd::FileDialog::new()
                                        .add_filter("Bookmark HTML", &["html", "htm"])
                                        .pick_file()
                                    {
                                        let data = fs::read_to_string(&p)
                                            .map_err(|e| e.to_string())
                                            .and_then(|v| {
                                                Source::new(
                                                    p.file_name()
                                                        .unwrap_or_default()
                                                        .to_string_lossy()
                                                        .into_owned(),
                                                    &v,
                                                )
                                            });
                                        match data {
                                            Ok(f) => {
                                                if self.demo {
                                                    self.files = Default::default();
                                                    self.demo = false
                                                }
                                                self.files[i] = f;
                                                self.refresh()
                                            }
                                            Err(e) => {
                                                self.files[i] = Source::default();
                                                self.refresh();
                                                self.message = e
                                            }
                                        }
                                    }
                                }

                                if !name.is_empty() {
                                    ui.label(txt(
                                        format!("{} links", self.files[i].links.len()),
                                        13.,
                                        DIM,
                                    ));
                                }
                            });
                        });
                    }
                });
                if visible.iter().any(|&i| i >= self.rows.len()) {
                    ctx.request_repaint();
                    return;
                }
                ui.add_space(18.);
                ui.horizontal(|ui| {
                    ui.label(
                        txt(
                            format!(
                                "{} {}",
                                self.rows.len(),
                                ["to recover", "to keep", "differences"][self.mode]
                            ),
                            18.,
                            WHITE,
                        )
                        .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_enabled_ui(!self.rows.is_empty(), |ui| {
                            if btn(
                                ui,
                                &format!("{}  Export all HTML", icons::EXPORT),
                                132.,
                                LILAC,
                                INK,
                            ) {
                                self.save_file()
                            }
                        });
                        let response = ui.add_sized(
                            [167., 30.],
                            TextEdit::singleline(&mut self.query)
                                .hint_text(txt("Search     Ctrl+F", 13., DIM))
                                .margin(Margin::symmetric(9, 7)),
                        );
                        if search {
                            response.request_focus()
                        }
                        if response.changed() {
                            ctx.request_repaint()
                        }
                    });
                });
                let skipped = self.files.iter().map(|s| s.skip).sum::<usize>();
                ui.add_space(4.);
                let status = format!(
                    "{}{}",
                    self.message,
                    if skipped > 0 {
                        format!("   /   {skipped} unsupported")
                    } else {
                        String::new()
                    }
                );
                ui.add(Label::new(txt(&status, 13., DIM)).truncate())
                    .on_hover_text(status);
                ui.add_space(9.);
                ui.separator();
                ui.add_space(6.);
                if visible.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space((ui.available_height() * 0.5 - 58.).max(0.));
                        mark(ui, 5, LILAC);
                        ui.add_space(10.);
                        ui.label(txt(
                            if !self.ready() {
                                "Choose two bookmark exports"
                            } else if !q.is_empty() {
                                "No matching bookmarks"
                            } else {
                                "No differences found"
                            },
                            19.,
                            WHITE,
                        ));
                        ui.label(txt("Your original files stay untouched.", 14., DIM));
                    });
                } else {
                    let table_area = ui.available_rect_before_wrap();
                    TableBuilder::new(ui)
                        .cell_layout(Layout::left_to_right(Align::Center))
                        .striped(true)
                        .resizable(true)
                        .sense(Sense::click())
                        .column(Column::initial(240.).at_least(120.).clip(true))
                        .column(Column::remainder().at_least(95.).clip(true))
                        .column(Column::initial(132.).at_least(82.).clip(true))
                        .header(31., |mut header| {
                            for title in [
                                "Bookmark",
                                "URL",
                                if self.mode == 2 { "Source" } else { "Folder" },
                            ] {
                                header.col(|ui| {
                                    ui.label(txt(title, 14., DIM).strong());
                                });
                            }
                        })
                        .body(|body| {
                            body.rows(46., visible.len(), |mut row| {
                                let i = visible[row.index()];
                                let (label, l) = &self.rows[i];
                                row.set_selected(i == self.selected);
                                row.col(|ui| {
                                    ui.label(txt(
                                        icons::BOOKMARK_SIMPLE,
                                        19.,
                                        [LILAC, LIME, MOCHA.peach, MOCHA.sky][i % 4],
                                    ));
                                    ui.add(
                                        Label::new(txt(&l.title, 15., WHITE))
                                            .truncate()
                                            .sense(Sense::hover()),
                                    );
                                });
                                row.col(|ui| {
                                    ui.add(
                                        Label::new(txt(&l.href, 13., DIM))
                                            .truncate()
                                            .sense(Sense::hover()),
                                    );
                                });
                                row.col(|ui| {
                                    if self.mode != 2 {
                                        ui.label(txt(icons::FOLDER, 16., MOCHA.yellow));
                                    }
                                    ui.add(
                                        Label::new(txt(
                                            if label.is_empty() { "Root" } else { label },
                                            14.,
                                            WHITE,
                                        ))
                                        .truncate()
                                        .sense(Sense::hover()),
                                    );
                                });
                                let r = row
                                    .response()
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text(format!(
                                        "{}\n{}\n{}\nRight-click to copy URL",
                                        l.title, l.href, label
                                    ));
                                let hit = ctx
                                    .pointer_interact_pos()
                                    .is_some_and(|p| r.rect.contains(p) && table_area.contains(p));
                                if hit && ctx.input(|s| s.pointer.primary_clicked()) {
                                    self.selected = i;
                                    self.copied = false;
                                    ctx.request_repaint()
                                }
                                if hit && ctx.input(|s| s.pointer.secondary_clicked()) {
                                    ctx.copy_text(l.href.clone());
                                    self.selected = i;
                                    self.copied = true;
                                    ctx.request_repaint()
                                }
                            });
                        });
                }
            });
    }
}
fn main() -> eframe::Result {
    let mut app = Desk::default();
    if std::env::args().any(|s| s == "--preview") {
        app.sample();
        app.shot = 1;
    }
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1180., 740.])
            .with_min_inner_size([850., 580.]),
        ..Default::default()
    };
    eframe::run_native(
        "Weave RS",
        options,
        Box::new(move |cc| {
            let mut fonts = FontDefinitions::default();
            egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
            cc.egui_ctx.set_fonts(fonts);
            catppuccin_egui::set_theme(&cc.egui_ctx, MOCHA);
            cc.egui_ctx.style_mut(|style| {
                style.visuals.selection.bg_fill = MOCHA.surface1;
                style.visuals.selection.stroke.color = MOCHA.text;
            });
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_modes() {
        let mut app = Desk::default();
        app.sample();
        assert_eq!(app.rows.len(), 5);
        app.query = "color".into();
        app.mode = 1;
        app.refresh();
        assert_eq!(app.rows.len(), 8);
        assert!(app.query.is_empty());
        app.mode = 2;
        app.refresh();
        assert_eq!(app.rows.len(), 6);
        assert_eq!(
            app.rows.iter().filter(|(s, _)| s == "Current only").count(),
            1
        );
        app.files[0] = Source::default();
        app.refresh();
        assert!(app.rows.is_empty());
    }
    #[test]
    fn empty_export() {
        assert!(Source::new("Empty".into(), "<DL></DL>").is_err())
    }
    #[test]
    fn click_table_and_switch_modes() {
        let ctx = Context::default();
        let mut app = Desk::default();
        app.sample();
        let frame = |events: Vec<Event>, desk: &mut Desk| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180., 740.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| desk.draw(ctx));
        };
        for _ in 0..3 {
            frame(vec![], &mut app)
        }
        for (x, y) in [(302., 470.), (78., 170.)] {
            let pos = pos2(x, y);
            frame(vec![Event::PointerMoved(pos)], &mut app);
            for pressed in [true, false] {
                frame(
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                    &mut app,
                )
            }
            if x > 200. {
                assert_eq!(app.selected, 1)
            } else {
                assert_eq!(app.mode, 1)
            }
        }
    }
}
