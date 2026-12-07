//! Objectives and the flags they watch.
//!
//! Chapters are gated by a handful of things the player did, not by a timer.
//! Every flag is one bit in the save, so progress survives a reload exactly.

use bevy::prelude::*;

use crate::game::Chapter;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Flag {
    Letter,
    Photo,
    Knocks,
    Kite,
    Pie,
    Drawing,
    DollA,
    DollB,
    DollC,
    TapeA,
    TapeB,
    TapeC,
    StallKey,
    StallOpen,
    Stove,
    Locket,
    Hatch,
    RootA,
    RootB,
    RootC,
    Secret,
}

impl Flag {
    pub fn bit(self) -> u64 {
        1 << (self as u8)
    }
}

#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub bits: u64,
}

impl Progress {
    pub fn has(self, flag: Flag) -> bool {
        self.bits & flag.bit() != 0
    }

    pub fn set(&mut self, flag: Flag) {
        self.bits |= flag.bit();
    }

    pub fn clear(&mut self) {
        self.bits = 0;
    }
}

pub struct Step {
    pub flag: Flag,
    pub text: &'static str,
}

/// The visible objective list of a chapter, in order.
pub fn steps(chapter: Chapter) -> &'static [Step] {
    const ONE: &[Step] = &[
        Step {
            flag: Flag::Letter,
            text: "READ THE LETTER ON THE ROAD.",
        },
        Step {
            flag: Flag::Photo,
            text: "GO INSIDE. TURN OVER THE PHOTOGRAPH.",
        },
        Step {
            flag: Flag::Knocks,
            text: "THE BARN IS KNOCKING. GO TO THE BARN.",
        },
    ];
    const TWO: &[Step] = &[
        Step {
            flag: Flag::Kite,
            text: "FIND YOUR KITE IN THE YARD.",
        },
        Step {
            flag: Flag::Pie,
            text: "FIND THE PIE SHE LEFT OUT.",
        },
        Step {
            flag: Flag::Drawing,
            text: "FIND THE DRAWING IN YOUR ROOM.",
        },
    ];
    const THREE: &[Step] = &[
        Step {
            flag: Flag::DollA,
            text: "FIND THE CORN DOLLS. ONE STANDS NEAR THE PATH.",
        },
        Step {
            flag: Flag::DollB,
            text: "A SECOND DOLL IS DEEPER IN THE FIELD.",
        },
        Step {
            flag: Flag::DollC,
            text: "THE THIRD IS WHERE THE FIELD ENDS.",
        },
    ];
    const FOUR: &[Step] = &[
        Step {
            flag: Flag::TapeA,
            text: "PLAY ARTHUR'S FIRST TAPE.",
        },
        Step {
            flag: Flag::TapeB,
            text: "PLAY THE SECOND TAPE.",
        },
        Step {
            flag: Flag::TapeC,
            text: "PLAY THE TAPE WITH HER VOICE.",
        },
        Step {
            flag: Flag::StallKey,
            text: "FIND THE STALL KEY IN THE BARN.",
        },
        Step {
            flag: Flag::StallOpen,
            text: "UNLOCK THE STALL AND STEP INSIDE.",
        },
    ];
    const FIVE: &[Step] = &[
        Step {
            flag: Flag::Stove,
            text: "TOUCH THE COLD STOVE. REMEMBER THE NIGHT.",
        },
        Step {
            flag: Flag::Locket,
            text: "FIND HER LOCKET ON THE TABLE.",
        },
        Step {
            flag: Flag::Hatch,
            text: "OPEN THE CELLAR HATCH.",
        },
    ];
    const SIX: &[Step] = &[
        Step {
            flag: Flag::RootA,
            text: "CUT THE FIRST ROOT.",
        },
        Step {
            flag: Flag::RootB,
            text: "CUT THE SECOND ROOT.",
        },
        Step {
            flag: Flag::RootC,
            text: "CUT THE LAST ROOT.",
        },
    ];
    match chapter {
        Chapter::One => ONE,
        Chapter::Two => TWO,
        Chapter::Three => THREE,
        Chapter::Four => FOUR,
        Chapter::Five => FIVE,
        Chapter::Six => SIX,
        Chapter::Seven => &[],
    }
}

pub fn current(chapter: Chapter, progress: &Progress) -> Option<&'static str> {
    steps(chapter)
        .iter()
        .find(|step| !progress.has(step.flag))
        .map(|step| step.text)
}

pub fn complete(chapter: Chapter, progress: &Progress) -> bool {
    steps(chapter).iter().all(|step| progress.has(step.flag))
}

/// The line under the chapter header, including the Ch.7 choice.
pub fn objective_line(chapter: Chapter, progress: &Progress) -> &'static str {
    match chapter {
        Chapter::Seven => "CHOOSE WHICH MEMORY SURVIVES.",
        _ => current(chapter, progress).unwrap_or("THE WAY IS OPEN."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flag_is_one_distinct_bit_inside_a_u64() {
        let flags = [
            Flag::Letter,
            Flag::Photo,
            Flag::Knocks,
            Flag::Kite,
            Flag::Pie,
            Flag::Drawing,
            Flag::DollA,
            Flag::DollB,
            Flag::DollC,
            Flag::TapeA,
            Flag::TapeB,
            Flag::TapeC,
            Flag::StallKey,
            Flag::StallOpen,
            Flag::Stove,
            Flag::Locket,
            Flag::Hatch,
            Flag::RootA,
            Flag::RootB,
            Flag::RootC,
            Flag::Secret,
        ];
        assert!(flags.len() <= 64);
        let mut all = 0;
        for flag in flags {
            assert_eq!(all & flag.bit(), 0, "duplicate bit for {flag:?}");
            all |= flag.bit();
        }
        assert_eq!(all.count_ones() as usize, flags.len());
    }

    #[test]
    fn flags_toggle_without_touching_neighbours() {
        let mut p = Progress::default();
        p.set(Flag::Photo);
        assert!(p.has(Flag::Photo));
        assert!(!p.has(Flag::Letter) && !p.has(Flag::Knocks));
        p.set(Flag::Secret);
        assert!(p.has(Flag::Photo) && p.has(Flag::Secret));
    }

    #[test]
    fn a_chapter_completes_only_when_every_step_is_done() {
        for chapter in Chapter::ALL {
            let mut p = Progress::default();
            let steps = steps(chapter);
            for (i, step) in steps.iter().enumerate() {
                assert_eq!(
                    complete(chapter, &p),
                    steps.is_empty(),
                    "{chapter:?} completed early"
                );
                p.set(step.flag);
                if i + 1 < steps.len() {
                    assert!(!complete(chapter, &p), "{chapter:?} completed on step {i}");
                }
            }
            assert!(complete(chapter, &p), "{chapter:?} never completes");
            assert!(current(chapter, &p).is_none());
        }
    }

    #[test]
    fn chapter_seven_has_no_steps_so_the_altars_are_the_only_way_out() {
        let p = Progress::default();
        assert!(steps(Chapter::Seven).is_empty());
        assert!(complete(Chapter::Seven, &p));
        assert_eq!(
            objective_line(Chapter::Seven, &p),
            "CHOOSE WHICH MEMORY SURVIVES."
        );
    }

    #[test]
    fn a_fresh_run_has_an_open_chapter_one_objective() {
        let p = Progress::default();
        assert_eq!(current(Chapter::One, &p), Some(steps(Chapter::One)[0].text));
    }
}
