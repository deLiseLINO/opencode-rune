//! The tray of working sessions under the list: at most 40% of the sidebar, or the height it was
//! dragged to by its top edge.

use opencode_ui::palette::Pal;
use rune::{Cursor, Drag, El, Phase, Tx, col, el};

use super::super::row::{Shown, render_section_rows};
use super::super::view_model::{NavServer, Section};
use super::super::{state, state_mut};
use super::section::render_section_header;
use super::SHELF_SCROLL_KEY;
use crate::App;
use crate::view::sidebar::{GAP_ROOM, INSET_END, INSET_START};

const MIN: f32 = 80.0;
/// What the list above always keeps.
const REST: f32 = 120.0;
const STORE: (&str, &str) = ("opencode.global.dat", "rune.inbox.workingShelfHeight");

#[derive(Default)]
pub(crate) struct Tray {
    /// The list's and the tray's height together, as last laid out.
    total: f32,
    /// The height picked in this window; before that, the saved one.
    height: Option<f32>,
    drag_from: Option<f32>,
}

impl Tray {
    fn picked(&self) -> Option<f32> {
        self.height.or_else(|| crate::storage::json(STORE.0, STORE.1)?.as_f64().map(|h| h as f32))
    }

    fn limit(&self) -> f32 {
        (self.total - REST).max(MIN)
    }

    fn max_height(&self) -> f32 {
        self.picked().map_or(self.total * 0.4, |h| h.clamp(MIN, self.limit()))
    }
}

pub(super) fn note_height(s: &mut App, rect: [f32; 4], tx: &mut Tx) {
    if (state(s).tray.total - rect[3]).abs() > 0.5 {
        state_mut(s).tray.total = rect[3];
    } else {
        tx.live_only();
    }
}

pub(super) fn view(s: &App, p: &Pal, sec: &Section, selected: Option<&str>, shown: Shown, servers: &[NavServer]) -> El {
    let tray = &state(s).tray;
    let mut out = col()
        .key("nav-running-shelf")
        // The aside's whole width, which reaches GAP_ROOM past the sidebar before its clip; a
        // full-width column would only shift left with the start margin.
        .w(crate::view::sidebar::effective_w(s) + GAP_ROOM)
        .shrink()
        .min_h(0.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
        // Bleed past the sidebar's insets so the border and hover span its full width.
        .ml(-INSET_START)
        .mb(-10.0)
        .pb(10.0)
        .child(render_section_header(s, p, sec, false));
    if tray.total > 0.0 {
        out = out.max_h(tray.max_height());
    }
    if !sec.rows.is_empty() {
        let rows = render_section_rows(s, p, sec, selected, shown, servers, &s.settings.new_navigation.row_actions);
        out = out.child(opencode_ui::scroller::scroller(SHELF_SCROLL_KEY).hidden(
            col().w_full().shrink().min_h(0.0).pl(INSET_START).pr(INSET_END + GAP_ROOM),
            rows,
        ));
    }
    out.child(handle())
}

/// The 9 pt band on the tray's top edge: dragging it resizes the tray, a double press resets it.
fn handle() -> El {
    el().key("nav-running-shelf-handle")
        .pin(Some(0.0), Some(-4.0), Some(0.0), None)
        .h(9.0)
        .cursor(Cursor::ResizeRow)
        .no_window_drag()
        .on_double_press(|s: &mut App, tx: &mut Tx| {
            tx.instant();
            state_mut(s).tray.height = None;
            crate::storage::set(STORE.0, STORE.1, "null".to_owned());
        })
        .on_drag(|s: &mut App, d: &mut Drag, tx: &mut Tx| {
            tx.instant();
            let tray = &mut state_mut(s).tray;
            match d.phase {
                Phase::Down => tray.drag_from = Some(tray.max_height()),
                Phase::Move => {
                    if let Some(from) = tray.drag_from {
                        tray.height = Some((from - d.dy).clamp(MIN, tray.limit()).round());
                    }
                }
                Phase::Up => {
                    let from = tray.drag_from.take();
                    if d.cancelled() {
                        tray.height = from;
                    } else if let Some(h) = tray.height {
                        crate::storage::set(STORE.0, STORE.1, h.to_string());
                    }
                }
            }
        })
}
