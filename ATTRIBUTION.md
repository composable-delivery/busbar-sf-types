# Attribution

`busbar-sf-types` holds Rust types generated from Salesforce metadata definitions. This document names each source, the modules generated from it, and the licence and copyright notice the source carries.

## Licence of this project

`busbar-sf-types` is licensed under `MIT OR Apache-2.0`, at your option: see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE), copyright Muselab LLC.

## Upstream notice

The npm packages `@salesforce/types`, `@salesforce/packaging` and `@salesforce/source-deploy-retrieve` each ship a `LICENSE.txt` with the Apache License, Version 2.0, and this notice:

> Copyright (c) 2026 Salesforce, Inc.
> All rights reserved.

The full text is in [licenses/Salesforce-LICENSE.txt](licenses/Salesforce-LICENSE.txt), copied from `@salesforce/types` 1.9.0; the files of the other two packages differ from it only by a final blank line.

## Metadata Types

The types of the `metadata`, `settings`, `common`, `cross_category` and `uncategorized` modules are generated from the TypeScript declarations of:

- **npm Package**: [@salesforce/types](https://www.npmjs.com/package/@salesforce/types) (`lib/metadata.d.ts`)
- **Licence declared in `package.json`**: BSD-3-Clause
- **Licence file the package ships (`LICENSE.txt`)**: Apache-2.0
- **Copyright**: Salesforce, Inc.

## Metadata WSDL Additions

Some types and elements of those modules that the declarations do not have are read from the Metadata API WSDL of scratch orgs, kept as names and types in `sf-typegen/schema/wsdl-additions.json`.

## API Version Availability

The table behind the `api-versions` feature is generated from the `describeMetadata` and `describeValueType` replies of one org at each supported API version, kept in `sf-typegen/schema/api-versions.json`.

## Packaging Types

The types of the `packaging` module are generated from:

- **npm Package**: [@salesforce/packaging](https://www.npmjs.com/package/@salesforce/packaging)
- **Source Repository**: [forcedotcom/packaging](https://github.com/forcedotcom/packaging)
- **Licence**: Apache-2.0 (see the upstream notice above)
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
- **File**: `presets/decomposePermissionSetBeta.json`, a beta preset of the library, copied unchanged from the same commit into `sf-typegen/registry/source-deploy-retrieve/presets/` with a `SOURCE` file naming the commit; the generator reads the sets its child types state from it as it does from the registry
- **Source Repository**: [forcedotcom/source-deploy-retrieve](https://github.com/forcedotcom/source-deploy-retrieve)
- **Licence**: Apache-2.0 (see the upstream notice above)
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

## Version Tracking

The crate has its own version; it does not follow the version of `@salesforce/types`. The versions of the npm packages a release was generated from are those `package-lock.json` holds at the release's commit, and `busbar_sf_types::API_VERSION` is the Salesforce API version of the types.
