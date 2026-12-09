//! Human-readable USB Power Delivery data reported by the TPS25730.
//!
//! These types describe the contents of the supported registers. Reading and
//! decoding those registers through I2C is not implemented yet. Values represent
//! USB PD messages and negotiated limits, not electrical measurements.

/// Maximum number of power data objects in a capabilities message.
pub const MAX_POWER_DATA_OBJECTS: usize = 7;

/// A received or transmitted USB PD capabilities message.
///
/// Valid objects appear in order at the start of `objects`; unused entries are
/// `None`. The register stores at most seven objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Capabilities {
    /// Whether these are source or sink capabilities.
    pub role: CapabilityRole,
    /// Power profiles, in the order advertised by the device.
    pub objects: [Option<PowerDataObject>; MAX_POWER_DATA_OBJECTS],
}

/// The role described by a capabilities message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CapabilityRole {
    /// Power available from a source.
    Source,
    /// Power requested or accepted by a sink.
    Sink,
}

/// One USB PD power data object (PDO).
///
/// The original word is retained so that capability flags and formats not yet
/// interpreted by this crate remain available. `supply` describes the same word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PowerDataObject {
    /// Original 32-bit PDO value.
    pub raw: u32,
    /// Supply type and values decoded from the PDO.
    pub supply: PowerSupply,
}

/// Voltage and current or power advertised by a PDO.
///
/// For fixed, variable, and battery PDOs, source current or power values are
/// maximums and sink values are operating values. PPS current is a maximum.
/// Consult [`CapabilityRole`] when interpreting the values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PowerSupply {
    /// A fixed voltage supply.
    Fixed {
        /// Supply voltage in millivolts.
        voltage_mv: u16,
        /// Advertised current in milliamps.
        current_ma: u16,
    },
    /// A supply with a variable voltage and a current limit.
    Variable {
        /// Minimum voltage in millivolts.
        min_voltage_mv: u16,
        /// Maximum voltage in millivolts.
        max_voltage_mv: u16,
        /// Advertised current in milliamps.
        current_ma: u16,
    },
    /// A supply described by a voltage range and power.
    Battery {
        /// Minimum voltage in millivolts.
        min_voltage_mv: u16,
        /// Maximum voltage in millivolts.
        max_voltage_mv: u16,
        /// Advertised power in milliwatts.
        power_mw: u32,
    },
    /// A programmable power supply (PPS) voltage range and current.
    Programmable {
        /// Minimum voltage in millivolts.
        min_voltage_mv: u16,
        /// Maximum voltage in millivolts.
        max_voltage_mv: u16,
        /// Maximum current in milliamps.
        current_ma: u16,
    },
    /// A PDO format not yet interpreted; inspect [`PowerDataObject::raw`].
    Other,
}

/// The power contract accepted by the source and requested by the sink.
///
/// The controller clears the underlying registers on disconnect, hard reset,
/// or power-role swap. A future read API must account for the absence of a
/// contract; zeroed register contents alone do not describe an active contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ActiveContract {
    /// Selected source PDO.
    pub source: PowerDataObject,
    /// Properties taken from the source's first PDO, regardless of which PDO
    /// was selected. This is the ten-bit value corresponding to bits 29:20.
    pub first_source_pdo_control_bits: u16,
    /// Request accepted by the source.
    pub request: PowerRequest,
}

/// An accepted request data object (RDO).
///
/// The first PDO has position 1. Position 0 is reserved; positions 1 through 7
/// identify the advertised PDO. The raw word retains fields and request formats
/// not yet interpreted by this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PowerRequest {
    /// Original 32-bit RDO value.
    pub raw: u32,
    /// Position of the requested PDO in the source capabilities.
    pub object_position: u8,
    /// Flags present in the request.
    pub flags: RequestFlags,
    /// Current or power requested, interpreted using the selected PDO type.
    pub operating: RequestOperatingValue,
}

/// Flags from the active contract's request data object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the device reports independent request flags"
)]
pub struct RequestFlags {
    /// The request uses `GiveBack` semantics.
    pub give_back: bool,
    /// The source capabilities do not satisfy the sink's requirements.
    pub capability_mismatch: bool,
    /// The sink supports USB communications.
    pub usb_communications_capable: bool,
    /// The sink does not support USB suspend.
    pub no_usb_suspend: bool,
    /// The sink supports unchunked extended messages.
    pub unchunked_supported: bool,
}

/// The operating quantities encoded in a request data object.
///
/// The meaning of the second value is controlled by the request's `GiveBack`
/// flag. These variants apply to the corresponding fixed/variable or battery
/// PDO formats; other request formats can be represented as [`Self::Other`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RequestOperatingValue {
    /// A current request for a fixed or variable supply.
    Current {
        /// Requested operating current in milliamps.
        operating_ma: u16,
        /// Maximum current, or minimum current when `GiveBack` is set, in milliamps.
        max_or_min_ma: u16,
    },
    /// A power request for a battery supply.
    Power {
        /// Requested operating power in milliwatts.
        operating_mw: u32,
        /// Maximum power, or minimum power when `GiveBack` is set, in milliwatts.
        max_or_min_mw: u32,
    },
    /// A request for a programmable power supply (PPS).
    Programmable {
        /// Requested output voltage in millivolts.
        voltage_mv: u16,
        /// Requested operating current in milliamps.
        operating_ma: u16,
    },
    /// A request whose format is not yet interpreted; see [`PowerRequest::raw`].
    Other,
}

/// Standard result from the first byte of a completed 4CC task's DATA register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TaskResult {
    /// The task completed successfully.
    Success,
    /// The task timed out or was aborted.
    TimedOutOrAborted,
    /// The controller or port partner rejected the task.
    Rejected,
    /// The task was rejected because the receive buffer was locked.
    ReceiveBufferLocked,
    /// A reserved or task-specific low-nibble result code.
    Other(u8),
}
