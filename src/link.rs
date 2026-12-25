//! **The links this port runs at, and the refusal of any other.**
//!
//! The link itself is `ethernet_link_state`'s: the controller's `mac_configuration` and `start` and
//! the physical layer device's `apply_speed` take its [`Up`], and
//! `ethernet_physical_layer_device::read_link` reports its `Link`.
//! The MAC runs at 10, 100 or 1000 Mbit/s, at half or full duplex, and at nothing else, so each of
//! them refuses any other [`Up`] with [`UnsupportedLinkError`] before it touches the hardware.

use ethernet_link_state::{Duplex, MegabitsPerSecond, Up};

/// **A link this port cannot run at**: a speed other than 10, 100 or 1000 Mbit/s, an unknown speed,
/// or an unknown duplex. It carries the link that was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedLinkError {
    link: Up,
}

impl UnsupportedLinkError {
    /// The link that was refused.
    pub const fn into_inner(self) -> Up {
        self.link
    }
}

impl core::fmt::Display for UnsupportedLinkError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(
            "the port runs only at 10, 100 or 1000 Mbit/s with a known duplex; the link is ",
        )?;
        match self.link.speed() {
            Some(speed) => write!(f, "{} Mbit/s", speed.get())?,
            None => f.write_str("at an unknown speed")?,
        }
        match self.link.duplex() {
            Some(Duplex::Full) => f.write_str(", full duplex"),
            Some(Duplex::Half) => f.write_str(", half duplex"),
            _ => f.write_str(", duplex unknown"),
        }
    }
}

impl core::error::Error for UnsupportedLinkError {}

/// The three speeds the MAC selects with its port and speed bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LinkSpeed {
    /// 10 Mbit/s.
    Ten,
    /// 100 Mbit/s.
    Hundred,
    /// 1000 Mbit/s.
    Thousand,
}

impl LinkSpeed {
    /// Megabits per second.
    pub(crate) const fn megabits_per_second(self) -> u32 {
        match self {
            LinkSpeed::Ten => 10,
            LinkSpeed::Hundred => 100,
            LinkSpeed::Thousand => 1000,
        }
    }
}

/// A link the MAC can run at: one of its three speeds, and a known duplex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MacLink {
    /// The speed negotiated.
    pub(crate) speed: LinkSpeed,
    /// Full duplex when true.
    pub(crate) full_duplex: bool,
}

impl MacLink {
    /// The MAC's reading of `link`, or [`UnsupportedLinkError`] for one it cannot run at.
    pub(crate) const fn from_up(link: Up) -> Result<MacLink, UnsupportedLinkError> {
        let speed = match link.speed() {
            Some(s) if s.get() == 10 => LinkSpeed::Ten,
            Some(s) if s.get() == 100 => LinkSpeed::Hundred,
            Some(s) if s.get() == 1000 => LinkSpeed::Thousand,
            _ => return Err(UnsupportedLinkError { link }),
        };
        let full_duplex = match link.duplex() {
            Some(Duplex::Full) => true,
            Some(Duplex::Half) => false,
            _ => return Err(UnsupportedLinkError { link }),
        };
        Ok(MacLink { speed, full_duplex })
    }

    /// The shared crate's [`Up`] for this link, with both its speed and its duplex known.
    pub(crate) const fn up(self) -> Up {
        Up::new(
            Some(MegabitsPerSecond::new(self.speed.megabits_per_second())),
            Some(if self.full_duplex {
                Duplex::Full
            } else {
                Duplex::Half
            }),
        )
    }
}
