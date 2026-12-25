---
id: sobjects-record-id-values
name: Typed sObject records, record IDs and checked values
status: preview
cargo_features: ["none (vocabulary of sobjects, record_id, text, temporal_value, DurationDays, Features)", text-pattern, origin, sobject-active-scratch-org, sobject-apex-class, sobject-apex-trigger, sobject-organization, sobject-package-install-request, sobject-permission-set, sobject-permission-set-assignment, sobject-scratch-org-info, sobject-subscriber-package-version, sobject-user, all-sobjects]
in_default: false
in_full: true
modules: ["busbar_sf_types::sobjects", "busbar_sf_types::record_id", "busbar_sf_types::values", "busbar_sf_types::text", "busbar_sf_types::temporal_value"]
introduced: { release: 0.0.2, prs: [113, 129] }
changed:
  - { release: 0.0.2, pr: 113, summary: "0ebc484e: sobjects::DateTime reads exactly RFC 3339 and basic-offset forms with a matching schema pattern; public parse errors become #[non_exhaustive]" }
  - { release: 0.0.2, pr: 113, summary: "65d4b80b: sobjects::FieldType becomes a closed DeclaredEnum; an undeclared describe type is an error" }
  - { release: 0.0.2, pr: 113, summary: "951feafe: temporal_value::TemporalValue replaces date_or_timestamp; a date is written back as the text it was read from" }
  - { release: 0.0.2, pr: 113, summary: "4052fb4f and 2747c1a4: module docs and lib.md rewritten" }
  - { release: 0.0.2, pr: 129, summary: "text module (ObjectName, FieldPath, Formula) and sf-typegen/schema/text-kinds.toml type 17 string fields of generated metadata" }
  - { release: 0.0.2, pr: pending, summary: "full now enables it: full is every feature of the crate, checked by sf-typegen/tests/it/feature_groups.rs" }
  - { release: 0.0.2, pr: pending, summary: "all-sobjects groups the ten sobject-* features" }
docs:
  - CHANGES-0.0.2.md
  - crates/sf-types/src/lib.md
  - crates/sf-types/src/sobjects/mod.rs
  - docs/reference/modules.md
  - docs/reference/features.md
  - docs/how-to/choose-features.md
  - docs/how-to/upgrade-from-0-0-1.md
  - sf-typegen/schema/text-kinds.toml
  - README.md
tests:
  - crates/sf-types/tests/rest_responses.rs
  - crates/sf-types/tests/secret_redaction.rs
  - crates/sf-types/tests/it/record_id.rs
  - crates/sf-types/tests/it/values/
  - crates/sf-types/tests/it/sobjects/
  - crates/sf-types/tests/it/temporal_value.rs
  - crates/sf-types/tests/text_values.rs
  - crates/sf-types/tests/text_kinds/main.rs
  - crates/sf-types/tests/undeclared_values.rs
  - sf-typegen/tests/it/committed_sobjects.rs
  - sf-typegen/tests/it/sobjects/
benches: []
depends_on: [type-generation-and-coverage, json-and-schemars, typed-xml-documents]
---
# Typed sObject records, record IDs and checked values

## What it is

Typed records for ten standard Salesforce objects. They are generated from Tooling and REST
describes at API 68.0 and sit beside small hand-written value types: a checked record ID, checked
strings (user name, org name, origin, a pattern), a date-or-time value, and three newtypes for
string fields that hold an object name, a field path or a formula. Everything here is new in
0.0.2. Two exceptions are breaking changes to types that existed in 0.0.1. `PackageInstallRequest`
and `SubscriberPackageVersion` in `packaging::packages` are now the generated records. The `text`
and `TemporalValue` types also replace `String` and `serde_json::Value` fields in generated
metadata.

The vocabulary below is always compiled (crates/sf-types/src/lib.rs:223-237). The rest is behind
the gates named.

