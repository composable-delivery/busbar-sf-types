---
title: Benchmarks
description: Heap memory, allocation counts and parsing throughput of busbar-sf-types across the latest Salesforce API metadata corpus, overall and by Cargo feature.
---

# Benchmarks

Heap memory, allocation counts, and throughput for reading, parsing, and writing the metadata fixtures of the latest default Salesforce API version. This page is generated automatically by the **Benchmarks** workflow (`site/scripts/render-benchmarks.mjs`).

> [!NOTE]
> Measured on API version `68.0` · 6,068 parsed documents (95.54 MiB / 100,186,136 bytes) · commit [`f5e78c75`](https://github.com/composable-delivery/busbar-sf-types/commit/f5e78c7505b153b69d860be2ccd55ec90868b557) · [workflow run](https://github.com/composable-delivery/busbar-sf-types/actions/runs/51920594483) · 2026-12-26 · runner `ubuntu-latest`.
>
> Heap memory counts (`peak/B`, `kept/B`, `allocs/doc`) come from a counting global allocator and are **exact and deterministic** across runs. Throughput numbers come from a shared CI runner whose CPU speed varies between VMs — compare **vs. `read_events`** within the same run rather than raw MiB/s across runs.

## Heap memory

| Operation | Peak / input byte | Kept / input byte | Allocs / doc | Largest single-file peak |
|---|---:|---:|---:|---|
| `document_tree` | 8.92 | 8.91 | 1943.0 | 24.19 MiB for 1.99 MiB of `profiles/Admin.profile` |
| `parse` | 1.07 | 0.73 | 507.1 | 1.05 MiB for 759.6 KiB of `labels/CustomLabels.labels` |
| `write` | 2.74 | 0.79 | 174.4 | 5.14 MiB for 1.99 MiB of `profiles/Admin.profile` |

## Throughput

| Operation | Time | Throughput | vs. `read_events` |
|---|---:|---:|---:|
| `read_events` | 202.70 ms | 471.4 MiB/s | 1.00× |
| `parse` | 1.369 s | 69.8 MiB/s | 6.75× |
| `write` | 142.18 ms | 672.0 MiB/s | 0.70× |

## By Cargo feature

Features are ordered descending by total input XML bytes across the corpus.

### Heap memory by feature

| Feature | Docs | Input size | Parse peak/B | Kept/B | Parse allocs/doc | Write peak/B | Largest parse peak |
|---|---:|---:|---:|---:|---:|---:|---|
| `permissions` | 795 | 78.34 MiB | 0.55 | 0.43 | 2959.5 | 2.78 | 927.6 KiB for 1.61 MiB of `profiles/Commerce Business User Profile.profile` |
| `objects` | 1,962 | 10.72 MiB | 4.36 | 2.38 | 214.1 | 2.61 | 492.1 KiB for 103.1 KiB of `objects/DataImport__c.object` |
| `layouts` | 780 | 2.66 MiB | 3.19 | 2.74 | 151.7 | 2.23 | 82.8 KiB for 28.7 KiB of `layouts/DataImport__c-Data Import Layout.layout` |
| `custommetadata` | 215 | 1014.8 KiB | 1.59 | 0.79 | 211.5 | 2.83 | 1.05 MiB for 759.6 KiB of `labels/CustomLabels.labels` |
| `settings` | 197 | 813.4 KiB | 0.53 | 0.34 | 138.9 | 2.74 | 167.4 KiB for 301.5 KiB of `settings/Forecasting.settings` |
| `packaging` | 7 | 569.3 KiB | 0.96 | 0.93 | 3039.6 | 2.87 | 544.3 KiB for 567.8 KiB of `package.xml` |
| `reports` | 84 | 487.9 KiB | 1.11 | 0.81 | 221.5 | 2.52 | 30.1 KiB for 25.2 KiB of `dashboards/CommerceDashboards/CommerceBusinessDashboard.dashboard` |
| `apex` | 1,216 | 398.7 KiB | 2.00 | 0.62 | 30.8 | 2.09 | 1.4 KiB for 1.3 KiB of `components/STG_DataBoundMultiSelect.component-meta.xml` |
| `automation` | 26 | 95.0 KiB | 1.01 | 0.81 | 128.2 | 2.42 | 47.9 KiB for 60.6 KiB of `cleanDataServices/DataCloudGeoLocation.cleanDataService` |
| `quickactions` | 63 | 87.8 KiB | 0.72 | 0.59 | 67.3 | 2.45 | 1.7 KiB for 2.9 KiB of `quickActions/New_Recurring_Donation.quickAction` |
| `advanceddecisiontable` | 42 | 83.3 KiB | 0.81 | 0.44 | 84.5 | 2.68 | 3.6 KiB for 5.0 KiB of `decisionTables/Rate_Adjustment_by_Volume_Entries_2.decisionTable` |
| `applications` | 55 | 71.1 KiB | 1.28 | 1.15 | 79.9 | 2.52 | 8.2 KiB for 6.8 KiB of `appMenus/AppSwitcher.appMenu` |
| `omnistudio` | 32 | 51.8 KiB | 2.23 | 1.74 | 80.3 | 2.20 | 16.7 KiB for 9.0 KiB of `flexipages/NPSP_Opportunity_Record_Page.flexipage` |
| `managedcontent` | 216 | 50.5 KiB | 1.90 | 0.36 | 23.7 | 2.55 | 1.7 KiB for 1.7 KiB of `managedContentTypes/news.managedContentType` |
| `lwc` | 176 | 50.4 KiB | 2.07 | 1.37 | 28.8 | 2.39 | 2.4 KiB for 1001 B of `lwc/rd2ChangeLog/rd2ChangeLog.js-meta.xml` |
| `platformevents` | 1 | 32.4 KiB | 0.49 | 0.26 | 707.0 | 2.55 | 16.0 KiB for 32.4 KiB of `notificationTypeConfig/NotificationTypeConfig.config` |
| `email` | 35 | 18.2 KiB | 1.28 | 0.98 | 35.7 | 2.49 | 1.6 KiB for 1.0 KiB of `email/unfiled$public/CommerceReorderPortalInvitation.email-meta.xml` |
| `integration` | 9 | 11.0 KiB | 1.28 | 0.72 | 46.3 | 2.85 | 7.0 KiB for 4.3 KiB of `externalServiceRegistrations/OpenAPIChallengeJson.externalServiceRegistration` |
| `b2cloyaltymanagementplus` | 21 | 9.1 KiB | 1.22 | 0.44 | 29.8 | 2.35 | 606 B for 551 B of `ExplainabilityActionVersions/PhmcyBnftVerfAutomWrkFlwAuditLog1.explainabilityActionVersion` |
| `territorymanagement` | 18 | 9.1 KiB | 1.07 | 0.52 | 44.6 | 2.45 | 578 B for 552 B of `territories/CustomerSupportInternational.territory` |
| `features` | 27 | 7.8 KiB | 1.83 | 0.35 | 28.0 | 2.31 | 568 B for 323 B of `featureParameters/Data_CountRdsWithDiffAmount.featureParameterInteger` |
| `businessrulesengine` | 3 | 6.7 KiB | 1.39 | 0.65 | 101.3 | 2.74 | 4.0 KiB for 2.6 KiB of `expressionSetObjectAlias/TransactionJournal.expressionSetObjectAlias` |
| `actionableeventorchestration` | 7 | 6.1 KiB | 1.62 | 0.46 | 24.4 | 2.24 | 7.0 KiB for 4.9 KiB of `timelineObjectDefinitions/CustomerStory.timelineObjectDefinition` |
| `salesforcepricing` | 1 | 3.6 KiB | 1.40 | 0.70 | 122.0 | 2.79 | 5.0 KiB for 3.6 KiB of `pricingRecipe/NGPDefaultRecipe.pricingRecipe` |
| `flows` | 2 | 3.5 KiB | 4.81 | 4.71 | 77.5 | 2.41 | 16.7 KiB for 3.4 KiB of `flows/sfdc_default_ReportExport_Protection_Flow.flow` |
| `scheduling` | 1 | 2.8 KiB | 0.27 | 0.27 | 106.0 | 3.17 | 774 B for 2.8 KiB of `fieldServiceMobileConfigs/Field_Service_Mobile_Settings.fieldServiceMobileConfig` |
| `b2bloyaltymanagement` | 3 | 2.5 KiB | 0.63 | 0.07 | 38.3 | 2.67 | 590 B for 2.1 KiB of `settings/IndustriesLoyalty.settings` |
| `servicecloud` | 4 | 2.4 KiB | 2.63 | 1.32 | 40.5 | 2.66 | 4.5 KiB for 1.6 KiB of `entitlementProcesses/standard case.entitlementProcess` |
| `documents` | 8 | 2.3 KiB | 2.03 | 1.30 | 29.6 | 2.44 | 807 B for 482 B of `documents/PSSExpCloudFillablePDFForms/LiheapApplicationWithPeriodicIncomeDetails_pdf.pdf-meta.xml` |
| `digitalexperience` | 2 | 1.8 KiB | 1.36 | 0.63 | 50.5 | 2.42 | 1.4 KiB for 1.2 KiB of `digitalExperiences/content/Brand_Center/Brand_Center.digitalExperience-meta.xml` |
| `agentforceforhealthcloudaddon` | 2 | 1.7 KiB | 0.62 | 0.04 | 42.0 | 2.59 | 536 B for 1.2 KiB of `settings/EinsteinGpt.settings` |
| `fieldmappings` | 2 | 1.5 KiB | 1.12 | 0.66 | 46.5 | 2.57 | 945 B for 807 B of `fieldRestrictionRules/Ruleeceed79d48cbd49d279d55f8dbcc3bdf3b94354a2fe7b5b93f7654cbc9df03aa.rule` |
| `brokerage` | 1 | 1.1 KiB | 0.49 | 0.04 | 54.0 | 2.58 | 552 B for 1.1 KiB of `settings/IndustriesPricing.settings` |
| `commercerlmsubscription` | 5 | 1.1 KiB | 2.26 | 0.17 | 21.6 | 2.41 | 528 B for 280 B of `settings/DynamicFulfillmentOrchestrator.settings` |
| `assetscheduling` | 1 | 1.0 KiB | 0.52 | 0.16 | 41.0 | 2.60 | 564 B for 1.0 KiB of `appointmentSchedulingPolicies/default_appointment_scheduling_policy.policy` |
| `crmuser` | 1 | 956 B | 0.58 | 0.05 | 46.0 | 2.70 | 552 B for 956 B of `settings/HighVelocitySales.settings` |
| `fleetmanagement` | 1 | 808 B | 0.71 | 0.06 | 42.0 | 2.84 | 576 B for 808 B of `settings/IndustriesManufacturing.settings` |
| `consentbannersettings` | 2 | 668 B | 1.57 | 0.89 | 31.0 | 2.21 | 527 B for 337 B of `actionableListDefinitions/General_Contact_List.actionableListDefinition` |
| `globalpromotionsmgmtbasic` | 1 | 664 B | 0.89 | 0.05 | 34.0 | 2.48 | 592 B for 664 B of `settings/IndustriesUnifiedPromotions.settings` |
| `billingadvanced` | 3 | 604 B | 2.61 | 1.05 | 22.3 | 2.65 | 570 B for 190 B of `settings/Billing.settings` |
| `multichannelnotificationsfeature` | 1 | 552 B | 0.98 | 0.06 | 32.0 | 2.34 | 540 B for 552 B of `settings/ServiceCloudNotificationOrchestrator.settings` |
| `homepage` | 1 | 534 B | 1.57 | 0.74 | 38.0 | 2.43 | 836 B for 534 B of `homePageLayouts/DE Default.homePageLayout` |
| `caseclassification` | 1 | 519 B | 0.97 | 0.08 | 34.0 | 2.42 | 501 B for 519 B of `settings/EinsteinAgent.settings` |
| `automotivedealeressentials` | 1 | 479 B | 1.18 | 0.08 | 32.0 | 2.46 | 564 B for 479 B of `settings/IndustriesAutomotive.settings` |
| `accountingsubledgergrowthedition` | 1 | 476 B | 1.04 | 0.07 | 32.0 | 2.49 | 495 B for 476 B of `settings/Accounting.settings` |
| `genreplyrecommendations` | 1 | 458 B | 1.25 | 0.09 | 30.0 | 2.50 | 572 B for 458 B of `settings/AIReplyRecommendations.settings` |
| `eanducoretimesheetservice` | 2 | 456 B | 2.27 | 0.19 | 22.0 | 2.35 | 521 B for 247 B of `settings/LaborCostOptimization.settings` |
| `revsubscriptionmanagement` | 2 | 434 B | 2.34 | 0.15 | 22.0 | 2.69 | 508 B for 217 B of `settings/CollectionsDashboard.settings` |
| `claimmgmtfoundation` | 2 | 430 B | 2.40 | 0.15 | 22.0 | 2.24 | 520 B for 223 B of `settings/ClaimMgmtFoundationEnabled.settings` |
| `einsteinassistant` | 1 | 401 B | 1.30 | 0.08 | 26.0 | 2.30 | 521 B for 401 B of `settings/EinsteinAssistant.settings` |
| `industriesfieldservice` | 1 | 322 B | 1.62 | 0.10 | 24.0 | 2.27 | 523 B for 322 B of `settings/IndustriesFieldService.settings` |
| `assetconnectedservices` | 1 | 302 B | 1.72 | 0.11 | 24.0 | 2.26 | 520 B for 302 B of `settings/IndustriesConnectedService.settings` |
| `mediacloud` | 2 | 295 B | 3.11 | 0.22 | 18.0 | 2.49 | 492 B for 185 B of `settings/MediaAdSales.settings` |
| `commsb2cserviceconsole` | 1 | 274 B | 1.85 | 0.12 | 24.0 | 2.34 | 506 B for 274 B of `settings/CommsServiceConsole.settings` |
| `channelpartnerinventory` | 1 | 265 B | 2.02 | 0.12 | 22.0 | 2.60 | 534 B for 265 B of `settings/IndustriesChannelPartnerInventory.settings` |
| `b2bcommerce` | 1 | 256 B | 2.08 | 0.13 | 26.0 | 2.45 | 532 B for 256 B of `settings/Inventory.settings` |
| `brandkit` | 1 | 247 B | 1.99 | 0.13 | 24.0 | 2.47 | 492 B for 247 B of `settings/BrandKit.settings` |
| `insurancebrokerage` | 1 | 241 B | 2.26 | 0.13 | 26.0 | 2.42 | 544 B for 241 B of `settings/IndustriesUsage.settings` |
| `rebateandaccrualmgmtadvncd` | 1 | 241 B | 2.16 | 0.13 | 22.0 | 2.62 | 520 B for 241 B of `settings/RebateAndAccrualMgmtAdvncd.settings` |
| `easytrialheaderallowed` | 1 | 233 B | 2.24 | 0.14 | 22.0 | 2.13 | 522 B for 233 B of `settings/PaynowStarterUpgradeEnabled.settings` |
| `commscloud` | 1 | 229 B | 2.24 | 0.14 | 22.0 | 2.66 | 514 B for 229 B of `settings/TmfOutboundNotification.settings` |
| `genaiassessmentquestions` | 1 | 225 B | 2.28 | 0.14 | 22.0 | 2.67 | 512 B for 225 B of `settings/IndustriesLsCommercial.settings` |
| `inventoryreplenishment` | 1 | 225 B | 2.28 | 0.14 | 22.0 | 2.67 | 512 B for 225 B of `settings/InventoryReplenishment.settings` |
| `referralmarketing` | 1 | 221 B | 2.30 | 0.14 | 22.0 | 2.53 | 508 B for 221 B of `settings/ReferralMarketing.settings` |
| `dealintelligence` | 1 | 217 B | 2.38 | 0.15 | 22.0 | 2.23 | 516 B for 217 B of `settings/UnifiedSalesIntelligence.settings` |
| `inventoryallocation` | 1 | 213 B | 2.38 | 0.15 | 22.0 | 2.70 | 506 B for 213 B of `settings/InventoryAllocation.settings` |
| `serviceworkforcemanagement` | 1 | 213 B | 2.38 | 0.15 | 22.0 | 2.70 | 506 B for 213 B of `settings/WorkforceEngagement.settings` |
| `mediaanalytics` | 1 | 205 B | 2.44 | 0.16 | 22.0 | 2.69 | 500 B for 205 B of `settings/OpportunityScore.settings` |
| `mfgserviceconsole` | 1 | 205 B | 2.45 | 0.16 | 22.0 | 2.73 | 502 B for 205 B of `settings/MfgServiceConsole.settings` |
| `industriesmanufacturing` | 1 | 195 B | 2.54 | 0.16 | 22.0 | 2.75 | 496 B for 195 B of `settings/ChannelRevMgmt.settings` |
| `stockrotation` | 1 | 189 B | 2.61 | 0.17 | 22.0 | 2.79 | 494 B for 189 B of `settings/StockRotation.settings` |
| `accountplans` | 1 | 181 B | 2.71 | 0.18 | 22.0 | 1.86 | 490 B for 181 B of `settings/AccountPlan.settings` |
| `agentforceforpartnersonwhatsapp` | 1 | 181 B | 2.71 | 0.18 | 22.0 | 1.86 | 490 B for 181 B of `settings/LiveMessage.settings` |
| `nftcloudentities` | 1 | 161 B | 2.97 | 0.20 | 22.0 | 1.74 | 478 B for 161 B of `settings/Web3.settings` |
| `experience` | 1 | 138 B | 3.41 | 2.32 | 22.0 | 1.74 | 470 B for 138 B of `communities/Internal Zone.community` |
| `emergencymanagement` | 1 | 127 B | 3.61 | 0.19 | 14.0 | 1.95 | 458 B for 127 B of `settings/ServiceMgmtKnwlgArtclConfig.settings` |
| `eanduagentforce` | 1 | 121 B | 3.69 | 0.26 | 14.0 | 1.95 | 446 B for 121 B of `settings/TmshtLaborCostOptimAi.settings` |

### Throughput by feature

| Feature | Docs | Input size | `read_events` | Parse | Parse / reader | Write |
|---|---:|---:|---:|---:|---:|---:|
| `permissions` | 795 | 78.34 MiB | 490.2 MiB/s | 72.7 MiB/s | 6.75× | 806.5 MiB/s |
| `objects` | 1,962 | 10.72 MiB | 441.7 MiB/s | 63.8 MiB/s | 6.92× | 367.9 MiB/s |
| `layouts` | 780 | 2.66 MiB | 501.1 MiB/s | 65.7 MiB/s | 7.63× | 533.5 MiB/s |
| `custommetadata` | 215 | 1014.8 KiB | 541.6 MiB/s | 75.4 MiB/s | 7.19× | 401.5 MiB/s |
| `settings` | 197 | 813.4 KiB | 566.4 MiB/s | 81.6 MiB/s | 6.94× | 704.7 MiB/s |
| `packaging` | 7 | 569.3 KiB | 589.4 MiB/s | 113.4 MiB/s | 5.20× | 1046.7 MiB/s |
| `reports` | 84 | 487.9 KiB | 519.1 MiB/s | 71.6 MiB/s | 7.25× | 462.6 MiB/s |
| `apex` | 1,216 | 398.7 KiB | 494.2 MiB/s | 63.9 MiB/s | 7.73× | 477.0 MiB/s |
| `automation` | 26 | 95.0 KiB | 669.9 MiB/s | 84.4 MiB/s | 7.94× | 622.6 MiB/s |
| `quickactions` | 63 | 87.8 KiB | 581.2 MiB/s | 77.1 MiB/s | 7.54× | 587.4 MiB/s |
| `advanceddecisiontable` | 42 | 83.3 KiB | 544.2 MiB/s | 68.7 MiB/s | 7.92× | 606.8 MiB/s |
| `applications` | 55 | 71.1 KiB | 552.6 MiB/s | 66.0 MiB/s | 8.37× | 566.8 MiB/s |
| `omnistudio` | 32 | 51.8 KiB | 615.7 MiB/s | 80.1 MiB/s | 7.69× | 535.0 MiB/s |
| `managedcontent` | 216 | 50.5 KiB | 598.2 MiB/s | 82.6 MiB/s | 7.24× | 513.7 MiB/s |
| `lwc` | 176 | 50.4 KiB | 657.8 MiB/s | 76.0 MiB/s | 8.66× | 444.2 MiB/s |
| `platformevents` | 1 | 32.4 KiB | 683.2 MiB/s | 95.7 MiB/s | 7.14× | 615.3 MiB/s |
| `email` | 35 | 18.2 KiB | 598.6 MiB/s | 69.0 MiB/s | 8.67× | 497.3 MiB/s |
| `integration` | 9 | 11.0 KiB | 669.0 MiB/s | 107.4 MiB/s | 6.23× | 693.8 MiB/s |
| `b2cloyaltymanagementplus` | 21 | 9.1 KiB | 743.8 MiB/s | 97.7 MiB/s | 7.61× | 515.1 MiB/s |
| `territorymanagement` | 18 | 9.1 KiB | 594.4 MiB/s | 68.9 MiB/s | 8.63× | 531.9 MiB/s |
| `features` | 27 | 7.8 KiB | 682.1 MiB/s | 83.4 MiB/s | 8.18× | 463.8 MiB/s |
| `businessrulesengine` | 3 | 6.7 KiB | 590.4 MiB/s | 78.2 MiB/s | 7.55× | 667.4 MiB/s |
| `actionableeventorchestration` | 7 | 6.1 KiB | 399.7 MiB/s | 104.0 MiB/s | 3.84× | 1168.8 MiB/s |
| `salesforcepricing` | 1 | 3.6 KiB | 733.7 MiB/s | 101.1 MiB/s | 7.25× | 694.6 MiB/s |
| `flows` | 2 | 3.5 KiB | 600.1 MiB/s | 66.5 MiB/s | 9.03× | 376.9 MiB/s |
| `scheduling` | 1 | 2.8 KiB | 694.3 MiB/s | 87.1 MiB/s | 7.97× | 560.4 MiB/s |
| `b2bloyaltymanagement` | 3 | 2.5 KiB | 862.2 MiB/s | 114.6 MiB/s | 7.52× | 563.7 MiB/s |
| `servicecloud` | 4 | 2.4 KiB | 629.0 MiB/s | 82.0 MiB/s | 7.67× | 461.6 MiB/s |
| `documents` | 8 | 2.3 KiB | 632.5 MiB/s | 73.5 MiB/s | 8.61× | 535.5 MiB/s |
| `digitalexperience` | 2 | 1.8 KiB | 612.0 MiB/s | 76.7 MiB/s | 7.98× | 500.6 MiB/s |
| `agentforceforhealthcloudaddon` | 2 | 1.7 KiB | 789.1 MiB/s | 103.3 MiB/s | 7.64× | 554.5 MiB/s |
| `fieldmappings` | 2 | 1.5 KiB | 602.0 MiB/s | 83.5 MiB/s | 7.21× | 626.1 MiB/s |
| `brokerage` | 1 | 1.1 KiB | 719.0 MiB/s | 93.9 MiB/s | 7.65× | 570.1 MiB/s |
| `commercerlmsubscription` | 5 | 1.1 KiB | 755.9 MiB/s | 92.8 MiB/s | 8.14× | 474.0 MiB/s |
| `assetscheduling` | 1 | 1.0 KiB | 745.2 MiB/s | 101.8 MiB/s | 7.32× | 548.2 MiB/s |
| `crmuser` | 1 | 956 B | 764.7 MiB/s | 99.5 MiB/s | 7.68× | 580.0 MiB/s |
| `fleetmanagement` | 1 | 808 B | 741.9 MiB/s | 98.1 MiB/s | 7.56× | 549.3 MiB/s |
| `consentbannersettings` | 2 | 668 B | 556.3 MiB/s | 65.8 MiB/s | 8.46× | 409.1 MiB/s |
| `globalpromotionsmgmtbasic` | 1 | 664 B | 864.7 MiB/s | 119.4 MiB/s | 7.24× | 559.3 MiB/s |
| `billingadvanced` | 3 | 604 B | 747.3 MiB/s | 90.8 MiB/s | 8.23× | 459.9 MiB/s |
| `multichannelnotificationsfeature` | 1 | 552 B | 781.6 MiB/s | 102.4 MiB/s | 7.63× | 546.1 MiB/s |
| `homepage` | 1 | 534 B | 693.0 MiB/s | 93.6 MiB/s | 7.41× | 790.2 MiB/s |
| `caseclassification` | 1 | 519 B | 681.5 MiB/s | 86.1 MiB/s | 7.91× | 545.7 MiB/s |
| `automotivedealeressentials` | 1 | 479 B | 732.3 MiB/s | 98.3 MiB/s | 7.45× | 522.5 MiB/s |
| `accountingsubledgergrowthedition` | 1 | 476 B | 682.5 MiB/s | 89.0 MiB/s | 7.67× | 528.3 MiB/s |
| `genreplyrecommendations` | 1 | 458 B | 757.7 MiB/s | 109.1 MiB/s | 6.94× | 518.5 MiB/s |
| `eanducoretimesheetservice` | 2 | 456 B | 795.8 MiB/s | 106.8 MiB/s | 7.45× | 499.0 MiB/s |
| `revsubscriptionmanagement` | 2 | 434 B | 766.0 MiB/s | 100.9 MiB/s | 7.59× | 474.5 MiB/s |
| `claimmgmtfoundation` | 2 | 430 B | 775.4 MiB/s | 104.2 MiB/s | 7.44× | 507.2 MiB/s |
| `einsteinassistant` | 1 | 401 B | 845.6 MiB/s | 113.5 MiB/s | 7.45× | 528.3 MiB/s |
| `industriesfieldservice` | 1 | 322 B | 854.5 MiB/s | 115.6 MiB/s | 7.39× | 487.3 MiB/s |
| `assetconnectedservices` | 1 | 302 B | 806.9 MiB/s | 108.8 MiB/s | 7.42× | 475.7 MiB/s |
| `mediacloud` | 2 | 295 B | 819.9 MiB/s | 93.0 MiB/s | 8.81× | 483.7 MiB/s |
| `commsb2cserviceconsole` | 1 | 274 B | 760.6 MiB/s | 102.5 MiB/s | 7.42× | 506.6 MiB/s |
| `channelpartnerinventory` | 1 | 265 B | 930.0 MiB/s | 128.2 MiB/s | 7.26× | 504.5 MiB/s |
| `b2bcommerce` | 1 | 256 B | 661.8 MiB/s | 92.1 MiB/s | 7.19× | 515.0 MiB/s |
| `brandkit` | 1 | 247 B | 695.4 MiB/s | 92.2 MiB/s | 7.54× | 500.6 MiB/s |
| `insurancebrokerage` | 1 | 241 B | 628.1 MiB/s | 85.7 MiB/s | 7.33× | 513.4 MiB/s |
| `rebateandaccrualmgmtadvncd` | 1 | 241 B | 844.0 MiB/s | 117.5 MiB/s | 7.18× | 480.6 MiB/s |
| `easytrialheaderallowed` | 1 | 233 B | 820.6 MiB/s | 112.3 MiB/s | 7.31× | 508.1 MiB/s |
| `commscloud` | 1 | 229 B | 803.9 MiB/s | 109.4 MiB/s | 7.35× | 497.7 MiB/s |
| `genaiassessmentquestions` | 1 | 225 B | 783.4 MiB/s | 108.9 MiB/s | 7.20× | 492.2 MiB/s |
| `inventoryreplenishment` | 1 | 225 B | 798.9 MiB/s | 109.2 MiB/s | 7.32× | 480.5 MiB/s |
| `referralmarketing` | 1 | 221 B | 795.6 MiB/s | 105.1 MiB/s | 7.57× | 480.0 MiB/s |
| `dealintelligence` | 1 | 217 B | 760.9 MiB/s | 106.6 MiB/s | 7.14× | 523.3 MiB/s |
| `inventoryallocation` | 1 | 213 B | 763.3 MiB/s | 103.8 MiB/s | 7.35× | 479.2 MiB/s |
| `serviceworkforcemanagement` | 1 | 213 B | 763.2 MiB/s | 100.8 MiB/s | 7.57× | 479.0 MiB/s |
| `mediaanalytics` | 1 | 205 B | 707.8 MiB/s | 99.0 MiB/s | 7.15× | 459.4 MiB/s |
| `mfgserviceconsole` | 1 | 205 B | 756.2 MiB/s | 98.4 MiB/s | 7.69× | 449.0 MiB/s |
| `industriesmanufacturing` | 1 | 195 B | 689.3 MiB/s | 97.8 MiB/s | 7.05× | 483.2 MiB/s |
| `stockrotation` | 1 | 189 B | 710.8 MiB/s | 91.7 MiB/s | 7.75× | 468.4 MiB/s |
| `accountplans` | 1 | 181 B | 657.3 MiB/s | 89.9 MiB/s | 7.31× | 511.9 MiB/s |
| `agentforceforpartnersonwhatsapp` | 1 | 181 B | 656.4 MiB/s | 88.4 MiB/s | 7.42× | 516.3 MiB/s |
| `nftcloudentities` | 1 | 161 B | 603.1 MiB/s | 79.9 MiB/s | 7.55× | 573.7 MiB/s |
| `experience` | 1 | 138 B | 605.4 MiB/s | 67.4 MiB/s | 8.98× | 568.9 MiB/s |
| `emergencymanagement` | 1 | 127 B | 1304.7 MiB/s | 118.9 MiB/s | 10.97× | 484.3 MiB/s |
| `eanduagentforce` | 1 | 121 B | 1266.4 MiB/s | 112.9 MiB/s | 11.22× | 471.8 MiB/s |

## Reproducing locally

See [Cargo features](./features.md) for the full list of category features.

```bash
# Full latest API corpus
cargo bench -p busbar-sf-types --bench corpus_memory --features full,dyn-component
cargo bench -p busbar-sf-types --bench corpus --features full,dyn-component
cargo bench -p busbar-sf-types --bench by_feature --features full,dyn-component

# Single feature (fast compile)
cargo bench -p busbar-sf-types --bench corpus_memory --no-default-features --features permissions,dyn-component
cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component
```
