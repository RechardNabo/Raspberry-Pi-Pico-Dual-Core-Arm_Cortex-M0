//! Executable specification of the extended CAN ID bit-packing contract.
//!
//! Layer-4 mirror of `CAN bus.h` from the Synergy project: the 29-bit
//! extended identifier layout for the distributed 50-node system.
//!
//! Bit layout (29-bit extended ID, carried in a u32 with bit 31 as the
//! extended-frame flag):
//!   bits 28..24  priority    (5 bits, 0 = highest)
//!   bits 23..16  source node (8 bits)
//!   bits 15..8   destination (8 bits; 0xFF broadcast, 0xFE group)
//!   bits 7..0    message type (8 bits)

pub const EXTENDED_FLAG: u32 = 0x8000_0000;
pub const DEST_BROADCAST: u32 = 0xFF;
pub const DEST_GROUP: u32 = 0xFE;
pub const DEST_CONTROLLER: u32 = 0x00;

/// Mirror of MAKE_EXTENDED_CAN_ID: inputs are masked to their field widths
/// before packing — an out-of-range priority or node id wraps modulo the
/// field width rather than corrupting neighbours. That masking behaviour is
/// part of the contract.
pub fn make_extended_id(priority: u32, src: u32, dest: u32, msg_type: u32) -> u32 {
    EXTENDED_FLAG
        | ((priority & 0x1F) << 24)
        | ((src & 0xFF) << 16)
        | ((dest & 0xFF) << 8)
        | (msg_type & 0xFF)
}

pub fn priority_of(id: u32) -> u32 {
    (id >> 24) & 0x1F
}

pub fn source_of(id: u32) -> u32 {
    (id >> 16) & 0xFF
}

pub fn dest_of(id: u32) -> u32 {
    (id >> 8) & 0xFF
}

pub fn msg_type_of(id: u32) -> u32 {
    id & 0xFF
}

pub fn is_extended(id: u32) -> bool {
    id & EXTENDED_FLAG != 0
}
