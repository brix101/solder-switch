use laravel::queue::{Queueable, job};

use crate::models::ProductPhoto;

/// Makes the small and large copies of a newly uploaded product photo.
#[derive(Queueable)]
pub struct ResizeProductPhoto {
    pub photo: ProductPhoto,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()], timeout = 2.minutes())]
impl ResizeProductPhoto {
    async fn handle(self) -> laravel::Result<()> {
        self.photo.make_sizes().await
    }
}
