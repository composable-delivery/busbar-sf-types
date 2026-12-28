//! [`SECRET_FIELDS`]: the fields of declared types whose values grant access, which the
//! generated `Debug` of their struct never writes.
//!
//! The records of the `sobjects` module have their own list,
//! [`SECRET_FIELDS`](crate::sobjects::SECRET_FIELDS), and hold a secret as a
//! `secrecy::SecretString`. A declared type keeps the field type its declaration gives, so
//! that it still serializes to the document or request it stands for.

/// The generated struct and the wire name of each secret field.
const SECRET_FIELDS: &[(&str, &str)] = &[
    ("AuthProvider", "consumerSecret"),
    ("AuthProvider", "ecKey"),
    ("BundleInstallOptions", "connection"),
    ("BundleUninstallOptions", "connection"),
    ("BundleVersionCreateOptions", "connection"),
    ("ConnectedAppOauthConfig", "consumerSecret"),
    ("ConvertPackageOptions", "installationKey"),
    ("DataConnectorS3", "s3SecretKey"),
    ("ExternalDataSource", "oauthRefreshToken"),
    ("ExternalDataSource", "oauthToken"),
    ("ExternalDataSource", "password"),
    ("ExtlClntAppApplePushConfig", "password"),
    ("ExtlClntAppGlobalOauthSettings", "consumerSecret"),
    ("InstalledPackage", "password"),
    ("MessagingMobileAppChannel", "accessToken"),
    ("MktDataConnectionCred", "value"),
    ("NamedCredential", "awsAccessSecret"),
    ("NamedCredential", "oauthRefreshToken"),
    ("NamedCredential", "oauthToken"),
    ("NamedCredential", "password"),
    ("NetworkAuthApiSettings", "recaptchaSecretKey"),
    ("OmniScriptElementPropertySetConfig", "googleMapsAPIKey"),
    ("Package2Version", "InstallKey"),
    ("Package2VersionCreateRequest", "InstallKey"),
    ("PackageAncestryOptions", "connection"),
    ("PackageAuthorizationOptions", "connection"),
    ("PackageInstallCreateRequest", "Password"),
    ("PackageOptions", "connection"),
    ("PackageUploadRequest", "Password"),
    ("PackageVersionCreateRequest", "InstallKey"),
    ("PackageVersionDependencyOptions", "connection"),
    ("PackageVersionDependencyOptions", "installationKey"),
    ("PackageVersionOptions", "connection"),
    ("PackageVersionUpdateOptions", "InstallKey"),
    ("SubscriberPackageVersionOptions", "connection"),
    ("SubscriberPackageVersionOptions", "password"),
];

/// Whether the field `wire_name` of the struct `rust_name` is a secret.
pub(super) fn is_secret(rust_name: &str, wire_name: &str) -> bool {
    SECRET_FIELDS.contains(&(rust_name, wire_name))
}

#[cfg(test)]
mod tests {
    //! The list agrees with the committed generated types: an entry that names no field would
    //! be silently ignored, and a newly declared secret would be printed by a derived `Debug`.

    use super::SECRET_FIELDS;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    /// The parts of a wire name, compared without case, that mark a text field as a secret.
    const MARKS: &[&str] = &[
        "password",
        "secret",
        "installkey",
        "installationkey",
        "token",
    ];

    /// The text fields whose names hold one of [`MARKS`] and whose values grant no access:
    /// page names, URLs, templates, policies, audiences and the names of tokens.
    const EXCUSED: &[(&str, &str)] = &[
        ("AnlytDshbrdWdgtDynamicTkn", "tokenName"),
        ("AnlytDshbrdWdgtDynamicTkn", "tokenSpec"),
        ("AuthProvider", "idTokenIssuer"),
        ("AuthProvider", "tokenUrl"),
        ("ConnectedAppOauthIdToken", "idTokenAudience"),
        ("ConnectedAppOauthPolicy", "refreshTokenPolicy"),
        ("CustomSite", "changePasswordPage"),
        ("CustomSite", "chatterAnswersForgotPasswordConfirmPage"),
        ("CustomSite", "chatterAnswersForgotPasswordPage"),
        ("CustomSite", "forgotPasswordPage"),
        ("DataCalcInsightTemplate", "tokenMap"),
        ("DataKitObjectTemplate", "entityPayloadTokenMap"),
        ("DocumentTemplate", "docTempTokens"),
        ("DocumentTemplate", "tokenList"),
        (
            "ExplainabilityMessageTemplateTokenMapping",
            "expressionSetMessageToken",
        ),
        ("ExternalAppIdTokenConfig", "idTokenAudience"),
        (
            "ExtlClntAppOauthConfigurablePolicies",
            "refreshTokenValidityUnit",
        ),
        ("ExtlClntAppOauthSettings", "assetTokenAudiences"),
        ("ExtlClntAppOauthSettings", "assetTokenSigningCertificate"),
        ("NamedCredential", "authTokenEndpointUrl"),
        ("Network", "changePasswordTemplate"),
        ("Network", "forgotPasswordTemplate"),
        ("Network", "headlessForgotPasswordTemplate"),
        ("OauthTokenExchangeHandler", "tokenHandlerApex"),
        ("PasswordPolicies", "minimumPasswordLength"),
        ("PasswordPolicies", "passwordAssistanceMessage"),
        ("PasswordPolicies", "passwordAssistanceURL"),
        ("SamlSsoConfig", "oauthTokenEndpoint"),
    ];

