# FieldEmbedModelConfig

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**model_name** | **String** |  | 
**api_key** | Option<**String**> |  | [optional]
**url** | Option<**String**> |  | [optional]
**access_token** | Option<**String**> |  | [optional]
**refresh_token** | Option<**String**> |  | [optional]
**client_id** | Option<**String**> |  | [optional]
**client_secret** | Option<**String**> |  | [optional]
**project_id** | Option<**String**> |  | [optional]
**region** | Option<**String**> | GCP region of the Vertex AI model. Default: `us-central1`. | [optional]
**service_account** | Option<[**models::FieldEmbedModelConfigServiceAccount**](Field_embed_model_config_service_account.md)> |  | [optional]
**document_task** | Option<**String**> | GCP task type used when embedding documents. Default: `RETRIEVAL_DOCUMENT`. | [optional]
**query_task** | Option<**String**> | GCP task type used when embedding queries. Default: `RETRIEVAL_QUERY`. | [optional]
**indexing_prefix** | Option<**String**> |  | [optional]
**query_prefix** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


