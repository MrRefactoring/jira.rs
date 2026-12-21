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

mod directory;
mod domains;
mod events;
mod groups;
mod meters;
mod orgs;
mod policies;
mod units;
mod users;
mod workspaces;

pub use directory::*;
pub use domains::*;
pub use events::*;
pub use groups::*;
pub use meters::*;
pub use orgs::*;
pub use policies::*;
pub use units::*;
pub use users::*;
pub use workspaces::*;
