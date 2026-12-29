use std::fs;

use open_drop_core::TransferLogger;
use open_drop_rune::control::drop_files;
use open_drop_rune::state::State;
use open_drop_rune::transfer::{import_paths, summarize};

#[test]
fn copies_files_and_folders_recursively() {
    let temp = tempfile::tempdir().unwrap();
    let source_root = temp.path().join("source");
    let share = temp.path().join("share");
    fs::create_dir_all(source_root.join("folder/nested")).unwrap();
    fs::write(source_root.join("a.txt"), "alpha").unwrap();
    fs::write(source_root.join("folder/nested/b.txt"), "beta").unwrap();

    let report = import_paths(
        &share,
        &[source_root.join("a.txt"), source_root.join("folder")],
    )
    .unwrap();

    assert_eq!(fs::read_to_string(share.join("a.txt")).unwrap(), "alpha");
    assert_eq!(
        fs::read_to_string(share.join("folder/nested/b.txt")).unwrap(),
        "beta"
    );
    assert_eq!(report.files, 2);
    assert_eq!(report.directories, 2);
    assert!(summarize(&report).contains("2 files"));
}

#[test]
fn collision_gets_a_unique_suffix() {
    let temp = tempfile::tempdir().unwrap();
    let first_root = temp.path().join("first");
    let second_root = temp.path().join("second");
    let share = temp.path().join("share");
    fs::create_dir_all(&first_root).unwrap();
    fs::create_dir_all(&second_root).unwrap();
    fs::write(first_root.join("report.txt"), "one").unwrap();
    fs::write(second_root.join("report.txt"), "two").unwrap();

    import_paths(&share, &[first_root.join("report.txt")]).unwrap();
    import_paths(&share, &[second_root.join("report.txt")]).unwrap();

    assert_eq!(fs::read_to_string(share.join("report.txt")).unwrap(), "one");
    assert_eq!(
        fs::read_to_string(share.join("report (1).txt")).unwrap(),
        "two"
    );
}

#[test]
fn skips_items_already_inside_or_containing_the_share() {
    let temp = tempfile::tempdir().unwrap();
    let share = temp.path().join("share");
    fs::create_dir_all(&share).unwrap();
    fs::write(share.join("inside.txt"), "inside").unwrap();

    let report = import_paths(&share, &[share.join("inside.txt"), share.clone()]).unwrap();
    assert_eq!(report.files, 0);
    assert_eq!(report.skipped.len(), 2);
}

#[test]
fn dropping_files_starts_the_server_and_shares_them() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("photo.png");
    let share = temp.path().join("share");
    fs::write(&source, "not really a png").unwrap();

    let mut state = State::new();
    state.folder.text = share.display().to_string();
    state.port.text = "0".into();
    drop_files(&mut state, std::slice::from_ref(&source));

    assert!(state.running());
    assert_eq!(state.importing, 0);
    assert!(state.error.is_empty(), "unexpected error: {}", state.error);
    assert_eq!(
        fs::read_to_string(share.join("photo.png")).unwrap(),
        "not really a png"
    );
    assert!(state.import_summary.contains("1 file"));
}

#[test]
fn desktop_drops_write_persistent_logs_without_tokens() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("song.flac");
    let share = temp.path().join("share");
    let log_path = temp.path().join("logs/open-drop.log");
    fs::write(&source, "audio").unwrap();
    let logger = TransferLogger::open(&log_path).unwrap();

    let mut state = State::new().with_logger(logger);
    state.folder.text = share.display().to_string();
    state.port.text = "0".into();
    state.token.text = "desktop-secret-token".into();
    drop_files(&mut state, std::slice::from_ref(&source));
    if let Some(mut server) = state.server.take() {
        server.stop();
    }

    let log = fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("server_started"));
    assert!(log.contains("desktop_import_complete"));
    assert!(log.contains("server_stopped"));
    assert!(!log.contains("desktop-secret-token"));
}

#[test]
fn drop_zone_is_wired_to_file_drops() {
    use open_drop_rune::{theme, view};
    use rune::{Cx, El, Env, Runtime};

    fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
        let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
        view::view(s, &kit)
    }

    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("notes.txt");
    let share = temp.path().join("share");
    fs::write(&source, "notes").unwrap();

    let mut state = State::new();
    state.folder.text = share.display().to_string();
    state.port.text = "0".into();
    let mut rt = Runtime::new(
        state,
        view_fn,
        (980.0, 740.0),
        Env {
            system_dark: true,
            scale: 2.0,
        },
    );
    rt.frame(0.0);
    let zone = rt.find("drop-zone").expect("drop zone should exist");
    rt.drag_files(vec![source.clone()], Some(zone));
    rt.frame(0.5 / 60.0);
    assert!(rt.state.drop_hover);
    rt.drop_files(vec![source], Some(zone));
    rt.frame(1.0 / 60.0);

    assert!(rt.state.running());
    assert!(!rt.state.drop_hover);
    assert_eq!(
        fs::read_to_string(share.join("notes.txt")).unwrap(),
        "notes"
    );
}
