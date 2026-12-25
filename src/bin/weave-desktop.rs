#![windows_subsystem = "windows"]
use eframe::egui::*;
use std::{collections::HashSet, fs, io::Write};
use weave_rs::{combine, parse, Link};

use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as icons;
const INK: Color32 = Color32::from_rgb(24, 32, 53);
const DIM: Color32 = Color32::from_rgb(90, 106, 133);
const BLUE: Color32 = Color32::from_rgb(40, 93, 242);
const LINE: Color32 = Color32::from_rgb(218, 226, 241);
const PALE: Color32 = Color32::from_rgb(239, 243, 250);
const WHITE: Color32 = Color32::WHITE;
const ICON: &[u8] = include_bytes!("../../assets/icon.png");
const ART: &[u8] = include_bytes!("../../assets/folder.png");
fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let path = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join("Fonts");
    if let Ok(bytes) = fs::read(path.join("segoeui.ttf")) {
        fonts
            .font_data
            .insert("system".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "system".into());
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let mut bold = fonts.families[&FontFamily::Proportional].clone();
    if let Ok(bytes) = fs::read(path.join("segoeuib.ttf")) {
        fonts
            .font_data
            .insert("bold".into(), FontData::from_owned(bytes).into());
        bold.insert(0, "bold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("heading".into()), bold);
    ctx.set_fonts(fonts);
    ctx.set_visuals(Visuals::light());
    ctx.style_mut(|style| {
        style.visuals.override_text_color = Some(INK);
        style.visuals.faint_bg_color = Color32::from_rgb(248, 250, 254);
        style.visuals.selection.bg_fill = Color32::from_rgb(221, 233, 255);
        style.visuals.selection.stroke.color = BLUE;
        style.visuals.widgets.noninteractive.bg_stroke.color = LINE;
        style.visuals.widgets.inactive.weak_bg_fill = PALE;
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(15.));
    });
}
fn font(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("heading".into()))
}
fn texture(ctx: &Context, name: &str, data: &[u8]) -> TextureHandle {
    let rgba = image::load_from_memory(data).unwrap().to_rgba8();
    ctx.load_texture(
        name,
        ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba),
        TextureOptions::LINEAR,
    )
}
fn center(ui: &Ui, at: Pos2, s: &str, f: FontId, c: Color32) {
    ui.painter().text(at, Align2::CENTER_CENTER, s, f, c);
}
fn hit(ui: &Ui, r: Rect, key: &str) -> Response {
    let response = ui
        .interact(r, ui.id().with(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, key));
    if response.has_focus() {
        ui.painter().rect_stroke(
            r.expand(3.),
            12,
            Stroke::new(1.5_f32, BLUE),
            StrokeKind::Outside,
        );
    }
    response
}
fn shadow(ui: &Ui, r: Rect, rad: u8) {
    for i in 1..=5 {
        ui.painter().rect_filled(
            r.translate(vec2(0., 2.)).expand(i as f32),
            rad + i,
            Color32::from_rgba_unmultiplied(38, 78, 164, 5),
        );
    }
}
fn primary(ui: &Ui, r: Rect, label: &str, icon: &str) -> bool {
    let b = hit(ui, r, label);
    shadow(ui, r, 11);
    ui.painter().rect_filled(
        r,
        11,
        if b.hovered() {
            Color32::from_rgb(26, 74, 219)
        } else {
            BLUE
        },
    );
    let width = ui
        .painter()
        .layout_no_wrap(label.into(), font(16.), WHITE)
        .size()
        .x;
    center(ui, r.center() - vec2(15., 0.), label, font(16.), WHITE);
    center(
        ui,
        r.center() + vec2(width / 2. + 7., 0.),
        icon,
        FontId::proportional(21.),
        WHITE,
    );
    b.clicked()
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
    results: bool,
    options: bool,
    confirming: bool,
    confirm_export: bool,
    art: Option<TextureHandle>,
    logo: Option<TextureHandle>,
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
                "Backup.html".into(),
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

        let on_results = self.results;
        CentralPanel::default()
            .frame(Frame::NONE.fill(WHITE))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let logo = self.logo.get_or_insert_with(|| texture(ctx, "brand", ICON));
                ui.painter().image(
                    logo.id(),
                    Rect::from_min_size(pos2(23., 19.), vec2(30., 30.)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    WHITE,
                );
                ui.painter()
                    .text(pos2(62., 34.), Align2::LEFT_CENTER, "Weave", font(20.), INK);
                let options = Rect::from_center_size(pos2(rect.right() - 36., 34.), vec2(38., 38.));
                let gear = hit(ui, options, "Options");
                center(
                    ui,
                    options.center(),
                    icons::SLIDERS_HORIZONTAL,
                    FontId::proportional(23.),
                    if gear.hovered() { BLUE } else { DIM },
                );
                if gear.on_hover_text("Options and help").clicked() {
                    self.options = true;
                }
                if self.demo {
                    let tag = options.translate(vec2(-66., 0.)).expand2(vec2(24., -6.));
                    ui.painter().rect_filled(tag, 12, PALE);
                    center(
                        ui,
                        tag.center(),
                        "Sample data",
                        FontId::proportional(12.),
                        DIM,
                    );
                }
                if on_results {
                    self.review(ui, rect)
                } else {
                    self.start(ui, rect)
                }
            });
        if self.options {
            let popup=Modal::new(Id::new("preferences")).show(ctx,|ui|{
 ui.set_width(340.);
 ui.heading("Weave RS");
 ui.label("Export your bookmarks as HTML in your browser’s bookmark manager. Choose your current file first and an older backup second.");
 ui.add_space(8.);
 ui.label("Only HTTP and HTTPS bookmarks are included. All processing happens on this device.");
 ui.add_space(10.);
 ui.checkbox(&mut self.confirm_export,"Confirm before saving an export");
 ui.add_space(10.);
 ui.horizontal(|ui|{
 if ui.button("Clear files").clicked(){self.clear()}
 if ui.button("Try sample files").clicked(){self.sample();self.message.clear();self.options=false;self.results=false}
 if ui.button("Done").clicked(){self.options=false}
 });
 });
            if popup.should_close() {
                self.options = false
            }
        }
        if self.confirming {
            let modal = Modal::new(Id::new("confirm")).show(ctx, |ui| {
                ui.set_width(330.);
                ui.heading("Export bookmarks?");
                ui.label(format!(
                    "Save all {} results, including any hidden by search, to a new HTML file.",
                    self.rows.len()
                ));
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.confirming = false
                    }
                    if ui.button("Choose destination").clicked() {
                        self.confirming = false;
                        self.save_file()
                    }
                });
            });
            if modal.should_close() {
                self.confirming = false
            }
        }
    }
    fn clear(&mut self) {
        self.files = Default::default();
        self.demo = false;
        self.results = false;
        self.options = false;
        self.refresh()
    }
    fn pick(&mut self, i: usize) {
        let Some(path) = rfd::FileDialog::new()
            .set_title(["Choose current bookmarks", "Choose backup bookmarks"][i])
            .add_filter("Bookmark HTML", &["html", "htm"])
            .pick_file()
        else {
            return;
        };
        let data = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|raw| {
                Source::new(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    &raw,
                )
            });
        match data {
            Ok(src) => self.replace(i, src),
            Err(err) => {
                self.message = err;
                if self.ready() {
                    self.files[i] = Source::default();
                    self.rows.clear();
                }
            }
        }
    }
    fn replace(&mut self, i: usize, src: Source) {
        if self.demo {
            self.clear()
        }
        self.files[i] = src;
        self.message.clear();
        self.rows.clear();
        self.results = false;
    }
    fn start(&mut self, ui: &mut Ui, rect: Rect) {
        let cx = rect.center().x;
        let y = (rect.height() - 553.).max(0.) * 0.42;
        let at = |x: f32, h: f32| pos2(cx + x, y + h);
        let block = |x, h, w, l| Rect::from_center_size(at(x, h), vec2(w, l));
        ui.painter()
            .rect_filled(block(0., 92., 334., 44.), 13, PALE);
        for (i, title) in ["Recover", "Merge", "Compare"].iter().enumerate() {
            let r = block((i as f32 - 1.) * 109., 92., 106., 36.);
            let b = hit(ui, r, title);
            if self.mode == i {
                shadow(ui, r, 10);
                ui.painter().rect_filled(r, 10, WHITE);
            }
            center(
                ui,
                r.center(),
                title,
                FontId::proportional(15.),
                if self.mode == i || b.hovered() {
                    BLUE
                } else {
                    DIM
                },
            );
            if b.clicked() {
                self.mode = i;
                self.message.clear()
            }
        }
        let art = self
            .art
            .get_or_insert_with(|| texture(ui.ctx(), "folder", ART));
        ui.painter().image(
            art.id(),
            block(0., 198., 506., 157.),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            WHITE,
        );
        center(
            ui,
            at(0., 299.),
            [
                "Find lost bookmarks",
                "Merge bookmarks",
                "Compare bookmarks",
            ][self.mode],
            font(29.),
            INK,
        );
        center(
            ui,
            at(0., 336.),
            [
                "Compare today’s bookmarks with an older backup.",
                "Combine both files and remove repeats in each folder.",
                "Find links that appear in only one file.",
            ][self.mode],
            FontId::proportional(15.),
            DIM,
        );
        for i in 0..2 {
            let f = &self.files[i];
            let r = block(if i == 0 { -103. } else { 103. }, 397., 169., 49.);
            let label = ["Current file", "Backup file"][i];
            let b = hit(ui, r, label);
            ui.painter().rect_stroke(
                r,
                11,
                Stroke::new(1.2_f32, if b.hovered() { BLUE } else { LINE }),
                StrokeKind::Inside,
            );
            let name = if f.name.is_empty() { label } else { &f.name };
            let text = ui.painter().layout(
                name.to_owned(),
                FontId::proportional(15.),
                INK,
                f32::INFINITY,
            );
            let start = r.center().x - (text.size().x.min(114.) + 29.) * 0.5;
            center(
                ui,
                pos2(start + 10., r.center().y),
                icons::FILE_TEXT,
                FontId::proportional(22.),
                BLUE,
            );
            let clip = r.shrink2(vec2(12., 4.));
            ui.painter().with_clip_rect(clip).galley(
                pos2(start + 29., r.center().y - text.size().y * 0.5),
                text,
                INK,
            );
            if b.on_hover_text(if f.name.is_empty() {
                format!("Choose {label}")
            } else {
                format!(
                    "{label}: {} ({} links) — click to replace",
                    f.name,
                    f.links.len()
                )
            })
            .clicked()
            {
                self.pick(i)
            }
        }
        let swap = hit(ui, block(0., 397., 34., 40.), "Swap files");
        center(
            ui,
            at(0., 397.),
            icons::ARROWS_LEFT_RIGHT,
            FontId::proportional(21.),
            if swap.hovered() { BLUE } else { DIM },
        );
        if swap
            .on_hover_text("Swap current and backup files")
            .clicked()
        {
            self.files.swap(0, 1);
            self.message.clear()
        }
        if primary(
            ui,
            block(0., 470., 375., 50.),
            ["Find missing links", "Preview merge", "Compare files"][self.mode],
            icons::ARROW_RIGHT,
        ) {
            if self.ready() {
                self.refresh();
                self.results = true
            } else {
                self.pick(if self.files[0].links.is_empty() { 0 } else { 1 })
            }
        }
        if self.message.is_empty() {
            let action = if self.files.iter().all(|f| f.links.is_empty()) {
                "Try sample files"
            } else {
                "Clear files"
            };
            let b = hit(ui, block(0., 524., 144., 32.), action);
            center(
                ui,
                b.rect.center(),
                action,
                FontId::proportional(14.),
                if b.hovered() { BLUE } else { DIM },
            );
            if b.clicked() {
                if action == "Clear files" {
                    self.clear()
                } else {
                    self.sample();
                    self.message.clear()
                }
            }
        } else {
            let msg = hit(
                ui,
                block(0., 524., rect.width() - 32., 38.),
                "Dismiss error",
            );
            ui.painter().with_clip_rect(msg.rect).text(
                msg.rect.center(),
                Align2::CENTER_CENTER,
                &self.message,
                FontId::proportional(13.),
                Color32::from_rgb(177, 45, 55),
            );
            if msg
                .on_hover_text(format!("{} · Click to dismiss", self.message))
                .clicked()
            {
                self.message.clear()
            }
        }
    }
    fn review(&mut self, ui: &mut Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        let w = rect.width().min(1000.) - 48.;
        let x = rect.center().x - w / 2.;
        let back = hit(
            ui,
            Rect::from_min_size(pos2(x, 65.), vec2(128., 33.)),
            "Back to files",
        );
        ui.painter().text(
            back.rect.left_center(),
            Align2::LEFT_CENTER,
            format!("{}   Back to files", icons::ARROW_LEFT),
            FontId::proportional(15.),
            BLUE,
        );
        if back.clicked()
            || (!self.options && !self.confirming && ctx.input(|i| i.key_pressed(Key::Escape)))
        {
            self.results = false;
            self.message.clear();
            return;
        }
        let title = ["Missing links", "Merged bookmarks", "Differences"][self.mode];
        ui.painter().text(
            pos2(x, 121.),
            Align2::LEFT_CENTER,
            format!("{}  ·  {}", title, self.rows.len()),
            font(22.),
            INK,
        );
        let search_box = Rect::from_min_size(pos2(x + w - 163., 105.), vec2(163., 32.));
        ui.painter().rect_filled(search_box, 9, PALE);
        let search = ui.put(
            Rect::from_min_size(pos2(x + w - 163., 105.), vec2(163., 32.)),
            TextEdit::singleline(&mut self.query)
                .frame(false)
                .margin(Margin::symmetric(9, 7))
                .hint_text(txt("Search    Ctrl+F", 14., DIM)),
        );
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F)) {
            search.request_focus()
        }
        let skipped = self.files.iter().map(|f| f.skip).sum::<usize>();
        let mut msg = self.message.clone();
        if msg.is_empty() {
            msg = "Unique URLs grouped by source".into()
        }
        if skipped > 0 {
            msg.push_str(&format!("   ·   {skipped} unsupported"))
        }
        ui.put(
            Rect::from_min_size(pos2(x, 143.), vec2(w, 25.)),
            Label::new(txt(&msg, 13., DIM)).truncate(),
        )
        .on_hover_text(msg);
        let q = self.query.to_lowercase();
        let visible: Vec<_> = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(i, (label, l))| {
                (q.is_empty()
                    || [label, &l.title, &l.href]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&q)))
                .then_some(i)
            })
            .collect();
        if !visible.contains(&self.selected) {
            self.selected = visible.first().copied().unwrap_or(0);
            self.copied = false;
        }
        let table_area = Rect::from_min_max(pos2(x, 178.), pos2(x + w, rect.bottom() - 144.));
        if visible.is_empty() {
            center(
                ui,
                table_area.center(),
                if self.rows.is_empty() {
                    "No differences found"
                } else {
                    "No matching bookmarks"
                },
                font(18.),
                DIM,
            );
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(table_area), |ui| {
                ui.set_clip_rect(table_area);
                TableBuilder::new(ui)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .striped(true)
                    .resizable(true)
                    .sense(Sense::click())
                    .column(Column::initial(163.).at_least(120.).clip(true))
                    .column(Column::remainder().at_least(95.).clip(true))
                    .column(Column::initial(111.).at_least(82.).clip(true))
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
                                ui.label(txt(icons::BOOKMARK_SIMPLE, 19., BLUE));
                                ui.add(
                                    Label::new(txt(&l.title, 15., INK))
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
                                    ui.label(txt(icons::FOLDER, 16., DIM));
                                }
                                ui.add(
                                    Label::new(txt(
                                        if label.is_empty() { "Root" } else { label },
                                        14.,
                                        INK,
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
                            let hit = ctx.pointer_interact_pos().is_some_and(|p| {
                                !self.options
                                    && !self.confirming
                                    && r.rect.contains(p)
                                    && table_area.contains(p)
                            });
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
            });
            let link = &self.rows[self.selected].1;
            let bar = Rect::from_min_size(pos2(x, rect.bottom() - 133.), vec2(w, 56.));
            ui.painter().rect_filled(bar, 10, PALE);
            let copy = hit(
                ui,
                Rect::from_center_size(bar.right_center() - vec2(58., 0.), vec2(104., 38.)),
                "Copy URL",
            );
            if copy.clicked() {
                ctx.copy_text(link.href.clone());
                self.copied = true
            }
            center(
                ui,
                copy.rect.center(),
                if self.copied { "Copied!" } else { "Copy URL" },
                font(14.),
                BLUE,
            );
            let folder = if link.path.is_empty() {
                "Root".into()
            } else {
                link.path.join(" / ")
            };
            for (i, s) in [folder.as_str(), &link.href].iter().enumerate() {
                let r = Rect::from_min_size(
                    bar.min + vec2(12., 6. + i as f32 * 21.),
                    vec2(w - 126., 21.),
                );
                ui.put(
                    r,
                    Label::new(txt(*s, 13., if i == 0 { DIM } else { INK })).truncate(),
                )
                .on_hover_text(*s);
            }
        }
        if !self.rows.is_empty() {
            if primary(
                ui,
                Rect::from_center_size(
                    pos2(rect.center().x, rect.bottom() - 39.),
                    vec2(w.min(375.), 46.),
                ),
                "Export all bookmarks",
                icons::DOWNLOAD_SIMPLE,
            ) {
                if self.confirm_export {
                    self.confirming = true
                } else {
                    self.save_file()
                }
            }
        }
    }
}
fn txt(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).size(size).color(color)
}
fn main() -> eframe::Result {
    let mut app = Desk::default();
    for s in std::env::args().skip(1) {
        if s == "--preview" || s == "--preview-results" {
            app.sample();
            app.results = s == "--preview-results";
            if !app.results {
                app.message.clear()
            }
            app.shot = 1;
        }
    }
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([560., 592.])
            .with_min_inner_size([488., 550.])
            .with_icon(eframe::icon_data::from_png_bytes(ICON).unwrap()),
        ..Default::default()
    };
    eframe::run_native(
        "Weave RS",
        options,
        Box::new(move |cc| {
            setup(&cc.egui_ctx);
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
    fn guided_flow() {
        let ctx = Context::default();
        setup(&ctx);
        let mut app = Desk::default();
        let frame = |events: Vec<Event>, desk: &mut Desk| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(560., 592.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| desk.draw(ctx));
        };
        let click = |pos: Pos2, desk: &mut Desk| {
            frame(vec![Event::PointerMoved(pos)], desk);
            for pressed in [true, false] {
                frame(
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                    desk,
                )
            }
            frame(vec![], desk);
        };
        frame(vec![], &mut app);
        click(pos2(280., 540.), &mut app);
        assert!(app.demo);
        click(pos2(280., 487.), &mut app);
        assert!(app.results);
        assert_eq!(app.rows.len(), 5);
        click(pos2(90., 284.), &mut app);
        assert_eq!(app.selected, 1);
        app.query = "trail maps".into();
        frame(vec![], &mut app);
        assert_eq!(app.selected, 4);
        click(pos2(80., 80.), &mut app);
        assert!(!app.results);
        click(pos2(280., 108.), &mut app);
        assert_eq!(app.mode, 1);
        click(pos2(280., 487.), &mut app);
        assert_eq!(app.rows.len(), 8);
        click(pos2(80., 80.), &mut app);
        click(pos2(390., 108.), &mut app);
        assert_eq!(app.mode, 2);
        click(pos2(280., 487.), &mut app);
        assert_eq!(app.rows.len(), 6);
    }
    #[test]
    fn real_input_removes_both_samples() {
        let mut app = Desk::default();
        app.sample();
        app.replace(
            1,
            Source::new(
                "backup.html".into(),
                include_str!("../../examples/backup.html"),
            )
            .unwrap(),
        );
        assert!(!app.ready() && !app.demo && app.rows.is_empty());
        app.replace(
            0,
            Source::new(
                "today.html".into(),
                include_str!("../../examples/current.html"),
            )
            .unwrap(),
        );
        app.refresh();
        assert_eq!(app.rows.len(), 1);
    }
}
