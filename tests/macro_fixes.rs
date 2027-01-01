use core_utils::indexed_store::IndexedStore;
use parser_lib::csv::*;
use rust_macro_internal::{csv2hash, csv_struct, packet_bit_vec};

#[packet_bit_vec("tests/data/packed_fields.mermaid")]
pub struct Packed {}

#[csv_struct("tests/data/rows.csv")]
pub struct Row {}

#[test]
fn packet_bit_vec_setters_stay_inside_their_field() {
    let mut packed = Packed::new();
    packed.set_b_bits(0xF);
    packed.set_a_bits(0x1);
    packed.set_c_bits(0x12);
    assert_eq!(packed.data, [0xF1, 0x12]);
    assert_eq!(packed.to_le_bytes(), [0xF1, 0x12]);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "does not fit")]
fn packet_bit_vec_rejects_oversized_values() {
    Packed::new().set_a_bits(0x1F);
}

#[test]
fn csv2hash_keeps_pairs_when_values_repeat() {
    let map = csv2hash!("tests/data/aliases.csv", mnemonic, variant);
    assert_eq!(map.len(), 4);
    assert_eq!(map["add"], "ADD");
    assert_eq!(map["sext.w"], "ADDIW");
    assert_eq!(map["addiw"], "ADDIW");
    assert_eq!(map["sub"], "SUB");
}

#[test]
fn csv_struct_loads_the_embedded_table() {
    assert_eq!(Row::to_typed_vec().len(), 2);
    assert_eq!(Row::to_indexed_typed_vec().len(), 2);
}
