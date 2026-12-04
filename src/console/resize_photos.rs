use laravel::console::{Console, command};

use crate::jobs::ResizeProductPhoto;
use crate::models::ProductPhoto;

/// Queues resizing for photos that have no small and large copies yet, such as those uploaded
/// before resizing existed. Safe to run again: photos that have their copies are skipped.
#[command("photos:resize")]
pub async fn resize_photos(console: &mut Console) -> laravel::Result<()> {
    let photos = ProductPhoto::query()
        .filter(ProductPhoto::small_path.is_null() | ProductPhoto::large_path.is_null())
        .get()
        .await?;
    let count = photos.len();

    for photo in photos {
        ResizeProductPhoto { photo }.dispatch().await?;
    }

    console.info(format!(
        "Queued {count} {} for resizing.",
        if count == 1 { "photo" } else { "photos" }
    ));

    Ok(())
}
