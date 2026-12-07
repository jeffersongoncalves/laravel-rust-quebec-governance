//! The privacy policy and the person in charge, rendered from [`export`].

use std::fmt::Write as _;

use serde_json::Value;

use crate::{PersonInCharge, ProcessingActivity, config, export};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// Language of the privacy policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    Fr,
}

struct Text {
    title: &'static str,
    updated_at: &'static str,
    business: &'static str,
    business_text: &'static str,
    address: &'static str,
    contact: &'static str,
    person_in_charge: &'static str,
    policies: &'static str,
    processing: &'static str,
    purpose: &'static str,
    data: &'static str,
    sensitive: &'static str,
    persons: &'static str,
    recipients: &'static str,
    outside_quebec: &'static str,
    retention: &'static str,
    none: &'static str,
    profiling: &'static str,
    rights: &'static str,
    rights_intro: &'static str,
    rights_list: [&'static str; 6],
    rights_request: &'static str,
    rights_contact: &'static str,
    complaint: &'static str,
    roles: [(&'static str, &'static str); 3],
}

const EN: Text = Text {
    title: "Privacy policy",
    updated_at: "Last updated on :date.",
    business: "Who is responsible for your information",
    business_text: ":name is responsible for protecting the personal information described in this policy.",
    address: "Address",
    contact: "Contact",
    person_in_charge: "Person in charge of the protection of personal information",
    policies: "Our governance policies and practices:",
    processing: "How we use your information",
    purpose: "Purpose",
    data: "Information",
    sensitive: "sensitive",
    persons: "Whose information",
    recipients: "Shared with",
    outside_quebec: "Communicated outside Quebec",
    retention: "How long we keep it",
    none: "No processing activities registered yet.",
    profiling: "We use technology that can identify, locate or profile you. It is off by default; you can activate it.",
    rights: "Your rights",
    rights_intro: "Under the Act respecting the protection of personal information in the private sector, you have the right to:",
    rights_list: [
        "Access your personal information (s. 27)",
        "Receive the computerized information you provided in a structured, commonly used technological format (s. 27)",
        "Have inaccurate, incomplete or equivocal information rectified, and outdated or unjustified information deleted (s. 28)",
        "Have the dissemination of your information stopped or a hyperlink de-indexed (s. 28.1)",
        "Be informed of a decision based exclusively on automated processing, and of the information, reasons and factors behind it (s. 12.1)",
        "Withdraw your consent at any time (s. 9.1)",
    ],
    rights_request: "Make a request",
    rights_contact: "To exercise your rights, contact the person in charge of the protection of personal information. We answer in writing within 30 days.",
    complaint: "If you disagree with our answer, you can apply to the",
    roles: [
        ("service_provider", "service provider"),
        ("third_party", "third party"),
        ("public_body", "public body"),
    ],
};

const FR: Text = Text {
    title: "Politique de confidentialité",
    updated_at: "Dernière mise à jour le :date.",
    business: "Qui est responsable de vos renseignements",
    business_text: ":name est responsable de la protection des renseignements personnels décrits dans cette politique.",
    address: "Adresse",
    contact: "Contact",
    person_in_charge: "Responsable de la protection des renseignements personnels",
    policies: "Nos politiques et pratiques de gouvernance :",
    processing: "Comment nous utilisons vos renseignements",
    purpose: "Fin",
    data: "Renseignements",
    sensitive: "sensible",
    persons: "Personnes concernées",
    recipients: "Communiqués à",
    outside_quebec: "Communiqués à l'extérieur du Québec",
    retention: "Durée de conservation",
    none: "Aucune activité de traitement enregistrée pour l'instant.",
    profiling: "Nous utilisons une technologie permettant de vous identifier, de vous localiser ou d'effectuer un profilage. Elle est désactivée par défaut; vous pouvez l'activer.",
    rights: "Vos droits",
    rights_intro: "En vertu de la Loi sur la protection des renseignements personnels dans le secteur privé, vous avez le droit :",
    rights_list: [
        "d'accéder à vos renseignements personnels (art. 27);",
        "de recevoir les renseignements informatisés que vous avez fournis dans un format technologique structuré et couramment utilisé (art. 27);",
        "de faire rectifier un renseignement inexact, incomplet ou équivoque, et de faire supprimer un renseignement périmé ou non justifié (art. 28);",
        "de faire cesser la diffusion de vos renseignements ou de faire désindexer un hyperlien (art. 28.1);",
        "d'être informé d'une décision fondée exclusivement sur un traitement automatisé, ainsi que des renseignements, raisons et facteurs qui la sous-tendent (art. 12.1);",
        "de retirer votre consentement en tout temps (art. 9.1).",
    ],
    rights_request: "Faire une demande",
    rights_contact: "Pour exercer vos droits, communiquez avec le responsable de la protection des renseignements personnels. Nous répondons par écrit dans les 30 jours.",
    complaint: "Si vous êtes en désaccord avec notre réponse, vous pouvez vous adresser à la",
    roles: [
        ("service_provider", "fournisseur de services"),
        ("third_party", "tiers"),
        ("public_body", "organisme public"),
    ],
};

fn text(locale: Locale) -> &'static Text {
    match locale {
        Locale::En => &EN,
        Locale::Fr => &FR,
    }
}

