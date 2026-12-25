# ExportDocumentsParameters

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**filter_by** | Option<**String**> | Filter conditions for refining your search results. Separate multiple conditions with &&. | [optional]
**include_fields** | Option<**String**> | List of fields from the document to include in the search result | [optional]
**exclude_fields** | Option<**String**> | List of fields from the document to exclude in the search result | [optional]
**batch_size** | Option<**i32**> | Number of documents the server reads and sends per chunk of the response. A larger value speeds up the export, but the server holds each chunk in memory. The default is 100. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


