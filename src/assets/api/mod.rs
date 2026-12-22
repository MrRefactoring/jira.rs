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

mod connected_tickets;
mod global_config;
mod icons;
mod import_sources;
mod imports;
mod object_schemas;
mod object_type_attributes;
mod object_types;
mod objects;
mod progress;
mod reference_types;
mod status_types;
mod usage;

pub use connected_tickets::*;
pub use global_config::*;
pub use icons::*;
pub use import_sources::*;
pub use imports::*;
pub use object_schemas::*;
pub use object_type_attributes::*;
pub use object_types::*;
pub use objects::*;
pub use progress::*;
pub use reference_types::*;
pub use status_types::*;
pub use usage::*;
