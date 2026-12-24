//! **The management data input/output (MDIO) bus, through the MAC's own two registers.** IEEE
//! 802.3 clause 22 names the bus "management data input/output"; `MDIO` is its abbreviation there.
//!
//! The command word and the busy-bit poll are OpenBSD's `dwqe_mii_readreg` and
//! `dwqe_mii_writereg` (`sys/dev/ic/dwqe.c`, ISC license, notice in the crate root): the data
//! first on a write, then the address with the busy bit set, then wait for the controller to clear
//! it. [`Bus`] implements the `ManagementDataIo` trait of `ethernet_physical_layer_device`; that
//! crate holds the clause 22 register numbers, register values and link functions this crate uses.

use crate::{Hardware, registers};

/// **control and status register (CSR) clock range shift** (`GMAC_MAC_MDIO_ADDR_CR_SHIFT`, `dwqereg.h`), the range of the management data clock (MDC)
/// field in [`registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER`].
#[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_SHIFT")]
pub(crate) const CLOCK_RANGE_SHIFT: u32 = 8;
/// **The rate range of the control and status register (CSR) clock**, which sets the divider
/// that makes the management data clock (MDC) from it. Each variant is the controller's clock
/// range field value, as OpenBSD's `dwqereg.h` names them (`GMAC_MAC_MDIO_ADDR_CR_*`); the
/// divider each picks is in its documentation, and RM0433 (`CR` in `ETH_MACMDIOAR`) agrees
/// for the six it documents; no BSD source or manual gives the other two, 204 and 324.
///
/// The choice only has to keep MDC at or under the standard's 2.5 megahertz. The default, the
/// largest divider, does that for every CSR clock up to 810 megahertz and merely runs MDC slower
/// below, which MDIO tolerates, so a caller with no clock rate to ask needs none, at the cost of
/// slower physical layer device register access during bring-up (tens of microseconds per access
/// rather than a few). OpenBSD reads the clock's rate and picks the matching range; a
/// caller that knows its rate does the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
#[doc(alias = "csr_clock")]
pub enum ClockRange {
    /// 20 to 35 megahertz: the CSR clock divided by 16 (`GMAC_MAC_MDIO_ADDR_CR_20_35`).
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_20_35")]
    From20To35Megahertz,
    /// 35 to 60 megahertz: divided by 26 (`GMAC_MAC_MDIO_ADDR_CR_35_60`).
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_35_60")]
    From35To60Megahertz,
    /// 60 to 100 megahertz: divided by 42 (`GMAC_MAC_MDIO_ADDR_CR_60_100`).
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_60_100")]
    From60To100Megahertz,
    /// 100 to 150 megahertz: divided by 62 (`GMAC_MAC_MDIO_ADDR_CR_100_150`).
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_100_150")]
    From100To150Megahertz,
    /// 150 to 250 megahertz: divided by 102 (`GMAC_MAC_MDIO_ADDR_CR_150_250`).
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_150_250")]
    From150To250Megahertz,
    /// 250 to 300 megahertz: divided by 124 (`GMAC_MAC_MDIO_ADDR_CR_250_300`).
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_250_300")]
    From250To300Megahertz,
    /// 300 to 500 megahertz: divided by 204 (`GMAC_MAC_MDIO_ADDR_CR_300_500`), unsourced.
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_300_500")]
    From300To500Megahertz,
    /// 500 to 800 megahertz: divided by 324 (`GMAC_MAC_MDIO_ADDR_CR_500_800`), the largest
    /// divider and the default; unsourced, like 204.
    #[doc(alias = "GMAC_MAC_MDIO_ADDR_CR_500_800")]
    #[default]
    From500To800Megahertz,
}

impl ClockRange {
    /// Every range, for the proofs and tests.
    #[cfg(any(test, kani))]
    pub(crate) const ALL: [ClockRange; 8] = [
        ClockRange::From20To35Megahertz,
        ClockRange::From35To60Megahertz,
        ClockRange::From60To100Megahertz,
        ClockRange::From100To150Megahertz,
        ClockRange::From150To250Megahertz,
        ClockRange::From250To300Megahertz,
        ClockRange::From300To500Megahertz,
        ClockRange::From500To800Megahertz,
    ];

    /// The clock range field's value, at most [`CLOCK_RANGE_FIELD_MASK`].
    pub(crate) const fn field(self) -> u32 {
        match self {
            ClockRange::From60To100Megahertz => 0,
            ClockRange::From100To150Megahertz => 1,
            ClockRange::From20To35Megahertz => 2,
            ClockRange::From35To60Megahertz => 3,
            ClockRange::From150To250Megahertz => 4,
            ClockRange::From250To300Megahertz => 5,
            ClockRange::From300To500Megahertz => 6,
            ClockRange::From500To800Megahertz => 7,
        }
    }
}

