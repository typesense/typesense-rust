//! Natural language search model management.
use crate::{Client, Error, execute_wrapper, models};
use typesense_codegen::apis::nl_search_models_api as api;

/// Created by calling `client.nl_search_models()`.
pub struct NlSearchModels<'a> {
    pub(super) client: &'a Client,
}

impl NlSearchModels<'_> {
    /// Lists all natural language search models.
    pub async fn retrieve(
        &self,
    ) -> Result<Vec<models::NlSearchModelSchema>, Error<api::RetrieveAllNlSearchModelsError>> {
        execute_wrapper!(self, api::retrieve_all_nl_search_models)
    }

    /// Registers a natural language search model.
    pub async fn create(
        &self,
        schema: models::NlSearchModelCreateSchema<'_>,
    ) -> Result<models::NlSearchModelSchema, Error<api::CreateNlSearchModelError>> {
        let params = api::CreateNlSearchModelParams {
            nl_search_model_create_schema: schema,
        };
        execute_wrapper!(self, api::create_nl_search_model, params)
    }
}

/// Created by calling `client.nl_search_model(model_id)`.
pub struct NlSearchModel<'a> {
    pub(super) client: &'a Client,
    pub(super) model_id: &'a str,
}

impl NlSearchModel<'_> {
    /// Retrieves this model's configuration.
    pub async fn retrieve(
        &self,
    ) -> Result<models::NlSearchModelSchema, Error<api::RetrieveNlSearchModelError>> {
        let params = api::RetrieveNlSearchModelParams {
            model_id: self.model_id.into(),
        };
        execute_wrapper!(self, api::retrieve_nl_search_model, params)
    }

    /// Updates this model's configuration.
    pub async fn update(
        &self,
        schema: models::NlSearchModelUpdateSchema<'_>,
    ) -> Result<models::NlSearchModelSchema, Error<api::UpdateNlSearchModelError>> {
        let params = api::UpdateNlSearchModelParams {
            model_id: self.model_id.into(),
            nl_search_model_update_schema: schema,
        };
        execute_wrapper!(self, api::update_nl_search_model, params)
    }

    /// Deletes this model and returns its ID.
    pub async fn delete(
        &self,
    ) -> Result<models::NlSearchModelDeleteSchema, Error<api::DeleteNlSearchModelError>> {
        let params = api::DeleteNlSearchModelParams {
            model_id: self.model_id.into(),
        };
        execute_wrapper!(self, api::delete_nl_search_model, params)
    }
}
