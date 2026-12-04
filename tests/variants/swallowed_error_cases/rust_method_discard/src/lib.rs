use std::io;

pub struct Store;

impl Store {
    fn save(&self) -> io::Result<()> {
        Ok(())
    }

    pub fn close(&self) {
        let _ = self.save();
    }

    pub fn flush(&self) {
        self.save().ok();
    }
}
