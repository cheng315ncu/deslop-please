pub trait SeparateInternal { fn act(&self); }
pub trait Restricted { fn act(&self); }
pub trait ParentRestricted { fn act(&self); }
pub trait Direct { fn act(&self); }
pub mod inner {
    pub trait ModuleExported { fn act(&self); }
    pub mod nested {
        pub trait NestedExported { fn act(&self); }
    }
    mod private_nested {
        pub trait NestedInternal { fn act(&self); }
    }
}

pub mod crate_only {
    pub trait RestrictedModule { fn act(&self); }
}
pub mod star {
    pub trait GlobExported { fn act(&self); }
}
