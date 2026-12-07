use laravel::config::Env;
use laravel::testing::prelude::*;
use laravel_rust_quebec::{DataCategory, Field, ModelSpec, QuebecField, QuebecServiceProvider};
use laravel_rust_quebec_governance::{
    Activity, Locale, Place, QuebecGovernanceServiceProvider, Recipient, export, gaps,
    person_in_charge_html, privacy_policy, register,
};

fn app(title: &'static str, policies: bool) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("APP_NAME", "Acme"),
            ("QUEBEC_BUSINESS_ADDRESS", "1 rue Principale, Montréal"),
            ("QUEBEC_PERSON_IN_CHARGE_NAME", "Bia"),
            ("QUEBEC_PERSON_IN_CHARGE_TITLE", title),
            ("QUEBEC_PERSON_IN_CHARGE_EMAIL", "privacy@acme.test"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
        ]))
        .with_providers(move |providers| {
            providers.add(
                QuebecServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(Field::new("email").outside_quebec())
                        .field(
                            Field::new("health_notes")
                                .category(DataCategory::Sensitive)
                                .profiling(),
                        ),
                ),
            );
            let governance = QuebecGovernanceServiceProvider::new();
            providers.add(if policies {
                governance.policy("Keeping and destruction", Some("/policies/keeping"))
            } else {
                governance
            });
        })
        .refresh_database()
        .create()
}

#[tokio::test]
async fn exports_finds_gaps_and_renders_the_policy() {
    app("Privacy Officer", true)
        .scope(async || {
            let empty = privacy_policy(Locale::En, None).await?;
            assert!(empty.contains("No processing activities registered yet."));
            assert!(!empty.contains("profile you"), "no profiling column yet");
            assert!(gaps().await?.is_empty());

            register(Activity {
                name: "Newsletter".into(),
                purpose: "Send <news>".into(),
                persons: vec!["Subscribers".into()],
                models: vec!["Customer".into()],
                recipients: vec![Recipient {
                    name: "Mailchimp".into(),
                    role: Some("service_provider".into()),
                }],
                outside_quebec: vec![Place {
                    place: "United States".into(),
                    pia: false,
                }],
                retention: Some("Until you unsubscribe".into()),
                ..Activity::default()
            })
            .await?;

            let data = export().await?;
            assert_eq!(data["business"]["name"], "Acme");
            assert_eq!(data["person_in_charge"]["title"], "Privacy Officer");
            assert_eq!(data["policies"][0]["url"], "/policies/keeping");
            let row = &data["activities"][0]["personal_data"];
            assert_eq!(row[0]["outside_quebec"], true);
            assert_eq!(row[1]["category"], "sensitive");
            assert_eq!(row[1]["profiling"], true);

            assert_eq!(
                gaps().await?,
                ["Newsletter: assess privacy factors before communicating to United States (s. 17)."]
            );

            let en = privacy_policy(Locale::En, Some("/privacy/requests")).await?;
            assert!(en.contains("Acme is responsible for protecting"));
            assert!(en.contains("Address: 1 rue Principale, Montréal"));
            assert!(en.contains("<span>Bia</span><span>, Privacy Officer</span>"));
            assert!(en.contains("href=\"mailto:privacy@acme.test\""));
            assert!(en.contains("<a href=\"/policies/keeping\">Keeping and destruction</a>"));
            assert!(en.contains("Send &lt;news&gt;"), "escaped");
            assert!(en.contains("email, health notes (sensitive)"));
            assert!(en.contains("Mailchimp (service provider)"));
            assert!(en.contains("<dd>United States</dd>"));
            assert!(en.contains("identify, locate or profile you"));
            assert!(en.contains("href=\"/privacy/requests\""));
            assert!(en.contains(
                "<a href=\"https://www.cai.gouv.qc.ca\">Commission d&#039;accès à l&#039;information du Québec</a>."
            ));

            let fr = privacy_policy(Locale::Fr, None).await?;
            assert!(fr.contains("Mailchimp (fournisseur de services)"));
            assert!(fr.contains("health notes (sensible)"));
            assert!(fr.contains("Nous répondons par écrit dans les 30 jours."));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn missing_person_in_charge_and_policies_are_gaps() {
    app("", false)
        .scope(async || {
            assert_eq!(gaps().await?.len(), 2);
            assert!(
                person_in_charge_html(Locale::En, None).contains("privacy@acme.test"),
                "the email alone is shown"
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
