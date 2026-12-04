pub fn total(amount: u32) -> u32 {
    amount + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(got: u32) {
        assert_eq!(got, 4);
    }

    #[test]
    fn checks_through_helper() {
        check(total(3));
    }
}
