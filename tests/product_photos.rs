use app::models::{Product, ProductPhoto, User};
use laravel::http::client::Attachment;
use laravel::model::create;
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

async fn paths(product: &Product) -> laravel::Result<Vec<String>> {
    Ok(product.photos().await?.into_iter().map(|photo| photo.path).collect())
}

/// Corne V4 with photos named `names`, in that order.
async fn corne_with_photos(app: &Application, admin: &User, names: &[&str]) -> laravel::Result<Product> {
    let mut request = app.post("/admin/products").acting_as(admin).form(FIELDS);
    for name in names {
        request = request.attach("photos[]", Attachment::fake_image(*name, 800, 600));
    }
    request.await.assert_redirect_to("/admin/products");
    corne().await
}

#[laravel::test]
async fn a_new_product_can_have_several_photos(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    let product = corne_with_photos(&app, &admin, &["front.png", "side.png", "back.png"]).await?;

    let paths = paths(&product).await?;
    assert_eq!(paths.len(), 3);
    for path in &paths {
        assert!(path.starts_with("products/"));
        disk.assert_exists(path).await;
    }

    app.get("/products/corne-v4")
        .await
        .assert_inertia()
        .has_count("photos", 3)
        // The first one uploaded is the main photo.
        .satisfies("product.photo_url", |url: String| url.ends_with(&paths[0]))
        .satisfies("photos.0.url", |url: String| url.ends_with(&paths[0]));

    Ok(())
}

#[laravel::test]
async fn a_product_can_have_no_photos(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    corne_with_photos(&app, &admin, &[]).await?;

    app.get("/products/corne-v4")
        .await
        .assert_inertia()
        .has_count("photos", 0)
        .equals("product.photo_url", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn photos_must_be_images(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(FIELDS)
        .attach("photos[]", Attachment::fake("notes.pdf", 10))
        .await
        .assert_invalid(&["photos"]);

    assert_eq!(Product::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_more_photos_later(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let product = corne_with_photos(&app, &admin, &["front.png"]).await?;
    let first = paths(&product).await?.remove(0);

    app.post("/admin/products/corne-v4/photos")
        .acting_as(&admin)
        .from("/admin/products/corne-v4/edit")
        .attach("photos[]", Attachment::fake_image("side.png", 800, 600))
        .attach("photos[]", Attachment::fake_image("back.png", 800, 600))
        .await
        .assert_redirect_back_without_errors();

    let paths = paths(&product).await?;
    assert_eq!(paths.len(), 3);
    assert_eq!(paths[0], first, "new photos go after the main one");
    disk.assert_exists(&paths[2]).await;

    Ok(())
}

#[laravel::test]
async fn a_product_has_at_most_ten_photos(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let names: Vec<String> = (0..9).map(|n| format!("{n}.png")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let product = corne_with_photos(&app, &admin, &names).await?;

    app.post("/admin/products/corne-v4/photos")
        .acting_as(&admin)
        .from("/admin/products/corne-v4/edit")
        .attach("photos[]", Attachment::fake_image("a.png", 800, 600))
        .attach("photos[]", Attachment::fake_image("b.png", 800, 600))
        .await
        .assert_redirect_back_with_errors(&["photos"]);

    assert_eq!(paths(&product).await?.len(), 9);

    Ok(())
}

#[laravel::test]
async fn admins_can_reorder_and_pick_the_main_photo(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let product = corne_with_photos(&app, &admin, &["a.png", "b.png", "c.png"]).await?;
    let ids: Vec<i64> = product.photos().await?.iter().map(|photo| photo.id).collect();

    app.put("/admin/products/corne-v4/photos")
        .acting_as(&admin)
        .from("/admin/products/corne-v4/edit")
        .json(json!({ "ids": [ids[2], ids[0], ids[1]] }))
        .await
        .assert_redirect_back();

    let reordered: Vec<i64> = product.photos().await?.iter().map(|photo| photo.id).collect();
    assert_eq!(reordered, [ids[2], ids[0], ids[1]]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_photo_removes_its_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let product = corne_with_photos(&app, &admin, &["a.png", "b.png"]).await?;
    let photos = product.photos().await?;
    let main = &photos[0];

    app.delete(format!("/admin/products/corne-v4/photos/{}", main.id))
        .acting_as(&admin)
        .from("/admin/products/corne-v4/edit")
        .await
        .assert_redirect_back();

    disk.assert_missing(&main.path).await;
    let left = product.photos().await?;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].id, photos[1].id);
    assert_eq!(left[0].position, 0, "the next photo becomes the main one");

    Ok(())
}

#[laravel::test]
async fn a_photo_of_another_product_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    corne_with_photos(&app, &admin, &[]).await?;
    let other = Product::factory().create().await?;
    let photo = create!(ProductPhoto {
        product_id: other.id,
        path: "products/other.png",
    })
    .await?;

    app.delete(format!("/admin/products/corne-v4/photos/{}", photo.id))
        .acting_as(&admin)
        .await
        .assert_not_found();

    assert!(ProductPhoto::find(photo.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn saving_the_details_keeps_the_photos(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let product = corne_with_photos(&app, &admin, &["a.png"]).await?;

    app.put("/admin/products/corne-v4")
        .acting_as(&admin)
        .form(FIELDS)
        .await
        .assert_redirect_to("/admin/products");

    assert_eq!(paths(&product).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn deleting_a_product_deletes_its_photos(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let product = corne_with_photos(&app, &admin, &["a.png", "b.png"]).await?;
    let paths = paths(&product).await?;

    app.delete("/admin/products/corne-v4")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");

    for path in &paths {
        disk.assert_missing(path).await;
    }
    assert_eq!(ProductPhoto::query().count().await?, 0);

    Ok(())
}
