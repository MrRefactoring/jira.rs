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

mod assets;
mod customer;
mod info;
mod knowledgebase;
mod organization;
mod request;
mod requesttype;
mod servicedesk;

pub use assets::*;
pub use customer::*;
pub use info::*;
pub use knowledgebase::*;
pub use organization::*;
pub use request::*;
pub use requesttype::*;
pub use servicedesk::*;