    /// The struct name, wire name and whether it holds text, of every field of every struct in
    /// the `.rs` files under `directory`.
    fn fields(directory: &Path, found: &mut Vec<(String, String, bool)>) {
        for entry in fs::read_dir(directory).expect("a generated directory") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                fields(&path, found);
                continue;
            }
            let source = fs::read_to_string(&path).expect("a generated file");
            let mut owner = String::new();
            let mut wire = None;
            for line in source.lines().map(str::trim) {
                if let Some(rest) = line.strip_prefix("pub struct ") {
                    owner = rest
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    wire = None;
                } else if let Some((_, rest)) = line.split_once("rename = \"") {
                    wire = rest.split_once('"').map(|(name, _)| name.to_owned());
                } else if let Some((name, kind)) = line
                    .strip_prefix("pub ")
                    .and_then(|rest| rest.split_once(": "))
                {
                    let kind = kind.trim_end_matches(',');
                    let kind = kind
                        .strip_prefix("Option<")
                        .and_then(|inner| inner.strip_suffix('>'))
                        .unwrap_or(kind);
                    let text = matches!(kind, "String" | "serde_json::Value");
                    let wire_name = wire.take().unwrap_or_else(|| name.to_owned());
                    found.push((owner.clone(), wire_name, text));
                }
            }
        }
    }

    fn declared_fields() -> Vec<(String, String, bool)> {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/sf-types/src");
        let mut found = Vec::new();
        for directory in ["metadata", "settings", "packaging"] {
            fields(&source.join(directory), &mut found);
        }
        found
    }

    #[test]
    fn every_entry_names_a_declared_text_field() {
        let declared: BTreeSet<(String, String)> = declared_fields()
            .into_iter()
            .filter(|(_, _, text)| *text)
            .map(|(owner, wire, _)| (owner, wire))
            .collect();
        for &(owner, wire) in SECRET_FIELDS.iter().chain(EXCUSED) {
            assert!(
                declared.contains(&(owner.to_owned(), wire.to_owned())),
                "no text field {owner}.{wire} is declared"
            );
        }
    }

    /// A connection to an org holds its access token.
    #[test]
    fn every_untyped_connection_is_listed() {
        let unlisted: BTreeSet<(String, String)> = declared_fields()
            .into_iter()
            .filter(|(_, wire, text)| *text && wire == "connection")
            .map(|(owner, wire, _)| (owner, wire))
            .filter(|(owner, wire)| !SECRET_FIELDS.contains(&(owner.as_str(), wire.as_str())))
            .collect();
        assert!(
            unlisted.is_empty(),
            "add each to SECRET_FIELDS: {unlisted:#?}"
        );
    }

    #[test]
    fn every_field_named_like_a_secret_is_listed_or_excused() {
        let unlisted: BTreeSet<(String, String)> = declared_fields()
            .into_iter()
            .filter(|(_, wire, text)| {
                let name = wire.to_lowercase();
                *text && MARKS.iter().any(|mark| name.contains(mark))
            })
            .map(|(owner, wire, _)| (owner, wire))
            .filter(|(owner, wire)| {
                let entry = (owner.as_str(), wire.as_str());
                !SECRET_FIELDS.contains(&entry) && !EXCUSED.contains(&entry)
            })
            .collect();
        assert!(
            unlisted.is_empty(),
            "add each to SECRET_FIELDS or to EXCUSED: {unlisted:#?}"
        );
    }
}
