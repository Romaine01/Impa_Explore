use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::routes;
use crate::services::notifications::ResendOutbox;
use crate::services::{accounts::MongoUsers, cache::MongoCache, sessions::MongoSessions};
use laravel::config::mail::MailerConfig;
use laravel::validation::PasswordRule;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _env| {
            config.mail.default = "impa_resend".into();
            config.mail.mailers.clear();
            config
                .mail
                .add_mailer("impa_resend", MailerConfig::custom("impa_resend"));
        })
        .with_auth(|auth, _| {
            auth.session::<MongoUsers>();
        })
        .with_services(|app| {
            app.instance(
                PasswordRule::min(12)
                    .max(128)
                    .letters()
                    .mixed_case()
                    .numbers()
                    .symbols(),
            );
            app.sessions().extend("mongo", |_app| async { Ok(MongoSessions) });
            app.cache()
                .extend("mongo", |_app, _definition| async { Ok(MongoCache) });
            app.mail().extend("impa_resend", async |_app, _mailer| Ok(ResendOutbox));
            if std::env::args().nth(1).as_deref() == Some("serve")
                && let Ok(handle) = tokio::runtime::Handle::try_current()
            {
                handle.spawn(crate::services::notifications::run_worker_loop());
                handle.spawn(async {
                    if let Ok(db) = crate::services::mongo::database().await {
                        let _ = crate::services::destination_research::seed_impasugong_destinations(&db).await;
                        let _ = crate::services::public_catalog::ensure_tours_migrated(&db).await;
                    }
                });
            }
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::webhooks::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    .append(crate::http::middleware::admin_mfa_gate);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
