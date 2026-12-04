use std::collections::HashMap;

use laravel::prelude::Session;
use serde::{Deserialize, Serialize};

use crate::config::services::Shipping;
use crate::models::{DiscountCode, Product, ProductView};

/// Where the cart lives in the session.
const SESSION_KEY: &str = "cart";
/// The discount code applied to the cart, as stored (uppercase).
const DISCOUNT_KEY: &str = "discount_code";

/// A shopping cart: product id → quantity. Kept in the session, so it's serialized to JSON
/// (`{"3": 2}`) and back on every request.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Cart {
    items: HashMap<i64, u32>,
}

impl Cart {
    pub fn from_session(session: &Session) -> Self {
        session.get(SESSION_KEY).unwrap_or_default()
    }

    pub fn save(&self, session: &Session) {
        if self.is_empty() {
            session.forget(SESSION_KEY);
        } else {
            session.put(SESSION_KEY, self);
        }
    }

    /// Empties the cart and drops its discount code, after a checkout.
    pub fn clear(session: &Session) {
        session.forget(SESSION_KEY);
        session.forget(DISCOUNT_KEY);
    }

    pub fn apply_discount(session: &Session, code: &DiscountCode) {
        session.put(DISCOUNT_KEY, &code.code);
    }

    pub fn remove_discount(session: &Session) {
        session.forget(DISCOUNT_KEY);
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// How many of one product are in the cart (0 when it isn't).
    pub fn quantity(&self, product_id: i64) -> u32 {
        self.items.get(&product_id).copied().unwrap_or(0)
    }

    /// Every unit in the cart: two of one keyboard and one of another is 3.
    pub fn count(&self) -> u32 {
        self.items.values().sum()
    }

    pub fn product_ids(&self) -> Vec<i64> {
        self.items.keys().copied().collect()
    }

    /// Adds `quantity` more of a product, never past `stock`. Returns how many are in the cart now.
    pub fn add(&mut self, product_id: i64, quantity: u32, stock: u32) -> u32 {
        let wanted = self.quantity(product_id).saturating_add(quantity);
        self.set_quantity(product_id, wanted, stock)
    }

    /// Sets a product's quantity, capped at `stock`. Zero takes it out of the cart.
    /// Returns the quantity that was kept.
    pub fn set_quantity(&mut self, product_id: i64, quantity: u32, stock: u32) -> u32 {
        let quantity = quantity.min(stock);

        if quantity == 0 {
            self.items.remove(&product_id);
        } else {
            self.items.insert(product_id, quantity);
        }

        quantity
    }

    pub fn remove(&mut self, product_id: i64) {
        self.items.remove(&product_id);
    }

    /// Keeps only products in `stock` (id → units on hand), capping each quantity at its stock.
    /// A product missing from `stock`, such as a deleted or unpublished one, drops out.
    /// Returns `true` when anything changed, so the caller knows to save.
    pub fn sync(&mut self, stock: &HashMap<i64, u32>) -> bool {
        let before = self.clone();

        self.items.retain(|id, quantity| match stock.get(id) {
            Some(&on_hand) if on_hand > 0 => {
                *quantity = (*quantity).min(on_hand);
                true
            }
            _ => false,
        });

        *self != before
    }
}

/// Units on hand as a `u32`. Stock is an `i32` column, and a negative value means none.
pub fn stock_of(product: &Product) -> u32 {
    u32::try_from(product.stock).unwrap_or(0)
}

/// One row of the cart as pages see it.
#[derive(Serialize)]
pub struct CartLine {
    pub product: ProductView,
    pub quantity: u32,
    /// `price × quantity`, in cents.
    pub line_total: i64,
}

/// A discount code on the cart, and what it takes off right now.
#[derive(Serialize)]
pub struct AppliedDiscount {
    pub code: String,
    /// Such as "10% off".
    pub label: String,
    /// Cents taken off the subtotal.
    pub amount: i64,
    #[serde(skip)]
    pub discount_code: DiscountCode,
}

/// The whole cart as pages see it: shared with every page as the `cart` prop.
#[derive(Serialize, Default)]
pub struct CartSummary {
    pub lines: Vec<CartLine>,
    pub count: u32,
    /// The sum of every line total, in cents.
    pub subtotal: i64,
    pub discount: Option<AppliedDiscount>,
    /// The flat shipping rate, in cents; 0 for an empty cart.
    pub shipping: i64,
    /// What the customer pays: the subtotal less the discount, plus shipping, in cents.
    pub total: i64,
}

impl CartSummary {
    /// Loads the cart's products, drops any that were deleted, unpublished or sold out,
    /// and saves the cleaned-up cart back to the session.
    pub async fn load(session: &Session) -> laravel::Result<Self> {
        let mut cart = Cart::from_session(session);
        if cart.is_empty() {
            return Ok(Self::default());
        }

        let products = Product::query()
            .filter(Product::id.is_in(cart.product_ids()))
            .filter(Product::published.eq(true))
            .order_by(Product::name.asc())
            .get()
            .await?;

        let stock: HashMap<i64, u32> = products.iter().map(|product| (product.id, stock_of(product))).collect();
        if cart.sync(&stock) {
            cart.save(session);
        }

        let mut lines = Vec::with_capacity(products.len());
        for product in products {
            let quantity = cart.quantity(product.id);
            if quantity == 0 {
                continue;
            }

            let line_total = i64::from(product.price) * i64::from(quantity);
            let product = ProductView::new(product).await?;
            lines.push(CartLine {
                product,
                quantity,
                line_total,
            });
        }

        let subtotal = lines.iter().map(|line| line.line_total).sum();
        let discount = applied_discount(session, subtotal).await?;
        let shipping = if lines.is_empty() { 0 } else { shipping_rate() };
        let total = subtotal - discount.as_ref().map_or(0, |discount| discount.amount) + shipping;

        Ok(Self {
            count: cart.count(),
            lines,
            subtotal,
            discount,
            shipping,
            total,
        })
    }
}

/// The cart's discount code, if it still works. One that expired or was deleted is dropped.
async fn applied_discount(session: &Session, subtotal: i64) -> laravel::Result<Option<AppliedDiscount>> {
    let Some(code) = session.get::<String>(DISCOUNT_KEY) else {
        return Ok(None);
    };
    let Some(discount_code) = DiscountCode::find_usable(&code).await? else {
        Cart::remove_discount(session);
        return Ok(None);
    };

    Ok(Some(AppliedDiscount {
        code: discount_code.code.clone(),
        label: discount_code.label(),
        amount: discount_code.amount_off(subtotal),
        discount_code,
    }))
}

/// The flat rate charged on every order (`SHIPPING_RATE`), in cents.
pub fn shipping_rate() -> i64 {
    laravel::config().section::<Shipping>().rate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_twice_adds_up() {
        let mut cart = Cart::default();
        cart.add(1, 1, 10);
        cart.add(1, 2, 10);

        assert_eq!(cart.quantity(1), 3);
        assert_eq!(cart.count(), 3);
    }

    #[test]
    fn adding_never_goes_past_stock() {
        let mut cart = Cart::default();

        assert_eq!(cart.add(1, 4, 3), 3);
        assert_eq!(cart.add(1, 1, 3), 3);
    }

    #[test]
    fn adding_a_sold_out_product_does_nothing() {
        let mut cart = Cart::default();

        assert_eq!(cart.add(1, 1, 0), 0);
        assert!(cart.is_empty());
    }

    #[test]
    fn setting_zero_removes_the_item() {
        let mut cart = Cart::default();
        cart.add(1, 2, 10);
        cart.set_quantity(1, 0, 10);

        assert!(cart.is_empty());
    }

    #[test]
    fn removing_takes_the_item_out() {
        let mut cart = Cart::default();
        cart.add(1, 2, 10);
        cart.add(2, 1, 10);
        cart.remove(1);

        assert_eq!(cart.quantity(1), 0);
        assert_eq!(cart.count(), 1);
    }

    #[test]
    fn sync_drops_missing_products_and_caps_stock() {
        let mut cart = Cart::default();
        cart.add(1, 5, 10);
        cart.add(2, 1, 10);
        cart.add(3, 1, 10);

        // Product 1 now has 2 left, product 2 is gone, product 3 sold out.
        let stock = HashMap::from([(1, 2), (3, 0)]);

        assert!(cart.sync(&stock));
        assert_eq!(cart.quantity(1), 2);
        assert_eq!(cart.count(), 2);
        assert!(!cart.sync(&stock), "a second sync changes nothing");
    }

    #[test]
    fn the_cart_round_trips_through_json() {
        let mut cart = Cart::default();
        cart.add(7, 2, 10);

        let json = serde_json::to_value(&cart).unwrap();
        assert_eq!(json, serde_json::json!({ "7": 2 }));
        assert_eq!(serde_json::from_value::<Cart>(json).unwrap(), cart);
    }
}
