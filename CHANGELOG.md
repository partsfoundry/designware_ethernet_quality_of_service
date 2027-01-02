# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## 0.1.0-pre.9

- Breaking: `memory_address_kinds` and `ethernet_link_state` move from commit pins to the release tag
  `v0.1.0-pre.1`. A caller that pins either by `rev` must name the same `tag`, because Cargo reads
  the two as different sources and the types do not match.
- Breaking: `ethernet_physical_layer_device` has no release tag and moves to commit
  `11ede980509bc0f3c9327f87ef9edb7386b5bf76`, which pins `ethernet_link_state` by the same tag. A
  caller that names that crate, for example to call `read_link` with `management_data_io::Bus`, must
  pin the same commit, or the two `ManagementDataIo` traits do not match.
- `DataPlane::start`, `stop` and `Drop` also count a direct memory access (DMA) channel as stopped
  when its process state field in DMA debug status register 0 reads zero, not only when the channel
  status register raises its process-stopped bits. Idle channels on a JH7110 appear not to raise
  those bits.

## 0.1.0-pre.8

- Breaking: `link::UnsupportedLink` is now `link::UnsupportedLinkError`, and its method `link` is
  now `into_inner`. An error type's name in this crate ends in `Error`, and `into_inner` is what the
  crate's other errors call the method that hands a value back. The variant
  `ApplySpeedError::UnsupportedLink` keeps its name.
- Breaking: `UnsupportedLinkError` and `ApplySpeedError` are no longer `Copy`, because each can hold
  a refused link.
- `ApplySpeedError` leaves the refused link or the management data input/output (MDIO) error out of
  its own message and returns it from `source`, under the library's error convention (decision
  0329, rule 3).

## 0.1.0-pre.7

- Breaking: the crate's own clause 22 `ManagementDataIo` trait, `physical_layer_device_id`,
  `is_link_up` and `restart_autonegotiation` leave `management_data_io`, and so do its
  crate-private clause 22 constants. `management_data_io::Bus` implements
  `ethernet_physical_layer_device::ManagementDataIo`, whose register types, constants and helpers
  replace them.
- Breaking: `motorcomm_physical_layer_device::read_link` leaves this crate. Call
  `ethernet_physical_layer_device::read_link`, which takes any implementation of that crate's
  `ManagementDataIo`; `management_data_io::Bus` implements it. It takes a
  `PhysicalLayerDeviceBusAddress`, not a `u8`. An up link can lack its duplex (a device with
  only 1000BASE-X abilities) or its speed (a reserved forced speed), which the removed function
  never reported.
- The license no longer carries the BSD-2-Clause term: the text it covered left with the decode.
- Breaking: `motorcomm_physical_layer_device::read_extended`, `write_extended`, `configure` and
  `apply_speed` take `&mut impl ethernet_physical_layer_device::ManagementDataIo<Error =
  management_data_io::Error>` instead of the crate's own trait, and `management_data_io::Bus`
  implements the shared trait; their `u8` bus address and return types are unchanged. A timeout
  names the address after the mask.
- The bring-up's autonegotiation restart is
  `ethernet_physical_layer_device::restart_autonegotiation`, which clears the basic mode control
  register's power-down and isolation bits (bits 11 and 10) where the crate's own left them as
  found.

## 0.1.0-pre.6

- Breaking: the link is `ethernet_link_state`'s, the vocabulary every Ethernet driver shares, so a
  network stack reads this port's link the way it reads any other's. The crate's own `link::Link`
  and `link::LinkSpeed` leave its interface.
  - `network_interface_controller::mac_configuration` and `start` take an
    `ethernet_link_state::Up`. Each refuses a link the media access control (MAC) has no setting
    for (a speed other than 10, 100 or 1000 Mbit/s, an unknown speed, or an unknown duplex) with
    the new `link::UnsupportedLink`, which carries the refused link. `start` refuses before it
    writes anything.
  - `motorcomm_physical_layer_device::apply_speed` takes an `Up` too, and returns the new
    `ApplySpeedError`: `UnsupportedLink` before any management data input/output (MDIO)
    transaction, or `ManagementDataIo`.
  - `motorcomm_physical_layer_device::read_link` returns an `ethernet_link_state::Link`:
    `Link::Down` where it returned `None`, and an up link always carries its speed and duplex.
  - `bring_up::Account::link` and `bring_up::BroughtUp::link` are `Option<Up>`.

