use firmware_contract_tests::can_id::*;
use proptest::prelude::*;

// ============================================================================
// Round-trip: pack then extract must return the exact inputs
// ============================================================================

#[test]
fn roundtrip_reference_vectors() {
    let id = make_extended_id(0, 1, DEST_BROADCAST, 0x18); // emergency stop broadcast
    assert_eq!(priority_of(id), 0);
    assert_eq!(source_of(id), 1);
    assert_eq!(dest_of(id), 0xFF);
    assert_eq!(msg_type_of(id), 0x18);
    assert!(is_extended(id));
}

#[test]
fn exhaustive_priority_roundtrip_all_32_levels() {
    for priority in 0u32..32 {
        let id = make_extended_id(priority, 42, 0xFF, 0x10);
        assert_eq!(priority_of(id), priority, "priority {priority} roundtrip");
    }
}

#[test]
fn exhaustive_source_dest_roundtrip_all_256_nodes() {
    for node in 0u32..256 {
        let id_src = make_extended_id(8, node, 0, 0);
        assert_eq!(source_of(id_src), node, "source node {node} roundtrip");
        let id_dst = make_extended_id(8, 0, node, 0);
        assert_eq!(dest_of(id_dst), node, "dest node {node} roundtrip");
    }
}

// ============================================================================
// Field isolation: no field may bleed into its neighbours
// ============================================================================

#[test]
fn fields_do_not_bleed_into_neighbours() {
    // Maximum values in every field at once
    let id = make_extended_id(31, 255, 255, 255);
    assert_eq!(priority_of(id), 31);
    assert_eq!(source_of(id), 255);
    assert_eq!(dest_of(id), 255);
    assert_eq!(msg_type_of(id), 255);
    // Bits 29/30 must remain clear — only bit 31 (extended flag) may be set
    // above the priority field
    assert_eq!(id & 0x6000_0000, 0, "bits 29-30 must never be set");
}

#[test]
fn out_of_range_inputs_mask_not_corrupt() {
    // priority 32 is out of the 5-bit field: must wrap (mask), never bleed
    // into the extended flag region or source field
    let id = make_extended_id(32, 0, 0, 0);
    assert_eq!(priority_of(id), 0, "priority 32 must mask to 0");
    assert_eq!(source_of(id), 0);
    // src 256 must mask to 0, not bleed into priority
    let id2 = make_extended_id(8, 256, 0, 0);
    assert_eq!(priority_of(id2), 8, "src overflow must not bleed into priority");
    assert_eq!(source_of(id2), 0);
}

#[test]
fn extended_flag_always_set() {
    let id = make_extended_id(0, 0, 0, 0);
    assert!(is_extended(id));
}

// ============================================================================
// Property-based: round-trip holds for the entire valid input space
// ============================================================================

proptest! {
    #[test]
    fn roundtrip_holds_for_all_valid_inputs(
        priority in 0u32..32,
        src in 0u32..256,
        dest in 0u32..256,
        msg_type in 0u32..256,
    ) {
        let id = make_extended_id(priority, src, dest, msg_type);
        prop_assert_eq!(priority_of(id), priority);
        prop_assert_eq!(source_of(id), src);
        prop_assert_eq!(dest_of(id), dest);
        prop_assert_eq!(msg_type_of(id), msg_type);
        prop_assert!(is_extended(id));
    }

    #[test]
    fn masking_never_bleeds_for_arbitrary_inputs(
        priority in any::<u32>(),
        src in any::<u32>(),
        dest in any::<u32>(),
        msg_type in any::<u32>(),
    ) {
        let id = make_extended_id(priority, src, dest, msg_type);
        // Whatever the inputs, extraction can only see the masked fields
        prop_assert_eq!(priority_of(id), priority & 0x1F);
        prop_assert_eq!(source_of(id), src & 0xFF);
        prop_assert_eq!(dest_of(id), dest & 0xFF);
        prop_assert_eq!(msg_type_of(id), msg_type & 0xFF);
        // And the packing region above bit 28 stays clean except the flag
        prop_assert_eq!(id & 0x6000_0000, 0);
    }

    #[test]
    fn distinct_inputs_distinct_ids_within_valid_range(
        p1 in 0u32..32, s1 in 0u32..256, d1 in 0u32..256, t1 in 0u32..256,
        p2 in 0u32..32, s2 in 0u32..256, d2 in 0u32..256, t2 in 0u32..256,
    ) {
        let id1 = make_extended_id(p1, s1, d1, t1);
        let id2 = make_extended_id(p2, s2, d2, t2);
        let same_inputs = (p1, s1, d1, t1) == (p2, s2, d2, t2);
        prop_assert_eq!(id1 == id2, same_inputs,
            "packing must be injective: distinct fields, distinct IDs");
    }
}
