//! The window. Drawing only: rules live in `state.rs`, work lives in the core (on a worker thread).
//! Rakvor dark theme; interface language EN/ES/FR switchable at any time (texts from i18n "ui").

use crate::help::Help;
use crate::help_fields::SCREENS;
use crate::state::{GuiState, LANG_CHOICES, Phase};
use eframe::egui;
use rv_report_core::{Event, HashAlgo, RunSummary, TOOL_VERSION};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

// Rakvor palette
const NIGHT: egui::Color32 = egui::Color32::from_rgb(0x0D, 0x11, 0x17);
const NIGHT2: egui::Color32 = egui::Color32::from_rgb(0x1A, 0x1F, 0x26);
const BLUE: egui::Color32 = egui::Color32::from_rgb(0x2A, 0x5C, 0xFF);
const VIOLET: egui::Color32 = egui::Color32::from_rgb(0x6B, 0x00, 0xFF);
const CYAN: egui::Color32 = egui::Color32::from_rgb(0x00, 0xE5, 0xFF);
const MIST: egui::Color32 = egui::Color32::from_rgb(0xE6, 0xE6, 0xE6);
const AMBER: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xB0, 0x40);
const UI_LANGS: [(&str, &str); 3] = [("en", "English"), ("es", "Español"), ("fr", "Français")];

enum Msg {
    Event(Event),
    Done(Result<RunSummary, String>),
}

pub struct ReportApp {
    pub state: GuiState,
    help: Help,
    rx: Option<Receiver<Msg>>,
    /// `RunFinished`, held back until the worker's result arrives: the window stays locked until then.
    final_event: Option<Event>,
    worker: Option<JoinHandle<()>>,
    cancel: Arc<AtomicBool>,
    closing: bool,
    run_error: bool,
    started: Option<Instant>,
    pub notice: Option<String>,
    themed: bool,
    /// Text fields being typed; applied (and audited) when the field loses focus.
    pub case_entry: String,
    mandate_entry: String,
    include_entry: String,
    exclude_entry: String,
    examiner_entry: String,
    examiner_id_entry: String,
}

/// Applies the Rakvor dark theme.
pub fn apply_theme(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = NIGHT;
    v.window_fill = NIGHT2;
    v.extreme_bg_color = NIGHT2;
    v.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2B, 0x32, 0x40));
    v.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2B, 0x32, 0x40));
    v.faint_bg_color = NIGHT2;
    v.override_text_color = Some(MIST);
    v.selection.bg_fill = BLUE;
    v.hyperlink_color = CYAN;
    v.widgets.inactive.bg_fill = NIGHT2;
    v.widgets.inactive.weak_bg_fill = NIGHT2;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, CYAN);
    v.widgets.active.bg_fill = BLUE;
    ctx.set_visuals(v);
}

impl ReportApp {
    pub fn new() -> Self {
        let state = GuiState::default();
        let examiner_entry = state.actor.clone();
        ReportApp {
            state,
            help: Help::new(|lang| rv_report_core::i18n::catalog(lang).root(), SCREENS),
            rx: None,
            final_event: None,
            worker: None,
            cancel: Arc::new(AtomicBool::new(false)),
            closing: false,
            run_error: false,
            started: None,
            notice: None,
            themed: false,
            case_entry: String::new(),
            mandate_entry: String::new(),
            include_entry: String::new(),
            exclude_entry: String::new(),
            examiner_entry,
            examiner_id_entry: String::new(),
        }
    }

    pub fn help(&self) -> &Help {
        &self.help
    }

    pub fn help_mut(&mut self) -> &mut Help {
        &mut self.help
    }

    /// Starts from the executable's arguments: `--case-dir DIR` (RV Hub), or a folder passed (or dropped on the
    /// .exe) that is a case folder.
    pub fn from_launch(args: crate::launch::LaunchArgs) -> Self {
        let mut app = Self::new();
        let dir = args.case_dir.or_else(|| {
            args.inputs
                .into_iter()
                .find(|p| std::fs::symlink_metadata(p.join("case.json")).is_ok())
        });
        if let Some(dir) = dir {
            app.state.set_case_dir_from_launcher(&dir);
            app.case_entry = dir.display().to_string();
            // A verified case opens on its section preview (read-only; audited as ui_preview_built).
            if app.state.case_summary.is_some() {
                app.state.build_preview();
            }
        }
        for n in &args.notes {
            app.state.note_launch_problem(n);
        }
        if !args.notes.is_empty() {
            app.notice = Some(args.notes.join("\n"));
        }
        app
    }

    fn start(&mut self, ctx: &egui::Context) {
        let (cfg, opts) = match self.state.to_config() {
            Ok(c) => c,
            Err(e) => {
                self.notice = Some(e);
                return;
            }
        };
        self.notice = None;
        self.state.start();
        self.cancel.store(false, Ordering::SeqCst);
        self.closing = false;
        self.run_error = false;
        self.started = Some(Instant::now());
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let cancel = self.cancel.clone();
        let repaint = ctx.clone();
        self.worker = Some(std::thread::spawn(move || {
            let tx2 = tx.clone();
            let r2 = repaint.clone();
            let mut sink = move |e: &Event| {
                let _ = tx2.send(Msg::Event(e.clone()));
                r2.request_repaint();
            };
            let result = rv_report_core::run::run_assemble(&cfg, &opts, &mut sink, &cancel);
            let _ = tx.send(Msg::Done(result));
            repaint.request_repaint();
        }));
    }

