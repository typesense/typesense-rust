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
}
