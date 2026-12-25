# MultiSearchSearchesParameter

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**union** | Option<**bool**> | When true, merges the search results from each search query into a single ordered set of hits. | [optional][default to false]
**remove_duplicates** | Option<**bool**> | When `union` is true, keeps only the highest-ranked hit of a document that more than one search returns. Ignored when the searches use `group_by`.  | [optional][default to true]
**searches** | [**Vec<models::MultiSearchCollectionParameters>**](MultiSearchCollectionParameters.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


