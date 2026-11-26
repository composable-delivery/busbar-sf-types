//! The committed `describeMetadata` result against the registry.

use std::path::Path;

use super::describe::{MetadataDescribe, MetadataDescribeError, MetadataObject};
use super::{read_registry, MetadataRegistry};

const SMALL: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<soapenv:Envelope xmlns:soapenv="http://schemas.xmlsoap.org/soap/envelope/" xmlns="http://soap.sforce.com/2006/04/metadata"><soapenv:Body><describeMetadataResponse><result>
<metadataObjects><childXmlNames>ZetaChild</childXmlNames><childXmlNames>AlphaChild</childXmlNames><directoryName>objects</directoryName><inFolder>false</inFolder><metaFile>false</metaFile><suffix>object</suffix><xmlName>Parent</xmlName></metadataObjects>
<metadataObjects><directoryName>lwc</directoryName><inFolder>false</inFolder><metaFile>false</metaFile><xmlName>Bundle</xmlName></metadataObjects>
<organizationNamespace></organizationNamespace><partialSaveAllowed>true</partialSaveAllowed><testRequired>false</testRequired>
</result></describeMetadataResponse></soapenv:Body></soapenv:Envelope>"#;

#[test]
fn entries_parse_in_sorted_order_with_sorted_children() {
    let describe = MetadataDescribe::parse(SMALL, "66.0").unwrap();
    assert_eq!(describe.api_version, "66.0");
    let names: Vec<&str> = describe
        .objects
        .iter()
        .map(|o| o.xml_name.as_str())
        .collect();
    assert_eq!(names, ["Bundle", "Parent"]);
    assert_eq!(describe.objects[0].suffix, None);
    assert_eq!(
        describe.objects[1].child_xml_names,
        ["AlphaChild", "ZetaChild"]
    );
}

#[test]
fn malformed_describes_are_refused() {
    let parse = |xml: &str| MetadataDescribe::parse(xml, "66.0");
    assert_eq!(parse("<a/>"), Err(MetadataDescribeError::Empty));
    assert!(matches!(
        parse("<a><b></a>"),
        Err(MetadataDescribeError::Xml { .. })
    ));
    let bad_bool = SMALL.replacen("<inFolder>false", "<inFolder>yes", 1);
    assert_eq!(
        parse(&bad_bool),
        Err(MetadataDescribeError::NotBoolean {
            position: 1,
            member: "inFolder"
        })
    );
    let duplicate = SMALL.replacen("<xmlName>Parent", "<xmlName>Bundle", 1);
    assert_eq!(
        parse(&duplicate),
        Err(MetadataDescribeError::Duplicate {
            xml_name: "Bundle".to_owned()
        })
    );
}

/// The entries of the committed describe that are absent from the registry or differ from it,
/// as the type name and the field: `missing`, `directoryName`, `suffix` or `inFolder`, sorted
/// by name.
///
/// The describe is the `describeMetadata` result, as of the API version in
/// `describe/metadata/api-version.txt`, of an Enterprise scratch org with no added feature. The
/// registry is the file of the source-deploy-retrieve commit named in its `SOURCE`, which lists
/// neither every type an org reports nor always the suffix the org reports, so a few entries
/// differ. A change of either input that changes this list fails the test below, so the change
/// is looked at.
const EXPECTED_DIFFERENCES: &[(&str, &str)] = &[
    ("AppFrameworkApp", "missing"),
    ("ContentTypeBundle", "suffix"),
    ("ContentWorkspace", "missing"),
    ("ContentWorkspacePermission", "missing"),
    ("Document", "suffix"),
    ("EngmtChannelTypeConfig", "missing"),
    ("ExperiencePropertyTypeBundle", "suffix"),
    ("LightningTypeBundle", "suffix"),
    ("MailAppOwaWhitelist", "missing"),
    ("PlatformEventMigration", "missing"),
    ("ReplyEmailConfig", "missing"),
    ("SecurityCustomBaseline", "missing"),
    ("SrvcMgmtCollabAppFldDef", "missing"),
    ("SrvcMgmtCollabAppObjDef", "missing"),
    ("StaticDynamicValMapping", "missing"),
    ("TagSet", "missing"),
];

/// The entries of `objects` that the registry, top-level and child types, lacks or differs in.
fn differences(
    registry: &MetadataRegistry,
    objects: &[MetadataObject],
) -> Vec<(String, &'static str)> {
    let mut all: Vec<&super::raw::RegistryType> = Vec::new();
    for top in registry.file.types.values() {
        all.push(top);
        if let Some(children) = &top.children {
            all.extend(children.types.values());
        }
    }
    let mut found = Vec::new();
    for object in objects {
        let Some(entry) = all.iter().find(|entry| entry.name == object.xml_name) else {
            found.push((object.xml_name.clone(), "missing"));
            continue;
        };
        if entry.directory_name != object.directory_name {
            found.push((object.xml_name.clone(), "directoryName"));
        }
        if entry.suffix != object.suffix {
            found.push((object.xml_name.clone(), "suffix"));
        }
        if entry.in_folder != object.in_folder {
            found.push((object.xml_name.clone(), "inFolder"));
        }
    }
    found.sort();
    found
}

#[test]
fn the_describe_differs_from_the_registry_only_in_the_pinned_entries() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let registry = read_registry(&root.join("registry/source-deploy-retrieve")).unwrap();
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let describe = MetadataDescribe::parse(
        &read("describe/metadata/describe-metadata.xml"),
        read("describe/metadata/api-version.txt").trim(),
    )
    .unwrap();
    let found = differences(&registry, &describe.objects);
    let found: Vec<(&str, &str)> = found.iter().map(|(n, f)| (n.as_str(), *f)).collect();
    assert_eq!(
        found, EXPECTED_DIFFERENCES,
        "the describe and the registry differ in other entries than the pinned ones"
    );
}
