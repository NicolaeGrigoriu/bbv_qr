use laravel::model::create;
use laravel::testing::prelude::*;

use app::accounts::User;
use app::qr_codes::QrCode;

#[laravel::test]
async fn the_profile_lists_only_the_users_own_qr_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let older = create!(QrCode::factory() { user: &user, url: "https://older.example" }).await?;
    let newer = create!(QrCode::factory() { user: &user, url: "https://newer.example" }).await?;
    create!(QrCode::factory() { url: "https://someone-else.example" }).await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("QrCodes/Profile")
        .has_count("qrCodes", 2)
        .equals("qrCodes.0.id", newer.id)
        .equals("qrCodes.1.id", older.id)
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password");

    Ok(())
}

#[laravel::test]
async fn the_create_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/qr-codes/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("QrCodes/Create");

    Ok(())
}

#[laravel::test]
async fn users_create_a_qr_code_from_a_url(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/qr-codes")
        .acting_as(&user)
        .form([("url", "https://laravel.com/rust"), ("label", "Docs")])
        .await
        .assert_redirect_to("/profile");

    app.assert_database_has(
        "qr_codes",
        json!({ "user_id": user.id, "url": "https://laravel.com/rust", "label": "Docs" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_label_is_optional(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/qr-codes")
        .acting_as(&user)
        .form([("url", "https://example.com"), ("label", "")])
        .await
        .assert_redirect_to("/profile");

    app.assert_database_has("qr_codes", json!({ "user_id": user.id, "label": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn only_web_urls_are_accepted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for url in ["", "not a url", "javascript:alert(1)", "ftp://example.com/file"] {
        app.post("/qr-codes")
            .acting_as(&user)
            .from("/qr-codes/create")
            .form([("url", url)])
            .await
            .assert_redirect_back_with_errors(&["url"]);
    }

    let too_long = format!("https://example.com/{}", "a".repeat(2048));
    app.post("/qr-codes")
        .acting_as(&user)
        .form([("url", too_long.as_str())])
        .await
        .assert_invalid(&["url"]);

    app.post("/qr-codes")
        .acting_as(&user)
        .form([("url", "https://example.com"), ("label", &"x".repeat(101))])
        .await
        .assert_invalid(&["label"]);

    app.assert_database_empty("qr_codes").await;

    Ok(())
}

#[laravel::test]
async fn the_image_encodes_the_url(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let qr_code = create!(QrCode::factory() { user: &user, url: "https://example.com/menu?table=7" }).await?;

    let response = app
        .get(format!("/qr-codes/{}/image", qr_code.id))
        .acting_as(&user)
        .await;

    response.assert_ok().assert_header("content-type", "image/png");
    assert_eq!(decode(response.bytes()), "https://example.com/menu?table=7");

    Ok(())
}

#[laravel::test]
async fn the_qr_code_downloads_as_a_png(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let qr_code =
        create!(QrCode::factory() { user: &user, url: "https://example.com", label: "Spring Flyer!" }).await?;

    let response = app
        .get(format!("/qr-codes/{}/download", qr_code.id))
        .acting_as(&user)
        .await;

    response.assert_ok().assert_download("spring-flyer.png");
    assert_eq!(decode(response.bytes()), "https://example.com");

    Ok(())
}

#[laravel::test]
async fn users_delete_their_qr_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let qr_code = create!(QrCode::factory() { user: &user }).await?;

    app.delete(format!("/qr-codes/{}", qr_code.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/profile");

    app.assert_model_missing(&qr_code).await;

    Ok(())
}

#[laravel::test]
async fn other_users_qr_codes_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let qr_code = QrCode::factory().create().await?;

    app.get(format!("/qr-codes/{}/image", qr_code.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get(format!("/qr-codes/{}/download", qr_code.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.delete(format!("/qr-codes/{}", qr_code.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_model_exists(&qr_code).await;

    Ok(())
}

fn decode(png: &[u8]) -> String {
    let image = image::load_from_memory(png).expect("a PNG image").into_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(image);
    let grids = prepared.detect_grids();

    assert_eq!(grids.len(), 1, "expected exactly one QR code");

    grids[0].decode().expect("a readable QR code").1
}

#[laravel::test]
async fn new_qr_codes_are_private_unless_marked_public(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/qr-codes")
        .acting_as(&user)
        .json(json!({ "url": "https://private.example" }))
        .await
        .assert_redirect_to("/profile");
    app.post("/qr-codes")
        .acting_as(&user)
        .json(json!({ "url": "https://public.example", "is_public": true }))
        .await
        .assert_redirect_to("/profile");

    app.assert_database_has(
        "qr_codes",
        json!({ "url": "https://private.example", "is_public": false }),
    )
    .await;
    app.assert_database_has(
        "qr_codes",
        json!({ "url": "https://public.example", "is_public": true }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_profile_shows_each_codes_visibility(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(QrCode::factory() { user: &user, is_public: true }).await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("qrCodes.0.is_public", true);

    Ok(())
}

#[laravel::test]
async fn owners_toggle_visibility(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let qr_code = create!(QrCode::factory() { user: &user }).await?;
    let path = format!("/qr-codes/{}/visibility", qr_code.id);

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "is_public": true }))
        .await
        .assert_redirect_to("/profile");
    app.assert_database_has("qr_codes", json!({ "id": qr_code.id, "is_public": true }))
        .await;

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "is_public": false }))
        .await
        .assert_redirect_to("/profile");
    app.assert_database_has("qr_codes", json!({ "id": qr_code.id, "is_public": false }))
        .await;

    Ok(())
}

#[laravel::test]
async fn only_the_owner_can_toggle_visibility(app: Application) -> laravel::Result<()> {
    let stranger = User::factory().create().await?;
    let qr_code = QrCode::factory().create().await?;
    let path = format!("/qr-codes/{}/visibility", qr_code.id);

    app.put(&path)
        .acting_as(&stranger)
        .json(json!({ "is_public": true }))
        .await
        .assert_not_found();
    app.put(&path)
        .form([("is_public", "true")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_has("qr_codes", json!({ "id": qr_code.id, "is_public": false }))
        .await;

    Ok(())
}

#[laravel::test]
async fn guests_see_public_images_only(app: Application) -> laravel::Result<()> {
    let public = create!(QrCode::factory() { url: "https://public.example/menu", is_public: true }).await?;
    let private = QrCode::factory().create().await?;

    let response = app.get(format!("/qr-codes/{}/image", public.id)).await;
    response
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header_contains("cache-control", "public");
    assert_eq!(decode(response.bytes()), "https://public.example/menu");

    app.get(format!("/qr-codes/{}/image", private.id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn downloads_stay_owner_only_even_when_public(app: Application) -> laravel::Result<()> {
    let stranger = User::factory().create().await?;
    let qr_code = create!(QrCode::factory() { is_public: true }).await?;
    let path = format!("/qr-codes/{}/download", qr_code.id);

    app.get(&path).await.assert_redirect_to("/login");
    app.get(&path).acting_as(&stranger).await.assert_not_found();

    Ok(())
}
