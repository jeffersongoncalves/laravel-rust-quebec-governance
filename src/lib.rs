//! Quebec Law 25 governance for Laravel for Rust: the business, the person in charge of the
//! protection of personal information (s. 3.1), the governance policies (s. 3.2) and each
//! processing activity, joined with the personal information declared on the
//! `laravel-rust-quebec` models it processes. [`gaps`] lists what the governance duties still
//! miss, `quebec:governance` prints it all, and [`privacy_policy`] renders a privacy policy in
//! English or French.

mod policy;

use laravel::config::{Config, Env};
use laravel::console::clap;
use laravel::container::Registrar;
use laravel::db::Json;
use laravel::foundation::ServiceProvider;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use policy::{Locale, person_in_charge_html, privacy_policy};

/// One processing activity: what personal information it collects, why, who receives it, where
/// it goes and how long it is kept.
#[model(table = "quebec_processing_activities")]
pub struct ProcessingActivity {
    pub id: i64,
    pub name: String,
    /// Set before collection and told to the person (s. 8).
    pub purpose: String,
    pub persons: Option<Json<Vec<String>>>,
    pub data_categories: Option<Json<Vec<String>>>,
    pub models: Option<Json<Vec<String>>>,
    pub recipients: Option<Json<Vec<Recipient>>>,
    pub outside_quebec: Option<Json<Vec<Place>>>,
    pub retention: Option<String>,
    /// Reasonable given the sensitivity (s. 10).
    pub security_measures: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Who the information is communicated to. `role`: `service_provider`, `third_party` or
/// `public_body`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipient {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// A communication outside Quebec, after a privacy impact assessment (`pia`, s. 17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub place: String,
    #[serde(default)]
    pub pia: bool,
}

/// A processing activity to register.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    pub name: String,
    pub purpose: String,
    /// e.g. customers, employees, visitors.
    pub persons: Vec<String>,
    /// Free text, beside the declared columns of `models`.
    pub data_categories: Vec<String>,
    /// Privacy model names (`ModelSpec::new("Customer", ..)`): their declared columns join the export.
    pub models: Vec<String>,
    pub recipients: Vec<Recipient>,
    pub outside_quebec: Vec<Place>,
    pub retention: Option<String>,
    pub security_measures: Option<String>,
}

/// The business as it appears in the privacy policy.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Business {
    pub name: Option<String>,
    pub address: Option<String>,
    pub contact: Option<String>,
}

/// The person in charge of the protection of personal information (s. 3.1): by default the
/// person with the highest authority; the function can be delegated in writing.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PersonInCharge {
    pub name: Option<String>,
    pub title: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

/// A governance policy or practice (s. 3.2), published in clear and simple terms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Policy {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Where persons can apply.
#[derive(Debug, Clone, Serialize)]
pub struct Authority {
    pub name: String,
    pub url: Option<String>,
}

/// Package config: the business and person in charge from env, the policies from the provider.
#[derive(Debug, Clone, Serialize)]
pub struct GovernanceConfig {
    /// `QUEBEC_BUSINESS_NAME` (default `APP_NAME`), `QUEBEC_BUSINESS_ADDRESS`, `QUEBEC_BUSINESS_CONTACT`.
    pub business: Business,
    /// `QUEBEC_PERSON_IN_CHARGE_NAME`, `_TITLE`, `_EMAIL`, `_PHONE`.
    pub person_in_charge: PersonInCharge,
    pub policies: Vec<Policy>,
    /// The Commission d'accès à l'information du Québec.
    pub authority: Authority,
}

pub(crate) fn config() -> GovernanceConfig {
    laravel::config::config()
        .section::<GovernanceConfig>()
        .clone()
}

fn list<T: Clone>(value: Option<&Json<Vec<T>>>) -> Vec<T> {
    value.map(|json| json.0.clone()).unwrap_or_default()
}

/// Register a processing activity.
///
/// # Errors
///
/// When the insert fails.
pub async fn register(activity: Activity) -> laravel::Result<ProcessingActivity> {
    create!(ProcessingActivity {
        name: activity.name,
        purpose: activity.purpose,
        persons: Some(Json(activity.persons)),
        data_categories: Some(Json(activity.data_categories)),
        models: Some(Json(activity.models)),
        recipients: Some(Json(activity.recipients)),
        outside_quebec: Some(Json(activity.outside_quebec)),
        retention: activity.retention,
        security_measures: activity.security_measures,
    })
    .await
}

/// The person in charge (s. 3.1).
#[must_use]
pub fn person_in_charge() -> PersonInCharge {
    config().person_in_charge
}

