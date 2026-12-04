use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            // Tests get their own database (copied per test), so they never wipe development data.
            (
                "DATABASE_URL",
                "postgres://postgres:postgres@127.0.0.1:5432/solder_switch_test",
            ),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            // Pinned so a different rate in `.env` can't change the totals tests expect.
            ("SHIPPING_RATE", "1500"),
            ("SMS_SENDER", "log"),
            // Fake keys: tests fake Stripe's API and sign webhooks with this secret.
            ("STRIPE_SECRET", "sk_test_fake"),
            ("STRIPE_WEBHOOK_SECRET", "whsec_test"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