## 0.1.0-pre.5

- Breaking: a count of bytes puts a quantity word before `_bytes`. The crate-private
  `queue_bytes`, `receive_queue_bytes` and `transmit_queue_bytes` are now `queue_size_bytes`,
  `receive_queue_size_bytes` and `transmit_queue_size_bytes` (a queue's size is a fixed dimension
  of the hardware), and the proof's `region_bytes` is `region_size_bytes`. No value changed.

## 0.1.0-pre.4

- Breaking: two names say what they are. `layout::RegionLayout` is now
  `layout::DirectMemoryAccessRegionLayout`, and `unsafe trait DirectMemoryAccessRegionBytes` is now
  `SizedDirectMemoryAccessRegion`. Its `REGION_BYTES` keeps its name. Nothing else changed.

## 0.1.0-pre.3

- The crate cites BSD drivers or vendor manuals for its values, with no other kernel as the
  model. The media access control (MAC) loopback bit cites the `STM32H7` reference manual
  (RM0433), the receive buffer size field NetBSD's and FreeBSD's register headers, the
  `YT8531`'s identifier its datasheet, and the receive clock enable bit NetBSD's `mcommphy.c`.
  No value changed. The sleep bit and the clock
  range dividers for codes 6 and 7 have no BSD or manual source and say so. The crate-private
  sleep bit takes the name `SLEEP_CONTROL_1_SLEEP_MODE_ENABLE`.
- The caller chooses the ring sizes. `DataPlane` takes two const parameters,
  `RECEIVE_RING_ENTRIES` and `TRANSMIT_RING_ENTRIES`, defaulting to `RECEIVE_ENTRIES` (64) and
  `TRANSMIT_ENTRIES` (16), so `DataPlane<R, C>` and `DataPlane::new` have the default rings.
  `DataPlane::with_ring_entries`, `network_interface_controller::configure_with_ring_entries` and
  `bring_up::bring_up_with_motorcomm_yt8531_and_ring_entries` take other sizes, and
  `layout::RegionLayout` gives the region's size and offsets for them. Each ring holds from 2 to
  `layout::MAXIMUM_RING_ENTRIES` (256) descriptors in its own page; only the buffers grow. A size
  out of that range does not compile. Those three take a region, or a bring-up port, that also
  implements the new `unsafe trait DirectMemoryAccessRegionBytes`. Its `REGION_BYTES` states how
  much memory the region holds. A layout larger than that does not compile, so a region sized for
  the default rings is never handed larger ones. It is a trait of its own because an associated
  constant on `DirectMemoryAccessRegion` would end `dyn DirectMemoryAccessRegion`.
- Breaking: `StationMacAddress::new` and `network_interface_controller::station_mac_address` return
  a `Result`. Its `StationMacAddressError` says through `kind()` which cause refused the octets
  (all zeros, all ones, multicast), and `into_inner` hands them back. Before, each returned `None`
  for all three, and under the library's error convention (decision 0329) an `Option` answers only
  an absence with one cause.
- Breaking: the error variants with named fields are `#[non_exhaustive]`, so a later field breaks
  nobody: `bring_up::Error::Silent` and `UnknownPhysicalLayerDevice`,
  `network_interface_controller::Error::RegionOutOfReach` and `management_data_io::Error::Timeout`.
  `bring_up::Error::NotCoherent` names its verdict in a `verdict` field, since a tuple variant
  holds only a wrapped error (decision 0329, rules 4 and 5). The bring-up's `# Errors` section
  lists each variant it returns.