    fn drain(&mut self) {
        let Some(rx) = &self.rx else { return };
        let mut finished = false;
        loop {
            let m = match rx.try_recv() {
                Ok(m) => m,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    if let Some(e) = self.final_event.take() {
                        self.state.apply(&e);
                    }
                    if !finished {
                        self.state.fail(self.state.tr("worker_interrupted"));
                        finished = true;
                    }
                    break;
                }
            };
            if matches!(m, Msg::Done(_))
                && let Some(e) = self.final_event.take()
            {
                self.state.apply(&e);
            }
            match m {
                Msg::Event(e @ Event::RunFinished { .. }) => self.final_event = Some(e),
                Msg::Event(e) => {
                    self.run_error |= matches!(&e, Event::Error { path: None, .. });
                    if let Event::Timestamp { status, reason, .. } = &e
                        && status != "ok"
                    {
                        self.state
                            .warnings
                            .push(format!("timestamp: {}", reason.as_deref().unwrap_or("-")));
                    }
                    self.state.apply(&e)
                }
                Msg::Done(Ok(_)) => finished = true,
                Msg::Done(Err(e)) => {
                    self.state.fail(e);
                    finished = true;
                }
            }
        }
        if finished {
            self.rx = None;
            self.started = None;
            self.state.refresh_case();
            // Folders can be dropped again: the refusal no longer applies.
            if self.notice.as_ref().is_some_and(|n| {
                ["en", "es", "fr"]
                    .iter()
                    .any(|l| *n == rv_report_core::i18n::catalog(l).ui("drop_ignored_running"))
            }) {
                self.notice = None;
            }
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        self.brand_header(ui);
        Self::update_banner(ui, &self.state.ui_lang);
    }

