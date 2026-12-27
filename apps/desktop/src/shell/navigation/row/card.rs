//! The Inbox layout's session card, which this build keeps: the project's tile and the title, then
//! the project, its server, worktree and branch marks, and at the end the status and the age.

use opencode_i18n::{plural, t};
use opencode_ui::palette::Pal;
use rune::{El, TextStyle, el, icon, row, text};
use rune_theme_opencode::icons as ic;

use super::super::view_model::{SessionRow, Status};
use super::AgeBucket;
use crate::App;

pub(super) const LINE_GAP: f32 = 6.0;
pub(super) const PAD_Y: f32 = 8.0;
pub(super) const H: f32 = PAD_Y + 16.0 + LINE_GAP + 16.0 + PAD_Y;
pub(super) const TITLE: TextStyle = TextStyle::new(13.0, 500.0).lh(16.0).tracking(-0.04);
const LINE: TextStyle = TextStyle::new(13.0, 440.0).lh(16.0).tracking(-0.04);
const AGE: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0).tracking(-0.04).features("\"tnum\"");

/// The card's leading column: the project's tile over its server's glyph, which names it on hover.
pub(super) fn leading(p: &Pal, tile: El, server: Option<&str>) -> El {
    rune::col().w(16.0).gap(LINE_GAP).child(tile).children(server.map(|name| {
        el().key("server").size(16.0, 16.0).center().label(name.to_owned()).help(name.to_owned()).help_side(rune::Side::Right)
            .child(icon(&ic::SERVER, 16.0).color(p.icon_muted))
    }))
}

/// The card's second line, `mark` being its status or draft mark.
pub(super) fn second_line(s: &App, p: &Pal, sr: &SessionRow, mark: Option<El>, age: Option<&str>) -> El {
    let info = &sr.session;
    let project = text(&*info.project_name).font(LINE).color(p.muted).shrink().min_w(0.0).truncate().dir(rune::Direction::Auto);
    let place = row().key("place").grow(1.0).shrink().min_w(0.0).gap(8.0).center_y().clip_x()
        .child(project)
        .children(info.worktree.as_deref().map(|dir| {
            icon(&ic::OUTLINE_WORKTREE, 16.0).key("worktree").color(p.icon_muted).help(dir.to_owned()).help_side(rune::Side::Right)
        }))
        .children(info.branch.as_deref().map(|branch| {
            icon(&ic::BRANCH, 16.0).key("branch").color(p.icon_muted).help(branch.to_owned()).help_side(rune::Side::Right)
        }));
    let age = match info.run_since.filter(|_| sr.status == Status::Working) {
        Some(since) => Some(elapsed(s, p, sr.uid(), since)),
        None => age.map(|a| text(a).key("age").font(AGE).color(p.faint)),
    };
    row().key("line2").w_full().h(16.0).gap(8.0).center_y()
        .child(place)
        .child(row().key("end").gap(6.0).center_y().children(mark).children(age))
}

/// How long the session has worked, by the second for its first minute. Its own region, so a tick
/// redraws only the time.
fn elapsed(s: &App, p: &Pal, uid: &str, since: i64) -> El {
    let faint = p.faint;
    rune::region_with(format!("nav-age-{uid}"), (since, faint, opencode_i18n::locale().id()), move || {
        let minute = s.now_minute_ms();
        let label = if minute.saturating_sub(since) >= 60_000 {
            AgeBucket::of(minute, since).format()
        } else {
            match (s.now_second_ms() - since).max(0) / 1000 {
                secs @ 0..60 => plural!("sidebar.inbox.elapsed.seconds", secs as usize),
                _ => t!("rune.navigation.age.minutes", count = 1),
            }
        };
        text(label).font(AGE).color(faint)
    })
}
