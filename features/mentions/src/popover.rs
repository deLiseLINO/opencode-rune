//! Build the mention popover and its suggestion rows, for `@` and for `^` models.

use std::collections::HashMap;

use opencode_ui::palette::Pal;
use opencode_ui::provider_mark;
use opencode_ui::style::SESSION as SPEECH_BUBBLE;
use rune::{Cx, El, icon};
use rune_theme_opencode::icons as ic;

use crate::list::{self, Row, Spec, popup};
use crate::{AttachedItem, Item, Kind, MentionsHost, attachment, index};

/// A row's mark (`editor.tsx:1916-1943`): 16 pt attachment preview/icon, `comment` (session) and
/// `post-skill` (skill), 14 pt `brain` (`size="small"`, `icon-info-active`), 16 pt file/folder;
/// a `^` model wears its maker's 16 pt mark, as the model picker draws it (`provider_mark::icon_for`),
/// or the custom-provider mark when it has none.
fn row_icon(p: &Pal, item: &Item, attached: &HashMap<String, &AttachedItem>) -> El {
    let ink = if p.dark { rune::Color::WHITE } else { rune::Color::BLACK };
    let info = rune::color::hex(if p.dark { "#fabbff" } else { "#912a9a" }).unwrap_or(p.info);
    match item.kind {
        Kind::Attachment => attachment::row_icon(p, item.key.strip_prefix("attachment:").and_then(|id| attached.get(id)).copied(), &item.label),
        Kind::Session => icon(&SPEECH_BUBBLE, 16.0).color(ink),
        Kind::Agent => icon(&ic::BRAIN, 14.0).color(info),
        Kind::Skill => icon(&ic::POST_SKILL, 16.0).color(ink),
        Kind::File => icon(rune_theme_opencode::file_icons::file(&item.label), 16.0).color(p.text),
        Kind::Reference => icon(rune_theme_opencode::file_icons::folder(item.key.strip_prefix("reference:").unwrap_or(&item.label), false), 16.0).color(p.text),
        Kind::Model => {
            let (provider, model) = item.key.strip_prefix("model:").and_then(|m| m.split_once('/')).unwrap_or(("", ""));
            icon(provider_mark::icon_for(provider, None, Some(model)).unwrap_or(&provider_mark::CUSTOM), 16.0).color(p.icon)
        }
    }
}

fn prepare_view(host: &dyn MentionsHost, p: &Pal, width: f32, boundary: Option<f32>) -> Option<(Spec, Vec<Row>, Option<String>)> {
    let (items, attachment_list, label, empty) = if let Some(query) = host.model_query() {
        (host.model_items(query), Vec::new(), opencode_i18n::t!("settings.models.title"), opencode_i18n::t!("dialog.model.empty"))
    } else {
        host.mention_query()?;
        (index::mention_items(host), host.mention_attachments(), opencode_i18n::t!("rune.composer.mentions"), opencode_i18n::t!("ui.promptInput.noMatchingItems"))
    };
    let active = host.mention_active().map(str::to_owned);
    let attached_map: HashMap<String, &AttachedItem> =
        attachment_list.iter().map(|a| (a.id.clone(), a)).collect();
    let att_count = items.iter().take_while(|i| i.kind == Kind::Attachment).count();
    let section = (att_count > 0 && att_count < items.len())
        .then(|| (opencode_i18n::t!("ui.promptInput.attachmentsSection").to_owned(), att_count));
    let rows = items
        .into_iter()
        .map(|i| {
            let lead = Some(row_icon(p, &i, &attached_map));
            let (description, trail) = if i.kind == Kind::Model {
                (String::new(), Some(i.description))
            } else {
                (i.description, None)
            };
            Row { lead, key: format!("mention-{}", i.key), id: i.key, label: i.label, description, trail }
        })
        .collect();
    let spec = Spec {
        key: "mentions",
        label,
        empty,
        width,
        boundary,
        search: None,
        section,
    };
    Some((spec, rows, active))
}

/// The popover over the composer, full width, 8 points up: rows of icon, label and a muted
/// description. It appears and goes at once.
pub fn view<H: MentionsHost + 'static>(s: &H, p: &Pal, cx: &Cx<H>) -> Option<El> {
    if s.mention_query().is_none() && s.model_query().is_none() {
        return None;
    }
    let width = cx.layout_size("composer").map_or(0.0, |[w, _]| w);
    let (spec, rows, active) = prepare_view(s, p, width, list::boundary(cx))?;
    Some(popup(p, spec, rows, active.as_deref(), |s: &mut H, key, tx| s.suggest_pointed(key, tx), |s: &mut H, key, tx| s.suggest_pick(key, tx)))
}
