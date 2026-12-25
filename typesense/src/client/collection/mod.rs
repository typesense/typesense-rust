//! Provides access to the collection and alias-related API endpoints.
//!
//! A `Collections` instance is created via the main `client.collections()` method.

mod document;
mod documents;

use crate::{Client, Error, execute_wrapper};
use ::std::borrow::Cow;
use serde::de::DeserializeOwned;
use typesense_codegen::{apis::collections_api, models};

/// Provides methods for interacting with a Typesense collection.
///
/// This struct is created by calling `client.collection()`.
pub struct Collection<'c, D = serde_json::Value>
where
    D: DeserializeOwned,
{
    client: &'c Client,
    collection_name: Cow<'c, str>,
    _phantom: core::marker::PhantomData<D>,
}

impl<'c, D> Collection<'c, D>
where
    D: DeserializeOwned,
{
    /// Creates a new `Collection` instance.
    #[inline]
    pub(super) fn new(client: &'c Client, collection_name: impl Into<Cow<'c, str>>) -> Self {
        Self {
            client,
            collection_name: collection_name.into(),
            _phantom: core::marker::PhantomData,
        }
    }

    /// Provides access to the document-related API endpoints for a specific collection.
    #[inline]
    pub fn documents<'d>(&'d self) -> documents::Documents<'d, D> {
        documents::Documents::new(self.client, &self.collection_name)
    }

    /// Provides access to the API endpoints for a single document within a Typesense collection.
    #[inline]
    pub fn document<'d>(
        &'d self,
        document_id: impl Into<Cow<'d, str>>,
    ) -> document::Document<'d, D> {
        document::Document::new(self.client, &self.collection_name, document_id)
    }

    /// Retrieves the details of a collection, given its name.
    #[inline]
    pub async fn retrieve(
        &self,
    ) -> Result<models::CollectionResponse, Error<collections_api::GetCollectionError>> {
        let params = collections_api::GetCollectionParams {
            collection_name: self.collection_name.as_ref().into(),
        };
        execute_wrapper!(self, collections_api::get_collection, params)
    }

    /// Creates a new collection with this collection's fields and settings.
    /// Metadata is excluded. Pass `true` to also copy the documents.
    ///
    /// ```no_run
    /// # async fn example(client: &typesense::Client) {
    /// let products = client.collection_schemaless("products");
    /// let staging = products.clone_to("products_staging", false).await.unwrap();
    /// # }
    /// ```
    pub async fn clone_to(
        &self,
        name: impl Into<Cow<'_, str>>,
        copy_documents: bool,
    ) -> Result<models::CollectionResponse, Error<collections_api::CreateCollectionError>> {
        let params = collections_api::CreateCollectionParams {
            collection_schema: models::CollectionSchema::new(name.into(), Vec::new()),
            src_name: Some(self.collection_name.as_ref().into()),
            // Typesense checks for the parameter's presence and clones even when its value is false.
            copy_documents: copy_documents.then_some(true),
        };
        execute_wrapper!(self, collections_api::create_collection, params)
    }

    /// Permanently drops a collection.
    #[inline]
    pub async fn delete(
        &self,
    ) -> Result<models::CollectionResponse, Error<collections_api::DeleteCollectionError>> {
        let params = collections_api::DeleteCollectionParams {
            compact_store: None,
            collection_name: self.collection_name.as_ref().into(),
        };
        execute_wrapper!(self, collections_api::delete_collection, params)
    }

    /// Updates a collection's schema to modify the fields and their types.
    ///
    /// # Arguments
    /// * `update_schema` - A `CollectionUpdateSchema` object describing the fields to update.
    #[inline]
    pub async fn update(
        &self,
        update_schema: models::CollectionUpdateSchema,
    ) -> Result<models::CollectionUpdateSchema, Error<collections_api::UpdateCollectionError>> {
        let params = collections_api::UpdateCollectionParams {
            collection_name: self.collection_name.as_ref().into(),
            collection_update_schema: update_schema,
        };
        execute_wrapper!(self, collections_api::update_collection, params)
    }
}
