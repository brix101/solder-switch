use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Product, ProductView};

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
    #[fill(skip)]
    #[validate(image, max_kilobytes(4096))]
    pub photo: Option<UploadedFile>,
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
    #[fill(skip)]
    #[validate(image, max_kilobytes(4096))]
    pub photo: Option<UploadedFile>,
    /// Ticked to take the current photo off without uploading a new one.
    #[fill(skip)]
    #[serde(default)]
    pub remove_photo: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let products = Product::query().order_by(Product::name.asc()).get().await?;
    let products = ProductView::many(products).await?;

    Ok(inertia::render("admin/products/Index", props! { products }))
}

pub async fn create() -> Page {
    inertia::render("admin/products/Create", props! {})
}

pub async fn store(Valid(input): Valid<NewProduct>) -> laravel::Result<Redirect> {
    let photo_path = match &input.photo {
        Some(photo) => Some(Product::store_photo(photo).await?),
        None => None,
    };

    let product = create!(Product { photo_path, ..input }).await?;

    inertia::flash("success", format!("{} was added.", product.name))?;

    Ok(redirect!(index))
}

pub async fn edit(product: Product) -> laravel::Result<Page> {
    let product = ProductView::new(product).await?;

    Ok(inertia::render("admin/products/Edit", props! { product }))
}

pub async fn update(mut product: Product, Valid(input): Valid<UpdateProduct>) -> laravel::Result<Redirect> {
    let old_photo = product.photo_path.clone();
    let photo_path = match (&input.photo, input.remove_photo) {
        (Some(photo), _) => Some(Product::store_photo(photo).await?),
        (None, true) => None,
        (None, false) => old_photo.clone(),
    };

    update!(product {
        photo_path: photo_path.clone(),
        ..input
    })
    .await?;

    // Only delete the old file once the product no longer points at it.
    if let Some(old) = old_photo.filter(|old| photo_path.as_ref() != Some(old)) {
        Product::delete_photo(&old).await?;
    }

    inertia::flash("success", format!("{} was saved.", product.name))?;

    Ok(redirect!(index))
}

pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    let name = product.name.clone();
    let photo_path = product.photo_path.clone();
    product.delete().await?;

    if let Some(path) = photo_path {
        Product::delete_photo(&path).await?;
    }

    inertia::flash("success", format!("{name} was deleted."))?;

    Ok(redirect!(index))
}
