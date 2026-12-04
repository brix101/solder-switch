use laravel::console::{Console, command};

use crate::config::services::Inventory;
use crate::mail::{LowStockAlert, keyboards};
use crate::models::{Product, User};

/// Email admins the keyboards that are about to sell out.
#[command("stock:alert")]
pub async fn stock_alert(console: &mut Console) -> laravel::Result<()> {
    match send_low_stock_alert().await? {
        0 => console.info("Every keyboard has enough stock. No email sent."),
        count => console.info(format!("Emailed admins about {} running low.", keyboards(count))),
    }

    Ok(())
}

/// Queues the low-stock email to every admin. Returns how many keyboards it lists; with none
/// running low, nothing is sent.
pub async fn send_low_stock_alert() -> laravel::Result<usize> {
    let threshold = laravel::config().section::<Inventory>().low_stock_threshold;
    let products = Product::query()
        .filter(Product::published.eq(true))
        .filter(Product::stock.le(threshold))
        .order_by(Product::stock.asc())
        .order_by(Product::name.asc())
        .get()
        .await?;
    if products.is_empty() {
        return Ok(0);
    }

    let alert = LowStockAlert::new(&products, threshold);
    let admins = User::query().filter(User::is_admin.eq(true)).get().await?;
    if admins.is_empty() {
        tracing::warn!("keyboards are running low, but there's no admin to email");
    }
    for admin in &admins {
        alert.queue_for(admin).await?;
    }

    Ok(products.len())
}
