//! An open folder in the Dosyalar panel: its listing, read one directory at
//! a time when the student expands it, in the background.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use kodevi_editor::search::fold;

/// A directory never lists more than this many entries, so a huge folder
/// (a downloads folder, a whole drive) cannot freeze the panel.
pub const MAX_ENTRIES: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
}

/// A directory's entries, and whether some were left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub cut: bool,
}

#[derive(Debug, Clone)]
pub struct Tree {
    pub root: PathBuf,
    pub expanded: HashSet<PathBuf>,
    pub listings: HashMap<PathBuf, Listing>,
}

/// A row of the tree as drawn, and how deep it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row<'a> {
    pub item: Item<'a>,
    pub depth: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item<'a> {
    Entry(&'a Entry),
    /// An expanded folder with nothing in it.
    Empty,
    /// The folder had more than [`MAX_ENTRIES`] entries.
    Cut,
}

impl Tree {
    pub fn new(root: PathBuf) -> Self {
        let mut expanded = HashSet::new();
        expanded.insert(root.clone());
        Self {
            root,
            expanded,
            listings: HashMap::new(),
        }
    }

    /// The folder's name for the panel header.
    pub fn name(&self) -> String {
        // Split by hand: a Windows path read on another system (snapshots)
        // still shows only its last part.
        let full = self.root.to_string_lossy();
        let trimmed = full.trim_end_matches(['\\', '/']);
        match trimmed.rsplit(['\\', '/']).next() {
            Some(name) if !name.is_empty() => name.to_string(),
            _ => full.into_owned(),
        }
    }

    /// The visible rows: the root's entries, and inside every expanded
    /// folder its entries, one level deeper.
    pub fn rows(&self) -> Vec<Row<'_>> {
        let mut rows = Vec::new();
        self.push_rows(&self.root, 0, &mut rows);
        rows
    }

    fn push_rows<'a>(&'a self, dir: &Path, depth: usize, rows: &mut Vec<Row<'a>>) {
        let Some(listing) = self.listings.get(dir) else {
            return;
        };
        if listing.entries.is_empty() {
            rows.push(Row {
                item: Item::Empty,
                depth,
            });
        }
        for entry in &listing.entries {
            rows.push(Row {
                item: Item::Entry(entry),
                depth,
            });
            if entry.is_dir && self.expanded.contains(&entry.path) {
                self.push_rows(&entry.path, depth + 1, rows);
            }
        }
        if listing.cut {
            rows.push(Row {
                item: Item::Cut,
                depth,
            });
        }
    }

    /// Folders that are expanded and must be listed (again).
    pub fn to_list(&self) -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = self.expanded.iter().cloned().collect();
        dirs.sort();
        dirs
    }
}

/// Reads one directory: folders first, then files, each in Turkish
/// alphabetical order ignoring case. Hidden entries (names starting with a
/// dot) and Python's `__pycache__` are left out.
pub async fn list(dir: PathBuf) -> (PathBuf, Option<Listing>) {
    let Ok(read) = std::fs::read_dir(&dir) else {
        return (dir, None);
    };
    let mut entries = Vec::new();
    let mut cut = false;
    for item in read.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "__pycache__" {
            continue;
        }
        if entries.len() == MAX_ENTRIES {
            cut = true;
            break;
        }
        let is_dir = item.file_type().is_ok_and(|t| t.is_dir());
        entries.push(Entry {
            path: item.path(),
            name,
            is_dir,
        });
    }
    entries.sort_by_cached_key(|e| (!e.is_dir, sort_key(&e.name)));
    (dir, Some(Listing { entries, cut }))
}

/// Case-insensitive, with the Turkish letters after their Latin neighbours
/// (c ç, g ğ, ı i, o ö, s ş, u ü), as students expect.
fn sort_key(name: &str) -> Vec<u32> {
    name.chars()
        .map(|c| {
            let c = match c {
                'I' => 'ı',
                'İ' => 'i',
                other => fold_keep_dotless(other),
            };
            match c {
                'ç' => u32::from('c') * 2 + 1,
                'ğ' => u32::from('g') * 2 + 1,
                'ı' => u32::from('h') * 2 + 1,
                'ö' => u32::from('o') * 2 + 1,
                'ş' => u32::from('s') * 2 + 1,
                'ü' => u32::from('u') * 2 + 1,
                other => u32::from(other) * 2,
            }
        })
        .collect()
}

/// Lowercase, keeping ı apart from i (unlike search, where they match).
fn fold_keep_dotless(c: char) -> char {
    if c == 'ı' { c } else { fold(c) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_sorts_hides_and_caps() {
        let root = crate::recovery::tests::temp_root("agac");
        for dir in ["proje", "Ödevler", ".git", "__pycache__"] {
            std::fs::create_dir(root.join(dir)).unwrap();
        }
        for file in ["zar.py", "çiçek.py", "Ilık.py", "ana.py", ".gizli"] {
            std::fs::write(root.join(file), "").unwrap();
        }
        let (_, listing) = iced::futures::executor::block_on(list(root.clone()));
        let names: Vec<_> = listing
            .unwrap()
            .entries
            .iter()
            .map(|e| e.name.clone())
            .collect();
        assert_eq!(
            names,
            [
                "Ödevler",
                "proje",
                "ana.py",
                "çiçek.py",
                "Ilık.py",
                "zar.py"
            ]
        );

        let mut tree = Tree::new(root.clone());
        let (dir, listing) = iced::futures::executor::block_on(list(root.clone()));
        tree.listings.insert(dir, listing.unwrap());
        let proje = root.join("proje");
        std::fs::write(proje.join("oyun.py"), "").unwrap();
        tree.expanded.insert(proje.clone());
        let (dir, listing) = iced::futures::executor::block_on(list(proje.clone()));
        tree.listings.insert(dir, listing.unwrap());
        let name = |row: &Row| match row.item {
            Item::Entry(e) => (e.name.clone(), row.depth),
            other => (format!("{other:?}"), row.depth),
        };
        let rows: Vec<_> = tree.rows().iter().map(name).collect();
        assert_eq!(rows[1], ("proje".to_string(), 0));
        assert_eq!(rows[2], ("oyun.py".to_string(), 1));
        assert_eq!(rows.len(), 7);

        // An empty folder says so.
        let odev = root.join("Ödevler");
        tree.expanded.insert(odev.clone());
        let (dir, listing) = iced::futures::executor::block_on(list(odev));
        tree.listings.insert(dir, listing.unwrap());
        let rows: Vec<_> = tree.rows().iter().map(name).collect();
        assert_eq!(rows[1], ("Empty".to_string(), 1));

        let big = root.join("buyuk");
        std::fs::create_dir(&big).unwrap();
        for i in 0..MAX_ENTRIES + 5 {
            std::fs::write(big.join(format!("{i}.txt")), "").unwrap();
        }
        let (_, listing) = iced::futures::executor::block_on(list(big));
        let listing = listing.unwrap();
        assert_eq!(listing.entries.len(), MAX_ENTRIES);
        assert!(listing.cut);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_folder_name_is_the_last_part() {
        for (path, name) in [
            (r"D:\okul\python-odevleri", "python-odevleri"),
            ("/home/ogrenci/proje/", "proje"),
            (r"E:\", "E:"),
            ("/", "/"),
        ] {
            assert_eq!(Tree::new(PathBuf::from(path)).name(), name);
        }
    }
}
