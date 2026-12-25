# CollectionUpdateSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**fields** | Option<[**Vec<models::Field>**](Field.md)> | A list of fields for querying, filtering and faceting | [optional]
**synonym_sets** | Option<**Vec<String>**> | List of synonym set names to associate with this collection | [optional]
**curation_sets** | Option<**Vec<String>**> | List of curation set names to associate with this collection | [optional]
**metadata** | Option<[**serde_json::Value**](.md)> | Optional details about the collection, e.g., when it was created, who created it etc.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


