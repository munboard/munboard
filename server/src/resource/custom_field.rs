use crate::model::custom_field::CustomField;
use crate::resource;
use crate::resource::field::Mask;
use crate::schema::{custom_field, post_custom_field};
use crate::string::SmallString;
use crate::time::DateTime;
use diesel::{ExpressionMethods, PgConnection, QueryDsl, QueryResult, RunQueryDsl};
use serde::Serialize;
use serde_with::skip_serializing_none;
use server_macros::non_nullable_options;
use std::collections::HashMap;
use strum::EnumString;
use utoipa::ToSchema;

#[derive(Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldValue {
    pub name: SmallString,
    pub value: i64,
    pub color: SmallString,
}

#[derive(Clone, Copy, EnumString)]
#[strum(serialize_all = "camelCase")]
pub enum Field {
    Version,
    Id,
    Name,
    Description,
    Color,
    CreationTime,
}

impl From<Field> for u64 {
    fn from(value: Field) -> Self {
        value as u64
    }
}

#[non_nullable_options]
#[skip_serializing_none]
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldInfo {
    version: Option<DateTime>,
    id: Option<i64>,
    name: Option<SmallString>,
    description: Option<SmallString>,
    color: Option<SmallString>,
    creation_time: Option<DateTime>,
}

impl CustomFieldInfo {
    pub fn new(custom_field: CustomField, fields: Mask<Field>) -> Self {
        resource::single(Self::new_batch(vec![custom_field], fields))
    }

    pub fn new_batch(custom_fields: Vec<CustomField>, fields: Mask<Field>) -> Vec<Self> {
        custom_fields
            .into_iter()
            .map(|cf| Self {
                version: fields[Field::Version].then_some(cf.last_edit_time),
                id: fields[Field::Id].then_some(cf.id),
                name: fields[Field::Name].then_some(cf.name),
                description: fields[Field::Description].then_some(cf.description),
                color: fields[Field::Color].then_some(cf.color),
                creation_time: fields[Field::CreationTime].then_some(cf.creation_time),
            })
            .collect()
    }
}

pub fn get_custom_fields_for_posts(
    conn: &mut PgConnection,
    post_ids: &[i64],
) -> QueryResult<Vec<Vec<CustomFieldValue>>> {
    let values: Vec<(i64, SmallString, i64, SmallString)> = post_custom_field::table
        .inner_join(custom_field::table)
        .select((
            post_custom_field::post_id,
            custom_field::name,
            post_custom_field::value,
            custom_field::color,
        ))
        .filter(post_custom_field::post_id.eq_any(post_ids))
        .load(conn)?;

    let mut map: HashMap<i64, Vec<CustomFieldValue>> = HashMap::new();
    for (post_id, name, value, color) in values {
        map.entry(post_id)
            .or_default()
            .push(CustomFieldValue { name, value, color });
    }
    Ok(post_ids
        .iter()
        .map(|id| map.remove(id).unwrap_or_default())
        .collect())
}
