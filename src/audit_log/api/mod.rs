// @generated. Do not edit: change the generator or the specification.

#![allow(clippy::module_inception)]
#![allow(clippy::doc_lazy_continuation)]

macro_rules! await_request {
    ($request:ident, $answer:ty) => {
        impl<'a> std::future::IntoFuture for $request<'a> {
            type Output = $crate::core::Result<$answer>;
            type IntoFuture = $crate::core::BoxFuture<'a, Self::Output>;

            fn into_future(self) -> Self::IntoFuture {
                Box::pin(self.send())
            }
        }
    };
}

mod event_actions;
mod event_queries;
mod events;

pub use event_actions::*;
pub use event_queries::*;
pub use events::*;
