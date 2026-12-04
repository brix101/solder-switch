use app::models::{Order, OrderItem, OrderStatus, Product, Review, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn bought(user: &User, product: &Product, status: OrderStatus) -> laravel::Result<()> {
    let order = create!(Order::factory().status(status) { user_id: user.id }).await?;
    create!(OrderItem {
        order_id: order.id,
        product_id: product.id,
        name: product.name.clone(),
        price: product.price,
        quantity: 1,
    })
    .await?;
    Ok(())
}

fn review_url(product: &Product) -> String {
    format!("/products/{}/review", product.slug)
}

fn page_url(product: &Product) -> String {
    format!("/products/{}", product.slug)
}

#[laravel::test]
async fn customers_can_review_a_keyboard_that_shipped(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    let user = create!(User::factory() { name: "Ada Lovelace" }).await?;
    bought(&user, &product, OrderStatus::Shipped).await?;

    app.get(page_url(&product))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("canReview", true);

    app.post(review_url(&product))
        .acting_as(&user)
        .from(&page_url(&product))
        .form([("rating", "5"), ("body", "  Lovely thock.  ")])
        .await
        .assert_redirect_back_without_errors();

    app.get(page_url(&product))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("reviews", 1)
        .equals("reviews.0.author", "Ada L.")
        .equals("reviews.0.body", "Lovely thock.")
        .equals("rating.average", 5.0)
        .equals("rating.count", 1)
        .equals("myReview.rating", 5)
        .equals("canReview", false);

    Ok(())
}

#[laravel::test]
async fn only_shipped_or_delivered_orders_count(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    let other = Product::factory().published().create().await?;

    for status in [OrderStatus::Pending, OrderStatus::Paid, OrderStatus::Cancelled] {
        let user = User::factory().create().await?;
        bought(&user, &product, status).await?;

        app.post(review_url(&product))
            .acting_as(&user)
            .form([("rating", "4"), ("body", "Nice.")])
            .await
            .assert_forbidden();
    }

    // Bought something else.
    let user = User::factory().create().await?;
    bought(&user, &other, OrderStatus::Delivered).await?;
    app.post(review_url(&product))
        .acting_as(&user)
        .form([("rating", "4"), ("body", "Nice.")])
        .await
        .assert_forbidden();
    app.get(page_url(&product))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("canReview", false);

    assert_eq!(Review::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn guests_are_asked_to_log_in(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;

    app.post(review_url(&product))
        .form([("rating", "4"), ("body", "Nice.")])
        .await
        .assert_redirect_to("/login");
    app.get(page_url(&product))
        .await
        .assert_inertia()
        .equals("canReview", false)
        .equals("myReview", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn one_review_per_customer(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    let user = User::factory().create().await?;
    bought(&user, &product, OrderStatus::Delivered).await?;
    create!(Review::factory() { product_id: product.id, user_id: user.id }).await?;

    app.post(review_url(&product))
        .acting_as(&user)
        .from(&page_url(&product))
        .form([("rating", "1"), ("body", "Second thoughts.")])
        .await
        .assert_redirect_back_with_errors(&["body"]);

    assert_eq!(Review::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn ratings_must_be_one_to_five_stars(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    let user = User::factory().create().await?;
    bought(&user, &product, OrderStatus::Delivered).await?;

    for rating in ["0", "6"] {
        app.post(review_url(&product))
            .acting_as(&user)
            .from(&page_url(&product))
            .form([("rating", rating), ("body", "Hmm.")])
            .await
            .assert_redirect_back_with_errors(&["rating"]);
    }

    Ok(())
}

#[laravel::test]
async fn customers_can_edit_and_delete_their_review(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    let user = User::factory().create().await?;
    let review = create!(Review::factory() { product_id: product.id, user_id: user.id, rating: 3 }).await?;

    app.put(review_url(&product))
        .acting_as(&user)
        .from(&page_url(&product))
        .form([("rating", "4"), ("body", "Grew on me.")])
        .await
        .assert_redirect_back_without_errors();

    let updated = Review::find(review.id).await?.expect("the review exists");
    assert_eq!((updated.rating, updated.body.as_str()), (4, "Grew on me."));

    app.delete(review_url(&product))
        .acting_as(&user)
        .from(&page_url(&product))
        .await
        .assert_redirect_back();

    assert_eq!(Review::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn customers_cannot_touch_someone_elses_review(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    let review = create!(Review::factory() { product_id: product.id }).await?;
    let user = User::factory().create().await?;

    app.put(review_url(&product))
        .acting_as(&user)
        .form([("rating", "1"), ("body", "Hijacked.")])
        .await
        .assert_not_found();
    app.delete(review_url(&product))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert!(Review::find(review.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_page_averages_the_ratings(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    for rating in [5, 4, 4] {
        create!(Review::factory() { product_id: product.id, rating: rating }).await?;
    }

    app.get(page_url(&product))
        .await
        .assert_inertia()
        .has_count("reviews", 3)
        .equals("rating.average", 4.3)
        .equals("rating.count", 3);

    Ok(())
}
