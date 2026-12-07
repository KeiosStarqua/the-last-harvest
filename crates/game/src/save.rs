//! One small save: seed, chapter, flags, inventory, endings found.
//!
//! Native writes a file (or `HARVEST_SAVE`); the browser writes one
//! localStorage key. The format is deliberately trivial and versioned, so a
//! corrupt or older save is rejected instead of panicking.

/// The whole run, encoded as `TLH1;seed;chapter;flags;items;endings`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Save {
    pub seed: u64,
    pub chapter: u8,
    pub flags: u64,
    pub items: u32,
    pub endings: u8,
}

const VERSION: &str = "TLH1";

impl Save {
    pub fn encode(&self) -> String {
        format!(
            "{VERSION};{};{};{};{};{}",
            self.seed, self.chapter, self.flags, self.items, self.endings
        )
    }

    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.trim().split(';');
        if parts.next()? != VERSION {
            return None;
        }
        let save = Self {
            seed: parts.next()?.parse().ok()?,
            chapter: parts.next()?.parse().ok()?,
            flags: parts.next()?.parse().ok()?,
            items: parts.next()?.parse().ok()?,
            endings: parts.next()?.parse().ok()?,
        };
        // Skip unknown trailing fields, but a missing one is a bad save.
        (1..=7).contains(&save.chapter).then_some(save)
    }
}

#[cfg(target_arch = "wasm32")]
mod disk {
    const KEY: &str = "the-last-harvest.save";

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn read() -> Option<String> {
        storage()?.get_item(KEY).ok()?
    }

    pub fn write(text: &str) {
        if let Some(storage) = storage() {
            let _ = storage.set_item(KEY, text);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod disk {
    use std::path::PathBuf;

    fn path() -> PathBuf {
        if let Ok(path) = std::env::var("HARVEST_SAVE") {
            return path.into();
        }
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        home.join(".local/share/the-last-harvest/save.txt")
    }

    pub fn read() -> Option<String> {
        std::fs::read_to_string(path()).ok()
    }

    pub fn write(text: &str) {
        let path = path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(error) = std::fs::write(&path, text) {
            eprintln!("save failed: {error}");
        }
    }
}

pub fn load() -> Option<Save> {
    Save::decode(&disk::read()?)
}

pub fn store(save: &Save) {
    disk::write(&save.encode());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Save {
        Save {
            seed: 42,
            chapter: 4,
            flags: 0b1010_0000_0000_0000_0000_0001,
            items: 0b1001,
            endings: 0b101,
        }
    }

    #[test]
    fn round_trip_preserves_every_field() {
        let save = sample();
        let text = save.encode();
        assert_eq!(Save::decode(&text), Some(save));
        assert_eq!(Save::decode(&text).unwrap().encode(), text);
    }

    #[test]
    fn extreme_seeds_and_masks_survive() {
        for seed in [0, 1, u64::MAX] {
            let save = Save {
                seed,
                flags: u64::MAX,
                items: u32::MAX,
                endings: u8::MAX,
                ..sample()
            };
            assert_eq!(Save::decode(&save.encode()), Some(save));
        }
    }

    #[test]
    fn truncated_or_corrupt_text_is_rejected_without_panicking() {
        let text = sample().encode();
        for end in 0..text.len() {
            assert!(Save::decode(&text[..end]).is_none(), "accepted {end} bytes");
        }
        assert!(Save::decode("").is_none());
        assert!(Save::decode("TLH1;42;4;1;1").is_none());
        assert!(Save::decode("TLH2;42;4;1;1;0").is_none());
        assert!(Save::decode("TLH1;x;4;1;1;0").is_none());
    }

    #[test]
    fn chapters_outside_the_run_are_rejected() {
        let mut save = sample();
        for chapter in [0, 8, 99] {
            save.chapter = chapter;
            assert!(Save::decode(&save.encode()).is_none());
        }
    }
}
