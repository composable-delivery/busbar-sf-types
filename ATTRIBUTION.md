# Attribution

This repository contains automatically generated Rust types derived from Salesforce metadata definitions. This document specifies the required attributions.

## Source Material

The types in this crate are generated from:

- **npm Package**: [@salesforce/types](https://www.npmjs.com/package/@salesforce/types)
- **Source Repository**: [forcedotcom/wsdl](https://github.com/forcedotcom/wsdl)
- **Original License**: BSD-3-Clause
- **Copyright**: Salesforce, Inc.

## Packaging Types

The types of the `packaging` module are generated from:

- **npm Package**: [@salesforce/packaging](https://www.npmjs.com/package/@salesforce/packaging)
- **Source Repository**: [forcedotcom/packaging](https://github.com/forcedotcom/packaging)
- **Original License**: Apache-2.0
- **Copyright**: Salesforce, Inc.

## Object Describes

The records of the `sobjects` module, and the picklist values of the packaging records, are generated from the describe results of standard objects that an org returns, kept in `sf-typegen/describe/`:

- **Source**: the sObject describe of the REST and Tooling APIs of one Salesforce org
- **Kept**: the names, types and capabilities of the fields of the objects listed; no record of the org

## Documentation Links

A generated type links to its page of the Metadata API Developer Guide. The links are read from the index of pages Salesforce publishes at `https://developer.salesforce.com/docs/llms-platform-obj-meta-tool.txt`:

- **Kept**: `sf-typegen/schema/documentation-pages.json` holds the title of the guide and the URL of each page
- **Not kept**: no text of the documentation is in this repository or in the crate
- **Copyright**: the documentation is © Salesforce, Inc.

## Metadata Type Registry

The table of metadata types in the `registry` module is generated from a file of Salesforce's source-deploy-retrieve library:

- **File**: `metadataRegistry.json`, copied unchanged into `sf-typegen/registry/source-deploy-retrieve/` with the project's `LICENSE.txt` and a `SOURCE` file naming the commit
- **File**: `presets/decomposePermissionSetBeta.json`, a beta preset of the library, copied unchanged from the same commit into `sf-typegen/registry/source-deploy-retrieve/presets/`; `sf-typegen/schema/list-semantics.toml` cites its unique-id elements
- **File**: `presets/decomposePermissionSetBeta.json`, a beta preset of the library, copied unchanged from the same commit into `sf-typegen/registry/source-deploy-retrieve/presets/`; `sf-typegen/schema/list-semantics.toml` cites its unique-id elements
- **Source Repository**: [forcedotcom/source-deploy-retrieve](https://github.com/forcedotcom/source-deploy-retrieve)
- **Original License**: Apache-2.0
- **Copyright**: Salesforce, Inc.

## Metadata Type Requirements

The file `sf-typegen/schema/type-requirements.json`, which lists the scratch org features and settings each metadata type needs, is read from Salesforce's Metadata Coverage Report:

- **Page**: `https://developer.salesforce.com/docs/success/metadata-coverage-report/references/metadata-types/v<version>/metadata-types.html`, saved from a browser as HTML
- **Source**: the page is Salesforce documentation; no licence is stated here for it
- **Copyright**: © Salesforce, Inc.
- **Kept**: the file holds type names and the feature names and setting keys of their sample scratch org definitions; the page is not copied into the repository

## Test Fixtures

The tests and benchmarks of `busbar-sf-types` parse the metadata documents of [composable-delivery/sf-metadata-fixtures](https://github.com/composable-delivery/sf-metadata-fixtures): the Metadata API retrieves of one scratch org at API versions 66.0, 67.0 and 68.0.

- **Where**: `crates/sf-types/tests/fixtures/` is a git submodule of that repository; no fixture file is committed to this one
- **Sources and licences**: the `ATTRIBUTION.md` of that repository names where the org's metadata comes from, with each source's commit and licence
- **Cited, not copied**: `sf-typegen/schema/omissions.toml` cites by URL files of [forcedotcom/source-deploy-retrieve](https://github.com/forcedotcom/source-deploy-retrieve) (Apache-2.0) and [SalesforceFoundation/NPSP](https://github.com/SalesforceFoundation/NPSP) (BSD-3-Clause) that hold an element the retrieves do not
- **Packaging**: the fixtures are not part of the published crate

## Codegen Tooling

The Rust code generation infrastructure is provided by:

- **Maintainer**: Muselab LLC
- **License**: BSD-3-Clause (see [LICENSE](LICENSE))

## Attribution Requirements

This entire project is licensed under BSD-3-Clause. When using this crate, you should provide attribution to:

1. **Salesforce, Inc.** and the [forcedotcom/wsdl](https://github.com/forcedotcom/wsdl) project as the original source of the metadata definitions
2. **Muselab LLC** for the Rust codegen tooling and this repository

### Example Attribution

**In documentation or README**:
```markdown
This project uses Rust types automatically generated from Salesforce metadata definitions.

Source: [forcedotcom/wsdl](https://github.com/forcedotcom/wsdl)  
Generated by: [busbar-sf-types](https://github.com/composable-delivery/busbar-sf-types)  
License: BSD-3-Clause
```

**In LICENSE/NOTICE file**:
```
This product includes types automatically generated from Salesforce metadata
definitions provided by forcedotcom/wsdl (https://github.com/forcedotcom/wsdl).

Licensed under BSD-3-Clause
Codegen by Muselab LLC
```

## Version Tracking

The crate has its own version; it does not follow the version of `@salesforce/types`. The versions of the npm packages a release was generated from are those `package-lock.json` holds at the release's commit, and `busbar_sf_types::API_VERSION` is the Salesforce API version of the types.

## License

This entire project (codegen tooling, generated types, and build infrastructure) is licensed under BSD-3-Clause. See [LICENSE](LICENSE) for full details.
