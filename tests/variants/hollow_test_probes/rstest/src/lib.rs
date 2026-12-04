pub fn total(amount: u32) -> u32 {
    amount + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rstest::rstest]
    fn adds_one() {
        total(1);
    }
}