/// **The clock range field's mask**, four bits at [`CLOCK_RANGE_SHIFT`] (`CR[3:0]`, bits 11:8 of
/// `ETH_MACMDIOAR`, RM0433); NetBSD's and FreeBSD's `GMAC_MAC_MDIO_ADDRESS_CR_MASK` is three.
#[doc(alias = "GMAC_MAC_MDIO_ADDRESS_CR_MASK")]
pub(crate) const CLOCK_RANGE_FIELD_MASK: u32 = 0xf;
/// **MDIO physical layer device address shift** (`GMAC_MAC_MDIO_ADDR_PA_SHIFT`, `dwqereg.h`).
#[doc(alias = "GMAC_MAC_MDIO_ADDR_PA_SHIFT")]
pub(crate) const PHYSICAL_LAYER_DEVICE_BUS_ADDRESS_SHIFT: u32 = 21;
/// **MDIO register address shift** (`GMAC_MAC_MDIO_ADDR_RDA_SHIFT`, `dwqereg.h`).
#[doc(alias = "GMAC_MAC_MDIO_ADDR_RDA_SHIFT")]
pub(crate) const REGISTER_BUS_ADDRESS_SHIFT: u32 = 16;
/// **gigabit media-independent interface (GMII) operation command, read** (`GMAC_MAC_MDIO_ADDR_GOC_READ`, `dwqereg.h`).
#[doc(alias = "GMAC_MAC_MDIO_ADDR_GOC_READ")]
pub(crate) const OPERATION_COMMAND_READ: u32 = 3 << 2;
/// **GMII operation command, write** (`GMAC_MAC_MDIO_ADDR_GOC_WRITE`, `dwqereg.h`).
#[doc(alias = "GMAC_MAC_MDIO_ADDR_GOC_WRITE")]
pub(crate) const OPERATION_COMMAND_WRITE: u32 = 1 << 2;
/// **GMII busy** (`GMAC_MAC_MDIO_ADDR_GB`, `dwqereg.h`): set by the driver to start a command,
/// cleared by the controller when it is done.
#[doc(alias = "GMAC_MAC_MDIO_ADDR_GB")]
pub(crate) const COMMAND_BUSY: u32 = 1 << 0;

/// How long one MDIO command may take before it is a timeout: OpenBSD's 2000 polls 10 µs apart.
pub(crate) const COMMAND_LIMIT_MICROSECONDS: u64 = 20_000;
/// The poll interval.
const POLL_MICROSECONDS: u64 = 10;

/// Why an MDIO command did not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The busy bit stayed set for `COMMAND_LIMIT_MICROSECONDS`: the MAC's CSR clock is off, or the
    /// command never started.
    #[non_exhaustive]
    Timeout {
        /// The physical layer device addressed, by its bus address.
        #[doc(alias = "phy")]
        physical_layer_device_bus_address: u8,
        /// The register addressed.
        register: u8,
    },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Timeout {
                physical_layer_device_bus_address,
                register,
            } => write!(
                f,
                "the MDIO command to register {register} of the physical layer device at bus address {physical_layer_device_bus_address} stayed busy past the command limit"
            ),
        }
    }
}

impl core::error::Error for Error {}

/// **An MDIO command word**: the clock range, the physical layer device and register addresses, the operation, and
/// the busy bit that starts it. Out-of-range addresses are reduced to the field (5 bits each)
/// rather than spilling into the neighbors. It builds the word and sends nothing.
pub(crate) const fn command_word(
    clock_range: ClockRange,
    physical_layer_device_bus_address: u8,
    register: u8,
    write: bool,
) -> u32 {
    ((clock_range.field() & CLOCK_RANGE_FIELD_MASK) << CLOCK_RANGE_SHIFT)
        | (((physical_layer_device_bus_address & 0x1f) as u32)
            << PHYSICAL_LAYER_DEVICE_BUS_ADDRESS_SHIFT)
        | (((register & 0x1f) as u32) << REGISTER_BUS_ADDRESS_SHIFT)
        | if write {
            OPERATION_COMMAND_WRITE
        } else {
            OPERATION_COMMAND_READ
        }
        | COMMAND_BUSY
}