fn str_of(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty())
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn entry(out: &mut String, term: &str, value: &str) {
    let _ = write!(out, "<dt>{}</dt><dd>{}</dd>", escape(term), escape(value));
}

fn address(t: &Text, person: &PersonInCharge, label: Option<&str>) -> String {
    if person.title.is_none() && person.email.is_none() {
        return String::new();
    }
    let mut out = format!(
        "<address class=\"quebec-person-in-charge\">{}:",
        escape(label.unwrap_or(t.person_in_charge))
    );
    if let Some(name) = &person.name {
        let _ = write!(out, " <span>{}</span>", escape(name));
    }
    if let Some(title) = &person.title {
        let comma = if person.name.is_some() { ", " } else { "" };
        let _ = write!(out, "<span>{comma}{}</span>", escape(title));
    }
    if let Some(email) = &person.email {
        let email = escape(email);
        let _ = write!(out, " &middot; <a href=\"mailto:{email}\">{email}</a>");
    }
    if let Some(phone) = &person.phone {
        let digits: String = phone
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect();
        let _ = write!(
            out,
            " &middot; <a href=\"tel:{digits}\">{}</a>",
            escape(phone)
        );
    }
    out.push_str("</address>");
    out
}

/// The person in charge as an HTML `<address class="quebec-person-in-charge">`, empty while
/// neither a title nor an email is set. Publish it on your website (s. 3.1).
#[must_use]
pub fn person_in_charge_html(locale: Locale, label: Option<&str>) -> String {
    address(text(locale), &config().person_in_charge, label)
}

