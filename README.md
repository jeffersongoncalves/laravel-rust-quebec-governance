![Laravel Rust Quebec Governance](banners/laravel-rust-quebec-governance.png)

# Laravel Rust Quebec Governance

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-quebec-governance?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-quebec-governance/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-quebec-governance/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-quebec-governance/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-quebec-governance?style=flat-square)](LICENSE.md)

Quebec Law 25 governance for [Laravel for Rust](https://laravel.com/rust): the business, the person in charge of the protection of personal information (s. 3.1), your governance policies and practices (s. 3.2) and each processing activity, joined with the personal information declared on the [laravel-rust-quebec](https://github.com/jeffersongoncalves/laravel-rust-quebec) models it processes. `gaps()` lists what the governance duties still miss, `quebec:governance` prints it all, and `privacy_policy()` renders a privacy policy in English or French.

Rust port of [jeffersongoncalves/laravel-quebec-governance](https://github.com/jeffersongoncalves/laravel-quebec-governance).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own. Your privacy policy needs legal review.

## Installation

```toml
[dependencies]
laravel-rust-quebec = { git = "https://github.com/jeffersongoncalves/laravel-rust-quebec" }
laravel-rust-quebec-governance = { git = "https://github.com/jeffersongoncalves/laravel-rust-quebec-governance" }
```

```rust
use laravel_rust_quebec_governance::QuebecGovernanceServiceProvider;

providers.add(QuebecServiceProvider::new().model(/* your ModelSpecs */));
providers.add(
    QuebecGovernanceServiceProvider::new()
        .policy("Roles and responsibilities of personnel", Some("/policies/roles"))
        .policy("Keeping and destruction", Some("/policies/keeping"))
        .policy("Complaint process", Some("/policies/complaints")),
); // migration + quebec:governance
```

| Env | Default | |
|---|---|---|
| `QUEBEC_BUSINESS_NAME` | `APP_NAME` | The business, as in the privacy policy |
| `QUEBEC_BUSINESS_ADDRESS`, `QUEBEC_BUSINESS_CONTACT` | | |
| `QUEBEC_PERSON_IN_CHARGE_NAME`, `_TITLE`, `_EMAIL`, `_PHONE` | | The person in charge (s. 3.1): by default the person with the highest authority; publish their title and contact |

## Usage

```rust
use laravel_rust_quebec_governance::{self as governance, Activity, Locale, Place, Recipient};

governance::register(Activity {
    name: "Newsletter".into(),
    purpose: "Send our news".into(),
    persons: vec!["Subscribers".into()],
    models: vec!["Customer".into()],                       // declared columns join the export
    recipients: vec![Recipient { name: "Mailchimp".into(), role: Some("service_provider".into()) }],
    outside_quebec: vec![Place { place: "United States".into(), pia: true }], // s. 17
    retention: Some("Until you unsubscribe".into()),
    ..Activity::default()
}).await?;

governance::export().await?;   // business, person_in_charge, policies, activities
governance::gaps().await?;     // ["Newsletter: assess privacy factors before communicating to ..."]

let html = governance::privacy_policy(Locale::Fr, Some("/privacy/requests")).await?;
let contact = governance::person_in_charge_html(Locale::En, None);
```

Recipient roles: `service_provider`, `third_party`, `public_body`. The policy mentions the profiling technology (s. 8.1) when a column is declared with `.profiling()`, flags `sensitive` columns, lists the rights (ss. 9.1, 12.1, 27 to 28.1) and points to the Commission d'accès à l'information.

```bash
your-app quebec:governance          # activities and gaps
your-app quebec:governance --json
```

## Errors

`register`, `export`, `gaps` and `privacy_policy` return `laravel::Result` (query errors). Differences from the PHP package: the policies are set on the provider instead of a config file, and the policy is an HTML string instead of Blade components (escape-safe, `class="quebec-privacy-policy"` and `class="quebec-person-in-charge"`).

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
