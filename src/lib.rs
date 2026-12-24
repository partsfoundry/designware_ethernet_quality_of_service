#![cfg_attr(not(test), no_std)]
#![deny(unsafe_code)]
#![doc = include_str!("../README.md")]
//! ## Sources
//!
//! The crate is everything the driver's two halves compute and nothing either touches. A kernel
//! half brings the
//! controller and its physical layer device up, measures direct memory access (DMA) coherence
//! and starts the DMA; a network-stack half fills descriptors and moves the tail pointers. Adapted
//! from OpenBSD's `dwqe` (`sys/dev/ic/dwqe.c`, `dwqereg.h`, `sys/dev/fdt/if_dwqe_fdt.c`, whose
//! JH7110 path reads `starfive,tx-use-rgmii-clk`) and `ytphy` (`sys/dev/mii/ytphy.c`). FreeBSD's and
//! NetBSD's `eqos` and `mcommphy` give the names OpenBSD lacks, such as the receive clock enable
//! bit. Most facts no BSD driver names come from vendor manuals, as each constant says: the
//! `STM32H7` reference manual (RM0433) for the controller, Motorcomm's `YT8531` datasheet for the
//! part. The sleep bit and two clock range dividers have no source of either kind, and each says
//! so.

//! The Internet Systems Consortium (ISC) license requires this notice:
//!
//! ```text
//! SPDX-License-Identifier: ISC
//!
//! Copyright (c) 2008, 2019 Mark Kettenis <kettenis@openbsd.org>
//! Copyright (c) 2017, 2022 Patrick Wildt <patrick@blueri.se>
//! Copyright (c) 2001 Theo de Raadt
//! Copyright (c) 2023 Mark Kettenis <kettenis@openbsd.org>
//!
//! Permission to use, copy, modify, and distribute this software for any
//! purpose with or without fee is hereby granted, provided that the above
//! copyright notice and this permission notice appear in all copies.
//!
//! THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
//! WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
//! MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
//! ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
//! WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
//! ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
//! OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
//! ```

#[cfg(test)]
extern crate std;

pub mod bring_up;
pub mod cache_coherence;
pub mod link;
#[doc(alias = "mdio")]
pub mod management_data_io;
pub mod motorcomm_physical_layer_device;
pub mod network_interface_controller;
pub mod registers;
#[cfg(test)]
mod simulator;

/// Offsets inside the DMA region, which the kernel half allocates contiguous: `e1000e`'s layout,
/// because the two network interface controllers' data planes have the same shape.
pub mod layout;

#[cfg(test)]
mod tests;

mod data_plane;
mod descriptor;
mod hardware;

pub use data_plane::{
    DataPlane, DirectMemoryAccessRegion, SizedDirectMemoryAccessRegion, StartError, StopError,
    Tails, TransmitError,
};
use descriptor::*;
pub use descriptor::{
    BUFFER_BYTES, DESCRIPTOR_BYTES, MAXIMUM_FRAME_BYTES, RECEIVE_ENTRIES, TRANSMIT_ENTRIES,
};
pub use hardware::Hardware;
pub use network_interface_controller::{
    StationMacAddress, StationMacAddressError, StationMacAddressErrorKind,
};

#[cfg(kani)]
mod proofs;