    /// The start-up release check (rv_report_core::update): a line with the release page when a newer release is
    /// published; nothing while it runs, when it is turned off or when it could not be made.
    fn update_banner(ui: &mut egui::Ui, lang: &str) {
        use rv_report_core::update;
        match update::gui_check() {
            Some(None) => ui
                .ctx()
                .request_repaint_after(std::time::Duration::from_millis(500)),
            Some(Some(c)) => {
                if let (Some(text), update::Check::Available { url, .. }) =
                    (update::banner(&c, "RV Report", lang), &c)
                {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(0xF5, 0xB0, 0x41), text);
                        ui.hyperlink_to(url.as_str(), url.as_str());
                    });
                }
            }
            None => {}
        }
    }

    fn brand_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
            ui.painter().rect(
                rect,
                8.0,
                NIGHT2,
                egui::Stroke::new(2.0, BLUE),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center() - egui::vec2(0.0, 3.0),
                egui::Align2::CENTER_CENTER,
                "RV",
                egui::FontId::proportional(16.0),
                MIST,
            );
            ui.painter().line_segment(
                [
                    rect.center() + egui::vec2(-8.0, 10.0),
                    rect.center() + egui::vec2(8.0, 10.0),
                ],
                egui::Stroke::new(2.0, CYAN),
            );
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("R A K V O R  ·  RV Report")
                        .strong()
                        .size(16.0),
                );
                let desc = rv_report_core::i18n::catalog(&self.state.ui_lang).brand()["descriptor"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                ui.label(egui::RichText::new(desc).color(CYAN).size(10.0));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.help.how_to_use(ui, "main");
                let current = UI_LANGS
                    .iter()
                    .find(|(k, _)| *k == self.state.ui_lang)
                    .map(|(_, v)| *v)
                    .unwrap_or("English");
                let mut chosen = None;
                let lang = egui::ComboBox::from_id_salt("ui-lang")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for (k, v) in UI_LANGS {
                            if ui.selectable_label(self.state.ui_lang == k, v).clicked() {
                                chosen = Some(k);
                            }
                        }
                    });
                self.help.field_tip(lang.response, "main", "ui_lang");
                if let Some(k) = chosen {
                    self.state.set_ui_lang(k);
                    self.help.set_lang(k);
                }
                ui.label(self.help.field_label("main", "ui_lang"));
                ui.weak(format!("v{}", TOOL_VERSION));
            });
        });
        ui.weak(self.state.tr("audit_note"));
        let (r, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 3.0), egui::Sense::hover());
        let third = r.width() / 3.0;
        for (i, c) in [BLUE, VIOLET, CYAN].iter().enumerate() {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    r.min + egui::vec2(third * i as f32, 0.0),
                    egui::vec2(third, 3.0),
                ),
                0.0,
                *c,
            );
        }
    }

    fn section_title(ui: &mut egui::Ui, text: String) {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(text).color(CYAN).strong().size(15.0));
    }

    /// Applies the case folder field; the mandate field follows (a new case starts without a mandate).
    fn change_case(&mut self) {
        let before = self.state.case_dir.clone();
        let had_values = self.state.final_report || !self.state.mandate.is_empty();
        self.state.set_case_dir(&self.case_entry.clone());
        if !before.is_empty() && before != self.state.case_dir {
            // Also removes a notice that belonged to the previous case.
            self.notice = had_values.then(|| self.state.tr("case_reset"));
        }
        self.mandate_entry = self.state.mandate.clone();
    }

    fn case_section(&mut self, ui: &mut egui::Ui, enabled: bool) {
        Self::section_title(ui, self.help.field_label("main", "case_dir"));
        ui.label(self.state.tr("case_help"));
        ui.add_enabled_ui(enabled, |ui| {
            ui.horizontal(|ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.case_entry)
                        .hint_text(self.state.tr("case_dir_hint"))
                        .desired_width(460.0),
                );
                let r = self.help.field_tip(r, "main", "case_dir");
                if r.lost_focus() {
                    self.change_case();
                }
                #[cfg(windows)]
                {
                    let browse = ui.button(self.state.tr("browse"));
                    if self.help.field_tip(browse, "main", "case_browse").clicked()
                        && let Some(d) = rfd::FileDialog::new().pick_folder()
                    {
                        self.case_entry = d.display().to_string();
                        self.change_case();
                    }
                }
            });
        });
        // Drag and drop of a case folder onto the window.
        let any_drop = ui.ctx().input(|i| !i.raw.dropped_files.is_empty());
        if any_drop && !enabled {
            // Refused whatever it is: nothing dropped during a run is looked at.
            if !self.closing {
                self.notice = Some(self.state.tr("drop_ignored_running"));
            }
        } else if let Some(d) = ui.ctx().input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .find(|p| p.is_dir())
        }) {
            self.case_entry = d.display().to_string();
            self.change_case();
        }
        if let Some(s) = &self.state.case_summary {
            ui.label(
                egui::RichText::new(format!(
                    "{} {} · {} {} · {} {}",
                    self.state.tr("case"),
                    s.case_id,
                    s.items,
                    self.state.tr("items"),
                    self.state.tr("jurisdiction_case"),
                    s.jurisdiction
                ))
                .color(CYAN),
            );
            ui.weak(format!(
                "{}: {}",
                self.state.tr("out_dir"),
                self.state.out_dir_display()
            ));
        } else if let Some(e) = &self.state.case_error {
            ui.colored_label(egui::Color32::from_rgb(0xFF, 0x6B, 0x6B), e);
        }
    }

    fn report_section(&mut self, ui: &mut egui::Ui, enabled: bool) {
        Self::section_title(ui, self.state.tr("report_section"));
        ui.add_enabled_ui(enabled, |ui| {
            egui::Grid::new("report-grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(self.help.field_label("main", "structure"));
                    let label = |j: &str| match j {
                        "co" => self.state.tr("jur_co"),
                        "fr" => self.state.tr("jur_fr"),
                        _ => self.state.tr("jur_case"),
                    };
                    let mut chosen = None;
                    let structure = egui::ComboBox::from_id_salt("jur")
                        .selected_text(label(&self.state.jurisdiction))
                        .show_ui(ui, |ui| {
                            for j in ["", "co", "fr"] {
                                if ui
                                    .selectable_label(self.state.jurisdiction == j, label(j))
                                    .clicked()
                                {
                                    chosen = Some(j);
                                }
                            }
                        });
                    self.help.field_tip(structure.response, "main", "structure");
                    if let Some(j) = chosen {
                        self.state.set_jurisdiction(j);
                    }
                    ui.end_row();
                    ui.label(self.help.field_label("main", "report_lang"));
                    let mut lang = None;
                    let report_lang = egui::ComboBox::from_id_salt("lang")
                        .selected_text(
                            LANG_CHOICES
                                .iter()
                                .find(|(k, _)| *k == self.state.lang)
                                .map(|(_, v)| *v)
                                .unwrap_or("English"),
                        )
                        .show_ui(ui, |ui| {
                            for (k, v) in LANG_CHOICES {
                                if ui.selectable_label(self.state.lang == k, v).clicked() {
                                    lang = Some(k);
                                }
                            }
                        });
                    self.help
                        .field_tip(report_lang.response, "main", "report_lang");
                    if let Some(l) = lang {
                        self.state.set_lang(l);
                    }
                    ui.end_row();
                    ui.label(self.help.field_label("main", "examiner"));
                    let a = ui.add(
                        egui::TextEdit::singleline(&mut self.examiner_entry).desired_width(260.0),
                    );
                    let a = self.help.field_tip(a, "main", "examiner");
                    ui.end_row();
                    ui.label(self.help.field_label("main", "examiner_id"));
                    let b = ui.add(
                        egui::TextEdit::singleline(&mut self.examiner_id_entry)
                            .hint_text(self.state.tr("optional"))
                            .desired_width(260.0),
                    );
                    let b = self.help.field_tip(b, "main", "examiner_id");
                    if a.lost_focus() || b.lost_focus() {
                        self.state.set_examiner(
                            &self.examiner_entry.clone(),
                            &self.examiner_id_entry.clone(),
                        );
                    }
                    ui.end_row();
                    ui.label(self.help.field_label("main", "mandate"));
                    ui.horizontal(|ui| {
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.mandate_entry)
                                .hint_text(self.state.tr("mandate_hint"))
                                .desired_width(320.0),
                        );
                        let r = self.help.field_tip(r, "main", "mandate");
                        // Only the Windows build has the file dialog; elsewhere `pick` stays None.
                        #[cfg_attr(not(windows), allow(unused_mut))]
                        let mut pick: Option<String> = None;
                        #[cfg(windows)]
                        {
                            let browse = ui.button(self.state.tr("browse"));
                            if self
                                .help
                                .field_tip(browse, "main", "mandate_browse")
                                .clicked()
                                && let Some(f) = rfd::FileDialog::new()
                                    .add_filter("Text", &["txt"])
                                    .pick_file()
                            {
                                pick = Some(f.display().to_string());
                            }
                        }
                        if let Some(p) = pick {
                            self.mandate_entry = p;
                        }
                        if (r.lost_focus()
                            || self.mandate_entry != self.state.mandate && !r.has_focus())
                            && let Err(e) = self.state.set_mandate(&self.mandate_entry.clone())
                        {
                            self.notice = Some(e);
                            self.mandate_entry = self.state.mandate.clone();
                        }
                    });
                    ui.end_row();
                    ui.label(self.help.field_label("main", "include_tools"));
                    let i = ui.add(
                        egui::TextEdit::singleline(&mut self.include_entry)
                            .hint_text("rv-pdfauth, rv-imgauth")
                            .desired_width(320.0),
                    );
                    let i = self.help.field_tip(i, "main", "include_tools");
                    ui.end_row();
                    ui.label(self.help.field_label("main", "exclude_tools"));
                    let x = ui.add(
                        egui::TextEdit::singleline(&mut self.exclude_entry).desired_width(320.0),
                    );
                    let x = self.help.field_tip(x, "main", "exclude_tools");
                    if (i.lost_focus() || x.lost_focus())
                        && let Err(e) = self.state.set_tool_filters(
                            &self.include_entry.clone(),
                            &self.exclude_entry.clone(),
                        )
                    {
                        self.notice = Some(e);
                    }
                    ui.end_row();
                    let hashes = ui.label(self.help.field_label("main", "hashes"));
                    self.help.field_tip(hashes, "main", "hashes");
                    ui.horizontal(|ui| {
                        for a in HashAlgo::ALL {
                            let mut on = self.state.selected.contains(&a);
                            let mut tick = |_: &str| {
                                ui.add_enabled(
                                    self.state.can_toggle(a),
                                    egui::Checkbox::new(&mut on, a.name()),
                                )
                            };
                            let r = match a {
                                HashAlgo::Md5 => self.help.field_tip(tick("md5"), "main", "md5"),
                                HashAlgo::Sha1 => self.help.field_tip(tick("sha1"), "main", "sha1"),
                                HashAlgo::Sha256 => {
                                    self.help.field_tip(tick("sha256"), "main", "sha256")
                                }
                                HashAlgo::Sha512 => {
                                    self.help.field_tip(tick("sha512"), "main", "sha512")
                                }
                                HashAlgo::Sha3_256 => {
                                    self.help.field_tip(tick("sha3_256"), "main", "sha3_256")
                                }
                                HashAlgo::Blake3 => {
                                    self.help.field_tip(tick("blake3"), "main", "blake3")
                                }
                            };
                            if r.changed()
                                && let Err(e) = self.state.toggle_algo(a)
                            {
                                self.notice = Some(e);
                            }
                        }
                    });
                    ui.end_row();
                    ui.label(self.state.tr("final"));
                    let mut fin = self.state.final_report;
                    let final_report = ui.checkbox(&mut fin, self.state.tr("final_help"));
                    if self.help.field_tip(final_report, "main", "final").changed() {
                        self.state.set_final(fin);
                    }
                    ui.end_row();
                });
        });
    }

    fn trust_section(&mut self, ui: &mut egui::Ui, enabled: bool) {
        Self::section_title(ui, self.state.tr("trust"));
        ui.add_enabled_ui(enabled, |ui| {
            egui::Grid::new("trust-grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(self.state.tr("tsa"));
                    let mut on = self.state.timestamp;
                    let mut url = self.state.tsa_url.clone();
                    let c = ui.checkbox(&mut on, "");
                    let c = self.help.field_tip(c, "main", "tsa");
                    ui.end_row();
                    ui.label(self.help.field_label("main", "tsa_url"));
                    let t = ui.add_enabled(
                        on,
                        egui::TextEdit::singleline(&mut url).desired_width(280.0),
                    );
                    let t = self.help.field_tip(t, "main", "tsa_url");
                    if c.changed() || t.lost_focus() {
                        self.state.set_timestamp(on, &url);
                    } else {
                        self.state.tsa_url = url;
                    }
                    ui.end_row();
                    ui.label(self.help.field_label("main", "sign_cert"));
                    ui.horizontal(|ui| {
                        let mut path = self.state.sign_cert.clone();
                        let r = ui.add(egui::TextEdit::singleline(&mut path).desired_width(280.0));
                        let r = self.help.field_tip(r, "main", "sign_cert");
                        if r.lost_focus() || r.changed() {
                            self.state.set_sign_cert(&path);
                        }
                        #[cfg(windows)]
                        {
                            let browse = ui.button(self.state.tr("browse"));
                            if self.help.field_tip(browse, "main", "cert_browse").clicked()
                                && let Some(f) = rfd::FileDialog::new()
                                    .add_filter("PKCS#12", &["p12", "pfx"])
                                    .pick_file()
                            {
                                self.state.set_sign_cert(&f.display().to_string());
                            }
                        }
                    });
                    ui.end_row();
                    ui.label(self.help.field_label("main", "sign_pass"));
                    let pass = ui.add(
                        egui::TextEdit::singleline(&mut self.state.sign_password)
                            .password(true)
                            .desired_width(280.0),
                    );
                    self.help.field_tip(pass, "main", "sign_pass");
                    ui.end_row();
                });
        });
    }

    fn preview_section(&mut self, ui: &mut egui::Ui, enabled: bool) {
        Self::section_title(ui, self.state.tr("preview_section"));
        ui.horizontal(|ui| {
            let preview = ui.add_enabled(
                enabled && self.state.can_start(),
                egui::Button::new(self.state.tr("preview")),
            );
            if self.help.field_tip(preview, "main", "preview").clicked() {
                self.state.build_preview();
            }
            ui.weak(self.state.tr("preview_help"));
        });
        if let Some(e) = &self.state.preview_error {
            ui.colored_label(egui::Color32::from_rgb(0xFF, 0x6B, 0x6B), e);
        }
        let secs = self.state.preview_sections();
        if secs.is_empty() {
            return;
        }
        if let Some(r) = &self.state.preview {
            let t = &r.totals;
            ui.label(
                egui::RichText::new(format!(
                    "{} {} · {} {} · {} {} · {} {}",
                    t.runs_verified,
                    self.state.tr("runs_verified"),
                    t.runs_excluded,
                    self.state.tr("runs_excluded"),
                    t.findings_quoted,
                    self.state.tr("findings_quoted"),
                    t.items_not_examined,
                    self.state.tr("not_examined"),
                ))
                .color(if t.runs_excluded > 0 { AMBER } else { CYAN }),
            );
        }
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(250.0);
                ui.weak(self.help.field_label("main", "preview_sections"));
                for (i, s) in secs.iter().enumerate() {
                    let section = ui.selectable_label(self.state.selected_section == i, &s.title);
                    if self
                        .help
                        .field_tip(section, "main", "preview_sections")
                        .clicked()
                    {
                        self.state.selected_section = i;
                    }
                }
            });
            ui.separator();
            let i = self.state.selected_section.min(secs.len() - 1);
            egui::ScrollArea::vertical()
                .id_salt("preview-text")
                .max_height(260.0)
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&secs[i].title).strong());
                        for l in &secs[i].lines {
                            ui.add(egui::Label::new(l).wrap());
                        }
                    });
                });
        });
    }

    fn run_section(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if self.state.is_running() {
                let cancel = ui.button(self.state.tr("cancel"));
                if self.help.field_tip(cancel, "main", "cancel").clicked() && !self.closing {
                    self.cancel.store(true, Ordering::SeqCst);
                    self.notice = Some(self.state.tr("cancelling"));
                }
            } else {
                let start = egui::Button::new(
                    egui::RichText::new(self.state.tr("start"))
                        .strong()
                        .color(egui::Color32::WHITE),
                )
                .fill(BLUE);
                let start = ui.add_enabled(self.state.can_start(), start);
                if self.help.field_tip(start, "main", "start").clicked() {
                    let ctx = ui.ctx().clone();
                    self.start(&ctx);
                }
            }
            if let Some(n) = &self.notice {
                ui.colored_label(AMBER, n);
            }
        });
        ui.add_space(6.0);
        ui.add(
            egui::ProgressBar::new(self.state.fraction())
                .text(self.state.progress_text())
                .fill(BLUE)
                .animate(self.state.is_running()),
        );
        let live = self.started.map(|s| s.elapsed().as_millis() as u64);
        ui.label(self.state.timing_text(live));
        if !self.state.current_item.is_empty() {
            ui.weak(format!(
                "{}: {}",
                self.state.tr("now"),
                self.state.current_item
            ));
        }
        match &self.state.phase {
            Phase::Failed(e) => {
                ui.colored_label(
                    egui::Color32::from_rgb(0xFF, 0x6B, 0x6B),
                    format!("{}: {}", self.state.tr("failed"), e),
                );
            }
            Phase::Finished | Phase::Cancelled => {
                if let Some(o) = self.state.outcome.clone() {
                    ui.separator();
                    let title = if self.state.phase == Phase::Cancelled {
                        self.state.tr("cancelled")
                    } else {
                        self.state.tr("done")
                    };
                    ui.label(egui::RichText::new(title).color(CYAN).strong());
                    ui.label(format!(
                        "{} {} \u{00B7} {}: {} / {} / {} / {}",
                        o.items,
                        self.state.tr("items"),
                        self.state.tr("signals"),
                        o.high,
                        o.medium,
                        o.low,
                        o.info
                    ));
                    ui.horizontal(|ui| {
                        let report = ui.button(self.state.tr("open_report"));
                        if self.help.field_tip(report, "main", "open_report").clicked() {
                            open_path(&o.report);
                        }
                        let logs = ui.button(self.state.tr("open_logs"));
                        if self.help.field_tip(logs, "main", "open_logs").clicked() {
                            open_path(&o.log_dir);
                        }
                    });
                }
            }
            _ => {}
        }
        if !self.state.warnings.is_empty() {
            let warnings = egui::CollapsingHeader::new(format!(
                "{} ({})",
                self.help.field_label("main", "warnings"),
                self.state.warnings.len()
            ))
            .default_open(true)
            .show(ui, |ui| {
                for w in &self.state.warnings {
                    ui.label(w);
                }
            });
            self.help
                .field_tip(warnings.header_response, "main", "warnings");
        }
    }
}

