// A separate attribution note.
pub struct Panel {
    balance: u32,
}

impl Panel {
    pub fn amount(&self) -> u32 { self.balance }
    pub fn first_value(&self) -> u32 { self.balance }
    pub fn second_value(&self) -> u32 { self.balance }
    pub fn effective_value(&self) -> u32 { self.balance * 2 }
    fn internal_update(&self) -> u32 { self.balance + 3 }
}
