//! What Elias is carrying, and what each thing means to the story.

use bevy::prelude::*;

use crate::objectives::Flag;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Item {
    Letter,
    Kite,
    Pie,
    Drawing,
    DollA,
    DollB,
    DollC,
    TapeA,
    TapeB,
    TapeC,
    Key,
    Locket,
    RootA,
    RootB,
    RootC,
    Secret,
}

impl Item {
    pub const ALL: [Self; 16] = [
        Self::Letter,
        Self::Kite,
        Self::Pie,
        Self::Drawing,
        Self::DollA,
        Self::DollB,
        Self::DollC,
        Self::TapeA,
        Self::TapeB,
        Self::TapeC,
        Self::Key,
        Self::Locket,
        Self::RootA,
        Self::RootB,
        Self::RootC,
        Self::Secret,
    ];

    pub fn bit(self) -> u32 {
        1 << (self as u8)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Letter => "LETTER",
            Self::Kite => "KITE",
            Self::Pie => "PIE",
            Self::Drawing => "DRAWING",
            Self::DollA | Self::DollB | Self::DollC => "CORN DOLL",
            Self::TapeA => "TAPE I",
            Self::TapeB => "TAPE II",
            Self::TapeC => "TAPE III",
            Self::Key => "KEY",
            Self::Locket => "LOCKET",
            Self::RootA => "ROOT I",
            Self::RootB => "ROOT II",
            Self::RootC => "ROOT III",
            Self::Secret => "DRAWING IV",
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            Self::Letter => "READ THE LETTER",
            Self::Kite => "TAKE THE KITE",
            Self::Pie => "TAKE THE PIE",
            Self::Drawing => "TAKE THE DRAWING",
            Self::DollA | Self::DollB | Self::DollC => "TAKE THE CORN DOLL",
            Self::TapeA | Self::TapeB | Self::TapeC => "PLAY THE TAPE",
            Self::Key => "TAKE THE STALL KEY",
            Self::Locket => "TAKE THE LOCKET",
            Self::RootA | Self::RootB | Self::RootC => "CUT THE ROOT",
            Self::Secret => "LOOK AT THE DRAWING",
        }
    }

    pub fn flag(self) -> Flag {
        match self {
            Self::Letter => Flag::Letter,
            Self::Kite => Flag::Kite,
            Self::Pie => Flag::Pie,
            Self::Drawing => Flag::Drawing,
            Self::DollA => Flag::DollA,
            Self::DollB => Flag::DollB,
            Self::DollC => Flag::DollC,
            Self::TapeA => Flag::TapeA,
            Self::TapeB => Flag::TapeB,
            Self::TapeC => Flag::TapeC,
            Self::Key => Flag::StallKey,
            Self::Locket => Flag::Locket,
            Self::RootA => Flag::RootA,
            Self::RootB => Flag::RootB,
            Self::RootC => Flag::RootC,
            Self::Secret => Flag::Secret,
        }
    }

    /// The line the HUD prints when it is taken.
    pub fn line(self) -> &'static str {
        match self {
            Self::Letter => "THE INK IS STILL WET. SOMEONE KNEW YOU WOULD COME.",
            Self::Kite => "A RED KITE. THE STRING IS CUT.",
            Self::Pie => "THE PIE IS STILL WARM. NOBODY HAS EATEN.",
            Self::Drawing => "THREE FIGURES IN CRAYON. YOU REMEMBER A FOURTH.",
            Self::DollA => "THE FIRST DOLL TURNS ITS HEAD AS YOU PICK IT UP.",
            Self::DollB => "THE SECOND DOLL IS FULL OF WET CORN SILK.",
            Self::DollC => "THE THIRD DOLL HAS YOUR FACE.",
            Self::TapeA => "ARTHUR: THE ROOTS ANSWER REPETITION, NOT LOVE.",
            Self::TapeB => "ARTHUR: MARGARET SAID IT WAS ALREADY HERE. I DID NOT LISTEN.",
            Self::TapeC => "MOTHER: ELI, IF HE ASKS YOU TO FORGET, DO NOT.",
            Self::Key => "A RUSTED STALL KEY. IT IS STILL WARM.",
            Self::Locket => "HER LOCKET. ONE FACE INSIDE HAS BEEN SCRATCHED OUT.",
            Self::RootA => "THE FIRST ROOT LETS GO. THE CEILING REMEMBERS LESS.",
            Self::RootB => "THE SECOND ROOT BLEEDS SOMETHING LIKE INK.",
            Self::RootC => "THE LAST ROOT. THE MEMORY HAS NOTHING LEFT TO HOLD.",
            Self::Secret => "FOUR FIGURES OUTSIDE THE BARN. THE FOURTH IS UNDER THE GROUND.",
        }
    }
}

#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inventory {
    pub bits: u32,
}

impl Inventory {
    pub fn has(self, item: Item) -> bool {
        self.bits & item.bit() != 0
    }

    pub fn add(&mut self, item: Item) {
        self.bits |= item.bit();
    }

    pub fn clear(&mut self) {
        self.bits = 0;
    }

    pub fn count(self) -> u32 {
        self.bits.count_ones()
    }

    /// A short bottom-left line. Four names, then "+N".
    pub fn summary(self) -> String {
        let names: Vec<&str> = Item::ALL
            .into_iter()
            .filter(|item| self.has(*item))
            .map(Item::name)
            .collect();
        if names.is_empty() {
            return "CARRYING NOTHING".into();
        }
        if names.len() <= 4 {
            format!("CARRYING {}", names.join(" + "))
        } else {
            format!("CARRYING {} +{}", names[..4].join(" + "), names.len() - 4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_bits_are_unique() {
        let mut all = 0;
        for item in Item::ALL {
            assert_eq!(all & item.bit(), 0, "duplicate bit for {item:?}");
            all |= item.bit();
        }
        assert_eq!(all.count_ones() as usize, Item::ALL.len());
    }

    #[test]
    fn adding_is_idempotent_and_counted() {
        let mut inv = Inventory::default();
        inv.add(Item::Key);
        inv.add(Item::Key);
        assert!(inv.has(Item::Key));
        assert_eq!(inv.count(), 1);
    }

    #[test]
    fn every_item_has_a_flag_a_name_and_a_line() {
        for item in Item::ALL {
            assert!(!item.name().is_empty());
            assert!(!item.line().is_empty());
            assert!(!item.prompt().is_empty());
            let _ = item.flag();
        }
    }

    #[test]
    fn summary_stays_short() {
        let mut inv = Inventory::default();
        for item in Item::ALL {
            inv.add(item);
        }
        let summary = inv.summary();
        assert!(summary.len() < 64, "{summary}");
        assert!(summary.ends_with("+12"), "{summary}");
    }
}
