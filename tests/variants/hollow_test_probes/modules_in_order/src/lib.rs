pub fn total(amount: u32) -> u32 {
    amount + 1
}

#[cfg(test)]
mod alpha {
    #[test]
    fn works() {
        super::total(1);
    }
}

#[cfg(test)]
mod beta {
    #[test]
    fn works() {
        super::total(2);
    }
}
