use laravel::db::Builder;
use laravel::http::UploadedFile;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::search::Searchable;
use laravel::storage;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::config::services::ProductPhotos;

#[model(route_key = "slug", searchable)]
pub struct Product {
    pub id: i64,
    #[search(full_text)]
    pub name: String,
    pub slug: String,
    #[search(full_text)]
    pub description: String,
    /// Whole cents: 12999 is $129.99.
    pub price: i32,
    #[default]
    pub stock: i32,
    #[default]
    pub published: bool,
    pub photo_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Product {
    /// Saves an uploaded photo under a random name and returns its path.
    pub async fn store_photo(photo: &UploadedFile) -> laravel::Result<String> {
        photo.store("products").disk(photos_disk()).await
    }

    pub async fn delete_photo(path: &str) -> laravel::Result<()> {
        storage::disk(&photos_disk())?.delete(path).await?;
        Ok(())
    }

    pub async fn photo_url(&self) -> laravel::Result<Option<String>> {
        match &self.photo_path {
            Some(path) => Ok(Some(storage::disk(&photos_disk())?.url(path).await?)),
            None => Ok(None),
        }
    }
}

fn photos_disk() -> String {
    laravel::config().section::<ProductPhotos>().disk.clone()
}

/// The shop's search box finds published products only.
impl Searchable for Product {
    fn indexed(query: Builder<Self>) -> Builder<Self> {
        query.filter(Product::published.eq(true))
    }
}

/// A product as pages see it: every column, plus the photo's URL on whichever disk stores photos.
#[derive(Serialize)]
pub struct ProductView {
    #[serde(flatten)]
    pub product: Product,
    pub photo_url: Option<String>,
}

impl ProductView {
    pub async fn new(product: Product) -> laravel::Result<Self> {
        let photo_url = product.photo_url().await?;
        Ok(Self { product, photo_url })
    }

    pub async fn many(products: Vec<Product>) -> laravel::Result<Vec<Self>> {
        let mut views = Vec::with_capacity(products.len());
        for product in products {
            views.push(Self::new(product).await?);
        }
        Ok(views)
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.words(2),
            slug: fake.unique().slug(),
            description: fake.paragraph(),
            price: fake.number(5_000..=40_000),
            stock: fake.number(0..=20),
        })
    }

    pub fn published(self) -> Self {
        self.state(|product, _| product.published(true))
    }

    pub fn out_of_stock(self) -> Self {
        self.state(|product, _| product.stock(0))
    }
}
