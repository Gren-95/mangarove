//! Room for downloads: a limit for what Mangarove downloads by itself, and the disk.
//! Chapters downloaded by hand or bookmarked are never removed to make room.
use crate::suwayomi::Stored;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Chapters Mangarove may keep downloaded by itself; 0 is no limit.
pub const LIMIT_CHOICES: [usize; 6] = [0, 100, 250, 500, 1000, 2500];
/// A disk with less free than this, or than 1/20 of its size, is nearly full.
const LEAST_FREE: u64 = 2 << 30;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum AtLimit {
    /// Download no more, and say so.
    #[default]
    Stop,
    /// Remove the oldest of its own downloads that were read.
    Oldest,
}

/// What to do about chapters that should be downloaded.
#[derive(Debug, PartialEq, Default)]
pub struct Plan {
    pub download: Vec<i64>,
    /// Own downloads to remove first, to make room.
    pub delete: Vec<i64>,
    /// Why some or all were not downloaded.
    pub held: Option<String>,
}

/// `ours` are the chapters on the server that Mangarove downloaded by itself.
pub fn plan(wanted: &[i64], ours: &[&Stored], limit: usize, at_limit: AtLimit, disk: Option<&Disk>) -> Plan {
    if wanted.is_empty() {
        return Plan::default();
    }
    if let Some(disk) = disk.filter(|d| d.is_nearly_full()) {
        return Plan { held: Some(format!("The disk is nearly full: {} free.", size(disk.free))), ..Plan::default() };
    }
    let room = if limit == 0 { usize::MAX } else { limit.saturating_sub(ours.len()) };
    if wanted.len() <= room {
        return Plan { download: wanted.to_vec(), ..Plan::default() };
    }
    let mut delete = Vec::new();
    if at_limit == AtLimit::Oldest {
        // Chapter ids grow as Suwayomi learns of chapters: a lower one was downloaded earlier.
        let mut spare: Vec<i64> = ours.iter().filter(|c| c.is_read && !c.is_bookmarked).map(|c| c.id).collect();
        spare.sort_unstable();
        delete = spare.into_iter().take(wanted.len() - room).collect();
    }
    let fits = room + delete.len();
    let held = (fits < wanted.len()).then(|| format!("The limit of {limit} chapters downloaded by Mangarove is reached."));
    Plan { download: wanted[..fits].to_vec(), delete, held }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disk {
    pub total: u64,
    pub free: u64,
}

impl Disk {
    pub fn is_nearly_full(&self) -> bool {
        self.free < LEAST_FREE || self.free.saturating_mul(20) < self.total
    }
}

/// Size and free space of the disk that holds `dir`, from `df`.
pub fn disk(dir: &Path) -> Option<Disk> {
    let out = std::process::Command::new("df").args(["-P", "-B1"]).arg(dir).output().ok()?;
    parse_df(&String::from_utf8_lossy(&out.stdout))
}

fn parse_df(text: &str) -> Option<Disk> {
    let fields: Vec<&str> = text.lines().nth(1)?.split_whitespace().collect();
    Some(Disk { total: fields.get(1)?.parse().ok()?, free: fields.get(3)?.parse().ok()? })
}

/// Space used per title folder of Suwayomi's downloads (`mangas/<source>/<title>`), largest first.
pub fn per_title(dir: &Path) -> Vec<(String, u64)> {
    let root = dir.join("mangas");
    let root = if root.is_dir() { root } else { dir.to_path_buf() };
    let mut sizes: Vec<(String, u64)> = Vec::new();
    for source in std::fs::read_dir(&root).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
        for title in std::fs::read_dir(source.path()).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
            let name = title.file_name().to_string_lossy().into_owned();
            let used = used(&title.path());
            match sizes.iter_mut().find(|(known, _)| *known == name) {
                Some((_, total)) => *total += used,
                None => sizes.push((name, used)),
            }
        }
    }
    sizes.sort_by(|a, b| b.1.cmp(&a.1));
    sizes
}

fn used(path: &Path) -> u64 {
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => used(&entry.path()),
            Ok(kind) if kind.is_file() => entry.metadata().map_or(0, |m| m.len()),
            _ => 0,
        })
        .sum()
}

/// A folder name compared with a title: Suwayomi leaves out characters that files cannot have.
pub fn same_name(folder: &str, title: &str) -> bool {
    let plain = |text: &str| text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    !plain(title).is_empty() && plain(folder) == plain(title)
}

