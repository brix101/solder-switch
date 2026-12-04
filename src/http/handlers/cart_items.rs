use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::models::{Cart, Product, stock_of};

#[laravel::input]
pub struct AddToCart {
    #[validate(required, min_value(1))]
    pub quantity: u32,
}

impl ValidatesRequest for AddToCart {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let product: Product = request.model("product").await?;
        let in_cart = Cart::from_session(request.session()?).quantity(product.id);
        let left = stock_of(&product).saturating_sub(in_cart);

        let message = match (left, in_cart) {
            (0, 0) => format!("{} is out of stock.", product.name),
            (0, _) => format!("You already have all {in_cart} in your cart."),
            _ => format!("Only {left} more can be added."),
        };

        Ok(rules.field("quantity", [Rule::max_value(left).message(message)]))
    }
}

#[laravel::input]
pub struct UpdateCartItem {
    #[validate(required)]
    pub quantity: u32,
}

impl ValidatesRequest for UpdateCartItem {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let product: Product = request.model("product").await?;
        let stock = stock_of(&product);

        Ok(rules.field(
            "quantity",
            [Rule::max_value(stock).message(format!("Only {stock} in stock."))],
        ))
    }
}

pub async fn store(session: Session, product: Product, Valid(input): Valid<AddToCart>) -> laravel::Result<Redirect> {
    laravel::abort_unless(product.published, 404)?;

    let mut cart = Cart::from_session(&session);
    cart.add(product.id, input.quantity, stock_of(&product));
    cart.save(&session);

    inertia::flash("cartAdded", product.name)?;

    Ok(Redirect::back())
}

pub async fn update(
    session: Session,
    product: Product,
    Valid(input): Valid<UpdateCartItem>,
) -> laravel::Result<Redirect> {
    let mut cart = Cart::from_session(&session);
    cart.set_quantity(product.id, input.quantity, stock_of(&product));
    cart.save(&session);

    Ok(Redirect::back())
}

pub async fn destroy(session: Session, product: Product) -> Redirect {
    let mut cart = Cart::from_session(&session);
    cart.remove(product.id);
    cart.save(&session);

    Redirect::back()
}
