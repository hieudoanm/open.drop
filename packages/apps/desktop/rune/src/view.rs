use std::sync::atomic::Ordering;

use rune::{
    Align, Color, El, ScrollSpec, Shape, SurfaceFit, TextStyle, canvas, col, el, row, text,
};
use rune_kit::{Button, ButtonVariant, ControlSize, Field, Kit, TextInput};

use crate::control;
use crate::state::State;
use crate::theme;

fn heading(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).lh(size * 1.15)
}

fn card(children: Vec<El>, k: &Kit) -> El {
    col()
        .w_full()
        .gap(12.0)
        .padding(16.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(16.0)
        .clip_rounded(16.0)
        .shadow(10.0, 28.0, theme::with_alpha(Color::BLACK, 0.16))
        .children(children)
}

fn label(content: impl Into<String>, k: &Kit) -> El {
    text(content.into().to_uppercase())
        .font(k.ty.caption().tracking(0.8))
        .color(k.c.text_faint)
        .truncate()
}

fn input_field(label_text: &'static str, control: El, k: &Kit) -> El {
    Field::new().label(label_text).control(control).build(k)
}

fn fact(name: &'static str, value: impl Into<String>, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(
            text(name)
                .font(k.ty.small)
                .color(k.c.text_faint)
                .w(104.0)
                .truncate(),
        )
        .child(
            text(value.into())
                .font(k.ty.mono)
                .color(k.c.text_base)
                .truncate()
                .align(Align::End)
                .grow(1.0)
                .flex_basis(0.0),
        )
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 || value >= 10.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

const LOGO_PATH: &str = "M174,47.75a254.19,254.19,0,0,0-41.45-38.3,8,8,0,0,0-9.18,0A254.19,254.19,0,0,0,82,47.75C54.51,79.32,40,112.6,40,144a88,88,0,0,0,176,0C216,112.6,201.49,79.32,174,47.75ZM128,216a72.08,72.08,0,0,1-72-72c0-57.23,55.47-105,72-118,16.53,13,72,60.75,72,118A72.08,72.08,0,0,1,128,216Zm55.89-62.66a57.6,57.6,0,0,1-46.56,46.55A8.75,8.75,0,0,1,136,200a8,8,0,0,1-1.32-15.89c16.57-2.79,30.63-16.85,33.44-33.45a8,8,0,0,1,15.78,2.68Z";

fn logo(_k: &Kit) -> El {
    let glyph = Shape::new().fill_svg(LOGO_PATH, Color::BLACK);
    col()
        .size(42.0, 42.0)
        .center()
        .fill(Color::WHITE)
        .radius(12.0)
        .child(
            canvas(glyph.view_box(256.0, 256.0))
                .key("mark")
                .size(30.0, 30.0),
        )
}

fn header(s: &State, k: &Kit) -> El {
    let status_color = if s.running() {
        theme::success()
    } else {
        k.c.text_faint
    };
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(logo(k))
        .child(
            col()
                .gap(2.0)
                .child(
                    text("OpenDrop")
                        .font(heading(21.0, 650.0))
                        .color(k.c.text_base),
                )
                .child(
                    text("File transfer over your existing Wi-Fi")
                        .font(k.ty.caption())
                        .color(k.c.text_faint)
                        .truncate(),
                ),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .items_center()
                .gap(7.0)
                .padding(8.0)
                .fill(theme::with_alpha(status_color, 0.10))
                .border(1.0, theme::with_alpha(status_color, 0.22))
                .radius(999.0)
                .child(el().size(6.0, 6.0).fill(status_color).radius(3.0))
                .child(
                    text(if s.running() { "Sharing" } else { "Stopped" })
                        .font(k.ty.caption())
                        .color(status_color),
                ),
        )
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k),
        )
}