/// The command word's five fields share no bit, so its `|`s are its `^`s: the clock range, the
/// physical layer device and register addresses (five bits each, reduced by mask), the operation, and the busy
/// bit; the compiler checks the pairwise disjointness here, and the mutation exemption for
/// `command_word` names this constant. Each operand enters through its own field mask.
#[allow(dead_code)]
pub(crate) const COMMAND_WORD_FIELDS_DO_NOT_OVERLAP: () = assert!(
    (CLOCK_RANGE_FIELD_MASK << CLOCK_RANGE_SHIFT)
        | (0x1f << PHYSICAL_LAYER_DEVICE_BUS_ADDRESS_SHIFT)
        | (0x1f << REGISTER_BUS_ADDRESS_SHIFT)
        | (0x3 << 2)
        | COMMAND_BUSY
        == (CLOCK_RANGE_FIELD_MASK << CLOCK_RANGE_SHIFT)
            ^ (0x1f << PHYSICAL_LAYER_DEVICE_BUS_ADDRESS_SHIFT)
            ^ (0x1f << REGISTER_BUS_ADDRESS_SHIFT)
            ^ (0x3 << 2)
            ^ COMMAND_BUSY
);

/// The MAC's MDIO registers, through whatever [`Hardware`] reaches the controller.
pub struct Bus<'a, H: Hardware> {
    hardware: &'a mut H,
    clock_range: ClockRange,
}

impl<'a, H: Hardware> Bus<'a, H> {
    /// The MDIO bus of the controller `hardware` reaches, at the default [`ClockRange`], the
    /// largest divider.
    pub fn new(hardware: &'a mut H) -> Bus<'a, H> {
        Bus::with_clock_range(hardware, ClockRange::default())
    }

    /// The MDIO bus of the controller `hardware` reaches, its clock divided for a CSR clock in
    /// `clock_range`.
    pub fn with_clock_range(hardware: &'a mut H, clock_range: ClockRange) -> Bus<'a, H> {
        Bus {
            hardware,
            clock_range,
        }
    }
}

impl<H: Hardware> Bus<'_, H> {
    fn wait(&mut self, physical_layer_device_bus_address: u8, register: u8) -> Result<(), Error> {
        let mut waited = 0;
        loop {
            if self
                .hardware
                .read(registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER)
                & COMMAND_BUSY
                == 0
            {
                return Ok(());
            }
            if waited >= COMMAND_LIMIT_MICROSECONDS {
                return Err(Error::Timeout {
                    physical_layer_device_bus_address,
                    register,
                });
            }
            self.hardware.delay_microseconds(POLL_MICROSECONDS);
            waited += POLL_MICROSECONDS;
        }
    }
}

impl<H: Hardware> ethernet_physical_layer_device::ManagementDataIo for Bus<'_, H> {
    type Error = Error;

    fn read(
        &mut self,
        physical_layer_device_bus_address: ethernet_physical_layer_device::PhysicalLayerDeviceBusAddress,
        register: ethernet_physical_layer_device::ClauseTwentyTwoRegister,
    ) -> Result<u16, Error> {
        let bus_address = physical_layer_device_bus_address.get();
        let register_number = register.get();
        // A command still running from someone else (firmware) would be overwritten mid-flight.
        self.wait(bus_address, register_number)?;
        self.hardware.write(
            registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER,
            command_word(self.clock_range, bus_address, register_number, false),
        );
        self.wait(bus_address, register_number)?;
        Ok(self
            .hardware
            .read(registers::MAC_MANAGEMENT_DATA_IO_DATA_REGISTER) as u16)
    }

