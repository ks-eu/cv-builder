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

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String")]
pub struct Month(String);

impl TryFrom<String> for Month {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let Some((year, month)) = value.split_once('-') else {
            return Err("expected YYYY-MM");
        };
        if year.len() != 4
            || year == "0000"
            || !year.bytes().all(|b| b.is_ascii_digit())
            || month.len() != 2
            || !month.bytes().all(|b| b.is_ascii_digit())
            || !("01"..="12").contains(&month)
        {
            return Err("expected YYYY-MM");
        }
        Ok(Self(value))
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Education {
    pub institution: String,
    pub qualification: String,
    pub start: Month,
    pub end: Option<Month>,
    pub summary: String,
    pub bullets: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkExperience {
    pub title: String,
    pub employer: String,
    pub location: String,
    pub start: Month,
    pub end: Option<Month>,
    pub summary: String,
    pub bullets: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub stack: Vec<String>,
    pub summary: String,
    pub bullets: Vec<String>,
    pub github: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(
    tag = "type",
    content = "entries",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Section {
    Summary(Vec<Summary>),
    Education(Vec<Education>),
    Projects(Vec<Project>),
    Publications(Vec<Publication>),
    Certifications(Vec<Certification>),
    Awards(Vec<Award>),
    Skills(Vec<Skill>),
    WorkExperience(Vec<WorkExperience>),
    Volunteering(Vec<WorkExperience>),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Publication {
    pub title: String,
    pub date: Month,
    pub authors: Vec<String>,
    pub journal: String,
    pub summary: String,
    pub bullets: Vec<String>,
    pub url: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Certification {
    pub name: String,
    pub date: Month,
    pub institution: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Award {
    pub name: String,
    pub date: Month,
    pub institution: String,
    pub summary: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub category: String,
    pub skills: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cv {
    pub header: Header,
    pub sections: Vec<Section>,
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete_cv_preserves_section_and_entry_order() {
        let mut value = example();
        value["sections"].as_array_mut().unwrap().reverse();
        round_trip::<Cv>(value);
    }
    #[test]
    fn skills_entry() {
        round_trip::<Skill>(entry("skills"));
        assert!(serde_json::from_value::<Skill>(json!({})).is_err());
    }
    #[test]
    fn awards_entry() {
        round_trip::<Award>(entry("awards"));
        assert!(serde_json::from_value::<Award>(json!({})).is_err());
    }
    #[test]
    fn certifications_entry() {
        round_trip::<Certification>(entry("certifications"));
        assert!(serde_json::from_value::<Certification>(json!({})).is_err());
    }
    #[test]
    fn publications_entry() {
        round_trip::<Publication>(entry("publications"));
        assert!(serde_json::from_value::<Publication>(json!({})).is_err());
    }
    #[test]
    fn volunteering_uses_the_role_layout() {
        let section: Section = serde_json::from_value(
            json!({"type":"volunteering","entries":[entry("volunteering")]}),
        )
        .unwrap();
        let Section::Volunteering(roles) = section else {
            panic!("expected a volunteer role")
        };
        assert_eq!(roles[0].employer, "Avon Community Cycling");
    }
    #[test]
    fn projects_entry() {
        round_trip::<Project>(entry("projects"));
        assert!(serde_json::from_value::<Project>(json!({})).is_err());
    }
    #[test]
    fn work_experience_entry() {
        round_trip::<WorkExperience>(entry("work_experience"));
        assert!(serde_json::from_value::<WorkExperience>(json!({})).is_err());
    }
    #[test]
    fn education_entry() {
        round_trip::<Education>(entry("education"));
        assert!(serde_json::from_value::<Education>(json!({})).is_err());
    }
    #[test]
    fn summary_entry() {
        round_trip::<Summary>(entry("summary"));
        assert!(serde_json::from_value::<Summary>(json!({})).is_err());
    }
    fn example() -> Value {
        serde_json::from_str(include_str!("../../cv.json")).unwrap()
    }
    fn entry(tag: &str) -> Value {
        let cv = example();
        let section = cv["sections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["type"] == tag)
            .unwrap();
        section["entries"][0].clone()
    }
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