fn form_card(s: &State, k: &Kit) -> El {
    let folder = TextInput::new(&s.folder)
        .label("Shared folder")
        .placeholder("/Users/you/Downloads/OpenDrop")
        .width(None)
        .on_edit(|s: &mut State| &mut s.folder)
        .build(k);
    let port = TextInput::new(&s.port)
        .label("Port")
        .placeholder("8734")
        .width(None)
        .on_edit(|s: &mut State| &mut s.port)
        .build(k);
    let token = TextInput::new(&s.token)
        .label("Pairing token")
        .placeholder("generated automatically")
        .width(None)
        .on_edit(|s: &mut State| &mut s.token)
        .build(k);

    let mut children = vec![
        label("Shared folder", k),
        input_field("Folder", folder, k),
        row()
            .w_full()
            .gap(8.0)
            .child(
                Button::new("Choose folder…")
                    .variant(ButtonVariant::Outline)
                    .disabled(s.running())
                    .on_press(|s: &mut State| control::choose_folder(s))
                    .build(k)
                    .grow(1.0)
                    .flex_basis(0.0),
            )
            .child(
                Button::new(if s.readonly {
                    "Read-only"
                } else {
                    "Read-write"
                })
                .variant(ButtonVariant::Outline)
                .disabled(s.running())
                .on_press(|s: &mut State| s.readonly = !s.readonly)
                .build(k)
                .grow(1.0)
                .flex_basis(0.0),
            ),
        row()
            .w_full()
            .gap(10.0)
            .child(input_field("Port", port, k).w(128.0))
            .child(input_field("Token", token, k).grow(1.0).flex_basis(0.0)),
        row()
            .w_full()
            .gap(8.0)
            .child(
                Button::new("New token")
                    .variant(ButtonVariant::Outline)
                    .disabled(s.running())
                    .on_press(|s: &mut State| control::regenerate_token(s))
                    .build(k)
                    .grow(1.0)
                    .flex_basis(0.0),
            )
            .child(
                Button::new(if s.running() {
                    "Stop sharing"
                } else {
                    "Start sharing"
                })
                .variant(ButtonVariant::Submit)
                .skin_with(|mut skin| {
                    skin.sheen = None;
                    skin
                })
                .on_press(|s: &mut State, _: &mut rune::Tx| control::toggle_server(s))
                .build(k)
                .grow(1.4)
                .flex_basis(0.0),
            ),
    ];
    if !s.error.is_empty() {
        children.push(
            text(&s.error)
                .font(k.ty.caption())
                .color(theme::danger())
                .truncate(),
        );
    } else if !s.notice.is_empty() {
        children.push(
            text(&s.notice)
                .font(k.ty.caption())
                .color(if s.running() {
                    theme::success()
                } else {
                    k.c.text_muted
                })
                .truncate(),
        );
    }
    children.push(
        text("Phones, tablets and computers on the same Wi-Fi can upload and download through the browser UI.")
            .font(k.ty.caption())
            .color(k.c.text_faint),
    );
    card(children, k)
}

fn drop_card(s: &State, k: &Kit) -> El {
    let active = s.drop_hover;
    let copying = s.importing > 0;
    let accent = theme::accent();
    let border = if active {
        accent
    } else if copying {
        theme::success()
    } else {
        k.c.border_muted
    };
    let fill = if active {
        theme::with_alpha(accent, 0.14)
    } else if copying {
        theme::with_alpha(theme::success(), 0.08)
    } else {
        theme::with_alpha(k.c.layer_01, 0.72)
    };
    let title = if copying {
        format!(
            "Copying {} item{} into the shared folder…",
            s.importing,
            if s.importing == 1 { "" } else { "s" }
        )
    } else if active {
        "Release to share".to_string()
    } else {
        "Drop files or folders here".to_string()
    };
    let detail = if copying {
        "Large folders copy in the background; the server stays responsive."
    } else if s.running() {
        "Dropped items are copied into the shared folder and become downloadable immediately."
    } else {
        "Dropping starts sharing automatically, then copies items into the shared folder."
    };
    col()
        .key("drop-zone")
        .w_full()
        .h(108.0)
        .center()
        .gap(4.0)
        .padding(14.0)
        .fill(fill)
        .border(if active { 2.0 } else { 1.0 }, border)
        .radius(18.0)
        .clip_rounded(18.0)
        .child(
            row()
                .items_center()
                .gap(10.0)
                .child(
                    text("↓")
                        .font(TextStyle::new(24.0, 750.0))
                        .color(if active { accent } else { k.c.text_muted }),
                )
                .child(text(title).font(heading(17.0, 650.0)).color(if active {
                    accent
                } else {
                    k.c.text_base
                })),
        )
        .child(
            text(detail)
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .center(),
        )
        .on_drop_files(|s: &mut State, files, _| control::drop_files(s, files))
        .on_drop_hover(|s: &mut State, over, _| s.drop_hover = over)
}

