use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Where product photos are stored. `public` (the default) keeps them in `storage/app/public`
/// for development. In production, set `s3` and the `AWS_*` variables (S3 or Cloudflare R2).
#[derive(Debug, Clone, Section)]
pub struct ProductPhotos {
    #[env("PRODUCT_PHOTOS_DISK", default = "public")]
    pub disk: String,
}

/// Shipping: a flat rate per order, in whole cents.
#[derive(Debug, Clone, Section)]
pub struct Shipping {
    #[env("SHIPPING_RATE", default = 1500)]
    pub rate: i64,
}

/// Stripe test or live keys. `STRIPE_WEBHOOK_SECRET` comes from `stripe listen` in development
/// and from the dashboard's webhook endpoint in production.
#[derive(Clone, Section)]
pub struct StripeConfig {
    #[env("STRIPE_SECRET", required)]
    pub secret: String,
    #[env("STRIPE_WEBHOOK_SECRET", required)]
    pub webhook_secret: String,
}

/// The daily low-stock email lists published keyboards with this many or fewer left.
#[derive(Debug, Clone, Section)]
pub struct Inventory {
    #[env("LOW_STOCK_THRESHOLD", default = 3)]
    pub low_stock_threshold: i32,
}
