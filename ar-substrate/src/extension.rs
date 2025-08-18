use crate::ArweaveSigner;
use alloc::sync::Arc;

pub type ArweaveSignerPtr = Arc<dyn ArweaveSigner>;

sp_externalities::decl_extension! {
    pub struct ArweaveSignerExt (ArweaveSignerPtr);
}

impl ArweaveSignerExt {
    pub fn from(t: ArweaveSignerPtr) -> Self {
        Self(t)
    }
    pub fn new<T: ArweaveSigner + 'static>(t: T) -> Self {
        Self(Arc::new(t))
    }
}
