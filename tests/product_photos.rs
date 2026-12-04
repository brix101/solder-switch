use app::models::{Product, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

const FIELDS: [(&str, &str); 6] = [
    ("name", "Corne V4"),
    ("slug", "corne-v4"),
    ("description", "A 42-key split."),
    ("price", "17900"),
    ("stock", "4"),
    ("published", "on"),
];

async fn corne() -> laravel::Result<Product> {
    Ok(Product::query()
        .filter(Product::slug.eq("corne-v4"))
        .first()
        .await?
        .expect("the product was created"))
}

#[laravel::test]
async fn a_new_product_can_have_a_photo(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photo", Attachment::fake_image("corne.png", 800, 600))
        .await
        .assert_redirect_to("/admin/products");

    let path = corne().await?.photo_path.expect("a photo path was saved");
    assert!(path.starts_with("products/"));
    disk.assert_exists(&path).await;

    app.get("/products/corne-v4")
        .await
        .assert_inertia()
        .satisfies("product.photo_url", |url: String| url.ends_with(&path));

    Ok(())
}

#[laravel::test]
async fn photos_must_be_images(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photo", Attachment::fake("notes.pdf", 10))
        .await
        .assert_invalid(&["photo"]);

    Ok(())
}

#[laravel::test]
async fn a_new_photo_replaces_and_deletes_the_old_one(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photo", Attachment::fake_image("old.png", 800, 600))
        .await;
    let old = corne().await?.photo_path.expect("first photo");

    app.put("/admin/products/corne-v4")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photo", Attachment::fake_image("new.png", 800, 600))
        .await
        .assert_redirect_to("/admin/products");
    let new = corne().await?.photo_path.expect("second photo");

    assert_ne!(old, new);
    disk.assert_exists(&new).await;
    disk.assert_missing(&old).await;

    Ok(())
}

#[laravel::test]
async fn saving_without_a_new_photo_keeps_the_old_one(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photo", Attachment::fake_image("corne.png", 800, 600))
        .await;
    let path = corne().await?.photo_path.expect("photo");

    app.put("/admin/products/corne-v4")
        .acting_as(&admin)
        .form(FIELDS)
        .await
        .assert_redirect_to("/admin/products");

    assert_eq!(corne().await?.photo_path.as_deref(), Some(path.as_str()));
    disk.assert_exists(&path).await;

    Ok(())
}

#[laravel::test]
async fn a_photo_can_be_removed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photo", Attachment::fake_image("corne.png", 800, 600))
        .await;
    let path = corne().await?.photo_path.expect("photo");

    let mut fields = FIELDS.to_vec();
    fields.push(("remove_photo", "on"));

    app.put("/admin/products/corne-v4")
        .acting_as(&admin)
        .form(fields)
        .await
        .assert_redirect_to("/admin/products");

    assert_eq!(corne().await?.photo_path, None);
    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_product_deletes_its_photo(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photo", Attachment::fake_image("corne.png", 800, 600))
        .await;
    let path = corne().await?.photo_path.expect("photo");

    app.delete("/admin/products/corne-v4")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");

    disk.assert_missing(&path).await;

    Ok(())
}
