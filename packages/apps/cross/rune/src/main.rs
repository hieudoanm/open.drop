#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use open_drop_core::{TransferLogger, configured_log_path};
use open_drop_rune::{state::State, theme, view};
use rune::{App, AppSpec, Cx, El};

fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
    view::view(s, &kit)
}

fn poll(s: &mut State, _: f64, tx: &mut rune::Tx) -> bool {
    if s.running() {
        tx.wake_after(Duration::from_secs(1));
        return true;
    }
    false
}

fn main() {
    let spec = AppSpec {
        poll: Some(poll),
        min_size: Some((760.0, 600.0)),
        ..AppSpec::without_init("OpenDrop", (980.0, 740.0), view_fn)
    };
    let app = App::new(spec);
    let handle = app.handle();
    app.init(move || {
        let mut state = State::new().with_handle(handle);
        let logging_error = match TransferLogger::open(configured_log_path()) {
            Ok(logger) => {
                state = state.with_logger(logger.with_component("desktop"));
                None
            }
            Err(error) => Some(format!("Persistent logging unavailable: {error}")),
        };
        if std::env::var_os("OPEN_DROP_AUTOSTART").is_some() {
            open_drop_rune::control::toggle_server(&mut state);
        }
        if let Some(error) = logging_error {
            state.error = error;
        }
        state
    })
    .run();
}