impl Default for ReportApp {
    fn default() -> Self {
        Self::new()
    }
}

fn open_path(p: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

impl ReportApp {
    /// Draws a frame for eframe, headless tests, and screenshots.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        self.help.set_lang(&self.state.ui_lang);
        if !self.themed {
            apply_theme(ui.ctx());
            self.themed = true;
        }
        if !self.closing {
            self.drain();
        }
        if self.rx.is_some() {
            // Keep polling through RunFinished until Done or disconnect.
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.header(ui);
                let enabled = !self.state.is_running();
                self.case_section(ui, enabled);
                self.report_section(ui, enabled);
                self.trust_section(ui, enabled);
                self.preview_section(ui, enabled);
                self.run_section(ui);
            });
        });
        self.help.show(ui.ctx());
        for (action, details) in self.help.take_events() {
            self.state.note(&action, details);
        }
    }
}

impl eframe::App for ReportApp {
    // Also runs while minimized, when eframe skips ui.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.rx.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.cancel.store(true, Ordering::SeqCst);
            self.closing = true;
            self.notice = Some(self.state.tr("closing"));
        }
        if !self.closing {
            return;
        }
        self.drain();
        if self.rx.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        self.closing = false;
        self.notice = None;
        if self.run_error || matches!(self.state.phase, Phase::Failed(_)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }

    // An exit that bypasses logic must still let the core finish the audit log.
    fn on_exit(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::parse_launch_args;
    use std::path::PathBuf;

    #[test]
    fn another_case_never_shows_the_previous_run() {
        let other = tempfile::tempdir().unwrap();
        let mut app = ReportApp::new();
        app.state.case_dir = "case-a".into();
        app.state.apply(&Event::RunFinished {
            items: 1,
            bytes: 1,
            errors: 0,
            elapsed_ms: 1,
            high: 0,
            medium: 0,
            low: 0,
            info: 0,
            report_dir: "a/reports/R".into(),
            log_dir: "a/logs/R".into(),
            cancelled: false,
        });
        app.state.warnings.push("from case A".into());
        app.state.set_final(true);
        app.state.mandate = "a/mandate.txt".into();
        app.mandate_entry = "a/mandate.txt".into();
        assert!(app.state.outcome.is_some());
        app.case_entry = other.path().display().to_string();
        app.change_case();
        assert!(!app.state.final_report && app.state.mandate.is_empty());
        assert!(app.mandate_entry.is_empty());
        assert_eq!(app.notice, Some(app.state.tr("case_reset")));
        assert!(app.state.outcome.is_none() && app.state.warnings.is_empty());
        assert!(matches!(app.state.phase, crate::state::Phase::Idle));
    }

    #[test]
    fn values_set_before_the_first_case_are_kept() {
        let case = tempfile::tempdir().unwrap();
        let mut app = ReportApp::new();
        app.state.set_final(true);
        app.state.mandate = "a/mandate.txt".into();
        app.case_entry = case.path().display().to_string();
        app.change_case();
        assert!(app.state.final_report && app.state.mandate == "a/mandate.txt");
        assert_eq!(app.notice, None);
    }

    #[test]
    fn the_window_stays_locked_until_the_result_arrives() {
        for delivered in [true, false] {
            let mut app = ReportApp::new();
            app.state.phase = crate::state::Phase::Running;
            let (tx, rx) = channel();
            app.rx = Some(rx);
            tx.send(Msg::Event(Event::RunFinished {
                items: 4,
                bytes: 400,
                errors: 0,
                elapsed_ms: 8000,
                high: 0,
                medium: 0,
                low: 0,
                info: 0,
                report_dir: "out/reports/R".into(),
                log_dir: "out/logs/R".into(),
                cancelled: false,
            }))
            .unwrap();
            app.drain();
            assert!(app.state.is_running() && !app.state.can_start() && app.rx.is_some());
            if delivered {
                tx.send(Msg::Done(Ok(RunSummary::default()))).unwrap();
            }
            drop(tx);
            app.drain();
            assert!(!app.state.is_running() && app.rx.is_none());
            assert_eq!(
                matches!(app.state.phase, crate::state::Phase::Failed(_)),
                !delivered
            );
        }
    }

    #[test]
    fn a_drop_during_a_run_changes_nothing_and_says_so() {
        #[derive(Debug)]
        struct DropFile(PathBuf);
        impl egui::DroppedFile for DropFile {
            fn path(&self) -> &std::path::Path {
                &self.0
            }

            fn bytes(&self) -> Result<Vec<u8>, String> {
                unreachable!("drops use only the path")
            }
        }

        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        for lang in ["en", "es", "fr"] {
            let mut app = ReportApp::new();
            app.state.ui_lang = lang.into();
            let ctx = egui::Context::default();
            let drop_file = |app: &mut ReportApp, path: &std::path::Path| {
                let raw = egui::RawInput {
                    dropped_files: vec![std::sync::Arc::new(DropFile(path.into()))],
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |ui| app.draw(ui));
                out.textures_delta.clear();
            };
            let shown = first.path().display().to_string();
            drop_file(&mut app, first.path());
            assert_eq!(app.state.case_dir, shown);
            app.state.phase = crate::state::Phase::Running;
            drop_file(&mut app, second.path());
            assert_eq!(app.state.case_dir, shown);
            let message = app.state.tr("drop_ignored_running");
            assert_ne!(message, "drop_ignored_running");
            assert_eq!(app.notice.as_ref(), Some(&message));
            app.notice = None;
            drop_file(&mut app, std::path::Path::new("not-a-folder.txt"));
            assert_eq!(app.notice.as_ref(), Some(&message));
            // The refusal disappears with the run, also when the language changed meanwhile.
            app.state.ui_lang = if lang == "en" { "fr" } else { "en" }.into();
            let (tx, rx) = channel();
            app.rx = Some(rx);
            tx.send(Msg::Done(Err("stopped".into()))).unwrap();
            app.drain();
            assert_eq!(app.notice, None);
        }
    }

    #[test]
    fn silent_disconnect_drains_then_fails() {
        let mut app = ReportApp::new();
        app.state.start();
        app.started = Some(Instant::now());
        let (tx, rx) = channel();
        app.rx = Some(rx);
        app.drain();
        assert!(app.state.is_running());
        tx.send(Msg::Event(Event::ItemStarted {
            index: 1,
            path: "queued".into(),
            size: 1,
        }))
        .unwrap();
        drop(tx);
        app.drain();
        assert_eq!(app.state.current_item, "queued");
        let message = app.state.tr("worker_interrupted");
        assert_ne!(message, "worker_interrupted");
        assert!(matches!(&app.state.phase, Phase::Failed(m) if *m == message));
        assert!(app.rx.is_none() && app.started.is_none());
    }

    #[test]
    fn done_before_disconnect_keeps_results() {
        let mut app = ReportApp::new();
        app.state.start();
        let (tx, rx) = channel();
        app.rx = Some(rx);
        tx.send(Msg::Done(Ok(RunSummary {
            run_id: "completed".into(),
            ..Default::default()
        })))
        .unwrap();
        drop(tx);
        app.drain();
        assert!(app.rx.is_none());
        assert!(!matches!(app.state.phase, Phase::Failed(_)));
    }

    /// Set in the child process of the two tests below: the folder it works in.
    const CLOSE_CHILD: &str = "RV_TEST_CLOSE_CHILD";

    /// What eframe does when the window goes away: `on_exit`, then the process ends with whatever is still running.
    fn close_the_process(mut app: ReportApp) -> ! {
        eframe::App::on_exit(&mut app);
        std::process::exit(0)
    }

    fn child_watchdog() {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(120));
            std::process::exit(2);
        });
    }

    // Hold assembly at its first event, before the core's only cancellation check.
    fn assembling(dir: &Path) -> ReportApp {
        let mut app = ReportApp::new();
        app.state.set_case_dir(&dir.display().to_string());
        app.state.timestamp = false;
        let (cfg, opts) = app.state.to_config().unwrap();
        app.state.start();
        let (tx, rx) = channel();
        app.rx = Some(rx);
        let cancel = app.cancel.clone();
        let (started, ready) = channel();
        app.worker = Some(std::thread::spawn(move || {
            let mut sink = |e: &Event| {
                tx.send(Msg::Event(e.clone())).unwrap();
                if matches!(e, Event::RunStarted { .. }) {
                    started.send(()).unwrap();
                    while !cancel.load(Ordering::SeqCst) {
                        std::thread::park_timeout(Duration::from_millis(1));
                    }
                }
            };
            let result = rv_report_core::run::run_assemble(&cfg, &opts, &mut sink, &cancel);
            tx.send(Msg::Done(result)).unwrap();
        }));
        ready.recv().unwrap();
        app
    }

    /// Runs `test` again in a process of its own, which must close itself, and returns the actions in its audit log.
    fn audit_after_close(test: &str) -> Vec<String> {
        let dir = tempfile::tempdir().unwrap();
        let case = crate::state::tests::sample_case(dir.path());
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("app::tests::{test}"), "--nocapture"])
            .env(CLOSE_CHILD, &case)
            .env_remove("HTTP_PROXY")
            .env_remove("http_proxy")
            .env_remove("HTTPS_PROXY")
            .env_remove("https_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env("NO_PROXY", "127.0.0.1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let run = std::fs::read_dir(case.join("runs/rv-report"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        let audit = run.path().join("logs/audit.jsonl");
        rv_report_core::audit::verify(&audit).unwrap();
        std::fs::read_to_string(audit)
            .unwrap()
            .lines()
            .map(|l| {
                let entry: serde_json::Value = serde_json::from_str(l).unwrap();
                entry["action"].as_str().unwrap().to_string()
            })
            .collect()
    }

    #[test]
    fn closing_during_a_run_still_ends_the_audit_log() {
        if let Some(dir) = std::env::var_os(CLOSE_CHILD) {
            child_watchdog();
            close_the_process(assembling(Path::new(&dir)));
        }
        let log = audit_after_close("closing_during_a_run_still_ends_the_audit_log");
        assert!(log.iter().any(|a| a == "run_cancelled"), "{log:?}");
        assert_eq!(log.last().unwrap(), "run_finished", "{log:?}");
    }

    #[test]
    fn closing_during_the_timestamp_request_still_ends_the_audit_log() {
        if let Some(dir) = std::env::var_os(CLOSE_CHILD) {
            child_watchdog();
            let tsa = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}", tsa.local_addr().unwrap());
            let mut app = ReportApp::new();
            app.state
                .set_case_dir(&Path::new(&dir).display().to_string());
            app.state.set_timestamp(true, &url);
            app.start(&egui::Context::default());
            assert!(app.state.is_running(), "{:?}", app.notice);
            let (request, _) = tsa.accept().unwrap();
            let cancel = app.cancel.clone();
            std::thread::spawn(move || {
                while !cancel.load(Ordering::SeqCst) {
                    std::thread::park_timeout(Duration::from_millis(1));
                }
                drop(request);
            });
            close_the_process(app);
        }
        let log =
            audit_after_close("closing_during_the_timestamp_request_still_ends_the_audit_log");
        assert!(!log.iter().any(|a| a == "run_cancelled"), "{log:?}");
        assert!(log.iter().any(|a| a == "timestamp_pending"), "{log:?}");
        assert_eq!(log.last().unwrap(), "run_finished", "{log:?}");
    }

    #[test]
    fn starting_a_run_clears_the_previous_error_and_cancellation() {
        let dir = tempfile::tempdir().unwrap();
        let case = crate::state::tests::sample_case(dir.path());
        let mut app = ReportApp::new();
        app.state.set_case_dir(&case.display().to_string());
        app.state.timestamp = false;
        app.run_error = true;
        app.cancel.store(true, Ordering::SeqCst);
        app.start(&egui::Context::default());
        assert!(!app.run_error);
        assert!(!app.cancel.load(Ordering::SeqCst));
        eframe::App::on_exit(&mut app);
    }

    /// An app whose run is `work`, which gets the cancel flag and the channel to the window.
    fn app_running(
        work: impl FnOnce(&AtomicBool, &std::sync::mpsc::Sender<Msg>) + Send + 'static,
    ) -> ReportApp {
        let mut app = ReportApp::new();
        app.state.start();
        let (tx, rx) = channel();
        app.rx = Some(rx);
        let cancel = app.cancel.clone();
        app.worker = Some(std::thread::spawn(move || work(&cancel, &tx)));
        app
    }

    /// One pass of the window as eframe runs it (only the logic while minimized) and what it asked eframe to do.
    fn commands(
        app: &mut ReportApp,
        ctx: &egui::Context,
        close: bool,
        minimized: bool,
    ) -> Vec<egui::ViewportCommand> {
        let mut frame = eframe::Frame::_new_kittest();
        let mut raw = egui::RawInput::default();
        if close {
            let root = raw.viewports.entry(egui::ViewportId::ROOT).or_default();
            root.events.push(egui::ViewportEvent::Close);
        }
        if minimized {
            let mut out = ctx.run_logic(&raw, |ctx| eframe::App::logic(app, ctx, &mut frame));
            out.viewport_commands.remove(&egui::ViewportId::ROOT)
        } else {
            let mut out = ctx.run_ui(raw, |ui| {
                eframe::App::logic(app, ui.ctx(), &mut frame);
                eframe::App::ui(app, ui, &mut frame);
            });
            out.textures_delta.clear();
            out.viewport_output
                .remove(&egui::ViewportId::ROOT)
                .map(|v| v.commands)
        }
        .unwrap_or_default()
    }

    /// The same, as (stay open, close).
    fn pass(
        app: &mut ReportApp,
        ctx: &egui::Context,
        close: bool,
        minimized: bool,
    ) -> (bool, bool) {
        let commands = commands(app, ctx, close, minimized);
        (
            commands.contains(&egui::ViewportCommand::CancelClose),
            commands.contains(&egui::ViewportCommand::Close),
        )
    }

    fn wait_for_worker(app: &mut ReportApp) {
        let _ = app.worker.take().unwrap().join();
    }

    #[test]
    fn the_window_stays_until_the_cancelled_run_has_ended() {
        for minimized in [false, true] {
            let ctx = egui::Context::default();
            let (finish, wait) = channel::<()>();
            let mut app = app_running(move |cancel, tx| {
                wait.recv().unwrap();
                assert!(cancel.load(Ordering::SeqCst));
                tx.send(Msg::Event(Event::Error {
                    path: Some("item".into()),
                    message: "file not found".into(),
                }))
                .unwrap();
                tx.send(Msg::Done(Ok(RunSummary::default()))).unwrap();
            });
            assert_eq!(pass(&mut app, &ctx, false, minimized), (false, false));
            assert!(!app.cancel.load(Ordering::SeqCst));
            // Every close request is held while the worker is busy, and the window keeps running.
            assert_eq!(pass(&mut app, &ctx, true, minimized), (true, false));
            assert!(app.cancel.load(Ordering::SeqCst));
            assert_eq!(app.notice, Some(app.state.tr("closing")));
            assert_eq!(pass(&mut app, &ctx, true, minimized), (true, false));
            assert_eq!(pass(&mut app, &ctx, false, minimized), (false, false));
            assert_eq!(pass(&mut app, &ctx, false, minimized), (false, false));
            assert!(ctx.has_requested_repaint(), "nothing would wake the window");
            finish.send(()).unwrap();
            wait_for_worker(&mut app);
            assert_eq!(pass(&mut app, &ctx, false, minimized), (false, true));
            assert_eq!(pass(&mut app, &ctx, true, minimized), (false, false));
        }
    }

    #[test]
    fn a_problem_while_closing_is_shown_before_the_window_goes() {
        #[derive(Clone, Copy, PartialEq)]
        enum Problem {
            Failed,
            Panicked,
            CaseLog,
        }
        for problem in [Problem::Failed, Problem::Panicked, Problem::CaseLog] {
            let ctx = egui::Context::default();
            let (finish, wait) = channel::<()>();
            let mut app = app_running(move |_, tx| {
                wait.recv().unwrap();
                assert!(problem != Problem::Panicked, "expected by this test");
                let result = if problem == Problem::CaseLog {
                    tx.send(Msg::Event(Event::Error {
                        path: None,
                        message: "case log: run_finished not recorded".into(),
                    }))
                    .unwrap();
                    Ok(RunSummary::default())
                } else {
                    Err("disk full".into())
                };
                tx.send(Msg::Done(result)).unwrap();
            });
            assert_eq!(pass(&mut app, &ctx, true, false), (true, false));
            finish.send(()).unwrap();
            wait_for_worker(&mut app);
            // Closed from the taskbar while minimized: the window comes back to show the problem.
            let asked = commands(&mut app, &ctx, false, true);
            assert!(asked.contains(&egui::ViewportCommand::Minimized(false)));
            assert!(asked.contains(&egui::ViewportCommand::Focus));
            assert!(!asked.contains(&egui::ViewportCommand::Close));
            assert_eq!(app.notice, None);
            match problem {
                Problem::Failed => assert_eq!(app.state.phase, Phase::Failed("disk full".into())),
                Problem::Panicked => assert_eq!(
                    app.state.phase,
                    Phase::Failed(app.state.tr("worker_interrupted"))
                ),
                Problem::CaseLog => assert!(app.state.warnings[0].contains("case log")),
            }
            // Nothing is left to wait for: the next close goes through.
            assert_eq!(pass(&mut app, &ctx, true, false), (false, false));
        }
    }

    #[test]
    fn the_results_of_a_cancelled_assembly_do_not_hold_the_window() {
        let dir = tempfile::tempdir().unwrap();
        let case = crate::state::tests::sample_case(dir.path());
        let ctx = egui::Context::default();
        let mut app = assembling(&case);
        let (held, closed) = pass(&mut app, &ctx, true, true);
        assert!(held && app.cancel.load(Ordering::SeqCst));
        wait_for_worker(&mut app);
        if !closed {
            assert_eq!(pass(&mut app, &ctx, false, true), (false, true));
        }
        assert_eq!(app.state.phase, Phase::Cancelled);
        assert!(app.state.outcome.unwrap().report.is_file());
    }

    #[test]
    fn a_run_that_ended_before_does_not_hold_the_window() {
        for failed in [false, true] {
            let ctx = egui::Context::default();
            let mut app = app_running(move |_, tx| {
                let result = if failed {
                    Err("disk full".into())
                } else {
                    Ok(RunSummary::default())
                };
                tx.send(Msg::Done(result)).unwrap();
            });
            wait_for_worker(&mut app);
            assert_eq!(pass(&mut app, &ctx, false, false), (false, false));
            assert_eq!(pass(&mut app, &ctx, true, false), (false, false));
        }
    }

    fn launch(args: &[&str]) -> ReportApp {
        ReportApp::from_launch(parse_launch_args(args.iter().map(std::ffi::OsString::from)))
    }

    fn actions(app: &ReportApp) -> Vec<&str> {
        app.state
            .ui_actions
            .iter()
            .map(|(a, _)| a.as_str())
            .collect()
    }

    #[test]
    fn launcher_case_dir_is_preset_and_audited() {
        let app = launch(&["--case-dir", "X"]);
        assert_eq!(app.state.case_dir, "X");
        assert_eq!(app.case_entry, "X");
        assert_eq!(
            actions(&app),
            ["ui_case_dir_from_launcher", "ui_case_dir_changed"]
        );
        let d = &app.state.ui_actions[0].1;
        assert_eq!(d["path"], "X");
        assert!(d["at_utc"].as_str().is_some_and(|t| t.ends_with('Z')));
        assert!(app.notice.is_none());
    }

    #[test]
    fn a_case_folder_passed_to_the_exe_is_opened() {
        let case = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/sample/case");
        let app = launch(&[case.to_str().unwrap()]);
        assert!(app.state.case_summary.is_some());
        assert!(!app.state.preview_sections().is_empty());
        // A file that is not a case folder is ignored.
        let app = launch(&["a.pdf"]);
        assert!(app.state.case_dir.is_empty() && actions(&app).is_empty());
    }

    #[test]
    fn case_dir_without_a_value_is_noted_and_ignored() {
        let app = launch(&["--case-dir"]);
        assert!(app.state.case_dir.is_empty());
        assert_eq!(actions(&app), ["ui_launch_argument_ignored"]);
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|n| n.contains("--case-dir"))
        );
    }
}
