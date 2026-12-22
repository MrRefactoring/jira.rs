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

mod backlog;
mod board;
mod builds;
mod deployments;
mod development_information;
mod devops_components;
mod epic;
mod feature_flags;
mod issue;
mod operations;
mod remote_links;
mod security_information;
mod sprint;

pub use backlog::*;
pub use board::*;
pub use builds::*;
pub use deployments::*;
pub use development_information::*;
pub use devops_components::*;
pub use epic::*;
pub use feature_flags::*;
pub use issue::*;
pub use operations::*;
pub use remote_links::*;
pub use security_information::*;
pub use sprint::*;
