#![windows_subsystem = "windows"]
use eframe::egui::*;
use std::{collections::HashSet, fs, io::Write};
use weave_rs::{combine, parse, Link};
const INK: Color32 = Color32::from_rgb(23, 42, 47);
const GREEN: Color32 = Color32::from_rgb(10, 112, 88);
const MINT: Color32 = Color32::from_rgb(162, 239, 193);
const DIM: Color32 = Color32::from_rgb(88, 109, 114);
const PALE: Color32 = Color32::from_rgb(241, 245, 243);
const WHITE: Color32 = Color32::WHITE;
fn txt(s: impl Into<String>, n: f32, c: Color32) -> RichText {
    RichText::new(s).size(n).color(c)
}
fn btn(ui: &mut Ui, s: &str, w: f32, bg: Color32, fg: Color32) -> bool {
    ui.add_sized(
        [w, 38.],
        Button::new(txt(s, 15., fg))
            .fill(bg)
            .stroke(Stroke::NONE)
            .corner_radius(9),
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
        SidePanel::left("navigation")
            .exact_width(198.)
            .resizable(false)
            .frame(Frame::NONE.fill(INK).inner_margin(20))
            .show(ctx, |ui| {
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(35., 34.), Sense::hover());
                    for i in 0..3 {
                        let p = r.min + vec2(i as f32 * 10., if i == 1 { 0. } else { 6. });
                        ui.painter()
                            .rect_filled(Rect::from_min_size(p, vec2(7., 25.)), 4, MINT);
                    }
                    ui.label(txt("Weave RS", 23., WHITE).strong());
                });
                ui.add_space(46.);
                ui.label(txt("WORKSPACE", 12., MINT));
                ui.add_space(10.);
                for (i, t) in ["Recover", "Merge", "Compare"].iter().enumerate() {
                    let active = i == self.mode;
                    if btn(
                        ui,
                        t,
                        158.,
                        if active {
                            MINT
                        } else {
                            Color32::from_rgb(37, 60, 65)
                        },
                        if active { INK } else { WHITE },
                    ) {
                        self.mode = i;
                        self.refresh()
                    }
                    ui.add_space(5.);
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.label(txt("v0.1.0   /   Windows", 12., Color32::LIGHT_GRAY));
                    ui.add_space(8.);
                    ui.label(txt("Local files only", 15., MINT));
                    ui.add_space(14.);
                    if btn(
                        ui,
                        "Try sample files",
                        158.,
                        Color32::from_rgb(37, 60, 65),
                        WHITE,
                    ) {
                        self.sample()
                    }
                });
            });
        CentralPanel::default()
            .frame(Frame::NONE.fill(PALE).inner_margin(28))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        txt(
                            ["Recover bookmarks", "Merge bookmarks", "Compare exports"][self.mode],
                            30.,
                            INK,
                        )
                        .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if btn(ui, "Reset", 82., WHITE, DIM) {
                            let mode = self.mode;
                            *self = Self {
                                mode,
                                ..Default::default()
                            }
                        }
                    });
                });
                ui.label(txt(
                    [
                        "Find links missing from your current bookmarks, even if folders changed.",
                        "Combine two exports and remove repeated URLs within each folder.",
                        "See which URLs appear in only one of your exports.",
                    ][self.mode],
                    15.,
                    DIM,
                ));
                ui.add_space(18.);
                ui.columns(2, |cols| {
                    for (i, u) in cols.iter_mut().enumerate() {
                        Frame::NONE
                            .fill(WHITE)
                            .corner_radius(14)
                            .inner_margin(16)
                            .show(u, |ui| {
                                let name = self.files[i].name.clone();
                                let w = ui.available_width();
                                ui.set_min_width(w);
                                ui.label(
                                    txt(
                                        ["01    CURRENT EXPORT", "02    BACKUP EXPORT"][i],
                                        12.,
                                        GREEN,
                                    )
                                    .strong(),
                                );
                                ui.add_space(5.);
                                ui.add(
                                    Label::new(txt(
                                        if name.is_empty() {
                                            "Choose bookmark HTML"
                                        } else {
                                            &name
                                        },
                                        18.,
                                        INK,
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
                                        95.,
                                        PALE,
                                        GREEN,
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
                                    if self.files[i].links.len() > 0 {
                                        ui.label(txt(
                                            format!("{} links", self.files[i].links.len()),
                                            14.,
                                            DIM,
                                        ));
                                    }
                                });
                            });
                    }
                });
                ui.add_space(16.);
                ui.horizontal(|ui| {
                    ui.label(
                        txt(
                            format!(
                                "{}  {}",
                                self.rows.len(),
                                ["to recover", "to keep", "differences"][self.mode]
                            ),
                            21.,
                            GREEN,
                        )
                        .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_enabled_ui(!self.rows.is_empty(), |ui| {
                            if btn(ui, "Export all HTML", 144., GREEN, WHITE) {
                                self.save_file()
                            }
                        });
                        ui.add_sized(
                            [176., 32.],
                            TextEdit::singleline(&mut self.query).hint_text("Search results"),
                        );
                    });
                });
                ui.add_space(6.);
                let skipped = self.files.iter().map(|s| s.skip).sum::<usize>();
                ui.add(
                    Label::new(txt(
                        format!(
                            "{}{}{}",
                            if self.demo { "Sample data   /   " } else { "" },
                            self.message,
                            if skipped > 0 {
                                format!("   /   {skipped} unsupported")
                            } else {
                                String::new()
                            }
                        ),
                        14.,
                        DIM,
                    ))
                    .truncate(),
                )
                .on_hover_text(&self.message);
                ui.add_space(10.);
                Frame::NONE
                    .fill(WHITE)
                    .inner_margin(16)
                    .corner_radius(14)
                    .show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        let q = self.query.to_lowercase();
                        let results: Vec<_> = self
                            .rows
                            .iter()
                            .filter(|(label, l)| {
                                q.is_empty()
                                    || [label, &l.title, &l.href]
                                        .iter()
                                        .any(|v| v.to_lowercase().contains(&q))
                            })
                            .collect();
                        if results.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space((ui.available_height() * 0.5 - 66.).max(0.));
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(84., 68.), Sense::hover());
                                for (i, c) in [MINT, GREEN].into_iter().enumerate() {
                                    let p = rect.min + vec2(9. + i as f32 * 25., i as f32 * 10.);
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(p, vec2(37., 50.)),
                                        7,
                                        c,
                                    );
                                    for y in [12., 21.] {
                                        ui.painter().rect_filled(
                                            Rect::from_min_size(p + vec2(8., y), vec2(21., 3.)),
                                            2,
                                            WHITE,
                                        );
                                    }
                                }
                                ui.label(
                                    txt(
                                        if !self.ready() {
                                            "Choose two exports to start"
                                        } else if !q.is_empty() {
                                            "No search results"
                                        } else {
                                            "No differences found"
                                        },
                                        20.,
                                        INK,
                                    )
                                    .strong(),
                                );
                                ui.label(txt("Your original files stay untouched.", 15., DIM));
                            });
                        } else {
                            ScrollArea::vertical().show_rows(
                                ui,
                                52.,
                                results.len(),
                                |ui, range| {
                                    for i in range {
                                        let (label, l) = results[i];
                                        ui.horizontal(|ui| {
                                            let w = ui.available_width();
                                            ui.allocate_ui_with_layout(
                                                vec2(w - 168., 52.),
                                                Layout::top_down(Align::Min),
                                                |ui| {
                                                    ui.set_min_size(vec2(w - 168., 52.));
                                                    ui.add_space(6.);
                                                    ui.add(
                                                        Label::new(
                                                            txt(&l.title, 16., INK).strong(),
                                                        )
                                                        .truncate(),
                                                    )
                                                    .on_hover_text(&l.title);
                                                    ui.add(
                                                        Label::new(txt(&l.href, 13., DIM))
                                                            .truncate(),
                                                    )
                                                    .on_hover_text(&l.href);
                                                },
                                            );
                                            ui.add(
                                                Label::new(txt(
                                                    if label.is_empty() { "Root" } else { label },
                                                    14.,
                                                    GREEN,
                                                ))
                                                .truncate(),
                                            )
                                            .on_hover_text(label);
                                        });
                                    }
                                },
                            );
                        }
                    });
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
            .with_inner_size([1020., 710.])
            .with_min_inner_size([850., 580.]),
        ..Default::default()
    };
    eframe::run_native(
        "Weave RS",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(Visuals::light());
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
}
