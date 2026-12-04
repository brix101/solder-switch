use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{MAX_PHOTOS, Product, ProductPhoto, ProductView};

// Slugs are lowercase words joined by dashes, such as `split-42`.
#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct NewProduct {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(
        required,
        max_length(255),
        regex(r"\A[a-z0-9]+(?:-[a-z0-9]+)*\z"),
        unique(Product::slug)
    )]
    pub slug: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, min_value(1))]
    pub price: i32,
    #[validate(required, min_value(0))]
    pub stock: i32,
    #[serde(default)]
    pub published: bool,
    #[serde(default)]
    pub featured: bool,
    /// The first becomes the main photo.
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(10), image, max_kilobytes(4096))]
    pub photos: Vec<UploadedFile>,
}

/// The same fields as `NewProduct`, but the slug may keep its current value.
#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct UpdateProduct {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(
        required,
        max_length(255),
        regex(r"\A[a-z0-9]+(?:-[a-z0-9]+)*\z"),
        unique(Product::slug, ignore = route("product"))
    )]
    pub slug: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, min_value(1))]
    pub price: i32,
    #[validate(required, min_value(0))]
    pub stock: i32,
    #[serde(default)]
    pub published: bool,
    #[serde(default)]
    pub featured: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let products = Product::query().order_by(Product::name.asc()).get().await?;
    let products = ProductView::many(products).await?;

    Ok(inertia::render("admin/products/Index", props! { products }))
}

pub async fn create() -> Page {
    inertia::render("admin/products/Create", props! {})
}

pub async fn store(Valid(mut input): Valid<NewProduct>) -> laravel::Result<Redirect> {
    let photos = std::mem::take(&mut input.photos);
    let product = create!(Product { ..input }).await?;
    product.add_photos(&photos).await?;

    inertia::flash("success", format!("{} was added.", product.name))?;

    Ok(redirect!(index))
}

pub async fn edit(product: Product) -> laravel::Result<Page> {
    let photos = ProductPhoto::views(&product.photos().await?).await?;
    let product = ProductView::new(product).await?;

    Ok(inertia::render(
        "admin/products/Edit",
        props! { product, photos, maxPhotos => MAX_PHOTOS },
    ))
}

/// Saves the product's details. Its photos are managed on the same page by `product_photos`.
pub async fn update(mut product: Product, Valid(input): Valid<UpdateProduct>) -> laravel::Result<Redirect> {
    update!(product { ..input }).await?;

    inertia::flash("success", format!("{} was saved.", product.name))?;

    Ok(redirect!(index))
}

pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    let name = product.name.clone();
    product.delete_photo_files().await?;
    product.delete().await?;

    inertia::flash("success", format!("{name} was deleted."))?;

    Ok(redirect!(index))
}
