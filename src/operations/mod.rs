#[cfg(any(feature = "cloud", feature = "server"))]
mod issues;
#[cfg(any(feature = "cloud", feature = "server"))]
pub use issues::*;
#[cfg(feature = "cloud")]
mod bulk;
#[cfg(feature = "cloud")]
pub use bulk::*;

pub struct Resource<'a, C, K, R> {
    client: &'a C,
    id: K,
    request: R,
}

impl<C, K, R: Clone> Resource<'_, C, K, R> {
    pub fn get(&self) -> R {
        self.request.clone()
    }
}

impl<C, K, R: std::future::IntoFuture> std::future::IntoFuture for Resource<'_, C, K, R> {
    type Output = R::Output;
    type IntoFuture = R::IntoFuture;
    fn into_future(self) -> Self::IntoFuture {
        self.request.into_future()
    }
}

macro_rules! resources {
    ($module:ident, $client:ident, $name:ident, $id:ty, $get:ident, $service:ident, $method:ident,
     $($child:ident : $child_type:ident => $group:ident.$operation:ident),*) => {
        impl crate::$module::$client {
            pub fn $name(&self, id: impl Into<$id>) -> Resource<'_, Self, $id, crate::$module::$get<'_>> {
                let id = id.into();
                let request = self.$service().$method(id.clone());
                Resource { client: self, id, request }
            }
        }
        impl<'a> Resource<'a, crate::$module::$client, $id, crate::$module::$get<'a>> {
            $(
                pub fn $child(&self) -> crate::$module::$child_type<'a> {
                    self.client.$group().$operation(self.id.clone())
                }
            )*
        }
    };
}

#[cfg(any(feature = "cloud", feature = "server"))]
macro_rules! platform {
    ($module:ident,$client:ident,$get:ident) => {
        resources!($module,$client,issue_ref,String,$get,issues,get_issue,comments:GetCommentsRequest=>issue_comments.get_comments);
        resources!($module,$client,project,String,GetProjectRequest,projects,get_project,
                    versions:GetProjectVersionsPaginatedRequest=>project_versions.get_project_versions_paginated,
                    components:GetProjectComponentsRequest=>project_components.get_project_components);
        impl<'a> Resource<'a, crate::$module::$client, String, crate::$module::$get<'a>> {
            pub fn comment(&self, id: impl Into<String>) -> crate::$module::GetCommentRequest<'a> {
                self.client.issue_comments().get_comment(&self.id, id)
            }
            pub fn select(&self, fields: impl IntoIterator<Item = impl Into<String>>) -> crate::$module::$get<'a> {
                self.get().fields(fields)
            }
        }
        impl crate::$module::$client {
            pub fn version(&self, id: impl Into<String>) -> crate::$module::GetVersionRequest<'_> {
                self.project_versions().get_version(id)
            }
            pub fn attachment(&self, id: impl Into<String>) -> crate::$module::GetAttachmentRequest<'_> {
                self.issue_attachments().get_attachment(id)
            }
        }
    };
}
#[cfg(feature = "cloud")]
platform!(cloud, CloudClient, GetIssueRequest);
#[cfg(feature = "server")]
platform!(server, ServerClient, IssuesGetIssueRequest);
#[cfg(feature = "cloud")]
impl crate::cloud::CloudClient {
    pub fn user(&self, id: impl Into<String>) -> crate::cloud::GetUserRequest<'_> {
        self.users().get_user(id)
    }
}
#[cfg(feature = "server")]
impl crate::server::ServerClient {
    pub fn user(&self, username: impl Into<String>) -> crate::server::GetUserRequest<'_> {
        self.users().get_user().username(username)
    }
}

#[cfg(any(feature = "server", feature = "agile"))]
macro_rules! boards {
    ($module:ident,$client:ident) => {
        resources!($module,$client,board_ref,i64,GetBoardRequest,board,get_board,
                    issues:GetIssuesForBoardRequest=>board.get_issues_for_board,sprints:GetAllSprintsRequest=>board.get_all_sprints);
        resources!($module,$client,sprint_ref,i64,GetSprintRequest,sprint,get_sprint,
                    issues:GetIssuesForSprintRequest=>sprint.get_issues_for_sprint);
    };
}
#[cfg(feature = "server")]
boards!(server, ServerClient);
#[cfg(feature = "agile")]
boards!(agile, AgileClient);
#[cfg(feature = "agile")]
impl crate::agile::AgileClient {
    pub fn issue_ref(&self, key: impl Into<String>) -> crate::agile::GetIssueRequest<'_> {
        self.issue().get_issue(key)
    }
}

#[cfg(any(feature = "service-desk", feature = "service-desk-server"))]
macro_rules! desk {
    ($module:ident,$client:ident,$requests:ident,$desks:ident,$types:ident,$id:ty) => {
        resources!($module,$client,request_ref,String,GetCustomerRequestByIdOrKeyRequest,$requests,get_customer_request_by_id_or_key,
                    comments:GetRequestCommentsRequest=>$requests.get_request_comments);
        resources!($module,$client,service_desk,String,GetServiceDeskByIdRequest,$desks,get_service_desk_by_id,
                    request_types:GetRequestTypesRequest=>$types.get_request_types);
        impl<'a>
            Resource<'a, crate::$module::$client, String, crate::$module::GetCustomerRequestByIdOrKeyRequest<'a>>
        {
            pub fn comment(&self, id: impl Into<$id>) -> crate::$module::GetRequestCommentByIdRequest<'a> {
                self.client.$requests().get_request_comment_by_id(&self.id, id.into())
            }
        }
    };
}
#[cfg(feature = "service-desk")]
desk!(service_desk, ServiceDeskClient, request, servicedesk, servicedesk, i64);
#[cfg(feature = "service-desk-server")]
desk!(service_desk_server, ServiceDeskServerClient, customer_requests, service_desks, request_types, String);
#[cfg(feature = "assets")]
resources!(assets,AssetsClient,object,String,LoadObjectRequest,objects,load_object,tickets:FindObjectTicketsRequest=>connected_tickets.find_object_tickets);
#[cfg(feature = "assets-server")]
resources!(assets_server,AssetsServerClient,object,String,LoadObjectRequest,objects,load_object,tickets:FindObjectTicketsRequest=>connected_tickets.find_object_tickets);
#[cfg(feature = "assets")]
resources!(assets,AssetsClient,schema,String,LoadSchemaRequest,object_schemas,load_schema,types:FindSchemaObjectTypesRequest=>object_schemas.find_schema_object_types);
#[cfg(feature = "assets-server")]
resources!(assets_server,AssetsServerClient,schema,String,LoadSchemaRequest,object_schemas,load_schema,types:FindObjectTypeFlatListRequest=>object_schemas.find_object_type_flat_list);

#[cfg(any(feature = "cloud", feature = "server", feature = "agile"))]
mod fields;
#[cfg(any(feature = "cloud", feature = "server", feature = "agile"))]
pub use fields::*;
#[cfg(any(feature = "cloud", feature = "server"))]
mod changes;
#[cfg(any(feature = "cloud", feature = "server"))]
pub use changes::*;
