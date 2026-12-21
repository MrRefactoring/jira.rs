use jiff::Timestamp;
core_gate! { optional_dates { use serde::{Deserialize, Deserializer, Serialize, Serializer}; } }
use serde_json::Value;

/// A `date-time` as an instant, or nothing when it was written in a way this does not read.
///
/// Nothing rather than an error, for the same reason an open enum has an `Other` arm: the specification these types
/// come from falls behind the API it describes, and a format Atlassian starts sending should cost the one field it
/// is on rather than the whole response. Under the `audit` feature the miss is reported, so a new format is
/// something the suite can find rather than something a caller has to notice.
pub fn parse(value: &Value) -> Option<Timestamp> {
    match value {
        Value::Number(number) => number.as_i64().and_then(|millis| Timestamp::from_millisecond(millis).ok()),
        Value::String(text) => parse_text(text),
        _ => None,
    }
}

fn parse_text(text: &str) -> Option<Timestamp> {
    if let Ok(instant) = text.parse::<Timestamp>() {
        return Some(instant);
    }

    match text.len() {
        10 => format!("{text}T00:00:00Z").parse().ok(),
        19.. if text.as_bytes().get(10) == Some(&b'T') => format!("{text}Z").parse().ok(),
        _ => None,
    }
}

core_gate! { optional_dates {
pub fn deserialize_datetime<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Timestamp>, D::Error> {
    let Some(value) = Option::<Value>::deserialize(deserializer)? else {
        return Ok(None);
    };

    if value.is_null() {
        return Ok(None);
    }

    let parsed = parse(&value);

    #[cfg(feature = "audit")]
    if parsed.is_none() {
        crate::core::audit::record_unreadable_timestamp(&value);
    }

    Ok(parsed)
}
} }

core_gate! { jira_datetime_serialization {
pub fn serialize_datetime<S: Serializer>(value: &Option<Timestamp>, serializer: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(instant) => instant.strftime("%Y-%m-%dT%H:%M:%S%.3f%z").to_string().serialize(serializer),
        None => serializer.serialize_none(),
    }
}
} }

core_gate! { rfc3339_datetime_serialization {
pub fn serialize_datetime_rfc3339<S: Serializer>(
    value: &Option<Timestamp>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(instant) => format!("{instant:.3}").serialize(serializer),
        None => serializer.serialize_none(),
    }
}
} }

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Option<Timestamp> {
        parse(&Value::String(text.to_owned()))
    }

    #[test]
    fn reads_the_format_atlassian_documents() {
        let parsed = at("2024-01-15T10:30:00.000+0000").expect("Jira's own spelling is readable");

        assert_eq!(parsed.to_string(), "2024-01-15T10:30:00Z");
    }

    #[test]
    fn reads_an_offset_that_is_not_utc() {
        let parsed = at("2024-01-15T10:30:00.000+0300").expect("an offset is readable");

        assert_eq!(parsed.to_string(), "2024-01-15T07:30:00Z");
    }

    #[test]
    fn reads_rfc_3339_as_well() {
        assert_eq!(at("2024-01-15T10:30:00Z").unwrap().to_string(), "2024-01-15T10:30:00Z");
        assert_eq!(at("2024-01-15T10:30:00.123456+03:00").unwrap().to_string(), "2024-01-15T07:30:00.123456Z");
    }

    #[test]
    fn reads_an_instant_without_an_offset_as_utc() {
        assert_eq!(at("2024-01-15T10:30:00").unwrap().to_string(), "2024-01-15T10:30:00Z");
    }

    #[test]
    fn reads_a_bare_date_as_midnight() {
        assert_eq!(at("2024-01-15").unwrap().to_string(), "2024-01-15T00:00:00Z");
    }

    #[test]
    fn reads_the_epoch_milliseconds_the_bulk_queue_sends() {
        let parsed = parse(&Value::Number(1_787_521_555_310_i64.into())).expect("a number is a timestamp too");

        assert_eq!(parsed.as_millisecond(), 1_787_521_555_310);
    }

    #[test]
    fn keeps_a_shape_it_cannot_read_out_of_the_way() {
        assert!(at("sometime last tuesday").is_none());
        assert!(at("").is_none());
        assert!(parse(&Value::Bool(true)).is_none());
    }

    core_gate! { jira_datetime_serialization {
        #[test]
        fn writes_back_the_spelling_it_read() {
            let parsed = at("2024-01-15T10:30:00.000+0000");
            let written = serde_json::to_value(Wrapper { at: parsed }).expect("an instant is serializable");

            assert_eq!(written["at"], "2024-01-15T10:30:00.000+0000");
        }

        #[derive(Serialize)]
        struct Wrapper {
            #[serde(serialize_with = "serialize_datetime")]
            at: Option<Timestamp>,
        }
    } }

    core_gate! { rfc3339_datetime_serialization {
        #[test]
        fn writes_rfc_3339_for_the_apis_that_read_only_that() {
            let parsed = at("2026-09-30T09:59:45.487+0000");
            let written = serde_json::to_value(Rfc3339Wrapper { at: parsed }).expect("an instant is serializable");

            assert_eq!(written["at"], "2026-09-30T09:59:45.487Z");
        }

        #[derive(Serialize)]
        struct Rfc3339Wrapper {
            #[serde(serialize_with = "serialize_datetime_rfc3339")]
            at: Option<Timestamp>,
        }
    } }
}
