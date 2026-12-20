//! Disk space of a file system (ADR 0027): the available space as `df`
//! gives it, the space reserved for the system, the used percentage counted
//! as `df` does, and the thresholds of low space.

/// One GB as the program shows sizes (1024³ bytes; units decided in 0.9.5).
pub const GB: u64 = 1024 * 1024 * 1024;

/// Warning under this share of the disk (or [`WARN_ABS`], whichever is smaller).
pub const WARN_SHARE: f64 = 0.10;
pub const WARN_ABS: u64 = 25 * GB;
/// Critical under this share of the disk (or [`CRIT_ABS`]), and always at 0.
pub const CRIT_SHARE: f64 = 0.05;
pub const CRIT_ABS: u64 = 10 * GB;

/// Disk space of a file system, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    /// Available to an ordinary user (`f_bavail`), the number of `df`.
    pub avail: u64,
    /// Free including the space reserved for the system (`f_bfree`).
    pub free: u64,
    /// Size of the file system (`f_blocks`).
    pub total: u64,
}

/// How low the available space is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpaceLevel {
    Ok,
    Low,
    Critical,
}

impl Space {
    /// From the counters of `statvfs` (blocks of `frsize` bytes).
    pub fn from_statvfs(blocks: u64, bfree: u64, bavail: u64, frsize: u64) -> Self {
        Space {
            avail: bavail.saturating_mul(frsize),
            free: bfree.saturating_mul(frsize),
            total: blocks.saturating_mul(frsize),
        }
    }

    /// Free space only the system administrator can use (never below 0:
    /// some servers report more available than free).
    pub fn reserved(&self) -> u64 {
        self.free.saturating_sub(self.avail)
    }

