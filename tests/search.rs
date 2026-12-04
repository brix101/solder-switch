use app::models::Product;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn catalog() -> laravel::Result<()> {
    create!(Product::factory().published() {
        name: "Split 42",
        description: "A split ergonomic board with silent linear switches.",
    })
    .await?;
    create!(Product::factory().published() {
        name: "Alpha 60",
        description: "A compact 60% board with clicky switches and a wireless mode.",
    })
    .await?;
    create!(Product::factory() {
        name: "Split Prototype",
        description: "Not for sale yet.",
        published: false,
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn the_shop_lists_everything_without_a_search(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/products")
        .await
        .assert_inertia()
        .component("products/Index")
        .has_count("products", 2)
        .equals("products.0.name", "Alpha 60")
        .equals("q", "");

    Ok(())
}

#[laravel::test]
async fn searching_matches_the_name_and_description(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/products?q=split")
        .await
        .assert_inertia()
        .has_count("products", 1)
        .equals("products.0.name", "Split 42")
        .equals("q", "split");

    app.get("/products?q=wireless")
        .await
        .assert_inertia()
        .has_count("products", 1)
        .equals("products.0.name", "Alpha 60");

    Ok(())
}

#[laravel::test]
async fn words_match_in_any_form(app: Application) -> laravel::Result<()> {
    catalog().await?;

    // "switch" finds "switches", and case doesn't matter.
    app.get("/products?q=SWITCH")
        .await
        .assert_inertia()
        .has_count("products", 2);
    app.get("/products?q=silently")
        .await
        .assert_inertia()
        .has_count("products", 1)
        .equals("products.0.name", "Split 42");

    Ok(())
}

#[laravel::test]
async fn every_word_has_to_match(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/products?q=silent+split")
        .await
        .assert_inertia()
        .has_count("products", 1)
        .equals("products.0.name", "Split 42");
    app.get("/products?q=silent+wireless")
        .await
        .assert_inertia()
        .has_count("products", 0);

    Ok(())
}

#[laravel::test]
async fn hidden_products_are_never_found(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/products?q=prototype")
        .await
        .assert_inertia()
        .has_count("products", 0)
        .equals("q", "prototype");

    Ok(())
}

#[laravel::test]
async fn a_blank_search_shows_the_whole_shop(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/products?q=+++")
        .await
        .assert_inertia()
        .has_count("products", 2)
        .equals("q", "");

    Ok(())
}
