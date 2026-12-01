use super::*;

const T: u64 = 1_800_000_000;

fn inner(phase: Phase, version: Option<&str>) -> Inner {
    Inner {
        phase,
        version: version.map(String::from),
        ..Default::default()
    }
}

#[test]
fn a_check_is_due_every_six_hours() {
    let memo = Memo {
        checked_at: Some(T),
        ..Default::default()
    };
    assert!(Memo::default().due(T));
    assert!(!memo.due(T + EVERY - 1));
    assert!(memo.due(T + EVERY));
    // A clock set back does not stop the checks.
    assert!(memo.due(T - 60));
}

#[test]
fn the_card_asks_only_for_a_ready_update() {
    for phase in [
        Phase::Idle,
        Phase::Checking,
        Phase::Latest,
        Phase::Downloading,
        Phase::Failed,
    ] {
        assert!(
            !view_of(&inner(phase, Some("9.0.0")), true).offer,
            "{phase:?}"
        );
    }
    let view = view_of(&inner(Phase::Ready, Some("9.0.0")), true);
    assert!(view.offer);
    assert_eq!(view.version.as_deref(), Some("9.0.0"));
    assert_eq!(
        view.notes_url.as_deref(),
        Some("https://github.com/ETSoftwareStudio/promptshelf/releases/tag/v9.0.0")
    );
}

#[test]
fn later_and_skip_hide_the_card_for_that_version_only() {
    let mut s = inner(Phase::Ready, Some("9.0.0"));
    s.later = Some("9.0.0".into());
    assert!(!view_of(&s, true).offer);

    let mut s = inner(Phase::Ready, Some("9.0.0"));
    s.memo.skipped = Some("9.0.0".into());
    assert!(!view_of(&s, true).offer);

    let mut s = inner(Phase::Ready, Some("9.0.1"));
    s.memo.skipped = Some("9.0.0".into());
    s.later = Some("9.0.0".into());
    assert!(view_of(&s, true).offer);
}

#[test]
fn the_version_shows_only_while_it_downloads_or_is_ready() {
    assert_eq!(
        view_of(&inner(Phase::Latest, Some("9.0.0")), true).version,
        None
    );
    assert_eq!(
        view_of(&inner(Phase::Latest, Some("9.0.0")), true).notes_url,
        None
    );
    assert!(
        view_of(&inner(Phase::Downloading, Some("9.0.0")), true)
            .version
            .is_some()
    );
}

#[test]
fn the_view_reads_as_the_ui_expects() {
    let json = serde_json::to_value(view_of(&inner(Phase::Ready, Some("9.0.0")), false)).unwrap();
    assert_eq!(json["phase"], "ready");
    assert_eq!(json["auto"], false);
    assert_eq!(json["current"], env!("CARGO_PKG_VERSION"));
    assert!(json.get("notesUrl").is_some());
    assert!(json.get("checkedAt").is_some());
}

#[test]
fn answers_read_as_the_ui_sends_them() {
    let a: Vec<Answer> = serde_json::from_str(r#"["later","skip"]"#).unwrap();
    assert_eq!(a, [Answer::Later, Answer::Skip]);
}

#[test]
fn the_memo_is_in_the_state_folder_and_survives_a_broken_file() {
    assert!(Memo::path().starts_with(config::state_dir()));
    let memo: Memo = serde_json::from_str(r#"{"skipped":"1.0.0"}"#).unwrap();
    assert_eq!(memo.skipped.as_deref(), Some("1.0.0"));
    assert_eq!(memo.checked_at, None);
}