    fn write(
        &mut self,
        physical_layer_device_bus_address: ethernet_physical_layer_device::PhysicalLayerDeviceBusAddress,
        register: ethernet_physical_layer_device::ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Error> {
        let bus_address = physical_layer_device_bus_address.get();
        let register_number = register.get();
        self.wait(bus_address, register_number)?;
        self.hardware.write(
            registers::MAC_MANAGEMENT_DATA_IO_DATA_REGISTER,
            u32::from(value),
        );
        self.hardware.write(
            registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER,
            command_word(self.clock_range, bus_address, register_number, true),
        );
        self.wait(bus_address, register_number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use ethernet_physical_layer_device::{
        BASIC_MODE_CONTROL_REGISTER, BASIC_MODE_STATUS_REGISTER, ClauseTwentyTwoRegister,
        ManagementDataIo, PHYSICAL_LAYER_DEVICE_ID_1_REGISTER, PhysicalLayerDeviceBusAddress,
    };

    /// The databook's field values, which put the four lowest rates out of rate order.
    #[test]
    fn each_clock_range_carries_the_databook_field_value() {
        let fields = ClockRange::ALL.map(ClockRange::field);
        assert_eq!(fields, [2, 3, 0, 1, 4, 5, 6, 7]);
        assert_eq!(ClockRange::default().field(), 7);
        for range in ClockRange::ALL {
            let word = command_word(range, 0, 0, false);
            assert_eq!(
                (word >> CLOCK_RANGE_SHIFT) & CLOCK_RANGE_FIELD_MASK,
                range.field()
            );
        }
    }

    #[test]
    fn a_read_command_carries_the_largest_divider_the_bus_addresses_and_the_busy_bit() {
        let c = command_word(
            ClockRange::default(),
            0,
            PHYSICAL_LAYER_DEVICE_ID_1_REGISTER.get(),
            false,
        );
        assert_eq!(c, 7 << 8 | 2 << 16 | 3 << 2 | 1);
        let w = command_word(ClockRange::default(), 31, 31, true);
        assert_eq!(w, 7 << 8 | 31 << 21 | 31 << 16 | 1 << 2 | 1);
    }

    use std::vec::Vec;

    /// The MAC's two MDIO registers and nothing else: every write is logged in order, a command's
    /// busy bit stays set for `busy_reads` reads of the address register, and a read command
    /// leaves `answer` in the data register when it completes.
    struct Pair {
        bus_address_register: u32,
        data: u32,
        answer: u16,
        busy_reads: u32,
        stuck: bool,
        writes: Vec<(u32, u32)>,
        waited_microseconds: u64,
    }

    impl Pair {
        fn new(answer: u16, busy_reads: u32) -> Pair {
            Pair {
                bus_address_register: 0,
                data: 0,
                answer,
                busy_reads,
                stuck: false,
                writes: Vec::new(),
                waited_microseconds: 0,
            }
        }
    }

    impl Hardware for Pair {
        fn read(&mut self, offset: u32) -> u32 {
            match offset {
                registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER => {
                    if self.bus_address_register & COMMAND_BUSY != 0 && !self.stuck {
                        if self.busy_reads == 0 {
                            self.bus_address_register &= !COMMAND_BUSY;
                            if self.bus_address_register & (0x3 << 2) == OPERATION_COMMAND_READ {
                                self.data = u32::from(self.answer);
                            }
                        } else {
                            self.busy_reads -= 1;
                        }
                    }
                    self.bus_address_register
                }
                registers::MAC_MANAGEMENT_DATA_IO_DATA_REGISTER => self.data,
                _ => panic!("MDIO touched {offset:#x}, outside its two registers"),
            }
        }
        fn write(&mut self, offset: u32, value: u32) {
            self.writes.push((offset, value));
            match offset {
                registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER => {
                    self.bus_address_register = value;
                }
                registers::MAC_MANAGEMENT_DATA_IO_DATA_REGISTER => self.data = value,
                _ => panic!("MDIO wrote {offset:#x}, outside its two registers"),
            }
        }
        fn delay_microseconds(&mut self, microseconds: u64) {
            self.waited_microseconds += microseconds;
            assert!(
                self.waited_microseconds <= 10 * COMMAND_LIMIT_MICROSECONDS,
                "a wait for the bus ran far past its limit: {} microseconds",
                self.waited_microseconds
            );
        }
    }

    #[test]
    fn a_read_issues_one_read_command_and_returns_the_data_register() {
        let mut hardware = Pair::new(0xbeef, 3);
        assert_eq!(
            <Bus<Pair> as ManagementDataIo>::read(
                &mut Bus::new(&mut hardware),
                PhysicalLayerDeviceBusAddress::new(4).unwrap(),
                BASIC_MODE_STATUS_REGISTER,
            ),
            Ok(0xbeef)
        );
        assert_eq!(
            hardware.writes,
            [(
                registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER,
                command_word(
                    ClockRange::default(),
                    4,
                    BASIC_MODE_STATUS_REGISTER.get(),
                    false
                )
            )]
        );
        assert_eq!(
            hardware.waited_microseconds,
            3 * POLL_MICROSECONDS,
            "it waited out the busy bit, poll by poll"
        );
    }

    #[test]
    fn a_write_puts_the_data_down_before_the_command_that_sends_it() {
        // The other order would send whatever the data register held before.
        let mut hardware = Pair::new(0, 2);
        <Bus<Pair> as ManagementDataIo>::write(
            &mut Bus::new(&mut hardware),
            PhysicalLayerDeviceBusAddress::new(1).unwrap(),
            BASIC_MODE_CONTROL_REGISTER,
            0x1200,
        )
        .unwrap();
        assert_eq!(
            hardware.writes,
            [
                (registers::MAC_MANAGEMENT_DATA_IO_DATA_REGISTER, 0x1200),
                (
                    registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER,
                    command_word(
                        ClockRange::default(),
                        1,
                        BASIC_MODE_CONTROL_REGISTER.get(),
                        true
                    )
                )
            ]
        );
    }

    #[test]
    fn a_typed_bus_address_and_register_reach_the_command_word() {
        let mut hardware = Pair::new(0xbeef, 3);
        assert_eq!(
            <Bus<Pair> as ManagementDataIo>::read(
                &mut Bus::new(&mut hardware),
                PhysicalLayerDeviceBusAddress::new(4).unwrap(),
                ClauseTwentyTwoRegister::new(1).unwrap(),
            ),
            Ok(0xbeef)
        );
        assert_eq!(
            hardware.writes,
            [(
                registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER,
                command_word(ClockRange::default(), 4, 1, false)
            )]
        );
        let mut hardware = Pair::new(0, 2);
        <Bus<Pair> as ManagementDataIo>::write(
            &mut Bus::new(&mut hardware),
            PhysicalLayerDeviceBusAddress::new(1).unwrap(),
            ClauseTwentyTwoRegister::new(0).unwrap(),
            0x1200,
        )
        .unwrap();
        assert_eq!(
            hardware.writes,
            [
                (registers::MAC_MANAGEMENT_DATA_IO_DATA_REGISTER, 0x1200),
                (
                    registers::MAC_MANAGEMENT_DATA_IO_BUS_ADDRESS_REGISTER,
                    command_word(ClockRange::default(), 1, 0, true)
                )
            ]
        );
    }

    #[test]
    fn a_command_still_busy_from_someone_else_is_waited_out_not_overwritten() {
        let mut hardware = Pair::new(0x1234, 2);
        hardware.bus_address_register = command_word(ClockRange::default(), 7, 9, false); // firmware's read, in flight
        assert_eq!(
            <Bus<Pair> as ManagementDataIo>::read(
                &mut Bus::new(&mut hardware),
                PhysicalLayerDeviceBusAddress::new(0).unwrap(),
                PHYSICAL_LAYER_DEVICE_ID_1_REGISTER,
            ),
            Ok(0x1234)
        );
        // Nothing was written until the firmware's command had cleared its busy bit.
        assert_eq!(hardware.writes.len(), 1);
        assert!(hardware.waited_microseconds >= 2 * POLL_MICROSECONDS);
    }

    #[test]
    fn a_busy_bit_that_never_clears_is_a_bounded_timeout_naming_the_access() {
        let mut hardware = Pair::new(0, 0);
        hardware.stuck = true;
        hardware.bus_address_register = COMMAND_BUSY;
        assert_eq!(
            <Bus<Pair> as ManagementDataIo>::read(
                &mut Bus::new(&mut hardware),
                PhysicalLayerDeviceBusAddress::new(3).unwrap(),
                BASIC_MODE_STATUS_REGISTER,
            ),
            Err(Error::Timeout {
                physical_layer_device_bus_address: 3,
                register: BASIC_MODE_STATUS_REGISTER.get()
            })
        );
        assert_eq!(hardware.waited_microseconds, COMMAND_LIMIT_MICROSECONDS);
        assert!(
            hardware.writes.is_empty(),
            "a bus held busy was never written"
        );
        let mut hardware = Pair::new(0, 0);
        hardware.stuck = true;
        assert_eq!(
            <Bus<Pair> as ManagementDataIo>::write(
                &mut Bus::new(&mut hardware),
                PhysicalLayerDeviceBusAddress::new(2).unwrap(),
                BASIC_MODE_CONTROL_REGISTER,
                1,
            ),
            Err(Error::Timeout {
                physical_layer_device_bus_address: 2,
                register: BASIC_MODE_CONTROL_REGISTER.get()
            })
        );
        assert_eq!(hardware.waited_microseconds, COMMAND_LIMIT_MICROSECONDS);
    }

    #[test]
    fn a_bus_address_too_wide_for_its_field_does_not_spill_into_the_next() {
        // PHY 33 is PHY 1; it must not set bit 26, which is outside the 5-bit field.
        assert_eq!(
            command_word(ClockRange::default(), 33, 0, false),
            command_word(ClockRange::default(), 1, 0, false)
        );
        assert_eq!(
            command_word(ClockRange::default(), 0, 0x3f, false)
                & (1 << PHYSICAL_LAYER_DEVICE_BUS_ADDRESS_SHIFT),
            0
        );
    }
}
