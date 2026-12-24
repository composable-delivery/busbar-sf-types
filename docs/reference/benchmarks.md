---
title: Benchmarks
description: Heap memory, allocation counts and parsing throughput of busbar-sf-types across the latest Salesforce API metadata corpus, overall and by Cargo feature.
---

# Benchmarks

Heap memory, allocation counts, and throughput for reading, parsing, and writing the metadata fixtures of the latest default Salesforce API version. This page is generated automatically by the **Benchmarks** workflow (`site/scripts/render-benchmarks.mjs`).

> [!NOTE]
> Measured on API version `68.0` · 6,068 strictly-parsed documents (95.54 MiB / 100,186,136 bytes) · commit [`1552821d`](https://github.com/composable-delivery/busbar-sf-types/commit/1552821d51dfba3f4904d2f23671bff0c93015d2) · [workflow run](https://github.com/composable-delivery/busbar-sf-types/actions/runs/51017808534) · 2026-12-22 · runner `ubuntu-latest`.
>
> Heap memory counts (`peak/B`, `kept/B`, `allocs/doc`) come from a counting global allocator and are **exact and deterministic** across runs. Throughput numbers come from a shared CI runner whose CPU speed varies between VMs — compare **vs. `read_events`** within the same run rather than raw MiB/s across runs.

## Heap memory

| Operation | Peak / input byte | Kept / input byte | Allocs / doc | Largest single-file peak |
|---|---:|---:|---:|---|
| `document_tree` | 8.92 | 8.91 | 1943.0 | 24.19 MiB for 1.99 MiB of `profiles/Admin.profile` |
| `parse_lenient` | 1.07 | 0.73 | 135.7 | 1.05 MiB for 759.6 KiB of `labels/CustomLabels.labels` |
| `parse_strict` | 1.07 | 0.73 | 504.9 | 1.05 MiB for 759.6 KiB of `labels/CustomLabels.labels` |
| `write` | 2.63 | 0.79 | 527.1 | 5.76 MiB for 1.91 MiB of `permissionsets/sfdcInternalInt__sfdc_accelerate_dms.permissionset` |

## Throughput

| Operation | Time | Throughput | vs. `read_events` |
|---|---:|---:|---:|
| `read_events` | 266.60 ms | 358.4 MiB/s | 1.00× |
| `scan_and_parse_lenient` | 1.273 s | 75.1 MiB/s | 4.78× |
| `scan_and_parse_strict` | 1.718 s | 55.6 MiB/s | 6.44× |
| `write` | 240.38 ms | 397.5 MiB/s | 0.90× |

## By Cargo feature

Features are ordered descending by total input XML bytes across the corpus.

### Heap memory by feature

| Feature | Docs | Input size | Lenient peak/B | Kept/B | Lenient allocs/doc | Strict allocs/doc | Write peak/B | Largest lenient peak |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `permissions` | 795 | 78.34 MiB | 0.55 | 0.43 | 635.9 | 2957.5 | 2.66 | 927.6 KiB for 1.61 MiB of `profiles/Commerce Business User Profile.profile` |
| `objects` | 1,962 | 10.72 MiB | 4.36 | 2.38 | 84.5 | 212.1 | 2.57 | 492.1 KiB for 103.1 KiB of `objects/DataImport__c.object` |
| `layouts` | 780 | 2.66 MiB | 3.19 | 2.74 | 69.3 | 149.7 | 2.23 | 82.8 KiB for 28.7 KiB of `layouts/DataImport__c-Data Import Layout.layout` |
| `custommetadata` | 215 | 1014.8 KiB | 1.59 | 0.79 | 110.8 | 202.4 | 2.58 | 1.05 MiB for 759.6 KiB of `labels/CustomLabels.labels` |
| `settings` | 197 | 813.4 KiB | 0.53 | 0.34 | 58.5 | 136.9 | 2.73 | 167.4 KiB for 301.5 KiB of `settings/Forecasting.settings` |
| `packaging` | 7 | 569.3 KiB | 0.96 | 0.93 | 1547.4 | 3036.7 | 2.87 | 544.3 KiB for 567.8 KiB of `package.xml` |
| `reports` | 84 | 487.9 KiB | 1.11 | 0.81 | 93.6 | 219.5 | 2.52 | 30.1 KiB for 25.2 KiB of `dashboards/CommerceDashboards/CommerceBusinessDashboard.dashboard` |
| `apex` | 1,216 | 398.7 KiB | 2.00 | 0.62 | 18.9 | 28.8 | 2.11 | 1.4 KiB for 1.3 KiB of `components/STG_DataBoundMultiSelect.component-meta.xml` |
| `automation` | 26 | 95.0 KiB | 1.01 | 0.81 | 63.9 | 125.9 | 2.42 | 47.9 KiB for 60.6 KiB of `cleanDataServices/DataCloudGeoLocation.cleanDataService` |
| `quickactions` | 63 | 87.8 KiB | 0.72 | 0.59 | 35.1 | 65.3 | 2.45 | 1.7 KiB for 2.9 KiB of `quickActions/New_Recurring_Donation.quickAction` |
| `advanceddecisiontable` | 42 | 83.3 KiB | 0.81 | 0.44 | 35.8 | 82.5 | 2.68 | 3.6 KiB for 5.0 KiB of `decisionTables/Rate_Adjustment_by_Volume_Entries_2.decisionTable` |
| `applications` | 55 | 71.1 KiB | 1.28 | 1.15 | 46.5 | 77.9 | 2.51 | 8.2 KiB for 6.8 KiB of `appMenus/AppSwitcher.appMenu` |
| `omnistudio` | 32 | 51.8 KiB | 2.23 | 1.74 | 43.7 | 78.3 | 2.20 | 16.7 KiB for 9.0 KiB of `flexipages/NPSP_Opportunity_Record_Page.flexipage` |
| `managedcontent` | 216 | 50.5 KiB | 1.90 | 0.36 | 16.3 | 21.7 | 2.56 | 1.7 KiB for 1.7 KiB of `managedContentTypes/news.managedContentType` |
| `lwc` | 176 | 50.4 KiB | 2.07 | 1.37 | 20.3 | 26.6 | 2.39 | 2.4 KiB for 1001 B of `lwc/rd2ChangeLog/rd2ChangeLog.js-meta.xml` |
| `platformevents` | 1 | 32.4 KiB | 0.49 | 0.26 | 137.0 | 705.0 | 2.37 | 16.0 KiB for 32.4 KiB of `notificationTypeConfig/NotificationTypeConfig.config` |
| `email` | 35 | 18.2 KiB | 1.28 | 0.98 | 21.5 | 33.7 | 2.53 | 1.6 KiB for 1.0 KiB of `email/unfiled$public/CommerceReorderPortalInvitation.email-meta.xml` |
| `integration` | 9 | 11.0 KiB | 1.28 | 0.72 | 28.2 | 44.3 | 2.70 | 7.0 KiB for 4.3 KiB of `externalServiceRegistrations/OpenAPIChallengeJson.externalServiceRegistration` |
| `b2cloyaltymanagementplus` | 21 | 9.1 KiB | 1.22 | 0.44 | 19.1 | 27.8 | 2.40 | 606 B for 551 B of `ExplainabilityActionVersions/PhmcyBnftVerfAutomWrkFlwAuditLog1.explainabilityActionVersion` |
| `territorymanagement` | 18 | 9.1 KiB | 1.07 | 0.52 | 31.7 | 42.6 | 2.45 | 578 B for 552 B of `territories/CustomerSupportInternational.territory` |
| `features` | 27 | 7.8 KiB | 1.83 | 0.35 | 19.0 | 26.0 | 2.31 | 568 B for 323 B of `featureParameters/Data_CountRdsWithDiffAmount.featureParameterInteger` |
| `businessrulesengine` | 3 | 6.7 KiB | 1.39 | 0.65 | 49.3 | 99.3 | 2.49 | 4.0 KiB for 2.6 KiB of `expressionSetObjectAlias/TransactionJournal.expressionSetObjectAlias` |
| `actionableeventorchestration` | 7 | 6.1 KiB | 1.62 | 0.46 | 18.0 | 22.4 | 2.24 | 7.0 KiB for 4.9 KiB of `timelineObjectDefinitions/CustomerStory.timelineObjectDefinition` |
| `salesforcepricing` | 1 | 3.6 KiB | 1.40 | 0.70 | 61.0 | 120.0 | 2.58 | 5.0 KiB for 3.6 KiB of `pricingRecipe/NGPDefaultRecipe.pricingRecipe` |
| `flows` | 2 | 3.5 KiB | 4.81 | 4.71 | 37.5 | 75.5 | 2.41 | 16.7 KiB for 3.4 KiB of `flows/sfdc_default_ReportExport_Protection_Flow.flow` |
| `scheduling` | 1 | 2.8 KiB | 0.27 | 0.27 | 53.0 | 104.0 | 3.26 | 774 B for 2.8 KiB of `fieldServiceMobileConfigs/Field_Service_Mobile_Settings.fieldServiceMobileConfig` |
| `b2bloyaltymanagement` | 3 | 2.5 KiB | 0.63 | 0.07 | 24.7 | 36.3 | 3.00 | 590 B for 2.1 KiB of `settings/IndustriesLoyalty.settings` |
| `servicecloud` | 4 | 2.4 KiB | 2.63 | 1.32 | 25.0 | 38.5 | 2.66 | 4.5 KiB for 1.6 KiB of `entitlementProcesses/standard case.entitlementProcess` |
| `documents` | 8 | 2.3 KiB | 2.03 | 1.30 | 20.4 | 27.6 | 2.41 | 807 B for 482 B of `documents/PSSExpCloudFillablePDFForms/LiheapApplicationWithPeriodicIncomeDetails_pdf.pdf-meta.xml` |
| `digitalexperience` | 2 | 1.8 KiB | 1.36 | 0.63 | 29.5 | 48.5 | 2.55 | 1.4 KiB for 1.2 KiB of `digitalExperiences/content/Brand_Center/Brand_Center.digitalExperience-meta.xml` |
| `agentforceforhealthcloudaddon` | 2 | 1.7 KiB | 0.62 | 0.04 | 27.0 | 40.0 | 2.79 | 536 B for 1.2 KiB of `settings/EinsteinGpt.settings` |
| `fieldmappings` | 2 | 1.5 KiB | 1.12 | 0.66 | 29.5 | 44.5 | 2.57 | 945 B for 807 B of `fieldRestrictionRules/Ruleeceed79d48cbd49d279d55f8dbcc3bdf3b94354a2fe7b5b93f7654cbc9df03aa.rule` |
| `brokerage` | 1 | 1.1 KiB | 0.49 | 0.04 | 33.0 | 52.0 | 2.58 | 552 B for 1.1 KiB of `settings/IndustriesPricing.settings` |
| `commercerlmsubscription` | 5 | 1.1 KiB | 2.26 | 0.17 | 15.8 | 19.6 | 2.41 | 528 B for 280 B of `settings/DynamicFulfillmentOrchestrator.settings` |
| `assetscheduling` | 1 | 1.0 KiB | 0.52 | 0.16 | 22.0 | 39.0 | 2.58 | 564 B for 1.0 KiB of `appointmentSchedulingPolicies/default_appointment_scheduling_policy.policy` |
| `crmuser` | 1 | 956 B | 0.58 | 0.05 | 29.0 | 44.0 | 3.10 | 552 B for 956 B of `settings/HighVelocitySales.settings` |
| `fleetmanagement` | 1 | 808 B | 0.71 | 0.06 | 27.0 | 40.0 | 2.80 | 576 B for 808 B of `settings/IndustriesManufacturing.settings` |
| `consentbannersettings` | 2 | 668 B | 1.57 | 0.89 | 20.0 | 29.0 | 2.21 | 527 B for 337 B of `actionableListDefinitions/General_Contact_List.actionableListDefinition` |
| `globalpromotionsmgmtbasic` | 1 | 664 B | 0.89 | 0.05 | 23.0 | 32.0 | 2.48 | 592 B for 664 B of `settings/IndustriesUnifiedPromotions.settings` |
| `billingadvanced` | 3 | 604 B | 2.61 | 1.05 | 16.3 | 20.3 | 2.65 | 570 B for 190 B of `settings/Billing.settings` |
| `multichannelnotificationsfeature` | 1 | 552 B | 0.98 | 0.06 | 21.0 | 30.0 | 2.34 | 540 B for 552 B of `settings/ServiceCloudNotificationOrchestrator.settings` |
| `homepage` | 1 | 534 B | 1.57 | 0.74 | 26.0 | 36.0 | 2.49 | 836 B for 534 B of `homePageLayouts/DE Default.homePageLayout` |
| `caseclassification` | 1 | 519 B | 0.97 | 0.08 | 22.0 | 32.0 | 2.36 | 501 B for 519 B of `settings/EinsteinAgent.settings` |
| `automotivedealeressentials` | 1 | 479 B | 1.18 | 0.08 | 22.0 | 30.0 | 2.34 | 564 B for 479 B of `settings/IndustriesAutomotive.settings` |
| `accountingsubledgergrowthedition` | 1 | 476 B | 1.04 | 0.07 | 21.0 | 30.0 | 2.34 | 495 B for 476 B of `settings/Accounting.settings` |
| `genreplyrecommendations` | 1 | 458 B | 1.25 | 0.09 | 21.0 | 28.0 | 2.39 | 572 B for 458 B of `settings/AIReplyRecommendations.settings` |
| `eanducoretimesheetservice` | 2 | 456 B | 2.27 | 0.19 | 16.0 | 20.0 | 2.35 | 521 B for 247 B of `settings/LaborCostOptimization.settings` |
| `revsubscriptionmanagement` | 2 | 434 B | 2.34 | 0.15 | 16.0 | 20.0 | 2.69 | 508 B for 217 B of `settings/CollectionsDashboard.settings` |
| `claimmgmtfoundation` | 2 | 430 B | 2.40 | 0.15 | 16.0 | 20.0 | 2.24 | 520 B for 223 B of `settings/ClaimMgmtFoundationEnabled.settings` |
| `einsteinassistant` | 1 | 401 B | 1.30 | 0.08 | 18.0 | 24.0 | 2.30 | 521 B for 401 B of `settings/EinsteinAssistant.settings` |
| `industriesfieldservice` | 1 | 322 B | 1.62 | 0.10 | 17.0 | 22.0 | 2.27 | 523 B for 322 B of `settings/IndustriesFieldService.settings` |
| `assetconnectedservices` | 1 | 302 B | 1.72 | 0.11 | 17.0 | 22.0 | 2.26 | 520 B for 302 B of `settings/IndustriesConnectedService.settings` |
| `mediacloud` | 2 | 295 B | 3.11 | 0.22 | 14.0 | 16.0 | 2.49 | 492 B for 185 B of `settings/MediaAdSales.settings` |
| `commsb2cserviceconsole` | 1 | 274 B | 1.85 | 0.12 | 17.0 | 22.0 | 2.34 | 506 B for 274 B of `settings/CommsServiceConsole.settings` |
| `channelpartnerinventory` | 1 | 265 B | 2.02 | 0.12 | 16.0 | 20.0 | 2.60 | 534 B for 265 B of `settings/IndustriesChannelPartnerInventory.settings` |
| `b2bcommerce` | 1 | 256 B | 2.08 | 0.12 | 19.0 | 24.0 | 2.45 | 532 B for 256 B of `settings/Inventory.settings` |
| `brandkit` | 1 | 247 B | 1.99 | 0.13 | 17.0 | 22.0 | 2.47 | 492 B for 247 B of `settings/BrandKit.settings` |
| `insurancebrokerage` | 1 | 241 B | 2.26 | 0.13 | 19.0 | 24.0 | 2.42 | 544 B for 241 B of `settings/IndustriesUsage.settings` |
| `rebateandaccrualmgmtadvncd` | 1 | 241 B | 2.16 | 0.13 | 16.0 | 20.0 | 2.62 | 520 B for 241 B of `settings/RebateAndAccrualMgmtAdvncd.settings` |
| `easytrialheaderallowed` | 1 | 233 B | 2.24 | 0.14 | 16.0 | 20.0 | 2.13 | 522 B for 233 B of `settings/PaynowStarterUpgradeEnabled.settings` |
| `commscloud` | 1 | 229 B | 2.24 | 0.14 | 16.0 | 20.0 | 2.66 | 514 B for 229 B of `settings/TmfOutboundNotification.settings` |
| `genaiassessmentquestions` | 1 | 225 B | 2.28 | 0.14 | 16.0 | 20.0 | 2.67 | 512 B for 225 B of `settings/IndustriesLsCommercial.settings` |
| `inventoryreplenishment` | 1 | 225 B | 2.28 | 0.14 | 16.0 | 20.0 | 2.67 | 512 B for 225 B of `settings/InventoryReplenishment.settings` |
| `referralmarketing` | 1 | 221 B | 2.30 | 0.14 | 16.0 | 20.0 | 2.53 | 508 B for 221 B of `settings/ReferralMarketing.settings` |
| `dealintelligence` | 1 | 217 B | 2.38 | 0.15 | 16.0 | 20.0 | 2.23 | 516 B for 217 B of `settings/UnifiedSalesIntelligence.settings` |
| `inventoryallocation` | 1 | 213 B | 2.38 | 0.15 | 16.0 | 20.0 | 2.70 | 506 B for 213 B of `settings/InventoryAllocation.settings` |
| `serviceworkforcemanagement` | 1 | 213 B | 2.38 | 0.15 | 16.0 | 20.0 | 2.70 | 506 B for 213 B of `settings/WorkforceEngagement.settings` |
| `mediaanalytics` | 1 | 205 B | 2.44 | 0.16 | 16.0 | 20.0 | 2.69 | 500 B for 205 B of `settings/OpportunityScore.settings` |
| `mfgserviceconsole` | 1 | 205 B | 2.45 | 0.16 | 16.0 | 20.0 | 2.73 | 502 B for 205 B of `settings/MfgServiceConsole.settings` |
| `industriesmanufacturing` | 1 | 195 B | 2.54 | 0.16 | 16.0 | 20.0 | 2.75 | 496 B for 195 B of `settings/ChannelRevMgmt.settings` |
| `stockrotation` | 1 | 189 B | 2.61 | 0.17 | 16.0 | 20.0 | 2.79 | 494 B for 189 B of `settings/StockRotation.settings` |
| `accountplans` | 1 | 181 B | 2.71 | 0.18 | 16.0 | 20.0 | 1.86 | 490 B for 181 B of `settings/AccountPlan.settings` |
| `agentforceforpartnersonwhatsapp` | 1 | 181 B | 2.71 | 0.18 | 16.0 | 20.0 | 1.86 | 490 B for 181 B of `settings/LiveMessage.settings` |
| `nftcloudentities` | 1 | 161 B | 2.97 | 0.20 | 16.0 | 20.0 | 1.74 | 478 B for 161 B of `settings/Web3.settings` |
| `experience` | 1 | 138 B | 3.41 | 2.32 | 16.0 | 20.0 | 1.74 | 470 B for 138 B of `communities/Internal Zone.community` |
| `emergencymanagement` | 1 | 127 B | 3.61 | 0.19 | 12.0 | 12.0 | 1.95 | 458 B for 127 B of `settings/ServiceMgmtKnwlgArtclConfig.settings` |
| `eanduagentforce` | 1 | 121 B | 3.69 | 0.26 | 12.0 | 12.0 | 1.95 | 446 B for 121 B of `settings/TmshtLaborCostOptimAi.settings` |

### Throughput by feature

| Feature | Docs | Input size | `read_events` | Lenient | Lenient / reader | Strict | Write |
|---|---:|---:|---:|---:|---:|---:|---:|
| `permissions` | 795 | 78.34 MiB | 407.8 MiB/s | 83.6 MiB/s | 4.88× | 62.2 MiB/s | 443.4 MiB/s |
| `objects` | 1,962 | 10.72 MiB | 360.2 MiB/s | 71.3 MiB/s | 5.05× | 52.0 MiB/s | 253.5 MiB/s |
| `layouts` | 780 | 2.66 MiB | 415.1 MiB/s | 71.6 MiB/s | 5.80× | 54.4 MiB/s | 335.1 MiB/s |
| `custommetadata` | 215 | 1014.8 KiB | 431.4 MiB/s | 84.5 MiB/s | 5.10× | 62.9 MiB/s | 277.1 MiB/s |
| `settings` | 197 | 813.4 KiB | 444.8 MiB/s | 89.5 MiB/s | 4.97× | 68.5 MiB/s | 455.4 MiB/s |
| `packaging` | 7 | 569.3 KiB | 500.0 MiB/s | 109.5 MiB/s | 4.56× | 96.5 MiB/s | 824.3 MiB/s |
| `reports` | 84 | 487.9 KiB | 397.0 MiB/s | 77.6 MiB/s | 5.11× | 58.4 MiB/s | 293.8 MiB/s |
| `apex` | 1,216 | 398.7 KiB | 403.4 MiB/s | 71.3 MiB/s | 5.65× | 53.7 MiB/s | 280.8 MiB/s |
| `automation` | 26 | 95.0 KiB | 514.1 MiB/s | 89.9 MiB/s | 5.72× | 65.8 MiB/s | 401.6 MiB/s |
| `quickactions` | 63 | 87.8 KiB | 465.8 MiB/s | 82.9 MiB/s | 5.62× | 61.2 MiB/s | 346.7 MiB/s |
| `advanceddecisiontable` | 42 | 83.3 KiB | 416.3 MiB/s | 76.4 MiB/s | 5.45× | 55.2 MiB/s | 403.2 MiB/s |
| `applications` | 55 | 71.1 KiB | 424.0 MiB/s | 72.9 MiB/s | 5.82× | 53.6 MiB/s | 359.6 MiB/s |
| `omnistudio` | 32 | 51.8 KiB | 487.7 MiB/s | 83.9 MiB/s | 5.81× | 62.6 MiB/s | 326.2 MiB/s |
| `managedcontent` | 216 | 50.5 KiB | 486.4 MiB/s | 87.6 MiB/s | 5.55× | 69.2 MiB/s | 322.0 MiB/s |
| `lwc` | 176 | 50.4 KiB | 508.0 MiB/s | 79.6 MiB/s | 6.38× | 61.6 MiB/s | 295.1 MiB/s |
| `platformevents` | 1 | 32.4 KiB | 539.0 MiB/s | 106.1 MiB/s | 5.08× | 79.6 MiB/s | 388.7 MiB/s |
| `email` | 35 | 18.2 KiB | 472.3 MiB/s | 83.9 MiB/s | 5.63× | 55.3 MiB/s | 346.3 MiB/s |
| `integration` | 9 | 11.0 KiB | 534.0 MiB/s | 111.1 MiB/s | 4.81× | 87.2 MiB/s | 516.0 MiB/s |
| `b2cloyaltymanagementplus` | 21 | 9.1 KiB | 578.3 MiB/s | 108.6 MiB/s | 5.32× | 80.5 MiB/s | 371.7 MiB/s |
| `territorymanagement` | 18 | 9.1 KiB | 469.5 MiB/s | 79.3 MiB/s | 5.92× | 56.5 MiB/s | 391.9 MiB/s |
| `features` | 27 | 7.8 KiB | 522.0 MiB/s | 85.6 MiB/s | 6.10× | 66.6 MiB/s | 339.9 MiB/s |
| `businessrulesengine` | 3 | 6.7 KiB | 457.0 MiB/s | 91.5 MiB/s | 4.99× | 65.9 MiB/s | 343.7 MiB/s |
| `actionableeventorchestration` | 7 | 6.1 KiB | 332.2 MiB/s | 93.3 MiB/s | 3.56× | 87.3 MiB/s | 819.9 MiB/s |
| `salesforcepricing` | 1 | 3.6 KiB | 588.5 MiB/s | 108.5 MiB/s | 5.43× | 83.1 MiB/s | 450.4 MiB/s |
| `flows` | 2 | 3.5 KiB | 493.8 MiB/s | 78.8 MiB/s | 6.27× | 53.6 MiB/s | 259.6 MiB/s |
| `scheduling` | 1 | 2.8 KiB | 565.6 MiB/s | 107.8 MiB/s | 5.24× | 71.2 MiB/s | 455.1 MiB/s |
| `b2bloyaltymanagement` | 3 | 2.5 KiB | 708.0 MiB/s | 120.7 MiB/s | 5.87× | 92.1 MiB/s | 435.1 MiB/s |
| `servicecloud` | 4 | 2.4 KiB | 491.9 MiB/s | 85.6 MiB/s | 5.75× | 66.0 MiB/s | 321.1 MiB/s |
| `documents` | 8 | 2.3 KiB | 503.3 MiB/s | 83.5 MiB/s | 6.03× | 60.5 MiB/s | 363.4 MiB/s |
| `digitalexperience` | 2 | 1.8 KiB | 477.2 MiB/s | 84.5 MiB/s | 5.65× | 62.9 MiB/s | 313.9 MiB/s |
| `agentforceforhealthcloudaddon` | 2 | 1.7 KiB | 628.6 MiB/s | 110.5 MiB/s | 5.69× | 84.8 MiB/s | 440.6 MiB/s |
| `fieldmappings` | 2 | 1.5 KiB | 503.1 MiB/s | 93.1 MiB/s | 5.41× | 69.0 MiB/s | 435.9 MiB/s |
| `brokerage` | 1 | 1.1 KiB | 585.7 MiB/s | 100.8 MiB/s | 5.81× | 75.7 MiB/s | 465.0 MiB/s |
| `commercerlmsubscription` | 5 | 1.1 KiB | 611.7 MiB/s | 92.5 MiB/s | 6.61× | 75.2 MiB/s | 320.3 MiB/s |
| `assetscheduling` | 1 | 1.0 KiB | 615.0 MiB/s | 121.8 MiB/s | 5.05× | 89.0 MiB/s | 462.6 MiB/s |
| `crmuser` | 1 | 956 B | 629.2 MiB/s | 108.4 MiB/s | 5.81× | 83.3 MiB/s | 456.3 MiB/s |
| `fleetmanagement` | 1 | 808 B | 620.9 MiB/s | 106.0 MiB/s | 5.86× | 81.2 MiB/s | 449.5 MiB/s |
| `consentbannersettings` | 2 | 668 B | 455.4 MiB/s | 75.3 MiB/s | 6.05× | 52.9 MiB/s | 281.4 MiB/s |
| `globalpromotionsmgmtbasic` | 1 | 664 B | 717.2 MiB/s | 127.6 MiB/s | 5.62× | 98.7 MiB/s | 435.1 MiB/s |
| `billingadvanced` | 3 | 604 B | 570.7 MiB/s | 92.8 MiB/s | 6.15× | 74.8 MiB/s | 320.5 MiB/s |
| `multichannelnotificationsfeature` | 1 | 552 B | 646.6 MiB/s | 112.5 MiB/s | 5.75× | 85.4 MiB/s | 420.7 MiB/s |
| `homepage` | 1 | 534 B | 557.6 MiB/s | 108.6 MiB/s | 5.14× | 79.9 MiB/s | 533.8 MiB/s |
| `caseclassification` | 1 | 519 B | 548.6 MiB/s | 94.6 MiB/s | 5.80× | 71.8 MiB/s | 417.4 MiB/s |
| `automotivedealeressentials` | 1 | 479 B | 595.4 MiB/s | 105.3 MiB/s | 5.66× | 81.8 MiB/s | 422.2 MiB/s |
| `accountingsubledgergrowthedition` | 1 | 476 B | 566.2 MiB/s | 97.2 MiB/s | 5.82× | 74.6 MiB/s | 411.8 MiB/s |
| `genreplyrecommendations` | 1 | 458 B | 647.5 MiB/s | 115.6 MiB/s | 5.60× | 91.6 MiB/s | 378.1 MiB/s |
| `eanducoretimesheetservice` | 2 | 456 B | 640.2 MiB/s | 101.9 MiB/s | 6.28× | 88.5 MiB/s | 346.1 MiB/s |
| `revsubscriptionmanagement` | 2 | 434 B | 611.9 MiB/s | 105.2 MiB/s | 5.82× | 85.2 MiB/s | 322.1 MiB/s |
| `claimmgmtfoundation` | 2 | 430 B | 639.6 MiB/s | 103.9 MiB/s | 6.16× | 84.3 MiB/s | 344.3 MiB/s |
| `einsteinassistant` | 1 | 401 B | 690.5 MiB/s | 121.7 MiB/s | 5.67× | 97.5 MiB/s | 384.4 MiB/s |
| `industriesfieldservice` | 1 | 322 B | 700.2 MiB/s | 120.6 MiB/s | 5.81× | 99.3 MiB/s | 377.7 MiB/s |
| `assetconnectedservices` | 1 | 302 B | 657.8 MiB/s | 115.1 MiB/s | 5.71× | 91.7 MiB/s | 342.7 MiB/s |
| `mediacloud` | 2 | 295 B | 666.5 MiB/s | 90.8 MiB/s | 7.34× | 77.9 MiB/s | 333.9 MiB/s |
| `commsb2cserviceconsole` | 1 | 274 B | 594.6 MiB/s | 104.4 MiB/s | 5.70× | 83.8 MiB/s | 349.8 MiB/s |
| `channelpartnerinventory` | 1 | 265 B | 761.7 MiB/s | 128.5 MiB/s | 5.93× | 109.4 MiB/s | 358.7 MiB/s |
| `b2bcommerce` | 1 | 256 B | 538.4 MiB/s | 94.4 MiB/s | 5.70× | 75.2 MiB/s | 339.6 MiB/s |
| `brandkit` | 1 | 247 B | 558.3 MiB/s | 96.0 MiB/s | 5.81× | 76.5 MiB/s | 320.5 MiB/s |
| `insurancebrokerage` | 1 | 241 B | 505.2 MiB/s | 87.6 MiB/s | 5.76× | 70.6 MiB/s | 344.9 MiB/s |
| `rebateandaccrualmgmtadvncd` | 1 | 241 B | 690.2 MiB/s | 116.1 MiB/s | 5.94× | 97.0 MiB/s | 326.5 MiB/s |
| `easytrialheaderallowed` | 1 | 233 B | 672.4 MiB/s | 112.7 MiB/s | 5.97× | 95.1 MiB/s | 349.9 MiB/s |
| `commscloud` | 1 | 229 B | 658.4 MiB/s | 113.7 MiB/s | 5.79× | 90.9 MiB/s | 313.6 MiB/s |
| `genaiassessmentquestions` | 1 | 225 B | 632.1 MiB/s | 108.0 MiB/s | 5.85× | 87.9 MiB/s | 338.3 MiB/s |
| `inventoryreplenishment` | 1 | 225 B | 682.0 MiB/s | 108.6 MiB/s | 6.28× | 88.3 MiB/s | 321.7 MiB/s |
| `referralmarketing` | 1 | 221 B | 629.4 MiB/s | 106.2 MiB/s | 5.93× | 88.2 MiB/s | 319.7 MiB/s |
| `dealintelligence` | 1 | 217 B | 627.9 MiB/s | 106.0 MiB/s | 5.92× | 87.6 MiB/s | 356.0 MiB/s |
| `inventoryallocation` | 1 | 213 B | 615.5 MiB/s | 102.0 MiB/s | 6.04× | 84.6 MiB/s | 332.1 MiB/s |
| `serviceworkforcemanagement` | 1 | 213 B | 610.4 MiB/s | 102.5 MiB/s | 5.95× | 83.6 MiB/s | 317.2 MiB/s |
| `mediaanalytics` | 1 | 205 B | 621.8 MiB/s | 97.0 MiB/s | 6.41× | 80.8 MiB/s | 321.3 MiB/s |
| `mfgserviceconsole` | 1 | 205 B | 606.9 MiB/s | 97.3 MiB/s | 6.24× | 80.3 MiB/s | 343.6 MiB/s |
| `industriesmanufacturing` | 1 | 195 B | 567.4 MiB/s | 96.1 MiB/s | 5.91× | 78.3 MiB/s | 319.0 MiB/s |
| `stockrotation` | 1 | 189 B | 583.0 MiB/s | 90.8 MiB/s | 6.42× | 75.2 MiB/s | 329.3 MiB/s |
| `accountplans` | 1 | 181 B | 522.6 MiB/s | 89.8 MiB/s | 5.82× | 71.5 MiB/s | 355.1 MiB/s |
| `agentforceforpartnersonwhatsapp` | 1 | 181 B | 486.9 MiB/s | 87.6 MiB/s | 5.56× | 72.9 MiB/s | 345.1 MiB/s |
| `nftcloudentities` | 1 | 161 B | 485.1 MiB/s | 79.4 MiB/s | 6.11× | 65.6 MiB/s | 359.0 MiB/s |
| `experience` | 1 | 138 B | 504.3 MiB/s | 70.2 MiB/s | 7.18× | 58.7 MiB/s | 358.8 MiB/s |
| `emergencymanagement` | 1 | 127 B | 1063.4 MiB/s | 115.3 MiB/s | 9.22× | 101.1 MiB/s | 410.3 MiB/s |
| `eanduagentforce` | 1 | 121 B | 1023.2 MiB/s | 107.0 MiB/s | 9.57× | 96.8 MiB/s | 394.7 MiB/s |

## Reproducing locally

See [Cargo features](./features.md) for the full list of category features.

```bash
# Full latest API corpus
cargo bench -p busbar-sf-types --bench corpus_memory --features all-types,dyn-component
cargo bench -p busbar-sf-types --bench corpus --features all-types,dyn-component
cargo bench -p busbar-sf-types --bench by_feature --features all-types,dyn-component

# Single feature (fast compile)
cargo bench -p busbar-sf-types --bench corpus_memory --no-default-features --features permissions,dyn-component
cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component
```
