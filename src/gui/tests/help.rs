//! The "How to use" panel (R-045): every field the GUI draws has its help in English, Spanish and French, no help
//! entry is orphaned, the registry matches the GUI source, the panel opens and closes with Escape (recorded), and
//! the quick guides' field reference is generated from the same data.
//!
//! Regenerate the guides' blocks after changing the help data:
//! `RAKVOR_BLESS_DOCS=1 cargo test -p rv-report-gui --test help`.

use eframe::egui;
use rv_report_core::case::{Case, Writer};
use rv_report_gui::app::ReportApp;
use rv_report_gui::help::{self, Catalog};
use rv_report_gui::help_fields::SCREENS;
use rv_report_gui::state::{Outcome, Phase};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

const LANGS: &[&str] = &["en", "es", "fr"];
const CATALOG: Catalog = |l| rv_report_core::i18n::catalog(l).root();

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn frame(app: &mut ReportApp, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 900.0),
        )),
        focused: true,
        events,
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| app.draw(ui));
    // Nothing is rendered: drop the font textures on purpose.
    out.textures_delta.clear();
    out
}

#[test]
fn help_data_is_complete_in_every_language_and_nothing_is_orphaned() {
    let problems = help::problems(CATALOG, SCREENS, LANGS);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    const EXTRA: &[help::Screen] = &[help::Screen {
        id: "other",
        fields: &[help::field("no_such_field", "start")],
    }];
    let p = help::problems(CATALOG, EXTRA, LANGS);
    assert!(
        p.iter()
            .any(|l| l.contains("no_such_field.meaning is missing"))
    );
    assert!(p.iter().any(|l| l.contains("help.main is orphaned")));
}

#[test]
fn registry_matches_the_gui_source() {
    let app = std::fs::read_to_string(root().join("src/gui/src/app.rs")).unwrap();
    let problems = help::source_problems(SCREENS, &[&app]);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let bad = "x.field_tip(r, \"main\", \"nope\")";
    assert!(!help::source_problems(SCREENS, &[&app, bad]).is_empty());
}

#[test]
fn every_input_drawn_has_help_and_required_fields_are_marked() {
    let mut a = sample_app();
    let ctx = egui::Context::default();
    frame(&mut a, &ctx, vec![]);
    a.state.phase = Phase::Running;
    frame(&mut a, &ctx, vec![]);
    a.state.phase = Phase::Finished;
    a.state.outcome = Some(Outcome {
        items: 0,
        high: 0,
        medium: 0,
        low: 0,
        info: 0,
        report: "expert-report.en.html".into(),
        log_dir: "logs".into(),
    });
    a.state.warnings.push("A run was excluded.".into());
    frame(&mut a, &ctx, vec![]);
    let drawn: BTreeSet<_> = a.help().drawn().into_iter().collect();
    let expected: BTreeSet<_> = SCREENS
        .iter()
        .flat_map(|s| {
            s.fields
                .iter()
                .map(|f| (s.id.to_string(), f.id.to_string()))
        })
        .filter(|(_, id)| cfg!(windows) || !id.ends_with("_browse"))
        .collect();
    assert_eq!(drawn, expected);

    for lang in LANGS {
        let mut a = ReportApp::new();
        a.state.set_ui_lang(lang);
        let ctx = egui::Context::default();
        let out = frame(&mut a, &ctx, vec![]);
        let mut h = help::Help::new(CATALOG, SCREENS);
        h.set_lang(lang);
        let ui = &CATALOG(lang)["ui"];
        for (field, label) in [("case_dir", "case_section"), ("hashes", "hashes")] {
            let marked = format!("{}{}", ui[label].as_str().unwrap(), help::REQUIRED_MARK);
            assert_eq!(h.field_label("main", field), marked);
            assert!(
                label_center(&out, &marked).is_some(),
                "{marked} was not drawn"
            );
        }
        assert_eq!(
            h.field_label("main", "examiner"),
            ui["examiner"].as_str().unwrap()
        );
    }
}

