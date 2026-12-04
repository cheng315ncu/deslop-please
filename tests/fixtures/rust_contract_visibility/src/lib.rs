mod hidden;
pub mod api;
pub use hidden::{Direct, inner};
pub(crate) use hidden::Restricted;
pub(in crate) use hidden::ParentRestricted;

mod inline_hidden {
    pub trait InlineInternal { fn act(&self); }
    pub mod inline_public {
        pub trait InlineExported { fn act(&self); }
    }
}
pub use inline_hidden::inline_public;
