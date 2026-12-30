//! Changing many titles at once, from the library.
use crate::app::*;
use crate::suwayomi::OfTitle;
use axum::{
    Json,
    extract::State,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

/// The most titles one request may change.
const MOST: usize = 2000;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Batch {
    AddToCategory {
        ids: Vec<i64>,
        category: i64,
    },
    RemoveFromCategory {
        ids: Vec<i64>,
        category: i64,
    },
    Read {
        ids: Vec<i64>,
    },
    Unread {
        ids: Vec<i64>,
    },
    /// The next unread chapters of each, at most `limit` per title (0: all).
    Download {
        ids: Vec<i64>,
        limit: usize,
    },
    DeleteDownloads {
        ids: Vec<i64>,
    },
    /// Goes to each title's source, so the page sends a few at a time.
    Refresh {
        ids: Vec<i64>,
    },
    Remove {
        ids: Vec<i64>,
    },
    Add {
        ids: Vec<i64>,
    },
    Favourite {
        ids: Vec<i64>,
    },
    Unfavourite {
        ids: Vec<i64>,
    },
}

#[derive(Serialize)]
pub struct Outcome {
    /// Titles where it did not work; the page keeps these selected.
    failed: Vec<i64>,
    /// For each failed title, why.
    reasons: Vec<String>,
}

impl Batch {
    fn ids(&self) -> &[i64] {
        match self {
            Self::AddToCategory { ids, .. }
            | Self::RemoveFromCategory { ids, .. }
            | Self::Read { ids }
            | Self::Unread { ids }
            | Self::Download { ids, .. }
            | Self::DeleteDownloads { ids }
            | Self::Refresh { ids }
            | Self::Remove { ids }
            | Self::Add { ids }
            | Self::Favourite { ids }
            | Self::Unfavourite { ids } => ids,
        }
    }
}

/// What a change does to the library as it is known.
enum Edit {
    Category(i64, bool),
    Remove,
    Favourite,
    Other,
}

pub async fn change_titles(State(app): Shared, headers: HeaderMap, Json(batch): Json<Batch>) -> Response {
    let ids = batch.ids().to_vec();
    if !is_own_request(&headers) || ids.is_empty() || ids.len() > MOST {
        return axum::http::StatusCode::BAD_REQUEST.into_response();
    }
    let all = |result: Result<(), String>| match result {
        Ok(()) => Outcome { failed: vec![], reasons: vec![] },
        Err(cause) => Outcome { failed: ids.clone(), reasons: vec![cause; ids.len()] },
    };
    let edit = match &batch {
        Batch::AddToCategory { category, .. } => Edit::Category(*category, true),
        Batch::RemoveFromCategory { category, .. } => Edit::Category(*category, false),
        Batch::Remove { .. } => Edit::Remove,
        Batch::Favourite { .. } | Batch::Unfavourite { .. } => Edit::Favourite,
        _ => Edit::Other,
    };
    let outcome = match batch {
        Batch::AddToCategory { category, .. } => all(app.api.assign_category_many(&ids, category, true).await),
        Batch::RemoveFromCategory { category, .. } => all(app.api.assign_category_many(&ids, category, false).await),
        Batch::Remove { .. } => all(app.api.set_in_library_many(&ids, false).await),
        Batch::Add { .. } => all(app.api.set_in_library_many(&ids, true).await),
        Batch::Read { .. } | Batch::Unread { .. } | Batch::Download { .. } | Batch::DeleteDownloads { .. } => {
            match app.api.chapters_of(&ids).await {
                Ok(chapters) => all(chapter_change(&app, &batch, &chapters).await),
                Err(cause) => all(Err(cause)),
            }
        }
        Batch::Favourite { .. } | Batch::Unfavourite { .. } => {
            let on = matches!(batch, Batch::Favourite { .. });
            let mut outcome = Outcome { failed: vec![], reasons: vec![] };
            for id in &ids {
                if let Err(cause) = crate::pages::title::set_favourite(&app, *id, on).await {
                    outcome.failed.push(*id);
                    outcome.reasons.push(cause);
                }
            }
            outcome
        }
        Batch::Refresh { .. } => {
            let mut outcome = Outcome { failed: vec![], reasons: vec![] };
            for id in &ids {
                if let Err(cause) = app.api.refresh(*id).await {
                    outcome.failed.push(*id);
                    outcome.reasons.push(cause);
                }
            }
            outcome
        }
    };
    // What only changes the titles is applied to the known library; the rest is fetched again.
    let worked = |id: i64| ids.contains(&id) && !outcome.failed.contains(&id);
    match edit {
        Edit::Category(category, on) => {
            app.library.edit(|cards| cards.iter_mut().filter(|c| worked(c.id)).for_each(|c| c.put_in(category, on)));
        }
        Edit::Remove => {
            app.library.edit(|cards| cards.retain(|c| !worked(c.id)));
            app.renew_updates();
        }
        Edit::Favourite => {} // `set_favourite` did
        Edit::Other => {
            app.forget();
            app.updates.forget();
            app.queue_counts.forget();
        }
    }
    Json(outcome).into_response()
}

/// Which chapters a change of whole titles touches.
fn chapters_for(batch: &Batch, chapters: &[OfTitle]) -> Vec<i64> {
    match batch {
        Batch::Read { .. } => chapters.iter().filter(|c| !c.is_read).map(|c| c.id).collect(),
        Batch::Unread { .. } => chapters.iter().filter(|c| c.is_read).map(|c| c.id).collect(),
        Batch::DeleteDownloads { .. } => chapters.iter().filter(|c| c.is_downloaded).map(|c| c.id).collect(),
        Batch::Download { ids, limit } => {
            let mut wanted = Vec::new();
            for title in ids {
                let mut own: Vec<&OfTitle> = chapters.iter().filter(|c| c.manga_id == *title && !c.is_read).collect();
                own.sort_by_key(|c| c.source_order);
                let take = if *limit == 0 { own.len() } else { *limit };
                wanted.extend(own.into_iter().take(take).filter(|c| !c.is_downloaded).map(|c| c.id));
            }
            wanted
        }
        _ => Vec::new(),
    }
}

async fn chapter_change(app: &App, batch: &Batch, chapters: &[OfTitle]) -> Result<(), String> {
    let ids = chapters_for(batch, chapters);
    if ids.is_empty() {
        return Ok(());
    }
    match batch {
        Batch::Read { .. } => {
            app.api.set_read(&ids, true).await?;
            app.read_elsewhere(&ids).await;
            Ok(())
        }
        Batch::Unread { .. } => app.api.set_read(&ids, false).await,
        Batch::Download { .. } => app.api.download(&ids).await,
        Batch::DeleteDownloads { .. } => app.api.delete_downloads(&ids).await,
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(id: i64, title: i64, order: i64, is_read: bool, is_downloaded: bool) -> OfTitle {
        OfTitle { id, manga_id: title, source_order: order, is_read, is_downloaded, chapter_number: 0.0 }
    }

    #[test]
    fn downloads_the_next_unread_of_each_title_up_to_the_limit() {
        let list = [
            chapter(1, 1, 1, true, false),
            chapter(2, 1, 2, false, true),
            chapter(3, 1, 3, false, false),
            chapter(4, 1, 4, false, false),
            chapter(5, 2, 1, false, false),
        ];
        let ids = |limit| chapters_for(&Batch::Download { ids: vec![1, 2], limit }, &list);
        assert_eq!(ids(2), [3, 5]); // chapter 2 counts towards the limit but is there already
        assert_eq!(ids(0), [3, 4, 5]);
        assert_eq!(chapters_for(&Batch::Read { ids: vec![1, 2] }, &list), [2, 3, 4, 5]);
        assert_eq!(chapters_for(&Batch::DeleteDownloads { ids: vec![1] }, &list), [2]);
    }
}