    /// Used space (`df`'s "Used": all blocks that are not free).
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }

    /// The disk as `df` counts the percentage: used + available.
    pub fn size(&self) -> u64 {
        self.used().saturating_add(self.avail)
    }

    /// Used percentage as `df` shows it: used / (used + available), rounded up.
    pub fn percent_used(&self) -> u64 {
        let size = self.size() as u128;
        if size == 0 {
            return 0;
        }
        (self.used() as u128 * 100).div_ceil(size) as u64
    }

    /// The level of the available space: under the smaller of a share of the
    /// disk and an amount; 0 available is always critical. A file system
    /// that reports nothing (size 0) is not known: `Ok`.
    pub fn level(&self) -> SpaceLevel {
        if self.total == 0 {
            return SpaceLevel::Ok;
        }
        if self.avail == 0 {
            return SpaceLevel::Critical;
        }
        let size = self.size() as f64;
        let under = |share: f64, abs: u64| (self.avail as f64) < (size * share).min(abs as f64);
        if under(CRIT_SHARE, CRIT_ABS) {
            SpaceLevel::Critical
        } else if under(WARN_SHARE, WARN_ABS) {
            SpaceLevel::Low
        } else {
            SpaceLevel::Ok
        }
    }

    /// How much is missing for `need` bytes (`None` = it fits). The reserve
    /// does not count: an ordinary user cannot write there.
    pub fn shortfall(&self, need: u64) -> Option<u64> {
        need.checked_sub(self.avail).filter(|&m| m > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: u64 = 4096;

    /// The owner's ext4 disk after space was freed (measured with statvfs):
    /// f_blocks 479374962, f_bfree 40724412, f_bavail 16355056, blocks of 4096 B.
    fn after_freeing() -> Space {
        Space::from_statvfs(479_374_962, 40_724_412, 16_355_056, BLOCK)
    }

    /// The same disk full, as `df` showed it: 0 available, 100 % used. This
    /// triple is constructed, not measured: only the reserve (24365260 blocks,
    /// from tune2fs) was left free.
    fn full() -> Space {
        Space::from_statvfs(479_374_962, 24_365_260, 0, BLOCK)
    }

    #[test]
    fn available_space_is_f_bavail_and_the_reserve_is_the_rest_of_f_bfree() {
        let s = after_freeing();
        assert_eq!(s.avail, 16_355_056 * BLOCK);
        assert_eq!(s.avail, 66_990_309_376, "67.0 GB in 10^9, as the owner counted");
        assert_eq!(s.free, 40_724_412 * BLOCK);
        assert_eq!(s.reserved(), (40_724_412 - 16_355_056) * BLOCK);
        assert_eq!(s.reserved(), 99_816_882_176, "the 99.8 GB of the reserve");
        assert_eq!(s.total, 479_374_962 * BLOCK);
        assert_eq!(s.used(), (479_374_962 - 40_724_412) * BLOCK, "df's Used leaves out all free blocks");
        assert_eq!(s.size(), s.used() + s.avail);
        let f = full();
        assert_eq!(f.avail, 0);
        assert_eq!(f.reserved(), 24_365_260 * BLOCK);
    }

    #[test]
    fn the_used_percentage_is_counted_as_df_does() {
        // df: Used / (Used + Avail), rounded up: 438650550 / 455005606 = 96.41 % → 97 %.
        assert_eq!(after_freeing().percent_used(), 97);
        assert_eq!(full().percent_used(), 100, "df said 100 % with 99.8 GB free for root");
        let empty = Space { avail: 0, free: 0, total: 0 };
        assert_eq!(empty.percent_used(), 0);
        // A tiny used part still shows 1 %, as in df.
        let almost_empty = Space::from_statvfs(1_000_000, 999_999, 999_999, BLOCK);
        assert_eq!(almost_empty.percent_used(), 1);
    }

    #[test]
    fn thresholds_are_the_smaller_of_a_share_and_an_amount() {
        // The owner's disk: 10 % of 1.7 TB is far above 25 GB, so 25 GB counts.
        assert_eq!(after_freeing().level(), SpaceLevel::Ok, "62.4 GB available");
        assert_eq!(full().level(), SpaceLevel::Critical, "0 available is always critical");
        let big = |avail_gb: u64| Space { avail: avail_gb * GB, free: avail_gb * GB, total: 2000 * GB };
        assert_eq!(big(50).level(), SpaceLevel::Ok, "2.5 % of a 2 TB disk is still 50 GB");
        assert_eq!(big(25).level(), SpaceLevel::Ok);
        assert_eq!(big(24).level(), SpaceLevel::Low);
        assert_eq!(big(10).level(), SpaceLevel::Low);
        assert_eq!(big(9).level(), SpaceLevel::Critical);
        // A 32 GB USB stick: the shares are smaller than the amounts.
        let stick = |avail_mb: u64| Space { avail: avail_mb << 20, free: avail_mb << 20, total: 32 * GB };
        assert_eq!(stick(3400).level(), SpaceLevel::Ok, "over 10 % (3.2 GB)");
        assert_eq!(stick(3000).level(), SpaceLevel::Low);
        assert_eq!(stick(1700).level(), SpaceLevel::Low);
        assert_eq!(stick(1500).level(), SpaceLevel::Critical, "under 5 % (1.6 GB)");
        // The share is of used + available, as df counts: the reserve is left out.
        let reserve = Space { avail: 9 * GB, free: 14 * GB, total: 100 * GB };
        assert_eq!(reserve.size(), 95 * GB);
        assert_eq!(reserve.level(), SpaceLevel::Low, "9 GB of 95 GB is 9.5 %");
        let one_byte = Space { avail: 1, free: 1, total: 100 };
        assert_eq!(one_byte.level(), SpaceLevel::Critical);
        assert_eq!(Space { avail: 0, free: 0, total: 0 }.level(), SpaceLevel::Ok, "a server that reports nothing: not known");
    }

    #[test]
    fn a_reserve_is_never_negative_and_a_shortfall_is_what_is_missing() {
        // Some servers report more available than free.
        assert_eq!(Space { avail: 10, free: 5, total: 100 }.reserved(), 0);
        let s = after_freeing();
        assert_eq!(s.shortfall(s.avail), None, "exactly fits");
        assert_eq!(s.shortfall(s.avail + 1), Some(1));
        assert_eq!(full().shortfall(1), Some(1), "the reserve does not count");
        assert_eq!(full().shortfall(0), None);
    }
}
