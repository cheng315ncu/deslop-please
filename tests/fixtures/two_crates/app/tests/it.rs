#[test]
fn reaches_in() {
    assert_eq!(std::mem::size_of_val(&lib::inner::Hidden), 0);
}
