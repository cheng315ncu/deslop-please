pub struct Helper {
    value: u32,
}

impl Helper {
    pub fn first(&self) -> u32 { self.value }
    pub fn second(&self) -> u32 { self.value }
    pub fn third(&self) -> u32 { self.value }
    pub fn fourth(&self) -> u32 { self.value }
}

#[test]
fn helper_reads_its_value() {
    let helper = Helper { value: 1 };
    assert_eq!(helper.first() + helper.second() + helper.third() + helper.fourth(), 4);
}
