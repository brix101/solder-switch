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
