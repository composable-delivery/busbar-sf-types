# Contributing

We welcome contributions! Here's how you can help:

## Getting Started

- **Questions or Ideas?** Start a [Discussion](../../discussions)
- **Found a Bug?** Open an [Issue](../../issues)
- **Have a Fix or Feature?** We'd love to see it—open an issue first to discuss, then submit a PR

## Where Help is Needed

### Categories and Overlays

The metadata types in this project benefit from rich documentation. We generate types from Salesforce's own metadata definitions, but we can enhance them significantly:

- **Categories**: Organize and classify metadata types in `crates/sf-typegen/`
- **Overlays**: Add additional metadata and documentation that layers on top of generated types

See `missing_categories.json` and `missing_overlays.json` for areas that need attention.

### Documentation Comments

One of the most impactful contributions is enriching the `///` doc comments on structs and their fields. These comments:

- Transfer directly through `schemars` to generated schemas
- Provide context and guidance for users of the generated types
- Help document Salesforce-specific behavior and gotchas

Overlay content in `sf-typegen/overlays.toml` appears in these doc comments: describe a type or field, add a usage example, or clarify a field's purpose. Write it in your own words. Salesforce's documentation is copyrighted, so its text is not copied into this repository.

Each type that has a page in Salesforce's Metadata API Developer Guide links to it. The links come from `sf-typegen/schema/documentation-pages.json`, which holds the URL of each page and no text of the guide. To refresh it:

```bash
curl --fail --silent --show-error --output /tmp/documentation-index.txt \
    https://developer.salesforce.com/docs/llms-platform-obj-meta-tool.txt
cargo run -p sf-typegen --bin documentation_pages -- --index /tmp/documentation-index.txt
./scripts/generate.sh
```

The `Update Salesforce Types` workflow does the same before it regenerates.

## Development

1. Clone the repository
2. Fetch the test fixtures, a submodule: `git submodule update --init`
3. Most changes involve modifying overlay files or adding documentation
4. For code changes, ensure existing tests pass. The tests that parse the fixtures need more features than the default: `cargo test -p busbar-sf-types --features full,dyn-component,registry,scratch-org-settings`

## Questions?

Open a [Discussion](../../discussions) if you're unsure about something or want to discuss an approach before diving in.