/// The privacy policy as an HTML `<article class="quebec-privacy-policy">`: the business and the
/// person in charge, the governance policies, each activity, the profiling notice when a column
/// is collected with profiling technology (s. 8.1), the rights (ss. 9.1, 12.1, 27 to 28.1) and
/// the CAI. `rights_url` links to where requests are made; without it, the person in charge is
/// the contact.
///
/// # Errors
///
/// When the query fails.
pub async fn privacy_policy(locale: Locale, rights_url: Option<&str>) -> laravel::Result<String> {
    let t = text(locale);
    let config = config();
    let export = export().await?;
    let updated_at = ProcessingActivity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| activity.updated_at)
        .max();

    let mut out = String::from("<article class=\"quebec-privacy-policy\">");
    let _ = write!(out, "<h2>{}</h2>", escape(t.title));
    if let Some(at) = updated_at {
        let date = at.strftime("%Y-%m-%d").to_string();
        let _ = write!(
            out,
            "<p>{}</p>",
            escape(&t.updated_at.replace(":date", &date))
        );
    }

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.business));
    let business = &export["business"];
    if let Some(name) = str_of(&business["name"]) {
        let _ = write!(
            out,
            "<p>{}</p>",
            escape(&t.business_text.replace(":name", name))
        );
    }
    out.push_str("<ul>");
    for (label, key) in [(t.address, "address"), (t.contact, "contact")] {
        if let Some(value) = str_of(&business[key]) {
            let _ = write!(out, "<li>{}: {}</li>", escape(label), escape(value));
        }
    }
    out.push_str("</ul>");
    out.push_str(&address(t, &config.person_in_charge, None));
    if !config.policies.is_empty() {
        let _ = write!(out, "<p>{}</p><ul>", escape(t.policies));
        for policy in &config.policies {
            match &policy.url {
                Some(url) => {
                    let _ = write!(
                        out,
                        "<li><a href=\"{}\">{}</a></li>",
                        escape(url),
                        escape(&policy.name)
                    );
                }
                None => {
                    let _ = write!(out, "<li>{}</li>", escape(&policy.name));
                }
            }
        }
        out.push_str("</ul>");
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.processing));
    let activities = items(&export["activities"]);
    if activities.is_empty() {
        let _ = write!(out, "<p>{}</p>", escape(t.none));
    }
    let mut profiling = false;
    for activity in activities {
        let _ = write!(
            out,
            "<section><h4>{}</h4><dl>",
            escape(activity["name"].as_str().unwrap_or_default())
        );
        entry(
            &mut out,
            t.purpose,
            activity["purpose"].as_str().unwrap_or_default(),
        );
        let mut data: Vec<String> = items(&activity["data_categories"])
            .iter()
            .filter_map(|c| c.as_str().map(str::to_owned))
            .collect();
        for row in items(&activity["personal_data"]) {
            profiling |= row["profiling"] == true;
            let mut column = row["column"].as_str().unwrap_or_default().replace('_', " ");
            if row["category"] == "sensitive" {
                column = format!("{column} ({})", t.sensitive);
            }
            if !data.contains(&column) {
                data.push(column);
            }
        }
        if !data.is_empty() {
            entry(&mut out, t.data, &data.join(", "));
        }
        let persons: Vec<&str> = items(&activity["persons"])
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if !persons.is_empty() {
            entry(&mut out, t.persons, &persons.join(", "));
        }
        let recipients: Vec<String> = items(&activity["recipients"])
            .iter()
            .map(|r| {
                let name = r["name"].as_str().unwrap_or_default();
                match str_of(&r["role"]) {
                    Some(role) => {
                        let label = t
                            .roles
                            .iter()
                            .find(|(k, _)| *k == role)
                            .map_or(role, |(_, l)| l);
                        format!("{name} ({label})")
                    }
                    None => name.to_owned(),
                }
            })
            .collect();
        if !recipients.is_empty() {
            entry(&mut out, t.recipients, &recipients.join(", "));
        }
        let places: Vec<&str> = items(&activity["outside_quebec"])
            .iter()
            .filter_map(|p| p["place"].as_str())
            .collect();
        if !places.is_empty() {
            entry(&mut out, t.outside_quebec, &places.join(", "));
        }
        if let Some(retention) = str_of(&activity["retention"]) {
            entry(&mut out, t.retention, retention);
        }
        out.push_str("</dl></section>");
    }
    if profiling {
        let _ = write!(out, "<p>{}</p>", escape(t.profiling));
    }
    out.push_str("</section>");

    let _ = write!(
        out,
        "<section><h3>{}</h3><p>{}</p><ul>",
        escape(t.rights),
        escape(t.rights_intro)
    );
    for right in t.rights_list {
        let _ = write!(out, "<li>{}</li>", escape(right));
    }
    out.push_str("</ul>");
    match rights_url {
        Some(url) => {
            let _ = write!(
                out,
                "<p><a href=\"{}\">{}</a></p>",
                escape(url),
                escape(t.rights_request)
            );
        }
        None => {
            let _ = write!(out, "<p>{}</p>", escape(t.rights_contact));
        }
    }
    let authority = &config.authority;
    let _ = write!(out, "<p>{} ", escape(t.complaint));
    match &authority.url {
        Some(url) => {
            let _ = write!(
                out,
                "<a href=\"{}\">{}</a>.",
                escape(url),
                escape(&authority.name)
            );
        }
        None => {
            let _ = write!(out, "{}.", escape(&authority.name));
        }
    }
    out.push_str("</p></section></article>");
    Ok(out)
}
