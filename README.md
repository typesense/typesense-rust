# Typesense (rust library)

[![Crate](https://img.shields.io/crates/v/typesense.svg)](https://crates.io/crates/typesense)
[![API](https://docs.rs/typesense/badge.svg)](https://docs.rs/typesense)

Community-maintained Rust client library for Typesense | Work In Progress &amp; Help Wanted!

```shell
cargo add typesense
```

[Typesense](https://typesense.org) is an open source search engine for developers and AI agents. It combines typo-tolerant keyword search with vector, semantic, hybrid, and geo search through one REST API. The quickest way to get a server is [Typesense Cloud](https://cloud.typesense.org), which runs it as a managed cluster. The server is open source, so you can also self-host it.

## Documentation

- [Typesense API reference](https://typesense.org/docs/latest/api/): every endpoint.
- [Rust client reference](https://docs.rs/typesense): the crate's API docs on docs.rs.
- [Build a search application](https://typesense.org/docs/guide/building-a-search-application.html): a walk-through from creating a collection to the first search.
- [llms.txt](https://typesense.org/docs/llms.txt): an index of the documentation for LLMs and coding agents. [llms-full.txt](https://typesense.org/docs/llms-full.txt) has the whole documentation in one file.

## Get a Typesense server

To use this client you need a Typesense host and an API key.

- **Typesense Cloud:** a managed cluster, with no servers to run or upgrade. [Create a cluster](https://cloud.typesense.org), then generate API keys from the cluster's page. Your nodes look like `xxx.a1.typesense.net`, on port `443` over `https`. A new account can start with a free-tier cluster.
- **Self-hosted:** run the open source server on your own infrastructure. With Docker:

  ```shell
  docker run -p 127.0.0.1:8108:8108 -v "$(pwd)/typesense-data:/data" typesense/typesense:30.2 \
    --data-dir /data --api-key=xyz --enable-cors
  ```

  Your node is then `localhost`, on port `8108` over `http`. See the [installation guide](https://typesense.org/docs/guide/install-typesense.html) for packages and binaries.

Both run the same server and API, so this client works the same with either.

## Collection schema derive

Apply `#[derive(Typesense)]` to any struct you want to index in Typesense. The macro generates:

- a `collection_schema()` definition based on your struct fields and attributes.
- a `{struct_name}Partial` struct for partial updates of Typesense documents.

### Quick example

```rust
#[derive(Typesense, Serialize, Deserialize)]
#[typesense(
    collection_name = "mega_products",
    default_sorting_field = "price",
    symbols_to_index = ["+", "-"]
)]
struct MegaProduct {
    id: String,

    #[typesense(infix, stem)]
    title: String,

    #[typesense(facet)]
    brand: String,

    #[typesense(sort)]
    price: f32,

    #[typesense(rename = "product_name", sort = true)]
    #[serde(rename = "product_name")]
    official_name: String,
}

// update a Typesense document using the generated partial struct
let update_payload = MegaProductPartial {
    price: Some(25.99),
    ..Default::default()
};

let result = client
    .collection::<MegaProduct>()
    .document("product-1")
    .update(&update_payload, None)
    .await;
```

### Supported collection parameters

| Key                     | Type            | Description / Notes                                                                                                                         |
| ----------------------- | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `collection_name`       | string          | Defaults to the struct name in lowercase                                                                                                    |
| `default_sorting_field` | string          | Must match the field name after `rename` if used                                                                                            |
| `enable_nested_fields`  | bool            | Enables Typesense nested field support                                                                                                      |
| `token_separators`      | list of strings | List of symbols or special characters to be used for splitting the text into individual words in addition to space and new-line characters. |
| `symbols_to_index`      | list of strings | List of symbols or special characters to be indexed.                                                                                        |

### Supported field parameter

| Attribute     | Type    | Description / Notes                                                                                                   |
| ------------- | ------- | --------------------------------------------------------------------------------------------------------------------- |
| `facet`       | bool    | Enable faceting for the field                                                                                         |
| `sort`        | bool    | Marks the field as sortable                                                                                           |
| `index`       | bool    | Whether to index the field in memmory                                                                                 |
| `store`       | bool    | Whether to store the field on disk                                                                                    |
| `infix`       | bool    | Enables infix search                                                                                                  |
| `stem`        | bool    | Values are stemmed before indexing in-memory.                                                                         |
| `range_index` | bool    | Enables an index optimized for range filtering on numerical fields                                                    |
| `optional`    | bool    | Fields with type `Option<T>` are optional in the generated Typesense schema. Setting this attribute will override it. |
| `num_dim`     | integer | Set this to a non-zero value to treat a field of type `float[]` as a vector field.                                    |
| `locale`      | string  | Locale for text processing                                                                                            |
| `vec_dist`    | string  | Distance metric to be used for vector search                                                                          |
| `reference`   | string  | Name of a field in another collection to be used for JOINs                                                            |
| `type`        | string  | Override the field type in Typesense                                                                                  |
| `rename`      | string  | Rename the field in the Typesense schema                                                                              |
| `flatten`     | --      | Generate Typesense field schemas for a nested struct                                                                  |
| `skip`        | --      | Skips this field in the Typesense schema                                                                              |

All boolean attributes can be either set to `true` using shorthand flags or explicitly set a value `=true/false`. Example:

```rust
#[typesense(facet)]
brand: String,

#[typesense(facet = false)]
weight: f32,
```

#### Indexing nested objects

When you have fields that are also structs, you need to mark all structs with `#[derive(Typesense)]`. The generated Typesense schema for those fields will have type of `object` (or `object[]` if the field is a vector).

Applying `#[typesense(flatten)]` on a field will expand the nested field schemas into the parent.

```rust
#[typesense(flatten)]
supplier: SupplierInfo,
```

If the field has a rename:

```rust
#[typesense(flatten, rename = "logistics_data")]
logistics: Logistics,
```

flattened fields become `logistics_data.field_name`.

`#[typesense(flatten, skip)]` produces only the flattened fields and omits the parent object field.

#### Nested objects example:

```rust
#[derive(Typesense, Serialize, Deserialize)]
struct ProductDetails {
    #[typesense(facet)]
    part_number: String,
    #[typesense(skip)]
    description: String,
}

#[derive(Typesense, Serialize, Deserialize)]
#[typesense(
    collection_name = "mega_products",
)]
struct MegaProduct {
    #[typesense(flatten)]
    details: ProductDetails,
}
```

Will generate this schema:

```jsonc
{
    "name": "mega_products"
    "fields": [
        {"name": "details", "type": "object"}, // <-- `#[typesense(flatten, skip)]` will omit this field
        {"name": "details.part_number", "type": "string", "facet": true}
        // `description` is skipped
    ],
}
```

## Using Typesense with AI coding agents

Coding agents write better Typesense code when they read the current docs instead of relying on training data.

- Add this to your project's `AGENTS.md` (or `CLAUDE.md`, `.cursor/rules`, or your agent's equivalent):

  ```markdown
  This project uses Typesense through the typesense Rust client (https://github.com/typesense/typesense-rust).
  - Docs index for agents: https://typesense.org/docs/llms.txt
  - Rust usage: https://github.com/typesense/typesense-rust#readme (the Typesense docs have no Rust code samples)
  - Use a search-only API key in any client-side code; keep the admin key on the server.
  ```

- If you use Typesense Cloud, connect your agent to the [Typesense Cloud MCP server](https://typesense.org/docs/guide/typesense-cloud/mcp-server.html) so it can create clusters and collections, import and search data, and manage API keys, within the permissions you grant when you connect it. In Claude Code, add the server:

  ```shell
  claude mcp add --transport http typesense-cloud https://cloud.typesense.org/mcp/v1
  ```

  Then open a new Claude Code session, run `/mcp`, select `typesense-cloud`, and choose Authenticate. The guide covers Codex, Cursor, VS Code, ChatGPT, and other MCP clients.

## Development

When updating or adding new parameters and endpoints, make changes directly in the [Typesense API spec repository](https://github.com/typesense/typesense-api-spec).

Once your changes are merged, you can update this project as follows (you can also run tasks individually):

```bash
cargo xtask fetch preprocess code-gen
```

This will:

- Download the latest API spec.
- Write it to our local [`openapi.yml`](./openapi.yml).
- Preprocess it into [`preprocessed_openapi.yml`](./preprocessed_openapi.yml).
- Regenerate the `/typesense_codegen` crate.

The preprocessing step does two things:

- Flatten the URL params defined as objects into individual URL parameters (in [`preprocess_openapi.rs`](xtask/src/preprocess_openapi.rs))
- Inject OpenAPI vendor attributes (e.g., generic parameters, schema builders) into the spec before code generation (in [`add_vendor_attributes.rs`](./xtask/src/add_vendor_attributes.rs))

You can also run `code-gen` directly through Docker:

```
docker run --rm \
    -v $PWD:/local openapitools/openapi-generator-cli generate \
    -i /local/preprocessed_openapi.yml \
    -g rust \
    -o /local/typesense_codegen \
    -t /local/openapi-generator-template \
    --additional-properties library=reqwest \
    --additional-properties supportMiddleware=true \
    --additional-properties useSingleRequestParameter=true
```

### Testing

Make sure you have a Typesense server up and running:

```bash
docker compose up
```

Then run this command in the root folder to run the integration tests:

```bash
cargo test-clean -- --all-features
```

This is an alias command which will run a script to clean up your Typesense server after the tests finish. You can pass any arguments of `cargo test` after the `--`.

To run test for wasm (chrome, headless):

```bash
cargo test-clean --wasm
```

If you'd like to contribute, please join our [Slack Community](https://typesense.link/slack-community) and say hello!
