pub fn total(amount: u32) -> u32 {
    amount + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_of_total() {
        insta::assert_snapshot!(total(3).to_string());
    }

    #[test]
    fn property_of_total() {
        proptest::prop_assert_eq!(total(1), 2);
    }
}
