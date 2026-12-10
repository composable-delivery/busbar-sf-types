---
title: Documents, components and nested types
description: Which generated types are the root of a metadata file and implement MetadataType, which are values nested in another type, and why the two differ.
---

# Documents, components and nested types

The crate has 3214 generated types, and 1001 of them implement `MetadataType`. This page says what separates the two groups. The difference decides what a type can do: only a `MetadataType` reads and writes a document.

## A component

A metadata component is what a deployment names. `ApexClass`, `CustomObject` and `Flow` are component types: a component of each is deployed and retrieved on its own and is named in a `package.xml` by its `fullName`.

A component type is a struct whose chain of bases reaches `Metadata`. It implements `MetadataType`, and through it `XmlSerializable` and `PackageComponent`. Its kind, `descriptor::TypeKind`, is `MetadataComponent`.

## A settings type

An org settings type, such as `SecuritySettings`, is a component with one difference: an org has one component of the type, and an org deploys it as a member of the one registry type `Settings`. The component of `SecuritySettings` is the file `settings/Security.settings`, and its `package.xml` member is `Security`.

A settings type implements `MetadataType` and also `SettingsType`, whose `MEMBER_NAME` is that member name. Its kind is `Settings`.

## A nested type

Most generated types are neither. `FlowStart` is a struct that appears only inside a `Flow`. It has no name of its own in a deployment. Its kind is `NestedValue`.

A nested type implements none of `MetadataType`, `XmlSerializable` and `PackageComponent`, so it has no `from_metadata_xml`. It is read and written as part of the component that holds it.

A nested type implements `Described`. Its descriptor states its fields, and the descriptor of a field names the type the field holds, so a component can be walked by its descriptors down to every nested value.

## A nested type that is a file in source format

Source format writes some parts of a component as files of their own, and the registry lists them as child types of the component's type. The registry lists `CustomFieldTranslation` as a child type of `CustomObjectTranslation`, with the suffix `fieldTranslation`.

A nested type that is the document of a registry child type implements `MetadataType` under the child type's name, because a file whose root element is that name exists. Its kind is still `NestedValue`, and its descriptor has a `registry_type_name()`.

## A document type

The types that implement `MetadataType` are together the document types: a generated type that is the root of a metadata file.

| Type | Example | `MetadataType` | Read and written |
|---|---|---|---|
| a component | `ApexClass` | yes | as its own document |
| a settings type | `SecuritySettings` | yes, and `SettingsType` | as its own document, or as JSON in a scratch org definition |
| a nested type that is the document of a registry child type | `CustomFieldTranslation` | yes | as its own document, or inside its parent |
| any other nested type | `FlowStart` | no | inside the component that holds it |
| an abstract base | `Metadata` | no | never alone: its fields are merged into the types that extend it |

`dyn_component` accepts the name of any document type, and `Document::read` reads any of them.

## Inherited fields

A struct holds the fields of the types it extends. `ApexClass` has `full_name` and `content`, which the declarations give to its bases. The bases are not Rust types that a struct contains; the descriptor of a type names them in `bases()`.

`api_name()` returns the `full_name` of a component. A document in source format usually omits `fullName`, because the file name carries it, and the result is then `None`.

A component whose body is a file, such as `ApexClass` or `StaticResource`, is a type whose chain of bases reaches `MetadataWithContent`. It implements `WithContent`, whose `content()` returns the component's content.

## Records are a separate family

The types of `sobjects` and the Tooling API records of `packaging` are records that an API returns as JSON. They are not metadata documents and do not implement `MetadataType`; they implement `sobjects::Record` or `ToolingType`. The record `sobjects::permission_set::PermissionSet` and the metadata type `busbar_sf_types::PermissionSet` are two types.
