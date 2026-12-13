//! `sf_typegen::type_requirements` on the fixtures under `tests/fixtures/type_requirements/`:
//! `first.html` lists Alpha, Beta, Gamma, Delta and Empty; `second.html` lists Alpha, Delta,
//! Omega, Beta and Zeta.

use sf_typegen::type_requirements::{
    Edition, Page, PageReadError, RequirementsReadError, Source, TypeRequirement, TypeRequirements,
    TypeRequirementsCommand, TypeRequirementsError, UsageProblem,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn fixture(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/type_requirements")
        .join(file)
}

fn source(api_version: &str, label: &str) -> Source {
    Source {
        api_version: api_version.to_owned(),
        label: label.to_owned(),
    }
}

fn first() -> Page {
    Page::read(&fixture("first.html")).expect("the first fixture reads")
}

fn second() -> Page {
    Page::read(&fixture("second.html")).expect("the second fixture reads")
}

fn united() -> TypeRequirements {
    TypeRequirements::union([
        (source("67.0", "first page"), first()),
        (source("68.0", "second page"), second()),
    ])
}

fn names(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn requirement(features: &[&str], settings: &[&str], editions: &[Edition]) -> TypeRequirement {
    TypeRequirement {
        features: names(features),
        settings: names(settings),
        editions: editions.iter().copied().collect(),
    }
}

/// A page of one type with the given edition headings, each followed by its `code-block`.
fn page_of(type_name: &str, editions: &[(&str, &str)]) -> String {
    let mut html =
        format!("<doc-heading header=\"{type_name}\" hash=\"x\" aria-level=\"2\"></doc-heading>\n");
    for (edition, block) in editions {
        html.push_str(&format!(
            "<doc-heading header=\"{edition}\" hash=\"x\" aria-level=\"3\"></doc-heading>\n\
             <div><dx-code-block code-block=\"{block}\"> </dx-code-block></div>\n"
        ));
    }
    html
}

fn only_definition(type_name: &str, block: &str) -> Result<Page, PageReadError> {
    Page::parse(&page_of(type_name, &[("Enterprise", block)]))
}

#[test]
fn a_type_with_a_definition_keeps_its_features_and_the_keys_of_its_settings() {
    let page = first();
    assert_eq!(
        page.defined["Alpha"],
        requirement(
            &["COMMUNITIES", "MAXAPEXCODESIZE"],
            &["aSettings", "zSettings"],
            &[]
        )
    );
}

#[test]
fn a_type_with_a_definition_that_names_nothing_is_defined_with_empty_sets() {
    assert_eq!(first().defined["Empty"], requirement(&[], &[], &[]));
}

#[test]
fn a_type_without_a_definition_is_undefined() {
    let page = first();
    assert_eq!(page.undefined, names(&["Delta"]));
    assert!(!page.defined.contains_key("Delta"));
}

#[test]
fn the_page_lists_every_type_once_and_only_types() {
    let page = first();
    let listed: BTreeSet<_> = page
        .defined
        .keys()
        .chain(&page.undefined)
        .cloned()
        .collect();
    assert_eq!(listed, names(&["Alpha", "Beta", "Delta", "Empty", "Gamma"]));
}

#[test]
fn enterprise_is_preferred_and_is_not_recorded() {
    let alpha = &first().defined["Alpha"];
    assert!(!alpha.features.contains("DEVONLY"));
    assert!(alpha.editions.is_empty());
}

#[test]
fn developer_is_the_next_choice_and_is_recorded() {
    assert_eq!(
        first().defined["Beta"],
        requirement(&["BETAFEATURE"], &["betaSettings"], &[Edition::Developer])
    );
}

#[test]
fn otherwise_the_first_edition_on_the_page_is_used_and_recorded() {
    assert_eq!(
        first().defined["Gamma"],
        requirement(&["PROFEATURE"], &[], &[Edition::Professional])
    );
}

#[test]
fn a_quantity_suffix_is_removed_and_a_feature_is_upper_case() {
    let page = only_definition(
        "T",
        "{&quot;features&quot;:[&quot;MaxApexCodeSize:10&quot;,&quot;communities&quot;,&quot;Odd:x&quot;]}",
    )
    .expect("the page reads");
    assert_eq!(
        page.defined["T"].features,
        names(&["MAXAPEXCODESIZE", "COMMUNITIES", "ODD:X"])
    );
}

#[test]
fn every_character_reference_in_a_code_block_is_decoded() {
    for (block, expected) in [
        ("{&quot;features&quot;:[&quot;A&quot;]}", "A"),
        ("{&#34;features&#34;:[&#34;B&#34;]}", "B"),
        ("{&#x22;features&#x22;:[&#x22;C&#x22;]}", "C"),
        ("{&#X22;features&#X22;:[&#X22;D&#X22;]}", "D"),
        ("{&quot;features&quot;:[&quot;E&amp;F&quot;]}", "E&F"),
        ("{&quot;features&quot;:[&quot;&lt;G&gt;&quot;]}", "<G>"),
        ("{&quot;features&quot;:[&quot;H&apos;I&quot;]}", "H'I"),
        ("{&quot;features&quot;:[&quot;J&#39;K&quot;]}", "J'K"),
        ("{&quot;features&quot;:[&quot;L&#x27;M&quot;]}", "L'M"),
        (
            "{&quot;features&quot;:[&quot;N&unknown;O&quot;]}",
            "N&UNKNOWN;O",
        ),
    ] {
        let page = only_definition("T", block).unwrap_or_else(|error| panic!("{block}: {error}"));
        assert_eq!(page.defined["T"].features, names(&[expected]), "{block}");
    }
}

#[test]
fn escaped_text_in_a_type_name_is_decoded() {
    let page =
        Page::parse("<doc-heading header=\"A&amp;B\" hash=\"x\" aria-level=\"2\"></doc-heading>")
            .expect("the page reads");
    assert_eq!(page.undefined, names(&["A&B"]));
}

#[test]
fn a_code_block_that_is_not_json_is_an_error_naming_the_type_and_edition() {
    let error = only_definition("Broken", "{&quot;features&quot;: [").expect_err("not JSON");
    assert!(
        matches!(&error, PageReadError::InvalidJson { type_name, edition, .. }
            if type_name == "Broken" && *edition == Edition::Enterprise),
        "{error}"
    );
    let message = error.to_string();
    assert!(
        message.contains("Broken") && message.contains("Enterprise"),
        "{message}"
    );
}

#[test]
fn a_broken_definition_of_an_edition_that_is_not_used_is_still_an_error() {
    let html = page_of("Broken", &[("Developer", "not json"), ("Enterprise", "{}")]);
    let error = Page::parse(&html).expect_err("the Developer definition is not JSON");
    assert!(error.to_string().contains("Developer"), "{error}");
}

#[test]
fn a_definition_that_is_not_an_object_is_an_error_naming_the_type() {
    let error = only_definition("Listed", "[1]").expect_err("an array");
    assert!(
        matches!(&error, PageReadError::NotAnObject { type_name, .. } if type_name == "Listed")
    );
}

#[test]
fn features_that_are_not_an_array_of_strings_are_an_error_naming_the_type() {
    for block in [
        "{&quot;features&quot;: &quot;A&quot;}",
        "{&quot;features&quot;: [1]}",
        "{&quot;features&quot;: null}",
    ] {
        let error = only_definition("Wrong", block).expect_err(block);
        assert!(
            matches!(&error, PageReadError::FeaturesNotStrings { type_name, .. } if type_name == "Wrong"),
            "{block}: {error}"
        );
    }
}

#[test]
fn settings_that_are_not_an_object_are_an_error_naming_the_type() {
    for block in [
        "{&quot;settings&quot;: [&quot;a&quot;]}",
        "{&quot;settings&quot;: &quot;a&quot;}",
        "{&quot;settings&quot;: null}",
    ] {
        let error = only_definition("Wrong", block).expect_err(block);
        assert!(
            matches!(&error, PageReadError::SettingsNotAnObject { type_name, .. } if type_name == "Wrong"),
            "{block}: {error}"
        );
    }
}

#[test]
fn a_code_block_without_a_closing_quotation_mark_is_an_error_naming_the_type() {
    let html = "<doc-heading header=\"Open\" hash=\"x\" aria-level=\"2\"></doc-heading>\n\
                <doc-heading header=\"Enterprise\" hash=\"x\" aria-level=\"3\"></doc-heading>\n\
                <dx-code-block code-block=\"{}>";
    let error = Page::parse(html).expect_err("the attribute is not closed");
    assert!(
        matches!(&error, PageReadError::UnclosedCodeBlock { type_name, .. } if type_name == "Open")
    );
}

#[test]
fn an_attribute_whose_name_ends_in_code_block_is_not_the_code_block() {
    let html = "<doc-heading header=\"Odd\" hash=\"x\" aria-level=\"2\"></doc-heading>\n\
                <doc-heading header=\"Enterprise\" hash=\"x\" aria-level=\"3\"></doc-heading>\n\
                <div data-code-block=\"{&quot;features&quot;:[&quot;WRONG&quot;]}\"></div>";
    let page = Page::parse(html).expect("the page reads");
    assert_eq!(page.undefined, names(&["Odd"]));
    assert!(page.defined.is_empty());
}

#[test]
fn a_second_heading_of_one_edition_under_a_type_is_an_error_naming_both() {
    let html = page_of("Twice", &[("Developer", "{}"), ("Developer", "{}")]);
    let error = Page::parse(&html).expect_err("two Developer headings");
    assert!(
        matches!(&error, PageReadError::DuplicateEdition { type_name, edition }
            if type_name == "Twice" && *edition == Edition::Developer),
        "{error}"
    );
    let message = error.to_string();
    assert!(
        message.contains("Twice") && message.contains("Developer"),
        "{message}"
    );
    let apart = format!(
        "{}{}",
        page_of("One", &[("Developer", "{}")]),
        page_of("Two", &[("Developer", "{}")])
    );
    Page::parse(&apart).expect("one heading of an edition under each of two types");
}

#[test]
fn a_feature_with_no_name_once_its_quantity_is_removed_is_an_error_naming_the_type() {
    for feature in ["", ":3"] {
        let block = format!("{{&quot;features&quot;:[&quot;{feature}&quot;]}}");
        let error = only_definition("Nameless", &block).expect_err(feature);
        assert!(
            matches!(&error, PageReadError::EmptyFeature { type_name, .. } if type_name == "Nameless"),
            "{feature:?}: {error}"
        );
        assert!(error.to_string().contains("Nameless"), "{error}");
    }
}

#[test]
fn united_pages_record_every_edition_used_that_is_not_enterprise() {
    let developer = page_of(
        "T",
        &[("Developer", "{&quot;features&quot;:[&quot;A&quot;]}")],
    );
    let professional = page_of(
        "T",
        &[("Professional", "{&quot;features&quot;:[&quot;B&quot;]}")],
    );
    let enterprise = page_of(
        "T",
        &[("Enterprise", "{&quot;features&quot;:[&quot;C&quot;]}")],
    );
    let united = TypeRequirements::union([
        (source("1", "d"), Page::parse(&developer).expect("reads")),
        (source("1", "e"), Page::parse(&enterprise).expect("reads")),
        (source("1", "p"), Page::parse(&professional).expect("reads")),
    ]);
    assert_eq!(
        united.types["T"],
        requirement(
            &["A", "B", "C"],
            &[],
            &[Edition::Developer, Edition::Professional]
        )
    );
    let json = united.to_json().expect("serializes");
    assert!(
        json.contains("\"editions\": [\n        \"developer\",\n        \"professional\"\n      ]"),
        "{json}"
    );
    let only_enterprise =
        TypeRequirements::union([(source("1", "e"), Page::parse(&enterprise).expect("reads"))]);
    let json = only_enterprise.to_json().expect("serializes");
    assert!(!json.contains("edition"), "{json}");
}

/// A requirements file with `types` set to `types` and `undefined` to `undefined`.
fn file(types: &str, undefined: &str) -> String {
    format!(r#"{{"format":1,"sources":[],"types":{types},"undefined":{undefined}}}"#)
}

#[test]
fn a_list_of_names_that_is_not_ascending_or_repeats_or_has_an_empty_name_is_refused_naming_it() {
    use sf_typegen::type_requirements::NameListError;
    let one = |body: &str| file(&format!(r#"{{"T":{{{body}}}}}"#), "[]");
    let cases = [
        (
            one(r#""features":["B","A"],"settings":[]"#),
            NameListError::Unsorted {
                list: "types.T.features".to_owned(),
                name: "A".to_owned(),
            },
        ),
        (
            one(r#""features":[],"settings":["a","a"]"#),
            NameListError::Duplicate {
                list: "types.T.settings".to_owned(),
                name: "a".to_owned(),
            },
        ),
        (
            one(r#""features":[""],"settings":[]"#),
            NameListError::Empty {
                list: "types.T.features".to_owned(),
            },
        ),
        (
            one(r#""features":[],"settings":[],"editions":["group","developer"]"#),
            NameListError::Unsorted {
                list: "types.T.editions".to_owned(),
                name: "Developer".to_owned(),
            },
        ),
        (
            file("{}", r#"["b","a"]"#),
            NameListError::Unsorted {
                list: "undefined".to_owned(),
                name: "a".to_owned(),
            },
        ),
        (
            file("{}", r#"["a","a"]"#),
            NameListError::Duplicate {
                list: "undefined".to_owned(),
                name: "a".to_owned(),
            },
        ),
        (
            file(r#"{"":{"features":[],"settings":[]}}"#, "[]"),
            NameListError::Empty {
                list: "types".to_owned(),
            },
        ),
    ];
    for (json, expected) in cases {
        match TypeRequirements::from_json(&json) {
            Err(RequirementsReadError::Names(found)) => assert_eq!(found, expected, "{json}"),
            other => panic!("{json}: {other:?}"),
        }
    }
}

#[test]
fn a_type_listed_twice_is_an_error_naming_it() {
    let html = format!("{}{}", page_of("Twice", &[]), page_of("Twice", &[]));
    let error = Page::parse(&html).expect_err("Twice is listed twice");
    assert!(matches!(&error, PageReadError::DuplicateType { type_name } if type_name == "Twice"));
}

#[test]
fn a_file_that_cannot_be_read_is_an_error_naming_it() {
    let error = Page::read(&fixture("absent.html")).expect_err("the file is absent");
    assert!(error.to_string().contains("absent.html"), "{error}");
}

#[test]
fn two_pages_unite_per_type_with_the_first_listed_first() {
    let united = united();
    assert_eq!(
        united.sources,
        [source("67.0", "first page"), source("68.0", "second page")]
    );
    assert_eq!(
        united.types["Alpha"],
        requirement(
            &["COMMUNITIES", "MAXAPEXCODESIZE", "NEWER"],
            &["aSettings", "bSettings", "zSettings"],
            &[]
        )
    );
    assert_eq!(
        united.types["Delta"],
        requirement(&["DELTAFEATURE"], &[], &[])
    );
    assert_eq!(united.types["Beta"].features, names(&["BETAFEATURE"]));
}

#[test]
fn a_type_is_undefined_only_when_no_page_defines_it() {
    assert_eq!(united().undefined, ["Omega", "Zeta"]);
}

#[test]
fn the_type_count_counts_each_type_once() {
    assert_eq!(united().type_count(), 7);
}

#[test]
fn feature_counts_list_the_most_named_first() {
    let requirements = united();
    let counts = requirements.feature_counts();
    let features: BTreeSet<_> = counts.iter().map(|(feature, _)| *feature).collect();
    assert_eq!(counts.len(), features.len());
    assert!(
        counts.windows(2).all(|pair| pair[0].1 >= pair[1].1),
        "{counts:?}"
    );
    assert!(counts.iter().all(|(_, count)| *count == 1), "{counts:?}");
}

#[test]
fn the_same_pages_give_the_same_bytes() {
    let one = united().to_json().expect("serializes");
    let two = TypeRequirements::union([
        (source("67.0", "first page"), first()),
        (source("68.0", "second page"), second()),
    ])
    .to_json()
    .expect("serializes");
    assert_eq!(one, two);
    assert!(one.ends_with("}\n"));
    let alpha = one.find("\"Alpha\"").expect("Alpha is written");
    let beta = one.find("\"Beta\"").expect("Beta is written");
    assert!(alpha < beta, "types are written in ascending order");
}

#[test]
fn nothing_but_names_is_written() {
    let json = united().to_json().expect("serializes");
    for left_out in ["Sample Org", "enableZ", "orgName", "Prose that", "prose"] {
        assert!(!json.contains(left_out), "{left_out} is in {json}");
    }
}

#[test]
fn the_written_file_reads_back_equal() {
    let written = united();
    let read = TypeRequirements::from_json(&written.to_json().expect("serializes"))
        .expect("the written file reads");
    assert_eq!(read, written);
}

#[test]
fn a_key_that_is_not_a_field_is_refused_at_every_level() {
    for json in [
        r#"{"format":1,"sources":[],"types":{},"undefined":[],"extra":1}"#,
        r#"{"format":1,"sources":[{"api_version":"1","label":"l","url":"u"}],"types":{},"undefined":[]}"#,
        r#"{"format":1,"sources":[],"types":{"T":{"features":[],"settings":[],"orgName":"x"}},"undefined":[]}"#,
        r#"{"format":1,"sources":[],"types":{"T":{"features":[]}},"undefined":[]}"#,
        r#"{"format":1,"sources":[],"types":{"T":{"features":[],"settings":[],"editions":["sandbox"]}},"undefined":[]}"#,
        r#"{"format":1,"sources":[],"types":{"T":{"features":[],"settings":[],"edition":"developer"}},"undefined":[]}"#,
    ] {
        let error = TypeRequirements::from_json(json).expect_err(json);
        assert!(
            matches!(error, RequirementsReadError::Json(_)),
            "{json}: {error}"
        );
    }
}

#[test]
fn a_file_of_another_format_is_refused_before_its_keys_are_read() {
    let error = TypeRequirements::from_json(r#"{"format":2,"anything":true}"#)
        .expect_err("format 2 is not read");
    assert!(matches!(
        error,
        RequirementsReadError::UnsupportedFormat {
            found: 2,
            supported: 1
        }
    ));
}

#[test]
fn the_command_parses_its_options_and_defaults_the_output() {
    let command = TypeRequirementsCommand::parse([
        "--page", "a.html", "67.0", "A", "--page", "b.html", "68.0", "B",
    ])
    .expect("parses");
    assert_eq!(
        command.pages,
        [
            (PathBuf::from("a.html"), source("67.0", "A")),
            (PathBuf::from("b.html"), source("68.0", "B"))
        ]
    );
    assert_eq!(
        command.out,
        PathBuf::from("sf-typegen/schema/type-requirements.json")
    );
}

#[test]
fn a_usage_error_names_the_option() {
    for (args, named) in [
        (&[][..], "--page"),
        (&["--nope"][..], "--nope"),
        (&["--page", "a.html", "67.0"][..], "--page"),
        (&["--page", "a.html", "67.0", "A", "--out"][..], "--out"),
        (
            &["--page", "a.html", "67.0", "A", "--out", "--page"][..],
            "--out",
        ),
        (
            &["--page", "a.html", "67.0", "A", "--out", "x", "--out", "y"][..],
            "--out",
        ),
        (&["--page", "a.html", "67.0", "--out"][..], "--out"),
        (
            &[
                "--page", "a.html", "67.0", "A", "--page", "b.html", "68.0", "A",
            ][..],
            "--page",
        ),
    ] {
        let error = TypeRequirementsCommand::parse(args.iter().copied())
            .expect_err(&format!("{args:?} is not a command"));
        assert!(error.to_string().contains(named), "{args:?}: {error}");
    }
}

#[test]
fn a_page_path_or_api_version_that_starts_with_two_dashes_is_refused_like_a_label() {
    for (args, given) in [
        (&["--page", "--out", "67.0", "A"][..], "--out"),
        (&["--page", "a.html", "--page", "A"][..], "--page"),
    ] {
        let error = TypeRequirementsCommand::parse(args.iter().copied())
            .expect_err(&format!("{args:?} is not a command"));
        assert!(
            matches!(&error, TypeRequirementsError::Usage(UsageProblem::ValueIsOption { option, value })
                if option == "--page" && value == given),
            "{args:?}: {error}"
        );
    }
}

#[test]
fn the_command_writes_the_file_and_summarizes_it() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let out = directory.path().join("nested/requirements.json");
    let command = TypeRequirementsCommand::parse([
        "--page".to_owned(),
        fixture("first.html").display().to_string(),
        "67.0".to_owned(),
        "first page".to_owned(),
        "--out".to_owned(),
        out.display().to_string(),
    ])
    .expect("parses");
    let summary = command.run().expect("runs");
    let written = std::fs::read_to_string(&out).expect("the file is written");
    assert_eq!(
        TypeRequirements::from_json(&written).expect("it reads"),
        summary.requirements
    );
    let text = summary.to_string();
    for line in [
        "types on the pages: 5",
        "with a sample definition: 4",
        "naming a feature: 3",
        "naming a setting: 2",
        "distinct features: 4",
    ] {
        assert!(text.contains(line), "{line} is not in {text}");
    }
    let second_run = command.run().expect("runs again");
    assert_eq!(
        std::fs::read_to_string(&out).expect("the file is written"),
        written
    );
    assert_eq!(second_run, summary);
}

#[test]
fn the_committed_file_loads_and_is_in_the_form_the_writer_gives() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/type-requirements.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    let committed = TypeRequirements::from_json(&text)
        .unwrap_or_else(|error| panic!("{} is a requirements file: {error}", path.display()));
    assert_eq!(committed.to_json().expect("serializes"), text);
    assert!(!committed.sources.is_empty());
    assert!(!committed.types.is_empty());
    for (name, requirement) in &committed.types {
        for feature in &requirement.features {
            assert!(
                !feature.is_empty() && !feature.contains(':') && *feature == feature.to_uppercase(),
                "{name} names the feature {feature}"
            );
        }
    }
    assert!(committed.undefined.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(committed
        .undefined
        .iter()
        .all(|name| !committed.types.contains_key(name)));
}

#[test]
fn an_error_page_with_no_type_heading_is_refused_naming_the_file() {
    let error = Page::read(&fixture("error_page.html")).expect_err("no type heading");
    assert!(
        matches!(&error, PageReadError::NoTypeHeading { path } if path.ends_with("error_page.html")),
        "{error}"
    );
    assert!(error.to_string().contains("error_page.html"), "{error}");
}

#[test]
fn a_page_of_type_headings_with_no_definition_is_refused_with_the_type_count() {
    let error = Page::read(&fixture("no_definitions.html")).expect_err("no definition");
    assert!(
        matches!(
            &error,
            PageReadError::NoSampleDefinition { type_count: 2, .. }
        ),
        "{error}"
    );
}

#[test]
fn the_command_refuses_a_page_that_is_not_the_report() {
    let command = TypeRequirementsCommand::parse([
        "--page",
        fixture("error_page.html").to_str().expect("UTF-8 path"),
        "67.0",
        "error page",
        "--out",
        fixture("never_written.json").to_str().expect("UTF-8 path"),
    ])
    .expect("the arguments parse");
    let error = command.run().expect_err("the page is refused");
    assert!(
        matches!(
            error,
            TypeRequirementsError::Page(PageReadError::NoTypeHeading { .. })
        ),
        "{error}"
    );
    assert!(!fixture("never_written.json").exists());
}
