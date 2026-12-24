# ImportDocumentsParameters

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**batch_size** | Option<**i32**> |  | [optional]
**return_id** | Option<**bool**> | Returning the id of the imported documents. If you want the import response to return the ingested document's id in the response, you can use the return_id parameter. | [optional]
**remote_embedding_batch_size** | Option<**i32**> |  | [optional]
**remote_embedding_timeout_ms** | Option<**i32**> | Timeout (in milliseconds) for fetching remote embeddings. Default: 60000. | [optional]
**remote_embedding_num_tries** | Option<**i32**> | Number of times to retry fetching remote embeddings. Default: 2. | [optional]
**return_doc** | Option<**bool**> |  | [optional]
**action** | Option<[**models::IndexAction**](IndexAction.md)> |  | [optional]
**dirty_values** | Option<[**models::DirtyValues**](DirtyValues.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