/// The business, the person in charge, the policies, and each activity (by name) with the
/// declared personal information (`table`, `column`, `category`, `retention`, `outside_quebec`,
/// `profiling`) of the models it processes.
///
/// # Errors
///
/// When the query fails.
pub async fn export() -> laravel::Result<Value> {
    let inventory = laravel_rust_quebec::privacy::inventory();
    let config = config();
    let activities: Vec<Value> = ProcessingActivity::query()
        .order_by(ProcessingActivity::name.asc())
        .get()
        .await?
        .iter()
        .map(|activity| {
            let personal_data: Vec<Value> = list(activity.models.as_ref())
                .iter()
                .flat_map(|model| {
                    inventory
                        .iter()
                        .filter(move |row| row.get("model") == Some(model))
                })
                .map(|row| {
                    let flag = |key: &str| row.get(key).is_some_and(|v| v == "true");
                    json!({
                        "table": row.get("table"),
                        "column": row.get("column"),
                        "category": row.get("category").map_or("personal", String::as_str),
                        "retention": row.get("retention").filter(|r| !r.is_empty()),
                        "outside_quebec": flag("outside_quebec"),
                        "profiling": flag("profiling"),
                    })
                })
                .collect();
            json!({
                "name": activity.name,
                "purpose": activity.purpose,
                "persons": list(activity.persons.as_ref()),
                "data_categories": list(activity.data_categories.as_ref()),
                "personal_data": personal_data,
                "recipients": list(activity.recipients.as_ref()),
                "outside_quebec": list(activity.outside_quebec.as_ref()),
                "retention": activity.retention,
                "security_measures": activity.security_measures,
            })
        })
        .collect();
    Ok(json!({
        "business": config.business,
        "person_in_charge": config.person_in_charge,
        "policies": config.policies,
        "activities": activities,
    }))
}

/// Gaps against the governance duties, as human-readable lines.
///
/// # Errors
///
/// When the query fails.
pub async fn gaps() -> laravel::Result<Vec<String>> {
    let config = config();
    let mut gaps = Vec::new();
    if config.person_in_charge.title.is_none() || config.person_in_charge.email.is_none() {
        gaps.push(
            "Set the title and contact of the person in charge (s. 3.1): QUEBEC_PERSON_IN_CHARGE_TITLE and _EMAIL."
                .to_owned(),
        );
    }
    if config.policies.is_empty() {
        gaps.push(
            "Publish your governance policies (s. 3.2): QuebecGovernanceServiceProvider::policy()."
                .to_owned(),
        );
    }
    let activities = ProcessingActivity::query()
        .order_by(ProcessingActivity::name.asc())
        .get()
        .await?;
    for activity in &activities {
        for place in list(activity.outside_quebec.as_ref()) {
            if !place.pia {
                gaps.push(format!(
                    "{}: assess privacy factors before communicating to {} (s. 17).",
                    activity.name, place.place
                ));
            }
        }
    }
    Ok(gaps)
}

fn joined<'a>(values: impl Iterator<Item = &'a str>) -> String {
    let text = values.collect::<Vec<_>>().join(", ");
    if text.is_empty() { "-".into() } else { text }
}

/// `quebec:governance [--json]`.
#[derive(clap::Parser)]
#[command(
    name = "quebec:governance",
    about = "Show the processing activities and the gaps against the Quebec Law 25 governance duties"
)]
pub struct GovernanceCommand {
    /// Print the full export as JSON.
    #[arg(long)]
    json: bool,
}

#[laravel::console::command]
impl GovernanceCommand {
    async fn handle(self) -> laravel::Result<()> {
        let export = export().await?;
        if self.json {
            println!("{export:#}");
            return Ok(());
        }
        println!("Activity | Personal information | Recipients | Outside Quebec | Retention");
        for activity in export["activities"].as_array().into_iter().flatten() {
            let columns: Vec<String> = activity["personal_data"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|row| {
                    format!(
                        "{}.{}",
                        row["table"].as_str().unwrap_or_default(),
                        row["column"].as_str().unwrap_or_default()
                    )
                })
                .collect();
            let names = |key: &str, field: &str| -> String {
                joined(
                    activity[key]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|item| item[field].as_str()),
                )
            };
            println!(
                "{} | {} | {} | {} | {}",
                activity["name"].as_str().unwrap_or("-"),
                joined(columns.iter().map(String::as_str)),
                names("recipients", "name"),
                names("outside_quebec", "place"),
                activity["retention"].as_str().unwrap_or("-"),
            );
        }
        for gap in gaps().await? {
            println!("! {gap}");
        }
        Ok(())
    }
}

/// Registers the `quebec_processing_activities` migration and `quebec:governance`. Add your
/// governance policies with [`policy`](Self::policy).
#[derive(Debug, Clone, Default)]
pub struct QuebecGovernanceServiceProvider {
    policies: Vec<Policy>,
}

impl QuebecGovernanceServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A governance policy or practice (s. 3.2): roles of personnel, keeping and destruction,
    /// complaints...
    #[must_use]
    pub fn policy(mut self, name: impl Into<String>, url: Option<&str>) -> Self {
        self.policies.push(Policy {
            name: name.into(),
            url: url.map(str::to_owned),
        });
        self
    }
}

impl ServiceProvider for QuebecGovernanceServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let get = |name: &str| env.get::<String>(name).filter(|value| !value.is_empty());
        config.set(GovernanceConfig {
            business: Business {
                name: get("QUEBEC_BUSINESS_NAME").or_else(|| get("APP_NAME")),
                address: get("QUEBEC_BUSINESS_ADDRESS"),
                contact: get("QUEBEC_BUSINESS_CONTACT"),
            },
            person_in_charge: PersonInCharge {
                name: get("QUEBEC_PERSON_IN_CHARGE_NAME"),
                title: get("QUEBEC_PERSON_IN_CHARGE_TITLE"),
                email: get("QUEBEC_PERSON_IN_CHARGE_EMAIL"),
                phone: get("QUEBEC_PERSON_IN_CHARGE_PHONE"),
            },
            policies: self.policies.clone(),
            authority: Authority {
                name: "Commission d'accès à l'information du Québec".into(),
                url: Some("https://www.cai.gouv.qc.ca".into()),
            },
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.commands().add::<GovernanceCommand>();
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");