- `bring_up::Error`, `network_interface_controller::Error`, `management_data_io::Error`,
  `TransmitError` and `StartError` implement `Display` and `core::error::Error`, under the library's
  error convention (decision 0329). `bring_up::Error` returns the management data input/output
  (MDIO) or controller error it wraps from `source`, and leaves it out of its own message.
- Breaking: the crate takes the name `designware_ethernet_quality_of_service`, because it drives the
  Synopsys DesignWare Ethernet QoS controller (4.x and 5.x) only, and not the gigabit media access controller (GMAC) or the 10-gigabit media access controller. The
  repository moves to `partsfoundry/designware_ethernet_quality_of_service`. No release carried
  the old name to a registry.
- Breaking: names match `e1000e`'s, ruled by the architect. `DataPlane::registers` lends the
  register page. `DirectMemoryAccessRegion::direct_memory_access_bus_address` returns
  `memory_address_kinds::VirtualDeviceAddress` rather than a bare `u64` (the crate's first
  dependency, pinned at a landed commit). `link::Speed` is `link::LinkSpeed`, and its variants
  `Ten`, `Hundred` and `Thousand` are `TenMegabitsPerSecond`, `HundredMegabitsPerSecond` and
  `OneGigabitPerSecond`.
- `DataPlane::stop` consumes the data plane. It returns the region and the registers when both
  channels stop, and otherwise `StopError`, holding the registers alone. The region is leaked with
  `core::mem::forget` then, never released under a device that may still write it. `StopError`
  implements `Display` and `core::error::Error` for any registers type, and `into_inner` gives
  them back. The data plane's documentation has a "Dropping and leaking" section.
- Breaking: `DirectMemoryAccessRegion` is an `unsafe trait` whose implementer reports the bus
  address the device sees the region at (`direct_memory_access_bus_address`). Its `# Safety`
  section lists what the implementer promises: the device sees the memory at that address, and
  the memory is valid for the region's length and mapped while the value lives. Nothing but the
  trait and the controller's direct memory access (DMA) reaches the memory, and every method is a
  volatile access. That `unsafe impl`, and the one of `DirectMemoryAccessRegionBytes` for ring sizes the
  caller chooses, is all the `unsafe` a caller writes; every call into the crate is safe. Before, a
  caller passed the bus address beside the region, and a wrong one let the device write memory the
  caller had not offered.
- Breaking: `DataPlane::new` takes the region and the DMA register page by value and owns them;
  `start`, `receive`, `is_frame_waiting`, `transmit` and `can_transmit` take no region, tails or
  bus address. `start` checks that the ring registers name this region and returns `StartError`
  when they do not (`RingsElsewhere`) or when a channel does not stop (`DidNotStop`). `transmit`
  before a successful start is `TransmitError::NotStarted`.
- Dropping a data plane stops both DMA channels, waits for the channel status register to say so,
  and empties both rings before the region is released; a channel that does not stop makes the
  drop leak the region instead. `DataPlane::stop` stops them the same way, and
  `DataPlane::region` and `DataPlane::registers` lend the region and the registers.
- Breaking: `network_interface_controller::configure` takes the region and reads its bus address
  from it. `Inputs` no longer carries the region's physical address, which the `Port`'s region
  reports, and the bring-up stops the DMA before it acts on the coherence probe's verdict, so a
  refused port leaves no channel running.

## 0.1.0-pre.2

- The receive ring has 64 descriptors (`RECEIVE_ENTRIES`), up from 16, so the ring holds a full
  65,535-byte Transmission Control Protocol (TCP) receive window: 45 segments of 1460 bytes, 46
  descriptors with the one the ring holds back. The descriptors take 1,024 bytes of their page,
  and the region grows to 42 pages (`layout::DIRECT_MEMORY_ACCESS_REGION_PAGES`), up from 18, for
  128 KiB of receive buffers. A caller that sizes its region from that constant needs no change.
