use heck::ToSnakeCase;
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

// ── SeaOrmEntity ─────────────────────────────────────────────────────────────

/// Converts a PascalCase struct name to a snake_case plural table name.
///   Appointment  →  appointments
///   ClinicForms  →  clinic_forms   (already ends with 's', no extra 's' added)
///   Patient      →  patients
fn table_name_from_ident(ident: &syn::Ident) -> String {
    let snake = ident.to_string().to_snake_case();
    if snake.ends_with('s') {
        snake
    } else {
        format!("{}s", snake)
    }
}

/// Reads schema.json from the workspace root and returns the primary key field
/// name for the given entity (e.g. "appointment" → "id").
fn primary_key_from_schema(entity_key: &str) -> String {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR not set");

    // CARGO_MANIFEST_DIR is the crate dir (e.g. .../bo), parent is workspace root
    let schema_path = std::path::Path::new(&manifest_dir)
        .parent()
        .expect("could not find workspace root")
        .join("schema.json");

    let content = std::fs::read_to_string(&schema_path)
        .unwrap_or_else(|_| panic!("could not read schema.json at {:?}", schema_path));

    let json: serde_json::Value = serde_json::from_str(&content)
        .expect("schema.json is not valid JSON");

    json.get(entity_key)
        .and_then(|arr| arr.as_array())
        .and_then(|entries| {
            entries.iter().find_map(|e| {
                e.get("primary_key").and_then(|v| v.as_str()).map(str::to_string)
            })
        })
        .unwrap_or_else(|| panic!("no primary_key defined for '{}' in schema.json", entity_key))
}

#[proc_macro_derive(SeaOrmEntity, attributes(sea_orm))]
pub fn derive_sea_orm_entity(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let table_name = table_name_from_ident(&input.ident);

    // e.g. "Appointment" → "appointment" to look up in schema.json
    let entity_key = input.ident.to_string().to_snake_case();
    let primary_key = primary_key_from_schema(&entity_key);

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => fields.named.iter().collect::<Vec<_>>(),
            _ => panic!("SeaOrmEntity only supports named structs"),
        },
        _ => panic!("SeaOrmEntity only supports structs"),
    };

    let model_fields = fields.iter().map(|f| {
        let name = &f.ident;
        let ty = &f.ty;
        // Only forward serde attributes; sea_orm(primary_key) comes from schema.json
        let attrs = f.attrs.iter().filter(|a| a.path().is_ident("serde"));
        let is_pk = name.as_ref().map(|n| n.to_string()).as_deref() == Some(&primary_key);

        if is_pk {
            // MySQL does not support AUTO_INCREMENT on non-integer columns.
            // Only the standard integer types get the default auto_increment = true.
            let ty_str = quote!(#ty).to_string();
            let is_integer = matches!(
                ty_str.trim(),
                "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64"
            );
            if is_integer {
                quote! {
                    #(#attrs)*
                    #[sea_orm(primary_key)]
                    pub #name: #ty,
                }
            } else {
                quote! {
                    #(#attrs)*
                    #[sea_orm(primary_key, auto_increment = false)]
                    pub #name: #ty,
                }
            }
        } else {
            quote! {
                #(#attrs)*
                pub #name: #ty,
            }
        }
    });

    let expanded = quote! {
        pub mod entity {
            use sea_orm::entity::prelude::*;
            use chrono::{DateTime, Utc};
            use super::*;

            #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, serde::Serialize, serde::Deserialize)]
            #[sea_orm(table_name = #table_name)]
            pub struct Model {
                #(#model_fields)*

                #[serde(skip_serializing)]
                pub created_at: DateTimeUtc,
                #[serde(skip_serializing)]
                pub updated_at: DateTimeUtc,
                #[serde(skip_serializing)]
                pub deleted_at: Option<DateTimeUtc>,
            }

            #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
            pub enum Relation {}

            impl ActiveModelBehavior for ActiveModel {}
        }
    };

    TokenStream::from(expanded)
}

// ── SeaOrmEnum ───────────────────────────────────────────────────────────────
//
// Apply to any plain enum to make it automatically storable as a TEXT column
// in the database. No attributes or boilerplate needed on the enum itself.

#[proc_macro_derive(SeaOrmEnum)]
pub fn derive_sea_orm_enum(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let variants = match &input.data {
        Data::Enum(data) => data.variants.iter().collect::<Vec<_>>(),
        _ => panic!("SeaOrmEnum only supports enums"),
    };

    let display_arms = variants.iter().map(|v| {
        let ident = &v.ident;
        let s = ident.to_string();
        quote! { #name::#ident => write!(f, #s), }
    });

    let from_str_arms = variants.iter().map(|v| {
        let ident = &v.ident;
        let s = ident.to_string();
        quote! { #s => Ok(#name::#ident), }
    });

    let expanded = quote! {
        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self { #(#display_arms)* }
            }
        }

        impl std::str::FromStr for #name {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    #(#from_str_arms)*
                    _ => Err(format!("Unknown variant: {}", s)),
                }
            }
        }

        impl From<#name> for sea_orm::Value {
            fn from(v: #name) -> Self {
                sea_orm::Value::String(Some(Box::new(v.to_string())))
            }
        }

        impl sea_orm::TryGetable for #name {
            fn try_get_by<I: sea_orm::ColIdx>(
                res: &sea_orm::QueryResult,
                idx: I,
            ) -> Result<Self, sea_orm::TryGetError> {
                let s: String = sea_orm::TryGetable::try_get_by(res, idx)?;
                s.parse::<#name>()
                    .map_err(|e| sea_orm::TryGetError::DbErr(sea_orm::DbErr::Type(e)))
            }
        }

        impl sea_orm::sea_query::ValueType for #name {
            fn try_from(v: sea_orm::Value) -> Result<Self, sea_orm::sea_query::ValueTypeErr> {
                match v {
                    sea_orm::Value::String(Some(s)) => {
                        s.parse::<#name>().map_err(|_| sea_orm::sea_query::ValueTypeErr)
                    }
                    _ => Err(sea_orm::sea_query::ValueTypeErr),
                }
            }
            fn type_name() -> String {
                stringify!(#name).to_owned()
            }
            fn array_type() -> sea_orm::sea_query::ArrayType {
                sea_orm::sea_query::ArrayType::String
            }
            fn column_type() -> sea_orm::sea_query::ColumnType {
                sea_orm::sea_query::ColumnType::String(
                    sea_orm::sea_query::StringLen::None,
                )
            }
        }

        impl sea_orm::sea_query::Nullable for #name {
            fn null() -> sea_orm::Value {
                sea_orm::Value::String(None)
            }
        }
    };

    TokenStream::from(expanded)
}