- `sobjects`: the traits `Record`, `RecordField` and `NewRecord`; `SObjectDescriptor` and the
  field descriptors; `FieldType`, `Address`, `Location`, `DateTime`, `TimeOfDay`; `Picklist<V>`
  (`Unrecognized(Unlisted<V>)` keeps text the snapshot does not list, sobjects/picklist.rs:116-120);
  `Reference`, `Children`; and `catalog()`.
- Per object, each module is behind `sobject-<kebab name>` (crates/sf-types/Cargo.toml:314-323).
  It holds:
  - `<Object>`, with every field an `Option` and `id: Option<RecordId>`
    (sobjects/scratch_org_info.rs:55-58);
  - `New<Object>`, except Organization and SubscriberPackageVersion;
  - `<Object>Field`, `<Object><Field>Value` (closed picklist enums), `<OBJECT>_SOBJECT_DESCRIPTOR`;
  - `references::*` and `children::*`, typed only when the target's feature is on;
  - `<Object>WithoutSecrets` (ScratchOrgInfo, PackageInstallRequest).
  A record that holds a secret field has a `secrecy::SecretString` field and derives neither
  `Serialize` nor `JsonSchema` (scratch_org_info.rs:53 vs :298).
- Objects: ActiveScratchOrg, ApexClass, ApexTrigger, Organization, PackageInstallRequest,
  PermissionSet, PermissionSetAssignment, ScratchOrgInfo, SubscriberPackageVersion, User.
- `record_id`: `RecordId` (15 or 18 characters, `key_prefix()`, `as_case_sensitive_str()`), `KeyPrefix`,
  and the errors `ParseRecordIdError` and `ParseKeyPrefixError`.
- `values`: `DurationDays` and `Features` are always compiled. `Username`, `OrgName` and
  `TextPattern` need `text-pattern` (adds `regex`). `Origin` needs `origin` (adds `url` and `http`,
  and implies `text-pattern`) (Cargo.toml:227-229).
- `text`: `ObjectName`, `FieldPath`, `Formula`, and `FieldDescriptor::text_kind()`.
- `temporal_value::TemporalValue`: a date, a timestamp or a time, backed by `jiff`.
- Feature pulls: `sobject-scratch-org-info` brings in `secrecy`, `origin` and `text-pattern`.
  `sobject-user` brings in `text-pattern`. The two packaging objects bring in `packaging`
  (Cargo.toml:318-321).
- `default` (`["common"]`) turns on none of `text-pattern`, `origin` or a `sobject-*`; `full`
  turns on all of them, and `all-sobjects` the ten `sobject-*`. They are listed only for docs.rs (:536-547) and in CI feature sets.

## Jobs to be done

