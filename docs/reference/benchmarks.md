---
title: Benchmarks
description: Heap memory, throughput and compile cost of busbar-sf-types, measured over retrieved Salesforce metadata.
---

# Benchmarks

What reading, writing and building busbar-sf-types 0.0.2 costs, measured over the metadata documents retrieved from one Salesforce org. This page is rendered from [`benchmarks/results/0.0.2.json`](https://github.com/composable-delivery/busbar-sf-types/blob/main/benchmarks/results/0.0.2.json) by `site/scripts/render-benchmarks.mjs`.

> [!WARNING]
> **Provisional numbers**, to be replaced by the run on the release commit.

> [!NOTE]
> Measured on API version `68.0` · 6,068 documents (95.54 MiB) · commit [`ea40f27d`](https://github.com/composable-delivery/busbar-sf-types/commit/ea40f27d4735cb8ac89f515e85dc78d86c42c355) · `rustc 1.100.1 (20ddd0171 2026-11-25)` · runner `local Darwin arm64 (development machine, not the release run); Apple M2 Max` · fixtures `500433f7` · 2026-12-24.
>
> Heap numbers are counted by the allocator and are the same on every run of one build. Times come from one machine, often a shared runner: compare them within one run, for example against `read_events`, and not across runs.

## Heap memory

`corpus_memory`: what each operation allocates, document by document. Built as `bench, opt-level=1, lto=false (benchmarks/scripts/heap.sh)`. These are the numbers a pull request is gated on.

`document_tree` reads the lossless `Document`; `parse` is `parse_component` (the check of the document against its type, then the typed read); `write` writes the typed component. *Peak / byte* is the most heap in use during the operation per byte of XML, *kept / byte* what the result still holds, *allocs / doc* the mean number of allocations.

| Operation | Peak / byte | Kept / byte | Allocs / doc | Largest single-document peak |
|---|---:|---:|---:|---:|
| `document_tree` | 8.92 | 8.91 | 1943.0 | 24.19 MiB for 1.99 MiB of `profiles/Admin.profile` |
| `parse` | 1.07 | 0.73 | 507.1 | 1.05 MiB for 759.6 KiB of `labels/CustomLabels.labels` |
| `write` | 2.74 | 0.79 | 174.4 | 5.14 MiB for 1.99 MiB of `profiles/Admin.profile` |

## Throughput

`corpus`: every document once per iteration. `read_events` is the XML reader alone, the floor for any read. Built as `bench (opt-level=3, lto=true, codegen-units=1)`, as are the benches below.

*No numbers yet: the release run fills this section.*

## Canonical digests

`canonical`: what change detection costs over the documents that have a canonical form. `parse` is the typed read for comparison, `document_parse` the lossless tree alone, and `document_parse_and_digest` the tree and its BLAKE3 digest.

*No numbers yet: the release run fills this section.*

## JSON beside XML

`json`: reading and writing the same components as XML and as JSON, for the three types with the most bytes. All four rates are over the XML bytes, so they compare as documents per second do.

*No numbers yet: the release run fills this section.*

## By Cargo feature

### Throughput

`by_feature`: the throughput benchmark for the features whose documents hold the most bytes. The others are too small to time reliably.

*No numbers yet: the release run fills this section.*

### Heap memory

`corpus_memory` again, for every feature, in descending order of input bytes.

| Feature | Docs | Input | Parse peak / byte | Parse kept / byte | Parse allocs / doc | Write peak / byte |
|---|---:|---:|---:|---:|---:|---:|
| `permissions` | 795 | 78.34 MiB | 0.55 | 0.43 | 2959.5 | 2.78 |
| `objects` | 1,962 | 10.72 MiB | 4.36 | 2.38 | 214.1 | 2.61 |
| `layouts` | 780 | 2.66 MiB | 3.19 | 2.74 | 151.7 | 2.23 |
| `custommetadata` | 215 | 1014.8 KiB | 1.59 | 0.79 | 211.5 | 2.83 |
| `settings` | 197 | 813.4 KiB | 0.53 | 0.34 | 138.9 | 2.74 |
| `packaging` | 7 | 569.3 KiB | 0.96 | 0.93 | 3039.6 | 2.87 |
| `reports` | 84 | 487.9 KiB | 1.11 | 0.81 | 221.5 | 2.52 |
| `apex` | 1,216 | 398.7 KiB | 2.00 | 0.62 | 30.8 | 2.09 |
| `automation` | 26 | 95.0 KiB | 1.01 | 0.81 | 128.2 | 2.42 |
| `quickactions` | 63 | 87.8 KiB | 0.72 | 0.59 | 67.3 | 2.45 |
| `advanceddecisiontable` | 42 | 83.3 KiB | 0.81 | 0.44 | 84.5 | 2.68 |
| `applications` | 55 | 71.1 KiB | 1.28 | 1.15 | 79.9 | 2.52 |
| `omnistudio` | 32 | 51.8 KiB | 2.23 | 1.74 | 80.3 | 2.20 |
| `managedcontent` | 216 | 50.5 KiB | 1.90 | 0.36 | 23.7 | 2.55 |
| `lwc` | 176 | 50.4 KiB | 2.07 | 1.37 | 28.8 | 2.39 |
| `platformevents` | 1 | 32.4 KiB | 0.49 | 0.26 | 707.0 | 2.55 |
| `email` | 35 | 18.2 KiB | 1.28 | 0.98 | 35.7 | 2.49 |
| `integration` | 9 | 11.0 KiB | 1.28 | 0.72 | 46.3 | 2.85 |
| `b2cloyaltymanagementplus` | 21 | 9.1 KiB | 1.22 | 0.44 | 29.8 | 2.35 |
| `territorymanagement` | 18 | 9.1 KiB | 1.07 | 0.52 | 44.6 | 2.45 |
| `features` | 27 | 7.8 KiB | 1.83 | 0.35 | 28.0 | 2.31 |
| `businessrulesengine` | 3 | 6.7 KiB | 1.39 | 0.65 | 101.3 | 2.74 |
| `actionableeventorchestration` | 7 | 6.1 KiB | 1.62 | 0.46 | 24.4 | 2.24 |
| `salesforcepricing` | 1 | 3.6 KiB | 1.40 | 0.70 | 122.0 | 2.79 |
| `flows` | 2 | 3.5 KiB | 4.81 | 4.71 | 77.5 | 2.41 |
| `scheduling` | 1 | 2.8 KiB | 0.27 | 0.27 | 106.0 | 3.17 |
| `b2bloyaltymanagement` | 3 | 2.5 KiB | 0.63 | 0.07 | 38.3 | 2.67 |
| `servicecloud` | 4 | 2.4 KiB | 2.63 | 1.32 | 40.5 | 2.66 |
| `documents` | 8 | 2.3 KiB | 2.03 | 1.30 | 29.6 | 2.44 |
| `digitalexperience` | 2 | 1.8 KiB | 1.36 | 0.63 | 50.5 | 2.42 |
| `agentforceforhealthcloudaddon` | 2 | 1.7 KiB | 0.62 | 0.04 | 42.0 | 2.59 |
| `fieldmappings` | 2 | 1.5 KiB | 1.12 | 0.66 | 46.5 | 2.57 |
| `brokerage` | 1 | 1.1 KiB | 0.49 | 0.04 | 54.0 | 2.58 |
| `commercerlmsubscription` | 5 | 1.1 KiB | 2.26 | 0.17 | 21.6 | 2.41 |
| `assetscheduling` | 1 | 1.0 KiB | 0.52 | 0.16 | 41.0 | 2.60 |
| `crmuser` | 1 | 956 B | 0.58 | 0.05 | 46.0 | 2.70 |
| `fleetmanagement` | 1 | 808 B | 0.71 | 0.06 | 42.0 | 2.84 |
| `consentbannersettings` | 2 | 668 B | 1.57 | 0.89 | 31.0 | 2.21 |
| `globalpromotionsmgmtbasic` | 1 | 664 B | 0.89 | 0.05 | 34.0 | 2.48 |
| `billingadvanced` | 3 | 604 B | 2.61 | 1.05 | 22.3 | 2.65 |
| `multichannelnotificationsfeature` | 1 | 552 B | 0.98 | 0.06 | 32.0 | 2.34 |
| `homepage` | 1 | 534 B | 1.57 | 0.74 | 38.0 | 2.43 |
| `caseclassification` | 1 | 519 B | 0.97 | 0.08 | 34.0 | 2.42 |
| `automotivedealeressentials` | 1 | 479 B | 1.18 | 0.08 | 32.0 | 2.46 |
| `accountingsubledgergrowthedition` | 1 | 476 B | 1.04 | 0.07 | 32.0 | 2.49 |
| `genreplyrecommendations` | 1 | 458 B | 1.25 | 0.09 | 30.0 | 2.50 |
| `eanducoretimesheetservice` | 2 | 456 B | 2.27 | 0.19 | 22.0 | 2.35 |
| `revsubscriptionmanagement` | 2 | 434 B | 2.34 | 0.15 | 22.0 | 2.69 |
| `claimmgmtfoundation` | 2 | 430 B | 2.40 | 0.15 | 22.0 | 2.24 |
| `einsteinassistant` | 1 | 401 B | 1.30 | 0.08 | 26.0 | 2.30 |
| `industriesfieldservice` | 1 | 322 B | 1.62 | 0.10 | 24.0 | 2.27 |
| `assetconnectedservices` | 1 | 302 B | 1.72 | 0.11 | 24.0 | 2.26 |
| `mediacloud` | 2 | 295 B | 3.11 | 0.22 | 18.0 | 2.49 |
| `commsb2cserviceconsole` | 1 | 274 B | 1.85 | 0.12 | 24.0 | 2.34 |
| `channelpartnerinventory` | 1 | 265 B | 2.02 | 0.12 | 22.0 | 2.60 |
| `b2bcommerce` | 1 | 256 B | 2.08 | 0.13 | 26.0 | 2.45 |
| `brandkit` | 1 | 247 B | 1.99 | 0.13 | 24.0 | 2.47 |
| `insurancebrokerage` | 1 | 241 B | 2.26 | 0.13 | 26.0 | 2.42 |
| `rebateandaccrualmgmtadvncd` | 1 | 241 B | 2.16 | 0.13 | 22.0 | 2.62 |
| `easytrialheaderallowed` | 1 | 233 B | 2.24 | 0.14 | 22.0 | 2.13 |
| `commscloud` | 1 | 229 B | 2.24 | 0.14 | 22.0 | 2.66 |
| `genaiassessmentquestions` | 1 | 225 B | 2.28 | 0.14 | 22.0 | 2.67 |
| `inventoryreplenishment` | 1 | 225 B | 2.28 | 0.14 | 22.0 | 2.67 |
| `referralmarketing` | 1 | 221 B | 2.30 | 0.14 | 22.0 | 2.53 |
| `dealintelligence` | 1 | 217 B | 2.38 | 0.15 | 22.0 | 2.23 |
| `inventoryallocation` | 1 | 213 B | 2.38 | 0.15 | 22.0 | 2.70 |
| `serviceworkforcemanagement` | 1 | 213 B | 2.38 | 0.15 | 22.0 | 2.70 |
| `mediaanalytics` | 1 | 205 B | 2.44 | 0.16 | 22.0 | 2.69 |
| `mfgserviceconsole` | 1 | 205 B | 2.45 | 0.16 | 22.0 | 2.73 |
| `industriesmanufacturing` | 1 | 195 B | 2.54 | 0.16 | 22.0 | 2.75 |
| `stockrotation` | 1 | 189 B | 2.61 | 0.17 | 22.0 | 2.79 |
| `accountplans` | 1 | 181 B | 2.71 | 0.18 | 22.0 | 1.86 |
| `agentforceforpartnersonwhatsapp` | 1 | 181 B | 2.71 | 0.18 | 22.0 | 1.86 |
| `nftcloudentities` | 1 | 161 B | 2.97 | 0.20 | 22.0 | 1.74 |
| `experience` | 1 | 138 B | 3.41 | 2.32 | 22.0 | 1.74 |
| `emergencymanagement` | 1 | 127 B | 3.61 | 0.19 | 14.0 | 1.95 |
| `eanduagentforce` | 1 | 121 B | 3.69 | 0.26 | 14.0 | 1.95 |

## Compile cost

A clean build of the library and its dependencies for each feature set: `default`, the two groups, the `permissions` category, and each capability feature added to the default. *Peak memory* is that of the largest compiler process.

*No numbers yet: the release run fills this section.*

## Reproducing

One command runs everything on this page and rewrites it; [`benchmarks/README.md`](https://github.com/composable-delivery/busbar-sf-types/blob/main/benchmarks/README.md) says how.

```bash
benchmarks/run-release.sh
```

Each bench on its own:

```bash
benchmarks/scripts/heap.sh memory.json   # corpus_memory, as the pull-request gate builds it
cargo bench -p busbar-sf-types --bench corpus --features all-types,dyn-component
cargo bench -p busbar-sf-types --bench by_feature --features all-types,dyn-component
cargo bench -p busbar-sf-types --bench json --features all-types,dyn-component
cargo bench -p busbar-sf-types --bench canonical --features all-types,dyn-component,canonical

# One category, for a fast build
cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component
```

See [Cargo features](./features.md) for the category features.
