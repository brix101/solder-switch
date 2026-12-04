use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{MAX_PHOTOS, Product, ProductPhoto};

#[laravel::input]
#[validate(authenticated)]
pub struct NewPhotos {
    #[validate(required, min_items(1), max_items(10), image, max_kilobytes(4096))]
    pub photos: Vec<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PhotoOrder {
    /// The product's photo ids in their new order; the first becomes the main photo.
    #[validate(required, max_items(10))]
    pub ids: Vec<i64>,
}

/// Adds photos after the product's current ones.
pub async fn store(product: Product, Valid(input): Valid<NewPhotos>) -> laravel::Result<Redirect> {
    let room = MAX_PHOTOS.saturating_sub(product.photos().await?.len());
    if input.photos.len() > room {
        invalid!(photos => format!("A product can have {MAX_PHOTOS} photos. There's room for {room} more."));
    }

    product.add_photos(&input.photos).await?;

    let count = input.photos.len();
    inertia::flash(
        "success",
        if count == 1 {
            "Photo added.".to_owned()
        } else {
            format!("{count} photos added.")
        },
    )?;

    Ok(Redirect::back())
}

/// Reorders the photos. Moving one to the front makes it the main photo.
pub async fn update(product: Product, Valid(input): Valid<PhotoOrder>) -> laravel::Result<Redirect> {
    product.reorder_photos(&input.ids).await?;

    Ok(Redirect::back())
}

pub async fn destroy(product: Product, Params((_, photo_id)): Params<(String, i64)>) -> laravel::Result<Redirect> {
    let photo = ProductPhoto::first_where(ProductPhoto::id.eq(photo_id) & ProductPhoto::product_id.eq(product.id))
        .await?
        .or_abort(404)?;
    photo.delete_with_file().await?;
    // Closes the gap, so the next photo becomes the main one if this was it.
    product.reorder_photos(&[]).await?;

    inertia::flash("success", "Photo deleted.")?;

    Ok(Redirect::back())
}