1. **Rust tool builder** (CLI or API client author). When I deserialize Tooling or REST query
   results for scratch orgs, package versions or users, I want compile-checked records whose
   restricted picklists survive values Salesforce adds later, so I can stop hand-writing serde
   structs that break on a new value. Evidence: busbar-sf-api 0.0.2's published README shows
   hand-written `#[serde(rename = "Id")]` structs ([README](https://docs.rs/crate/busbar-sf-api/0.0.2/source/README.md));
   for lossless picklists see sobjects/picklist.rs:116.
2. **ISV packaging / CI engineer**. When my pipeline creates scratch orgs and installs package
   versions, I want typed create payloads (`NewScratchOrgInfo` with `OrgName` and `DurationDays`)
   and typed status enums, so I can catch a bad field or value before a job burns a scratch org.
   Evidence: the object list matches the DX/2GP lifecycle (inference; CHANGES does not state why
   these ten were chosen).
3. **Platform / DevOps team**. When I log or persist org and install-request records, I want
   secret fields that cannot be serialized and print redacted, so I can keep auth codes and tokens
   out of CI logs and artifacts. Evidence: Salesforce removed secrets from `sf org display`
   output in 2026 ([forcedotcom/cli#3560](https://github.com/forcedotcom/cli/issues/3560)). I
   found no documented leak of ScratchOrgInfo secrets specifically, so this is inference.
4. **Integration / data engineer**. When I join or route records across systems, I want one
   validated ID type with its key prefix, so I can avoid treating the 15 and 18 character forms
   of one ID as different and send each ID to the right object. Evidence: Salesforce help on
   15/18 character IDs ([help](https://help.salesforce.com/HTViewSolution?id=000005288)).
   `RecordId` equality treats the two forms of one ID as equal; the example asserts it.
5. **AI-agent / MCP builder**. When I expose Salesforce operations as tool calls, I want the JSON
   Schema of each argument (pattern, origin, picklist) to come from the same types that validate
   it in Rust, so the model's arguments are checked before they reach an org. Evidence: the
   `schemars` derives on the non-secret types (scratch_org_info.rs:299). That the patterns match
   `FromStr` is stated by CHANGES and was not verified for every type.

## What you can build on it

- **busbar-sf-api typed layer.** Examples: `query::<ScratchOrgInfo>()`, `create(NewPermissionSetAssignment)`
  and `RecordId` in REST and Bulk results. Today busbar-sf-api pins 0.0.2 (Cargo.toml:133) with
  `common, custommetadata, integration, layouts, objects, settings` (:87). It uses no `sobject-*`,
  `text-pattern` or `origin` feature, and has no reference to `sobjects`, `record_id`, `values`,
  `text` or `RecordId` in its sources (grep, 2026-12-23). sf-auth has its own `ReplyInstanceUrl`
  (crates/sf-auth/src/lib.rs:54), which might adopt `values::Origin`. That is a candidate, not
  something I checked.
- **A Rust MCP server for the DX lifecycle**: scratch org, package install and permission-set
  assignment tools, with schemas from these types. The official `@salesforce/mcp` is Node, and it
  lists scratch-org tools as non-GA
  ([docs](https://developer.salesforce.com/docs/platform/sfdx-dev/guide/sfdx-dev-mcp.html)).
- **CI gate.** It polls `PackageInstallRequest.status` and fails on `Picklist::Unrecognized`, or on
  an ID whose key prefix is not the expected object.
- **Audit export.** It writes `ScratchOrgInfoWithoutSecrets`, `ActiveScratchOrg` and
  `PermissionSetAssignment` as JSON that cannot carry secrets.
- **Test fixtures.** A mock server that returns typed records for sf-api tests.

## How it compares

- [rustforce](https://docs.rs/rustforce): no generated sObject types, and a generic
  `QueryResponse<T>`. Search snippets describe [cirrus](https://docs.rs/crate/cirrus/) and
  [force](https://docs.rs/crate/force/latest) as offering typed objects. I did not verify that.
- TypeScript: [jsforce](https://jsforce.github.io/blog/posts/20191216-jsforce20-alpha-preview-with-schema-type-feature.html)
  `jsforce-gen-schema`, [ts-force](https://github.com/ChuckJonas/ts-force) and
  [@forcetrails/sobject-types](https://github.com/rahulgawale/sobject-types) generate types from a
  connected org's describe, for any object including custom objects.
- Table stakes: typed structs for standard objects.
- Differentiated (inference):
  - secret-bearing records that cannot be serialized;
  - lossless `Picklist`;
  - `RecordId` and `KeyPrefix`;
  - a feature flag per object;
  - field descriptors usable at run time;
  - one Rust type per object shared with the `packaging` declarations (sobjects/mod.rs:40-50).
- Behind the alternatives:
  - only ten objects;
  - no custom objects;
  - no per-org generation exposed to users;
  - pinned to a single API 68.0 describe.

## History

| Release | PR | Change |
|---|---|---|
| 0.0.2 | #113 (authored on its branch, 2378a9fc, 2026-11-18) | `sobjects`, `record_id` and `values` added, with the sf-typegen sobject pipeline |
| 0.0.2 | #113 (2747c1a4, 0ebc484e, 2026-11-25) | Doc wording; `DateTime` limited to RFC 3339 and basic-offset forms; parse errors made non-exhaustive |
| 0.0.2 | #113 (65d4b80b, 2026-12-01) | `FieldType` closed as a `DeclaredEnum`; `tests/undeclared_values.rs` |
| 0.0.2 | #113 (951feafe, 2026-12-07) | `temporal_value.rs` added (it replaces `date_or_timestamp`) |
| 0.0.2 | #113 (4052fb4f, 2026-12-08) | lib.md and module docs written |
| 0.0.2 | #129 (stacked on #128's branch, merged 2026-12-10; to main via #113 on 2026-12-13) | `text` module, `text-kinds.toml`, `text_kinds` and `text_values` tests |

`git log v0.0.1..main` shows no commit to these source paths after #113. Not verified: whether the
#154 (1.9.0) regeneration changed any `text-kinds.toml` field in generated metadata.

## Evidence

- Tests:
  - `tests/it/record_id.rs`, with a proptest;
  - `tests/it/values/{duration_days,features,org_name,origin,username}.rs`;
  - `tests/it/sobjects/{catalog,date_time,descriptor_builders,field_type,picklist,record_fields,time_of_day,permission_set_assignment}.rs`,
    with `proptest-regressions/sobjects/date_time.txt`;
  - `tests/it/temporal_value.rs`;
  - `tests/text_values.rs`;
  - `tests/text_kinds/main.rs`, which needs `all-types` (Cargo.toml:112-115) and parses each retrieved
    value of a text-kinds field as its type;
  - `tests/undeclared_values.rs`.
- Generator: `sf-typegen/tests/it/committed_sobjects.rs` checks that the committed records match
  the generator output, plus `sf-typegen/tests/it/sobjects/*`.
- Doc tests: sobjects/mod.rs has an example near line 58, gated on `permissions` and
  `sobject-permission-set`.
- Benches: none. No file in `crates/sf-types/benches` or `examples` names `sobjects`, `RecordId`,
  `TextPattern`, `TemporalValue` or `ObjectName` (git grep on main).
- Gap: the tests use synthetic JSON or describe-derived data. No corpus of real REST or Tooling
  JSON from an org is deserialized into the records. Not exhaustively confirmed.

## Documentation state

- **Exists:**
  - CHANGES-0.0.2.md "New: sobjects, record_id and values" (about :390-:428), and the breaking
    tables at about :72-:83 and :214-:224 (PackageInstallRequest);
  - lib.md module table :86-:90 and features :118, :123-:124;
  - docs/reference/modules.md:26-29, docs/reference/features.md, docs/how-to/choose-features.md;
  - the sobjects/mod.rs rustdoc: an item table, relationships, one type per object;
  - the header of text-kinds.toml.
- **Wrong:** README.md:36 says `sobjects` is "written by hand", but README.md:25 says the object
  modules of `sobjects` are generated. Only the vocabulary files are written by hand.
- **Missing from docs/reference/modules.md:** the `text` module. lib.md:88 lists it.
- **Upgrade guide incomplete:** docs/how-to/upgrade-from-0-0-1.md:27 says "A date is a
  `TemporalValue`". It does not cover:
  - the 17 `String` to `ObjectName`, `FieldPath` or `Formula` changes, where the name types refuse
    empty or non-API-name text and have no `Default`;
  - the field-by-field changes to `PackageInstallRequest` and `SubscriberPackageVersion`
    (`String` to `Option<RecordId>` and `Option<sobjects::DateTime>`, required to `Option`,
    `serde_json::Value` to `Picklist`), which CHANGES lists at about :216-:224.
- **No tutorial or how-to:** nothing for reading a REST or Tooling result into a record,
  building a `New<Object>`, using `WithoutSecrets`, or routing by `KeyPrefix`.
- **Not stated:**
  - how a record behaves against an org on an API version other than 68.0;
  - whether unknown JSON keys are refused or ignored by records (the strict refusal of #160/#161
    concerns metadata documents);
  - the compile cost of each `sobject-*` feature.
- **Asymmetry to document:** `User.username` is `Option<String>` (sobjects/user.rs:63), but
  `NewUser.username` is `values::Username` (:1513).

## Gaps and risks

- Only ten objects. There is no path to a custom object or to any other standard object, and
  `sf-typegen` is not presented as a tool for users.
- `PackageInstallRequest` and `SubscriberPackageVersion` changed shape from 0.0.1. Every field is
  now an `Option` and the structs are `#[non_exhaustive]`. Code that built them with literals, or
  read required fields, breaks.
- The name clash `sobjects::permission_set::PermissionSet` vs the root metadata `PermissionSet`
  needs a module-qualified import (sobjects/mod.rs:52-60).
- A secret-bearing record cannot be serialized, so there is no round trip. Users must convert to
  `<Object>WithoutSecrets`. Whether a `From` or other conversion exists was not verified.
- `Picklist` is lenient: unknown text is kept. Generated metadata enums and `FieldType` are strict:
  unknown text is an error (65d4b80b). A user moving between the two will see different behavior.
- `TemporalValue` refuses a timestamp with no offset. `...+0000` and `...Z` compare unequal
  because it keeps the text as read. That is surprising for comparison and deduplication.
- `Formula` accepts any text and has no grammar.
- Compile size: permission_set.rs is about 38.6k lines, user.rs 12.8k, organization.rs 8.3k
  (report figures, not re-counted). No per-feature build time is measured.
- `text-pattern` pulls in `regex`, and `origin` pulls in `url` and `http`. This matters for wasm
  consumers such as sf-wasm-types (not verified that it uses them).

## Benchmark needs

None exist today. Suggested, all with criterion inside the existing benches layout:

- `RecordId::from_str` for 15 and 18 character input, and its 15-to-18 conversion and
  `key_prefix()`, at 1, 10k and 1M IDs. These are hot loops in Bulk API result processing.
- Deserializing REST/Tooling query pages into records:
  - 200 and 2,000 records per page;
  - narrow `SELECT Id, Name` vs all fields;
  - User (about 100+ fields) vs PermissionSet (very wide) vs PermissionSetAssignment (narrow);
  - compared against `serde_json::Value` and a hand-written struct.
- `Picklist` deserialize when listed vs `Unrecognized`, and `Username`/`OrgName`/`TextPattern`/
  `Origin` parse cost (regex compilation once vs per call).
- `TemporalValue` and `DateTime` parse and write, across date, timestamp and time forms.
- `text_kinds`: the cost of `ObjectName`/`FieldPath` checks on the retrieved corpus, compared with
  a plain `String`.
- Compile time and rlib size per `sobject-*` feature, and for all ten, tracked in CI. The crate's
  own note that documenting every feature needs about 10 GB (Cargo.toml near :530) says this cost
  is real.

## Open questions for the maintainers

1. What is the intended path for objects outside the ten, including custom objects: more features
   here, `sf-typegen` as a user tool, or a separate crate?
2. Settled: `RecordId` treats the 15 and 18 character forms of one ID as equal (record_id.rs;
   asserted in the example and stated on the how-to page).
3. Records ignore unknown JSON keys, unlike metadata documents; the how-to page says so. Should
   the rustdoc of `sobjects` say it too, and should the docs tell users to call REST at a
   supported API version, which newer orgs still serve?
4. Settled for 0.0.2: `full` includes `text-pattern`, `origin` and the `sobject-*` features,
   and `all-sobjects` names the ten.
5. Why is `User.username` a `String` while `NewUser.username` is a `Username`?
6. Will busbar-sf-api's next release adopt `RecordId`, the records and `Origin`? If so, which
   feature set will it enable, and should its pinned rev move past 6092b3e2?
7. Should `TemporalValue` offer a comparison by instant beside the text-preserving `Eq`?