fn sample_app() -> ReportApp {
    let case = root().join("examples/sample/case").into_os_string();
    ReportApp::from_launch(rv_report_gui::launch::parse_launch_args([case]))
}

fn label_center(output: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
    output.shapes.iter().find_map(|clipped| {
        if let egui::Shape::Text(text) = &clipped.shape
            && text.galley.text() == label
        {
            return Some(text.pos + text.galley.size() * 0.5);
        }
        None
    })
}

#[test]
fn the_top_bar_button_opens_the_current_screen_and_escape_closes_it() {
    let temp = tempfile::tempdir().unwrap();
    let writer = Writer {
        tool: "rv-report".into(),
        version: rv_report_core::TOOL_VERSION.into(),
        run_id: "help-test".into(),
        actor: "Examiner".into(),
    };
    Case::open_or_create(temp.path(), Some("CASE-HELP"), "co", &writer).unwrap();
    let mut a = ReportApp::new();
    a.state.set_case_dir(&temp.path().to_string_lossy());
    a.case_entry = a.state.case_dir.clone();
    a.state.set_timestamp(false, "");
    let ctx = egui::Context::default();
    frame(&mut a, &ctx, vec![]);
    let out = frame(&mut a, &ctx, vec![]);
    let label = CATALOG("en")["help"]["panel"]["open"].as_str().unwrap();
    let pos = label_center(&out, label).expect("How to use button");
    assert!(!a.help().is_open());
    for pressed in [true, false] {
        frame(
            &mut a,
            &ctx,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    assert!(a.help().is_open());
    assert_eq!(a.help().shown_screen(), "main");
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(!a.help().is_open());
    let (cfg, opts) = a.state.to_config().unwrap();
    let run = rv_report_core::run::run_assemble(&cfg, &opts, &mut |_| {}, &AtomicBool::new(false))
        .unwrap();
    let audit = std::fs::read_to_string(run.log_dir.join("audit.jsonl")).unwrap();
    let help_events: Vec<Value> = audit
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|entry| entry["action"].as_str().unwrap().starts_with("ui_help_"))
        .collect();
    let actions: Vec<_> = help_events
        .iter()
        .map(|entry| {
            let details = &entry["details"];
            assert_eq!(details["screen"], "main");
            assert!(details["at_utc"].as_str().is_some_and(|t| t.ends_with('Z')));
            entry["action"].as_str().unwrap()
        })
        .collect();
    assert_eq!(actions, ["ui_help_opened", "ui_help_closed"]);
}

fn guide_path(lang: &str) -> PathBuf {
    match lang {
        "en" => root().join("docs/quick-guide.md"),
        l => root().join(format!("docs/quick-guide.{l}.md")),
    }
}

#[test]
fn quick_guides_field_reference_is_generated_from_the_help_data() {
    let bless = std::env::var_os("RAKVOR_BLESS_DOCS").is_some();
    for lang in LANGS {
        let p = guide_path(lang);
        // A Windows checkout may hold CRLF copies: compare the text, not the line endings.
        let doc = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
        let block = help::markdown(CATALOG, SCREENS, lang);
        let want = help::replace_block(&doc, &block).unwrap_or_else(|| {
            panic!(
                "{}: no {} ... {} block",
                p.display(),
                help::BEGIN,
                help::END
            )
        });
        if bless {
            std::fs::write(&p, &want).unwrap();
        } else {
            assert!(
                doc == want,
                "{} is out of date: run RAKVOR_BLESS_DOCS=1 cargo test -p rv-report-gui --test help",
                p.display()
            );
        }
    }
}

/// The panel's own controls are drawn in help.rs (not scanned by the docs test): the guides name them.
#[test]
fn quick_guides_name_the_help_button_and_close() {
    for lang in LANGS {
        let doc = std::fs::read_to_string(guide_path(lang)).unwrap();
        for k in ["open", "close", "guide_open"] {
            let label = CATALOG(lang)["help"]["panel"][k].as_str().unwrap();
            assert!(
                doc.contains(&format!("**{label}**")),
                "{lang} quick guide lacks **{label}**"
            );
        }
    }
}
