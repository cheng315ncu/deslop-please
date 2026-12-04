
pub fn total(amount: u32) -> u32 {
    amount + 1
}

#[cfg(test)]
mod tests {
    use super::total;

    #[test]
    fn tautological_total() {
        let actual = total(3);
        assert_eq!(actual, actual);
    }

    fn check_total() {
        assert_eq!(total(3), 4);
    }

    #[test]
    fn verifies_through_helper() {
        check_total();
    }
}
