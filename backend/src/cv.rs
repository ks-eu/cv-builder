use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin: Option<String>,
}

#[cfg(test)]
mod tests {
    #[test]
    fn month_requires_a_real_year_and_month() {
        round_trip::<Month>(json!("2024-09"));
        for bad in [
            "2024-00", "2024-13", "2024-1", "0000-11", "xxxx-02", "2024/12", "2024-+1", "日月1",
        ] {
            assert!(
                serde_json::from_value::<Month>(json!(bad)).is_err(),
                "{bad}"
            );
        }
    }
    use super::*;
    use serde_json::{Value, json};

    fn round_trip<T: serde::de::DeserializeOwned + serde::Serialize>(input: Value) {
        let parsed: T = serde_json::from_value(input.clone()).unwrap();
        assert_eq!(serde_json::to_value(parsed).unwrap(), input);
    }

    #[test]
    fn header_contacts_are_optional() {
        round_trip::<Header>(json!({"name":"Alex Morgan"}));
        round_trip::<Header>(
            json!({"name":"Alex Morgan","email":"alex@example.com","linkedin":"https://linkedin.com/in/alex","github":"https://github.com/alex"}),
        );
        assert!(serde_json::from_str::<Header>("{}").is_err());
    }
}