pub fn size(bytes: u64) -> String {
    match bytes {
        b if b < 1 << 20 => format!("{} KB", b.div_ceil(1 << 10)),
        b if b < 1 << 30 => format!("{} MB", b >> 20),
        b if b < 1 << 40 => format!("{:.1} GB", b as f64 / f64::from(1u32 << 30)),
        b => format!("{:.1} TB", b as f64 / (1u64 << 40) as f64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::Titled;

    fn stored(id: i64, is_read: bool, is_bookmarked: bool) -> Stored {
        Stored { id, is_read, is_bookmarked, manga: Titled { id: 1, title: String::new() } }
    }

    #[test]
    fn under_the_limit_everything_downloads() {
        let ours = [stored(1, true, false)];
        let refs: Vec<&Stored> = ours.iter().collect();
        assert_eq!(plan(&[5, 6], &refs, 3, AtLimit::Stop, None), Plan { download: vec![5, 6], ..Plan::default() });
        assert_eq!(plan(&[5, 6], &refs, 0, AtLimit::Stop, None).download, [5, 6]);
    }

    #[test]
    fn at_the_limit_it_stops_and_says_so() {
        let ours = [stored(1, true, false), stored(2, false, false)];
        let refs: Vec<&Stored> = ours.iter().collect();
        let plan = plan(&[5, 6], &refs, 3, AtLimit::Stop, None);
        assert_eq!((plan.download, plan.delete), (vec![5], vec![]));
        assert!(plan.held.unwrap().contains("limit of 3"));
    }

    #[test]
    fn or_removes_the_oldest_read_but_never_bookmarks_or_unread() {
        let ours = [stored(9, true, false), stored(3, true, true), stored(4, false, false), stored(7, true, false)];
        let refs: Vec<&Stored> = ours.iter().collect();
        let made = plan(&[20, 21, 22], &refs, 4, AtLimit::Oldest, None);
        // Two read ones can go, the bookmark and the unread one stay: one of three cannot come.
        assert_eq!((made.download.clone(), made.delete.clone()), (vec![20, 21], vec![7, 9]));
        assert!(made.held.is_some());
        let made = plan(&[20], &refs, 4, AtLimit::Oldest, None);
        assert_eq!((made.download, made.delete, made.held), (vec![20], vec![7], None));
    }

    #[test]
    fn a_nearly_full_disk_stops_whatever_the_limit() {
        let full = Disk { total: 1 << 40, free: 1 << 30 };
        let made = plan(&[1], &[], 0, AtLimit::Oldest, Some(&full));
        assert!(made.download.is_empty() && made.held.unwrap().contains("nearly full"));
        let small = Disk { total: 20 << 30, free: 3 << 30 };
        assert!(!small.is_nearly_full());
        assert!(Disk { total: 100 << 30, free: 3 << 30 }.is_nearly_full());
    }

    #[test]
    fn measures_each_title_folder() {
        let dir = std::env::temp_dir().join(format!("mangarove-space-{}", std::process::id()));
        let chapter = dir.join("mangas/Source (EN)/A Title/Chapter 1");
        std::fs::create_dir_all(&chapter).unwrap();
        std::fs::write(chapter.join("001.jpg"), vec![0u8; 3000]).unwrap();
        std::fs::write(dir.join("mangas/Source (EN)/A Title/Chapter 2.cbz"), vec![0u8; 1000]).unwrap();
        std::fs::create_dir_all(dir.join("mangas/Other (EN)/Small")).unwrap();
        assert_eq!(per_title(&dir), [("A Title".to_string(), 4000), ("Small".to_string(), 0)]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn reads_df_and_compares_folder_names() {
        let text = "Filesystem 1-blocks Used Available Capacity Mounted on\nData/x 1000000 400000 600000 40% /data\n";
        assert_eq!(parse_df(text), Some(Disk { total: 1_000_000, free: 600_000 }));
        assert_eq!(parse_df("nothing"), None);
        assert!(same_name("Fish  Chips Deluxe Edition", "Fish & Chips <Deluxe> \"Edition\""));
        assert!(!same_name("Other", "Fish"));
        assert_eq!(size(3 << 30), "3.0 GB");
        assert_eq!(size(1_439_062_556_672), "1.3 TB");
    }
}
