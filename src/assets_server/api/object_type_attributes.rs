// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ObjectTypeAttributes operations.
pub struct ObjectTypeAttributesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ObjectTypeAttributesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Delete a single object type attribute.
    pub fn delete_object_type_attribute(&self, id: impl Into<String>) -> DeleteObjectTypeAttributeRequest<'a> {
        DeleteObjectTypeAttributeRequest::new(self.client, id)
    }

    /// Store an object type attribute.
    pub fn store_object_type_attribute(
        &self,
        object_type_id: impl Into<String>,
    ) -> StoreObjectTypeAttributeRequest<'a> {
        StoreObjectTypeAttributeRequest::new(self.client, object_type_id)
    }

    /// Update an object type attribute.
    pub fn update_object_type_attribute(
        &self,
        object_type_id: impl Into<String>,
        id: impl Into<String>,
    ) -> UpdateObjectTypeAttributeRequest<'a> {
        UpdateObjectTypeAttributeRequest::new(self.client, object_type_id, id)
    }
}

/// Delete a single object type attribute.
#[derive(Clone)]
pub struct DeleteObjectTypeAttributeRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> DeleteObjectTypeAttributeRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/assets/1.0/objecttypeattribute/{}", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<()> {
        self.client.send_empty(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteObjectTypeAttributeRequest, ());

/// Store an object type attribute.
#[derive(Clone)]
pub struct StoreObjectTypeAttributeRequest<'a> {
    client: &'a crate::core::Client,
    object_type_id: String,
    object_type_attribute_in: Option<ObjectTypeAttributeIn>,
}

impl<'a> StoreObjectTypeAttributeRequest<'a> {
    fn new(client: &'a crate::core::Client, object_type_id: impl Into<String>) -> Self {
        Self { client, object_type_id: object_type_id.into(), object_type_attribute_in: None }
    }

    #[must_use]
    pub fn object_type_attribute_in(mut self, value: ObjectTypeAttributeIn) -> Self {
        self.object_type_attribute_in = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/assets/1.0/objecttypeattribute/{}", crate::core::encode_path_segment(&self.object_type_id)),
        );

        let body = match serde_json::to_value(&self.object_type_attribute_in)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ObjectTypeAttribute> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(StoreObjectTypeAttributeRequest, ObjectTypeAttribute);

/// Update an object type attribute.
#[derive(Clone)]
pub struct UpdateObjectTypeAttributeRequest<'a> {
    client: &'a crate::core::Client,
    object_type_id: String,
    id: String,
    body: Option<ObjectTypeAttributeIn>,
}

impl<'a> UpdateObjectTypeAttributeRequest<'a> {
    fn new(client: &'a crate::core::Client, object_type_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self { client, object_type_id: object_type_id.into(), id: id.into(), body: None }
    }

    #[must_use]
    pub fn body(mut self, value: ObjectTypeAttributeIn) -> Self {
        self.body = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/assets/1.0/objecttypeattribute/{}/{}",
                crate::core::encode_path_segment(&self.object_type_id),
                crate::core::encode_path_segment(&self.id)
            ),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ObjectTypeAttribute> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateObjectTypeAttributeRequest, ObjectTypeAttribute);
