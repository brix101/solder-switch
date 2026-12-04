use laravel::db::{self, Builder, col};
use laravel::http::UploadedFile;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::search::Searchable;
use laravel::storage;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::config::services::ProductPhotos;
use crate::models::OrderStatus;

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
    #[default]
    pub featured: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One of a product's photos. The one with the lowest `position` is the main photo.
#[model]
pub struct ProductPhoto {
    pub id: i64,
    pub product_id: i64,
    pub path: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A photo as pages see it.
#[derive(Serialize)]
pub struct PhotoView {
    pub id: i64,
    pub url: String,
}

/// The most photos a product can have.
pub const MAX_PHOTOS: usize = 10;

impl Product {
    /// The product's photos in display order, main photo first.
    pub async fn photos(&self) -> laravel::Result<Vec<ProductPhoto>> {
        ProductPhoto::query()
            .filter(ProductPhoto::product_id.eq(self.id))
            .order_by(ProductPhoto::position.asc())
            .order_by(ProductPhoto::id.asc())
            .get()
            .await
    }

    /// Saves uploaded photos after the ones the product already has, in the order given.
    pub async fn add_photos(&self, files: &[UploadedFile]) -> laravel::Result<()> {
        let mut position = self.photos().await?.last().map_or(0, |last| last.position + 1);
        for file in files {
            let path = file.store("products").disk(photos_disk()).await?;
            create!(ProductPhoto {
                product_id: self.id,
                path,
                position,
            })
            .await?;
            position += 1;
        }
        Ok(())
    }

    /// Puts the photos in the order of `ids`. Ids that aren't this product's are ignored, and
    /// photos left out keep their place after the listed ones.
    pub async fn reorder_photos(&self, ids: &[i64]) -> laravel::Result<()> {
        let mut photos = self.photos().await?;
        photos.sort_by_key(|photo| ids.iter().position(|id| *id == photo.id).unwrap_or(usize::MAX));
        for (position, photo) in photos.iter_mut().enumerate() {
            let position = i32::try_from(position).unwrap_or(i32::MAX);
            if photo.position != position {
                update!(photo { position }).await?;
            }
        }
        Ok(())
    }

    /// Up to `limit` published products for the home page: featured ones first, then the newest.
    pub async fn showcase(limit: u64) -> laravel::Result<Vec<Product>> {
        shop_window().limit(limit).get().await
    }

    /// Up to `limit` other published products to suggest on this one's page: the ones most often
    /// bought with it, then featured ones, then the newest.
    pub async fn related(&self, limit: u64) -> laravel::Result<Vec<Product>> {
        let bought_together: Vec<i64> = db::table("order_items as mine")
            .join("order_items as other", col("other.order_id").eq(col("mine.order_id")))
            .join("orders", col("orders.id").eq(col("mine.order_id")))
            .join("products", col("products.id").eq(col("other.product_id")))
            .filter(col("mine.product_id").eq(self.id))
            .filter(col("other.product_id").ne(self.id))
            // Orders that were actually paid for, not abandoned checkouts.
            .filter(col("orders.status").is_in([OrderStatus::Paid, OrderStatus::Shipped, OrderStatus::Delivered]))
            .filter(col("products.published").eq(true))
            .group_by(["other.product_id"])
            .order_by(db::raw!("count(distinct other.order_id)").desc())
            .order_by("other.product_id")
            .limit(limit)
            .pluck("other.product_id")
            .await?;

        let mut related = Product::query()
            .filter(Product::id.is_in(&bought_together))
            .get()
            .await?;
        related.sort_by_key(|product| bought_together.iter().position(|id| *id == product.id));

        let room = limit.saturating_sub(related.len() as u64);
        if room > 0 {
            let mut shown = bought_together;
            shown.push(self.id);
            related.extend(
                shop_window()
                    .filter(Product::id.is_not_in(&shown))
                    .limit(room)
                    .get()
                    .await?,
            );
        }
        Ok(related)
    }

    /// Deletes the product's photo files. Their rows go with the product.
    pub async fn delete_photo_files(&self) -> laravel::Result<()> {
        for photo in self.photos().await? {
            storage::disk(&photos_disk())?.delete(&photo.path).await?;
        }
        Ok(())
    }
}

impl ProductPhoto {
    pub async fn url(&self) -> laravel::Result<String> {
        storage::disk(&photos_disk())?.url(&self.path).await
    }

    pub async fn view(&self) -> laravel::Result<PhotoView> {
        Ok(PhotoView {
            id: self.id,
            url: self.url().await?,
        })
    }

    pub async fn views(photos: &[ProductPhoto]) -> laravel::Result<Vec<PhotoView>> {
        let mut views = Vec::with_capacity(photos.len());
        for photo in photos {
            views.push(photo.view().await?);
        }
        Ok(views)
    }

    /// Deletes the photo and its file.
    pub async fn delete_with_file(self) -> laravel::Result<()> {
        let path = self.path.clone();
        self.delete().await?;
        storage::disk(&photos_disk())?.delete(&path).await?;
        Ok(())
    }
}

/// Published products, featured first, then newest first.
fn shop_window() -> Builder<Product> {
    Product::query()
        .filter(Product::published.eq(true))
        .order_by(Product::featured.desc())
        .order_by(Product::created_at.desc())
        .order_by(Product::id.desc())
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

/// A product as pages see it: every column, plus its main photo's URL.
#[derive(Serialize)]
pub struct ProductView {
    #[serde(flatten)]
    pub product: Product,
    pub photo_url: Option<String>,
}

impl ProductView {
    pub async fn new(product: Product) -> laravel::Result<Self> {
        Ok(Self::many(vec![product]).await?.pop().expect("one product in, one out"))
    }

    /// One query for all the products' main photos, however many products there are.
    pub async fn many(products: Vec<Product>) -> laravel::Result<Vec<Self>> {
        let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
        let photos = ProductPhoto::query()
            .filter(ProductPhoto::product_id.is_in(&ids))
            .order_by(ProductPhoto::position.asc())
            .order_by(ProductPhoto::id.asc())
            .get()
            .await?;

        let mut views = Vec::with_capacity(products.len());
        for product in products {
            let photo_url = match photos.iter().find(|photo| photo.product_id == product.id) {
                Some(photo) => Some(photo.url().await?),
                None => None,
            };
            views.push(Self { product, photo_url });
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

    pub fn featured(self) -> Self {
        self.state(|product, _| product.featured(true))
    }

    pub fn out_of_stock(self) -> Self {
        self.state(|product, _| product.stock(0))
    }
}
