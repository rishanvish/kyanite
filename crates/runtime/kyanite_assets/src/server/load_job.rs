//! One load: read the file and decode it with its loader, catching loader panics.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use kyanite_core::{KyError, KyResult, codes};

use super::tracking::LoadTicket;
use crate::LoadContext;
use crate::loader::{ErasedAsset, ErasedLoader};

/// Work sent to a worker thread.
pub(crate) struct LoadJob {
    pub(crate) loader: Arc<dyn ErasedLoader>,
    pub(crate) context: LoadContext,
    pub(crate) ticket: LoadTicket,
}

/// Result sent back to the main thread.
pub(crate) struct CompletedLoad {
    pub(crate) ticket: LoadTicket,
    pub(crate) result: KyResult<ErasedAsset>,
}

impl LoadJob {
    /// Reads and decodes. Never panics: a panicking loader becomes a `KY2102` error.
    pub(crate) fn run(self) -> CompletedLoad {
        let LoadJob { loader, context, ticket } = self;
        let attempt = catch_unwind(AssertUnwindSafe(|| {
            let bytes = context.read_own_bytes()?;
            loader.load_erased(&bytes, &context)
        }));
        let result = attempt.unwrap_or_else(|payload| {
            Err(KyError::new(
                &codes::assets::ASSET_DECODE_FAILED,
                format!("the loader of `{}` panicked: {}", ticket.path, panic_message(payload.as_ref())),
            )
            .with_fix("This is a bug in the loader of this file format; report it together with the file."))
        });
        CompletedLoad { ticket, result }
    }
}

fn panic_message(payload: &(dyn Any + Send)) -> &str {
    if let Some(text) = payload.downcast_ref::<&str>() {
        text
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text
    } else {
        "unknown panic"
    }
}