- Breaking: `bring_up::bring_up` is now `bring_up_with_motorcomm_yt8531`, since it brings up that
  one physical layer device. A board with another device drives the controller through the module
  functions, and a generic bring-up can follow as an addition.
- Breaking: `bring_up_with_motorcomm_yt8531` returns `BroughtUp`, the station address it
  programmed and the link it found. Before, a caller could not learn which address the controller
  took.
- Breaking: a station address is a `StationMacAddress`, whose constructor refuses all zeros, all
  ones and a multicast address. `configure`, `Inputs`, `Account` and the coherence probe take
  it, so an unusable address never reaches the controller.
- Breaking: `Link`, `BusConfiguration`, `Settings` and `Inputs` are `#[non_exhaustive]` with a
  `new` constructor, and `Bus::new` builds a `Bus`, so a later field needs no major version. `DataPlane::dropped` is a method.
- Breaking: the bring-up refuses an inconclusive coherence probe unless the caller sets
  `Inputs::accept_inconclusive_coherence`. Before, it went on as if coherent.
- Breaking: `Settings::to_word` and `from_word` are private until the word carries a version.
- `DataPlane::receive` counts a frame longer than `out` in `dropped_for_lack_of_room` as well as
  `dropped`, so a caller can tell its short buffer from a bad frame.
- `management_data_io::ClockRange` and `BusConfiguration::management_data_io_clock_range` set the
  management data input/output (MDIO) clock range; `Bus::with_clock_range` takes one. Before, the
  driver always programmed the range for a 500 to 800 megahertz clock, which stays the default.
- A clock that steps back no longer ends a bring-up wait early: elapsed time saturates at zero.
- Every fallible public function documents its errors; the bring-up, `configure` and `DataPlane`
  carry examples, and the README is the crate page. The README no longer claims a board run.
- The package ships only the source, the licenses, the README and the CHANGELOG, and the manifest
  names its documentation.

## 0.1.0-pre.1

- First version.
- Breaking: the `jh7110` module is gone, with `Discovered`, `SystemController`, the compatible
  strings, addresses, interface-select register and `BUS_CONFIGURATION` of that system-on-chip, and
  so is `Settings::FALLBACK_GMAC0`. The crate now knows no system-on-chip. `bring_up::Inputs`
  gains `bus_configuration`, which `bring_up` and its coherence probe program, and
  `Settings::from_mainline` is public so a caller can decode the mainline device-tree spelling.
- `cache_coherence::Observation::new` builds an observation from its four parts. A caller that
  packs an account into words can now rebuild it. Before, `#[non_exhaustive]` left no way to
  build one.
- Breaking: the crate root re-exports only `DataPlane`, its traits, its error and the ring sizes.
  The descriptor bits, `CRC_BYTES`, the descriptor constructors and `receive_verdict` are private.
  The descriptor format can now change without a major version.
- `DataPlane::is_frame_waiting` says whether `receive` has a descriptor to take. A poll loop no
  longer judges the next descriptor itself.
- `DataPlane::start` puts its three ring cursors back to slot 0. A data plane started again after
  a controller reset now follows the device.
- `configure` and `apply_speed` restore the extended-address port when a step fails, too. They
  return the step's error.
- `Applied` gains `receive_clock_drive_defaulted` and `receive_data_drive_defaulted`. A drive
  current the table lacks still gets the part's default, and the caller can now report it.
- `cache_coherence` no longer exports `is_transmit_complete` or `POSTED_RECEIVE_ENTRIES`. Only the
  crate's own tests used them, so the tests now hold their own copies.
- Named constants with OpenBSD's spellings as aliases replace the last bare bits: flow control,
  the jumbo bit and the transmit flush limit.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