fn qr_card(s: &State, k: &Kit) -> El {
    let mut children = vec![label("Pairing", k)];
    if s.running() {
        children.push(
            el().w_full().center().child(
                el().size(238.0, 238.0)
                    .radius(12.0)
                    .fill(Color::WHITE)
                    .padding(10.0)
                    .pixels_fit(&s.qr, SurfaceFit::Fit),
            ),
        );
        children.push(fact("Link", &s.url, k));
        children.push(
            Button::new("Open browser UI")
                .variant(ButtonVariant::Outline)
                .on_press(|s: &mut State| control::open_browser(s))
                .build(k)
                .w_full(),
        );
    } else {
        children.push(
            el().w_full()
                .h(238.0)
                .center()
                .fill(theme::with_alpha(k.c.text_base, 0.035))
                .border(1.0, k.c.border_muted)
                .radius(12.0)
                .child(
                    text("Start sharing to show a QR code")
                        .font(k.ty.small)
                        .color(k.c.text_faint)
                        .center(),
                ),
        );
    }
    card(children, k)
}

fn stats_card(s: &State, k: &Kit) -> El {
    let mut rows = Vec::new();
    if let Some(server) = &s.server {
        let stats = server.stats();
        rows.push(fact("Port", server.port().to_string(), k));
        rows.push(fact("Folder", server.root().display().to_string(), k));
        rows.push(fact(
            "Uploads",
            format!(
                "{} · {}",
                stats.upload_count.load(Ordering::Relaxed),
                format_bytes(stats.uploaded_bytes.load(Ordering::Relaxed))
            ),
            k,
        ));
        rows.push(fact(
            "Downloads",
            format!(
                "{} · {}",
                stats.download_count.load(Ordering::Relaxed),
                format_bytes(stats.downloaded_bytes.load(Ordering::Relaxed))
            ),
            k,
        ));
        rows.push(fact(
            "Active uploads",
            stats.active_uploads.load(Ordering::Relaxed).to_string(),
            k,
        ));
    } else {
        rows.push(fact(
            "Mode",
            if s.readonly {
                "read-only"
            } else {
                "read-write"
            },
            k,
        ));
        rows.push(fact("Port", s.port.text.trim(), k));
        rows.push(fact("Folder", s.folder.text.trim(), k));
    }
    rows.push(fact("Log file", &s.log_path, k));
    card(
        vec![label("Server", k), col().w_full().gap(9.0).children(rows)],
        k,
    )
}

pub fn view(s: &State, k: &Kit) -> El {
    col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .padding(18.0)
        .gap(16.0)
        .child(el().h(14.0))
        .child(header(s, k))
        .child(
            el().w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(
                    col()
                        .w_full()
                        .gap(14.0)
                        .pb(12.0)
                        .child(drop_card(s, k))
                        .child(
                            row()
                                .w_full()
                                .gap(14.0)
                                .child(form_card(s, k).grow(1.2).flex_basis(0.0).min_w(0.0))
                                .child(qr_card(s, k).grow(0.8).flex_basis(0.0).min_w(0.0)),
                        )
                        .child(stats_card(s, k)),
                ),
        )
}
