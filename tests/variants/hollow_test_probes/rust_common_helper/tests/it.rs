mod common;

#[test]
fn checks_through_shared_helper() {
    common::assert_total(probe_rust::total(1), 2);
}
