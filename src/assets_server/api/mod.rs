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

mod analytics;
mod aql;
mod attachments;
mod comments;
mod connected_tickets;
mod icons;
mod index_configuration;
mod object_attributes;
mod object_schemas;
mod object_type_attributes;
mod object_types;
mod objects;
mod progress;
mod qr_code;
mod status_types;

pub use analytics::*;
pub use aql::*;
pub use attachments::*;
pub use comments::*;
pub use connected_tickets::*;
pub use icons::*;
pub use index_configuration::*;
pub use object_attributes::*;
pub use object_schemas::*;
pub use object_type_attributes::*;
pub use object_types::*;
pub use objects::*;
pub use progress::*;
pub use qr_code::*;
pub use status_types::*;
