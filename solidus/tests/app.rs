//! Storefront end-to-end tests through Application::call with real views.

use iron::prelude::*;
use iron::session::SessionStore;
use serde_json::json;
use storefront::models::{
    Address, Adjustment, LineItem, Order, OrderState, Payment, Product, ProductTaxon, Promotion,
    Shipment, Taxon, User, Variant,
};

async fn app() -> Application {
    let app = storefront::build_in_memory(Environment::Test).unwrap();
    storefront::prepare(&app).await.unwrap();
    app
}

fn cookie_name(app: &Application) -> String {
    SessionStore::from_config(app.config())
        .cookie_name()
        .to_string()
}

fn token(html: &str) -> String {
    let marker = "name=\"authenticity_token\"";
    let start = html.find(marker).expect("page has a csrf token") + marker.len();
    let rest = &html[start..];
    let value = rest.find("value=\"").expect("token has a value") + 7;
    let rest = &rest[value..];
    let end = rest.find('"').expect("token value ends");
    rest[..end].to_string()
}

fn url_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "+".to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

async fn get_page(app: &Application, cookie: &str, path: &str) -> Response {
    let name = cookie_name(app);
    app.call(Request::get(path).header("cookie", format!("{name}={cookie}")))
        .await
}

async fn submit(app: &Application, cookie: &str, csrf: &str, path: &str, body: &str) -> Response {
    let name = cookie_name(app);
    app.call(
        Request::post(path)
            .header("cookie", format!("{name}={cookie}"))
            .form(format!("authenticity_token={csrf}&{body}")),
    )
    .await
}

async fn guest_start(app: &Application) -> (String, String) {
    let name = cookie_name(app);
    let page = app.call(Request::get("/sessions/new")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    let cookie = page
        .cookie(&name)
        .expect("guest session cookie")
        .to_string();
    (cookie, csrf)
}

async fn sign_up(
    app: &Application,
    existing_cookie: Option<&str>,
    email: &str,
    first_name: &str,
    last_name: &str,
    password: &str,
) -> (String, String, i64) {
    let name = cookie_name(app);
    let request = match existing_cookie {
        Some(cookie) => Request::get("/signup").header("cookie", format!("{name}={cookie}")),
        None => Request::get("/signup"),
    };
    let page = app.call(request).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    let cookie = page
        .cookie(&name)
        .or_else(|| existing_cookie.map(str::to_string))
        .expect("signup cookie");
    let body = format!(
        "authenticity_token={csrf}&user[email]={}&user[first_name]={}&user[last_name]={}&user[password]={}&user[password_confirmation]={}",
        url_encode(email),
        url_encode(first_name),
        url_encode(last_name),
        url_encode(password),
        url_encode(password),
    );
    let response = app
        .call(
            Request::post("/signup")
                .header("cookie", format!("{name}={cookie}"))
                .form(body),
        )
        .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "signup failed: {}",
        response.body_string()
    );
    let cookie = response.cookie(&name).unwrap_or(cookie).to_string();
    let page = get_page(app, &cookie, "/").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    let user = User::query(app.database())
        .where_eq("email", email)
        .first()
        .await
        .unwrap()
        .expect("signup saved the user");
    (cookie, csrf, user.id.unwrap())
}

async fn sign_in(
    app: &Application,
    existing_cookie: Option<&str>,
    email: &str,
    password: &str,
) -> (String, String) {
    let name = cookie_name(app);
    let request = match existing_cookie {
        Some(cookie) => Request::get("/sessions/new").header("cookie", format!("{name}={cookie}")),
        None => Request::get("/sessions/new"),
    };
    let page = app.call(request).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    let cookie = page
        .cookie(&name)
        .or_else(|| existing_cookie.map(str::to_string))
        .expect("login cookie");
    let response = app
        .call(
            Request::post("/sessions")
                .header("cookie", format!("{name}={cookie}"))
                .form(format!(
                    "authenticity_token={csrf}&session[email]={}&session[password]={}",
                    url_encode(email),
                    url_encode(password)
                )),
        )
        .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "sign in failed: {}",
        response.body_string()
    );
    let cookie = response.cookie(&name).unwrap_or(cookie).to_string();
    let page = get_page(app, &cookie, "/").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let csrf = token(&page.body_string());
    (cookie, csrf)
}

async fn add_to_cart(
    app: &Application,
    cookie: &str,
    csrf: &str,
    variant_id: i64,
    quantity: i64,
) -> Response {
    submit(
        app,
        cookie,
        csrf,
        "/cart/add",
        &format!("variant_id={variant_id}&quantity={quantity}"),
    )
    .await
}

async fn product_id(app: &Application, slug: &str) -> i64 {
    Product::query(app.database())
        .where_eq("slug", slug)
        .first()
        .await
        .unwrap()
        .expect("seeded product")
        .id
        .unwrap()
}

async fn variant_id(app: &Application, sku: &str) -> i64 {
    Variant::query(app.database())
        .where_eq("sku", sku)
        .first()
        .await
        .unwrap()
        .expect("seeded variant")
        .id
        .unwrap()
}

async fn taxon_id(app: &Application, permalink: &str) -> i64 {
    Taxon::query(app.database())
        .where_eq("permalink", permalink)
        .first()
        .await
        .unwrap()
        .expect("seeded taxon")
        .id
        .unwrap()
}

fn address_body(email: &str, first: &str, last: &str, country: &str) -> String {
    format!(
        "email={}&address[first_name]={}&address[last_name]={}&address[address1]={}&address[address2]={}&address[city]={}&address[state]={}&address[zipcode]={}&address[country]={}&address[phone]={}",
        url_encode(email),
        url_encode(first),
        url_encode(last),
        url_encode("1 Main Street"),
        url_encode("Apt 2"),
        url_encode("Springfield"),
        url_encode("IL"),
        url_encode("62704"),
        url_encode(country),
        url_encode("555-0100"),
    )
}

#[allow(clippy::too_many_arguments)]
async fn save_promotion(
    app: &Application,
    code: &str,
    kind: &str,
    value: i64,
    starts_at: Option<&str>,
    expires_at: Option<&str>,
    usage_limit: Option<i64>,
    used_count: i64,
) -> i64 {
    let mut promo = Promotion {
        code: code.into(),
        kind: kind.into(),
        value,
        starts_at: starts_at.map(str::to_string),
        expires_at: expires_at.map(str::to_string),
        usage_limit,
        used_count,
        ..Promotion::default()
    };
    promo.save(app.database()).await.unwrap();
    promo.id.unwrap()
}

#[tokio::test]
async fn catalog_taxons_search_paging_and_visibility() {
    let app = app().await;
    let db = app.database();
    assert_eq!(Product::count(db).await.unwrap(), 3);
    assert_eq!(Variant::count(db).await.unwrap(), 6);
    assert_eq!(Taxon::count(db).await.unwrap(), 2);
    assert_eq!(ProductTaxon::count(db).await.unwrap(), 3);

    let page = app.call(Request::get("/")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Shop the catalog"), "{body}");
    assert!(body.contains("Classic Cotton Tee"));
    assert!(body.contains("Canvas Tote Bag"));
    assert!(body.contains("Everyday Hoodie"));
    assert!(
        body.contains("$18.00"),
        "cards show the lowest variant price"
    );

    let page = app.call(Request::get("/products")).await;
    assert_eq!(page.status, Status::OK);
    assert!(page.body_string().contains("3 products"));

    let page = app.call(Request::get("/products/search?q=hoodie")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Everyday Hoodie"));
    assert!(!body.contains("Canvas Tote Bag"));
    assert!(body.contains("value=\"hoodie\""));

    let page = app.call(Request::get("/products/search?q=canvas")).await;
    assert!(page.body_string().contains("Canvas Tote Bag"));
    assert!(!page.body_string().contains("Classic Cotton Tee"));

    let page = app.call(Request::get("/products/search?q=zzzz")).await;
    assert_eq!(page.status, Status::OK);
    let body = page.body_string();
    assert!(body.contains("No products found"));
    assert!(body.contains("Clear search"));

    let page = app.call(Request::get("/products/search")).await;
    assert_eq!(page.status, Status::OK);
    assert!(page.body_string().contains("No products found"));

    let clothing = taxon_id(&app, "clothing").await;
    let accessories = taxon_id(&app, "accessories").await;
    let page = app.call(Request::get(format!("/taxons/{clothing}"))).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Clothing"));
    assert!(body.contains("Classic Cotton Tee"));
    assert!(body.contains("Everyday Hoodie"));
    assert!(!body.contains("Canvas Tote Bag"));
    let page = app
        .call(Request::get(format!("/taxons/{accessories}")))
        .await;
    assert!(page.body_string().contains("Canvas Tote Bag"));
    assert!(!page.body_string().contains("Everyday Hoodie"));
    let page = app.call(Request::get("/taxons/9999")).await;
    assert_eq!(page.status, Status::NOT_FOUND);

    let tee = product_id(&app, "classic-cotton-tee").await;
    let page = app.call(Request::get(format!("/products/{tee}"))).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Classic Cotton Tee"));
    assert!(body.contains("SKU TEE-S"));
    assert!(body.contains("SKU TEE-M"));
    assert!(body.contains("$25.00"));
    assert!(body.contains("left in stock"));
    assert!(body.contains("Add to cart"));
    assert!(body.contains("Size: S") || body.contains(">S<"), "{body}");
    let page = app.call(Request::get("/products/9999")).await;
    assert_eq!(page.status, Status::NOT_FOUND);

    // Tied timestamps: page 1 holds the newest 25 of 27 active products.
    let now = iron::time::now_rfc3339();
    for number in 1..=24 {
        let mut product = Product {
            name: format!("Paged Product {number:02}"),
            slug: format!("paged-product-{number:02}"),
            description: "A paged test product.".into(),
            status: "active".into(),
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Product::default()
        };
        product.save(db).await.unwrap();
        Variant {
            product_id: product.id.unwrap(),
            sku: format!("PAGED-{number:02}"),
            price_cents: 1000,
            currency: "USD".into(),
            track_inventory: true,
            stock_count: 5,
            is_master: true,
            created_at: now.clone(),
            updated_at: now.clone(),
            ..Variant::default()
        }
        .save(db)
        .await
        .unwrap();
    }
    let mut hidden = Product {
        name: "Hidden Draft".into(),
        slug: "hidden-draft".into(),
        description: "Not public.".into(),
        status: "draft".into(),
        created_at: now.clone(),
        updated_at: now.clone(),
        ..Product::default()
    };
    hidden.save(db).await.unwrap();
    let hidden_id = hidden.id.unwrap();

    let page = app.call(Request::get("/products")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("27 products"), "{body}");
    assert!(body.contains("Paged Product 24"));
    assert!(!body.contains("Canvas Tote Bag"));
    assert!(!body.contains("Hidden Draft"));
    assert!(body.contains("page=2"));

    let page = app.call(Request::get("/products?page=2")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Page 2 of 2"));
    assert!(body.contains("Canvas Tote Bag"));
    assert!(body.contains("Classic Cotton Tee"));
    assert!(!body.contains("Paged Product 01"));
    assert!(!body.contains("Hidden Draft"));

    // A draft is 404 in public, even when requested directly.
    let page = app
        .call(Request::get(format!("/products/{hidden_id}")))
        .await;
    assert_eq!(page.status, Status::NOT_FOUND);
    let page = app.call(Request::get("/products/search?q=hidden")).await;
    assert!(!page.body_string().contains("Hidden Draft"));
}

#[tokio::test]
async fn signup_signin_signout_validation_and_public_mounts() {
    let app = app().await;
    for path in [
        "/",
        "/products",
        "/products/search",
        "/sessions/new",
        "/signup",
        "/cart",
    ] {
        let page = app.call(Request::get(path)).await;
        assert_eq!(page.status, Status::OK, "{path}: {}", page.body_string());
        let body = page.body_string();
        assert!(body.contains("Solidus"), "{path} did not use the layout");
    }
    for path in [
        "/orders",
        "/admin/products",
        "/admin/orders",
        "/admin/stock",
    ] {
        let page = app.call(Request::get(path)).await;
        assert_eq!(page.status, Status::FOUND, "{path}");
        assert_eq!(page.location(), Some("/sessions/new"), "{path}");
    }
    let page = app.call(Request::get("/checkout")).await;
    assert_eq!(page.status, Status::FOUND);
    assert_eq!(page.location(), Some("/cart"));
    let page = app.call(Request::get("/orders/9999")).await;
    assert_eq!(page.status, Status::NOT_FOUND);

    let name = cookie_name(&app);
    let page = app.call(Request::get("/signup")).await;
    let csrf = token(&page.body_string());
    let cookie = page.cookie(&name).unwrap().to_string();
    let response = app
        .call(
            Request::post("/signup")
                .header("cookie", format!("{name}={cookie}"))
                .form(format!(
                    "authenticity_token={csrf}&user[email]=not-an-email&user[first_name]=&user[last_name]=&user[password]=short&user[password_confirmation]=different"
                )),
        )
        .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    let body = response.body_string();
    assert!(body.contains("is not a valid address"), "{body}");
    assert!(body.contains("first_name:"));
    assert!(body.contains("is too short"));

    let (admin_cookie, admin_csrf, admin_id) = sign_up(
        &app,
        None,
        "ada@example.com",
        "Ada",
        "Lovelace",
        "password123",
    )
    .await;
    let admin = User::find(app.database(), admin_id).await.unwrap();
    assert!(admin.admin);
    assert!(storefront::auth::verify_password(
        "password123",
        &admin.password_digest
    ));
    let page = get_page(&app, &admin_cookie, "/").await;
    assert!(page.body_string().contains("Admin"));
    assert!(page.body_string().contains("Ada"));

    // Duplicate email is rejected with 422.
    let (guest_cookie, guest_csrf) = guest_start(&app).await;
    let response = submit(
        &app,
        &guest_cookie,
        &guest_csrf,
        "/signup",
        "user[email]=ada%40example.com&user[first_name]=Ada&user[last_name]=Again&user[password]=password123&user[password_confirmation]=password123",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("has already been taken"));

    let (customer_cookie, _customer_csrf, customer_id) = sign_up(
        &app,
        None,
        "grace@example.com",
        "Grace",
        "Hopper",
        "password123",
    )
    .await;
    assert!(!User::find(app.database(), customer_id).await.unwrap().admin);

    let response = submit(
        &app,
        &customer_cookie,
        &_customer_csrf,
        "/sessions/sign_out",
        "_method=delete",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let page = get_page(&app, &customer_cookie, "/orders").await;
    assert_eq!(page.status, Status::FOUND);
    assert_eq!(page.location(), Some("/sessions/new"));

    let (fresh_cookie, fresh_csrf) = guest_start(&app).await;
    let response = submit(
        &app,
        &fresh_cookie,
        &fresh_csrf,
        "/sessions",
        "session[email]=grace%40example.com&session[password]=wrong-password",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("incorrect"));

    let (logged_in_cookie, logged_in_csrf) =
        sign_in(&app, None, "grace@example.com", "password123").await;
    let page = get_page(&app, &logged_in_cookie, "/").await;
    let body = page.body_string();
    assert!(body.contains("Grace"));
    assert!(!body.contains("Admin"));
    let _ = (admin_csrf, logged_in_csrf);
}

#[tokio::test]
async fn guest_cart_stock_updates_remove_and_adoption() {
    let app = app().await;
    let db = app.database();
    let (cookie, csrf) = guest_start(&app).await;
    let tee_s = variant_id(&app, "TEE-S").await;
    let tote_n = variant_id(&app, "TOTE-N").await;
    let tee_id = product_id(&app, "classic-cotton-tee").await;

    let response = add_to_cart(&app, &cookie, &csrf, tee_s, 2).await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(response.location(), Some("/cart"));
    let order = Order::query(db)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .expect("guest cart created");
    let order_id = order.id.unwrap();
    assert!(order.session_token.is_some());
    assert_eq!(order.user_id, None);
    let line = LineItem::query(db)
        .where_eq("order_id", order_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(line.quantity, 2);
    assert_eq!(line.price_cents, 2500);

    let page = get_page(&app, &cookie, "/cart").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Classic Cotton Tee"));
    assert!(body.contains("Added Classic Cotton Tee to your cart."));
    assert!(body.contains("SKU TEE-S"));
    assert!(body.contains("$50.00"));
    assert!(body.contains("Items (2)"));

    // Same variant merges quantity, then a second variant adds a line.
    let _ = add_to_cart(&app, &cookie, &csrf, tee_s, 1).await;
    let _ = add_to_cart(&app, &cookie, &csrf, tote_n, 1).await;
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.item_total_cents, 3 * 2500 + 1800);
    assert_eq!(order.total_cents, 9300);
    assert_eq!(
        LineItem::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        2
    );

    // Stock cap on add: 3 + 8 > 10.
    let response = add_to_cart(&app, &cookie, &csrf, tee_s, 8).await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(
        response.location(),
        Some(format!("/products/{tee_id}").as_str())
    );
    let page = get_page(&app, &cookie, &format!("/products/{tee_id}")).await;
    assert!(page
        .body_string()
        .contains("Only 10 left in stock for TEE-S."));
    let tee_line = LineItem::query(db)
        .where_eq("order_id", order_id)
        .where_eq("variant_id", tee_s)
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tee_line.quantity, 3);

    // Invalid variant and invalid quantity are refused cleanly.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/cart/add",
        "variant_id=abc&quantity=1",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(response.location(), Some("/products"));
    let (bad_cookie, bad_csrf) = guest_start(&app).await;
    let response = add_to_cart(&app, &bad_cookie, &bad_csrf, tee_s, 0).await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(response.location(), Some("/cart"));
    let page = get_page(&app, &bad_cookie, "/cart").await;
    assert!(page
        .body_string()
        .contains("Quantity must be a whole number of at least 1."));

    let tee_line_id = tee_line.id.unwrap();
    let tote_line = LineItem::query(db)
        .where_eq("order_id", order_id)
        .where_eq("variant_id", tote_n)
        .first()
        .await
        .unwrap()
        .unwrap();
    let tote_line_id = tote_line.id.unwrap();

    // Update quantity, reject zero and stock overflow, then remove a line.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        &format!("/cart/items/{tee_line_id}"),
        "quantity=4",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(LineItem::find(db, tee_line_id).await.unwrap().quantity, 4);
    assert_eq!(
        Order::find(db, order_id).await.unwrap().item_total_cents,
        11800
    );

    let response = submit(
        &app,
        &cookie,
        &csrf,
        &format!("/cart/items/{tee_line_id}"),
        "quantity=0",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(LineItem::find(db, tee_line_id).await.unwrap().quantity, 4);
    let page = get_page(&app, &cookie, "/cart").await;
    assert!(page
        .body_string()
        .contains("Quantity must be a whole number of at least 1."));

    let response = submit(
        &app,
        &cookie,
        &csrf,
        &format!("/cart/items/{tee_line_id}"),
        "quantity=99",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(LineItem::find(db, tee_line_id).await.unwrap().quantity, 4);
    let page = get_page(&app, &cookie, "/cart").await;
    assert!(page
        .body_string()
        .contains("Only 10 left in stock for TEE-S."));

    let response = submit(
        &app,
        &cookie,
        &csrf,
        &format!("/cart/items/{tote_line_id}/remove"),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(
        LineItem::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        Order::find(db, order_id).await.unwrap().item_total_cents,
        10000
    );

    // Another session cannot touch this line.
    let (other_cookie, other_csrf) = guest_start(&app).await;
    let response = submit(
        &app,
        &other_cookie,
        &other_csrf,
        &format!("/cart/items/{tee_line_id}"),
        "quantity=1",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(LineItem::find(db, tee_line_id).await.unwrap().quantity, 4);

    // Signing up with a guest session adopts the cart.
    let (buyer_cookie, buyer_csrf, buyer_id) = sign_up(
        &app,
        Some(&cookie),
        "buyer@example.com",
        "Buyer",
        "One",
        "password123",
    )
    .await;
    let adopted = Order::find(db, order_id).await.unwrap();
    assert_eq!(adopted.user_id, Some(buyer_id));
    assert_eq!(adopted.session_token, None);
    assert_eq!(adopted.item_total_cents, 10000);

    let response = add_to_cart(&app, &buyer_cookie, &buyer_csrf, tote_n, 1).await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(
        LineItem::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        2
    );

    // A new guest cart is merged into the signed-in user's cart on sign-in.
    let (guest_cookie, guest_csrf) = guest_start(&app).await;
    let _ = add_to_cart(&app, &guest_cookie, &guest_csrf, tee_s, 1).await;
    let guest_order = Order::query(db)
        .where_not("id", order_id)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .expect("second guest cart");
    let guest_order_id = guest_order.id.unwrap();
    assert_eq!(guest_order.user_id, None);
    let (_buyer_cookie2, _buyer_csrf2) = sign_in(
        &app,
        Some(&guest_cookie),
        "buyer@example.com",
        "password123",
    )
    .await;
    assert!(
        Order::find(db, guest_order_id).await.is_err(),
        "guest cart was merged and removed"
    );
    let merged = Order::find(db, order_id).await.unwrap();
    assert_eq!(merged.user_id, Some(buyer_id));
    assert_eq!(merged.session_token, None);
    let tee_after = LineItem::query(db)
        .where_eq("order_id", order_id)
        .where_eq("variant_id", tee_s)
        .first()
        .await
        .unwrap()
        .unwrap();
    let tote_after = LineItem::query(db)
        .where_eq("order_id", order_id)
        .where_eq("variant_id", tote_n)
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tee_after.quantity, 5);
    assert_eq!(tote_after.quantity, 1);
    assert_eq!(merged.item_total_cents, 5 * 2500 + 1800);

    // A guest who is already mid-checkout keeps that order when signing in.
    let standard_id = storefront::models::ShippingMethod::query(db)
        .where_eq("code", "standard")
        .first()
        .await
        .unwrap()
        .unwrap()
        .id
        .unwrap();
    let (mid_cookie, mid_csrf) = guest_start(&app).await;
    let _ = add_to_cart(&app, &mid_cookie, &mid_csrf, tee_s, 1).await;
    let mid_order = Order::query(db)
        .where_eq("state", "cart")
        .where_not("id", order_id)
        .order_desc("id")
        .first()
        .await
        .unwrap()
        .unwrap();
    let mid_order_id = mid_order.id.unwrap();
    let response = submit(
        &app,
        &mid_cookie,
        &mid_csrf,
        "/checkout/address",
        &address_body("guest@example.com", "Guest", "Shopper", "US"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let response = submit(
        &app,
        &mid_cookie,
        &mid_csrf,
        "/checkout/delivery",
        &format!("shipping_method_id={standard_id}"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let (buyer_cookie3, _buyer_csrf3) =
        sign_in(&app, Some(&mid_cookie), "buyer@example.com", "password123").await;
    let adopted_mid = Order::find(db, mid_order_id).await.unwrap();
    assert_eq!(adopted_mid.user_id, Some(buyer_id));
    assert_eq!(adopted_mid.state, "delivery");
    assert_eq!(adopted_mid.session_token, None);
    let page = get_page(&app, &buyer_cookie3, "/checkout").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(
        body.contains("Payment") || body.contains("payment"),
        "{body}"
    );
    let page = get_page(&app, &buyer_cookie3, "/orders").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let orders_body = page.body_string();
    assert!(
        !orders_body.contains(&merged.number),
        "an open cart is not listed as an order: {orders_body}"
    );
    assert!(
        orders_body.contains(&adopted_mid.number),
        "the in-checkout order is listed with its state: {orders_body}"
    );

    // Sign-up mid-checkout also adopts the order in its current step.
    let (up_cookie, up_csrf) = guest_start(&app).await;
    let _ = add_to_cart(&app, &up_cookie, &up_csrf, tote_n, 1).await;
    let response = submit(
        &app,
        &up_cookie,
        &up_csrf,
        "/checkout/address",
        &address_body("new@example.com", "New", "Shopper", "CA"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let (new_cookie, _new_csrf, new_id) = sign_up(
        &app,
        Some(&up_cookie),
        "new@example.com",
        "New",
        "Shopper",
        "password123",
    )
    .await;
    let up_order = Order::query(db)
        .where_eq("state", "address")
        .order_desc("id")
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(up_order.user_id, Some(new_id));
    assert_eq!(up_order.session_token, None);
    let page = get_page(&app, &new_cookie, "/checkout").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("Standard shipping"));
}

#[tokio::test]
async fn promotions_apply_validate_replace_and_remove() {
    let app = app().await;
    let db = app.database();
    let (cookie, csrf) = guest_start(&app).await;
    let tee_s = variant_id(&app, "TEE-S").await;
    let tote_n = variant_id(&app, "TOTE-N").await;

    // Empty cart refuses a code without creating an adjustment.
    let response = submit(&app, &cookie, &csrf, "/cart/promo", "code=WELCOME10").await;
    assert_eq!(response.status, Status::FOUND);
    let page = get_page(&app, &cookie, "/cart").await;
    assert!(page
        .body_string()
        .contains("Add an item to your cart before applying a promotion."));
    assert_eq!(Adjustment::count(db).await.unwrap(), 0);

    let _ = add_to_cart(&app, &cookie, &csrf, tee_s, 2).await;
    let order = Order::query(db)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .unwrap();
    let order_id = order.id.unwrap();
    assert_eq!(order.item_total_cents, 5000);

    // Seeded percent promotion, case-insensitive code.
    let response = submit(&app, &cookie, &csrf, "/cart/promo", "code=welcome10").await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Adjustment::count(db).await.unwrap(), 1);
    let adjusted = Order::find(db, order_id).await.unwrap();
    assert_eq!(adjusted.promo_total_cents, 500);
    assert_eq!(adjusted.total_cents, 4500);
    let page = get_page(&app, &cookie, "/cart").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Promotion applied."));
    assert!(body.contains("WELCOME10"));
    assert!(body.contains("-$5.00"));
    assert!(body.contains("$45.00"));
    assert!(body.contains("Remove promotion"));

    // A second code is refused until the first is removed.
    let _ = save_promotion(&app, "FIVEOFF", "amount", 500, None, None, None, 0).await;
    let response = submit(&app, &cookie, &csrf, "/cart/promo", "code=FIVEOFF").await;
    assert_eq!(response.status, Status::FOUND);
    let page = get_page(&app, &cookie, "/cart").await;
    assert!(page.body_string().contains("already has a promotion"));
    assert_eq!(Adjustment::count(db).await.unwrap(), 1);

    let response = submit(&app, &cookie, &csrf, "/cart/promo_remove", "").await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Adjustment::count(db).await.unwrap(), 0);
    assert_eq!(Order::find(db, order_id).await.unwrap().total_cents, 5000);
    let page = get_page(&app, &cookie, "/cart").await;
    assert!(page.body_string().contains("Promotion removed."));
    assert!(!page.body_string().contains("Remove promotion"));

    // Fixed amount code.
    let response = submit(&app, &cookie, &csrf, "/cart/promo", "code=FIVEOFF").await;
    assert_eq!(response.status, Status::FOUND);
    let adjusted = Order::find(db, order_id).await.unwrap();
    assert_eq!(adjusted.promo_total_cents, 500);
    assert_eq!(adjusted.total_cents, 4500);
    let _ = submit(&app, &cookie, &csrf, "/cart/promo_remove", "").await;

    // Unknown, future, expired and used-up codes are refused with flash alerts.
    let _ = save_promotion(
        &app,
        "FUTURE",
        "percent",
        20,
        Some("2099-01-01T00:00:00Z"),
        None,
        None,
        0,
    )
    .await;
    let _ = save_promotion(
        &app,
        "EXPIRED",
        "percent",
        20,
        None,
        Some("2020-01-01T00:00:00Z"),
        None,
        0,
    )
    .await;
    let _ = save_promotion(&app, "USEDUP", "percent", 20, None, None, Some(1), 1).await;
    for (code, expected) in [
        ("NOPE", "not valid"),
        ("FUTURE", "not started"),
        ("EXPIRED", "expired"),
        ("USEDUP", "usage limit"),
    ] {
        let response = submit(&app, &cookie, &csrf, "/cart/promo", &format!("code={code}")).await;
        assert_eq!(response.status, Status::FOUND);
        let page = get_page(&app, &cookie, "/cart").await;
        let body = page.body_string();
        assert!(body.contains(expected), "{code}: {body}");
        assert_eq!(
            Adjustment::count(db).await.unwrap(),
            0,
            "{code} was not saved"
        );
    }

    // A fixed discount is capped to the item total, never negative.
    let _ = save_promotion(&app, "BIG", "amount", 999999, None, None, None, 0).await;
    let response = submit(&app, &cookie, &csrf, "/cart/promo", "code=BIG").await;
    assert_eq!(response.status, Status::FOUND);
    let adjusted = Order::find(db, order_id).await.unwrap();
    assert_eq!(adjusted.promo_total_cents, 5000);
    assert_eq!(adjusted.total_cents, 0);
    let _ = submit(&app, &cookie, &csrf, "/cart/promo_remove", "").await;
    assert_eq!(Order::find(db, order_id).await.unwrap().total_cents, 5000);

    // A percent discount follows later cart changes in both directions.
    let _ = add_to_cart(&app, &cookie, &csrf, tote_n, 1).await;
    let response = submit(&app, &cookie, &csrf, "/cart/promo", "code=WELCOME10").await;
    assert_eq!(response.status, Status::FOUND);
    let adjusted = Order::find(db, order_id).await.unwrap();
    assert_eq!(adjusted.item_total_cents, 6800);
    assert_eq!(adjusted.promo_total_cents, 680);
    assert_eq!(adjusted.total_cents, 6120);
    let adjustment = Adjustment::query(db)
        .where_eq("order_id", order_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(adjustment.amount_cents, 680);
    let page = get_page(&app, &cookie, "/cart").await;
    let body = page.body_string();
    assert!(body.contains("-$6.80"), "{body}");
    assert!(body.contains("$61.20"), "{body}");

    let tote_line = LineItem::query(db)
        .where_eq("order_id", order_id)
        .where_eq("variant_id", tote_n)
        .first()
        .await
        .unwrap()
        .unwrap();
    let response = submit(
        &app,
        &cookie,
        &csrf,
        &format!("/cart/items/{}/remove", tote_line.id.unwrap()),
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let adjusted = Order::find(db, order_id).await.unwrap();
    assert_eq!(adjusted.item_total_cents, 5000);
    assert_eq!(adjusted.promo_total_cents, 500);
    assert_eq!(adjusted.total_cents, 4500);
    let adjustment = Adjustment::query(db)
        .where_eq("order_id", order_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(adjustment.amount_cents, 500);
}

#[tokio::test]
async fn full_guest_checkout_complete_idempotent_and_limits() {
    let app = app().await;
    let db = app.database();
    let (cookie, csrf) = guest_start(&app).await;
    let tee_s = variant_id(&app, "TEE-S").await;
    let tote_n = variant_id(&app, "TOTE-N").await;
    let standard = storefront::models::ShippingMethod::query(db)
        .where_eq("code", "standard")
        .first()
        .await
        .unwrap()
        .unwrap();
    let standard_id = standard.id.unwrap();
    assert_eq!(standard.cost_cents, 500);

    let _ = add_to_cart(&app, &cookie, &csrf, tee_s, 2).await;
    let _ = add_to_cart(&app, &cookie, &csrf, tote_n, 1).await;
    let order = Order::query(db)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .unwrap();
    let order_id = order.id.unwrap();
    let _ = submit(&app, &cookie, &csrf, "/cart/promo", "code=WELCOME10").await;
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.item_total_cents, 6800);
    assert_eq!(order.promo_total_cents, 680);

    let page = get_page(&app, &cookie, "/checkout").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Shipping address"), "{body}");
    assert!(body.contains("Address"));
    assert!(body.contains("$68.00"));

    // Skipping delivery is refused and re-renders the address step.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/delivery",
        "shipping_method_id=1",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("cannot move to delivery"));
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "cart");

    // Address step: GB tax is 20% of the discounted item total.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/address",
        &address_body("guest@example.com", "Ada", "Lovelace", "GB"),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "address failed: {}",
        response.body_string()
    );
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "address");
    assert_eq!(order.email, "guest@example.com");
    assert_eq!(order.item_total_cents, 6800);
    assert_eq!(order.promo_total_cents, 680);
    assert_eq!(order.tax_total_cents, 1224, "20% of 6120");
    assert_eq!(order.total_cents, 7344);
    let addresses = Address::query(db)
        .where_eq("order_id", order_id)
        .all()
        .await
        .unwrap();
    assert_eq!(addresses.len(), 2);
    assert!(addresses.iter().any(|row| row.kind == "shipping"));
    assert!(addresses.iter().any(|row| row.kind == "billing"));

    let page = get_page(&app, &cookie, "/checkout").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Delivery method"));
    assert!(body.contains("$5.00"));
    assert!(body.contains("$12.00"));
    assert!(body.contains("Step 2 of 4"));
    assert!(body.contains("Standard shipping"));

    // Skipping payment is refused.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/payment",
        "payment[card_name]=Ada+Lovelace&payment[card_number]=4242424242424242",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("cannot move to payment"));
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "address");

    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/delivery",
        &format!("shipping_method_id={standard_id}"),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "delivery failed: {}",
        response.body_string()
    );
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "delivery");
    assert_eq!(order.ship_total_cents, 500);
    assert_eq!(order.total_cents, 6120 + 500 + 1224);
    let shipment = Shipment::query(db)
        .where_eq("order_id", order_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(shipment.cost_cents, 500);
    assert_eq!(shipment.shipping_method_id, standard_id);

    let page = get_page(&app, &cookie, "/checkout").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains("Step 3 of 4"));
    assert!(body.contains("Payment"));
    assert!(body.contains("$78.44"), "6120 + 500 + 1224 = 7844: {body}");

    // Bad card number is rejected by the fake gateway.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/payment",
        "payment[card_name]=Ada+Lovelace&payment[card_number]=1234",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("at least 12 digits"));
    assert_eq!(Payment::count(db).await.unwrap(), 0);
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "delivery");

    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/payment",
        "payment[card_name]=Ada+Lovelace&payment[card_number]=4242+4242+4242+4242",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "payment failed: {}",
        response.body_string()
    );
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "payment");
    let payments = Payment::query(db)
        .where_eq("order_id", order_id)
        .all()
        .await
        .unwrap();
    assert_eq!(payments.len(), 1);
    assert_eq!(payments[0].state, "authorized");
    assert_eq!(payments[0].amount_cents, 7844);
    assert_eq!(payments[0].last4, "4242");
    assert!(payments[0].transaction_id.is_some());

    let page = get_page(&app, &cookie, "/checkout").await;
    let body = page.body_string();
    assert!(body.contains("Review your order"), "{body}");
    assert!(body.contains("Continue to confirmation"));
    assert!(body.contains("Card ending 4242"));
    assert!(body.contains("$78.44"));

    let response = submit(&app, &cookie, &csrf, "/checkout/confirm", "").await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "confirm failed: {}",
        response.body_string()
    );
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "confirm");
    let page = get_page(&app, &cookie, "/checkout").await;
    let body = page.body_string();
    assert!(body.contains("Confirm and place order"), "{body}");
    assert!(body.contains("Place order"));
    assert!(body.contains("Step 4 of 4"));

    let promo = Promotion::query(db)
        .where_eq("code", "WELCOME10")
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(promo.used_count, 0);
    let response = submit(&app, &cookie, &csrf, "/checkout/complete", "").await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "complete failed: {}",
        response.body_string()
    );
    let order = Order::find(db, order_id).await.unwrap();
    let location = format!("/orders/{order_id}?number={}", order.number);
    assert_eq!(response.location(), Some(location.as_str()));
    assert_eq!(order.state, "complete");
    assert!(order.completed_at.is_some());
    assert_eq!(order.total_cents, 7844);
    assert_eq!(order.session_token, None);
    assert_eq!(
        Payment::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(Variant::find(db, tee_s).await.unwrap().stock_count, 8);
    assert_eq!(Variant::find(db, tote_n).await.unwrap().stock_count, 11);
    assert_eq!(
        Promotion::query(db)
            .where_eq("code", "WELCOME10")
            .first()
            .await
            .unwrap()
            .unwrap()
            .used_count,
        1
    );

    let page = get_page(&app, &cookie, &location).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains(&order.number));
    assert!(body.contains("Thank you"));
    assert!(body.contains("Complete"));
    assert!(body.contains("Classic Cotton Tee"));
    assert!(body.contains("Canvas Tote Bag"));
    assert!(body.contains("card ending 4242"));
    assert!(body.contains("$78.44"));
    assert!(body.contains("Springfield"));

    // Second complete POST is idempotent: no second stock drop, payment or use.
    let response = submit(&app, &cookie, &csrf, "/checkout/complete", "").await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(response.location(), Some(location.as_str()));
    assert_eq!(Variant::find(db, tee_s).await.unwrap().stock_count, 8);
    assert_eq!(Variant::find(db, tote_n).await.unwrap().stock_count, 11);
    assert_eq!(
        Payment::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        Promotion::query(db)
            .where_eq("code", "WELCOME10")
            .first()
            .await
            .unwrap()
            .unwrap()
            .used_count,
        1
    );

    // The guest cart is now empty.
    let page = get_page(&app, &cookie, "/cart").await;
    assert_eq!(page.status, Status::OK);
    assert!(page.body_string().contains("Your cart is empty"));

    // Guest confirmation works with the number query, but bare id is 403.
    let page = app.call(Request::get(&location)).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains(&order.number));
    let page = app.call(Request::get(format!("/orders/{order_id}"))).await;
    assert_eq!(page.status, Status::FORBIDDEN);
}

#[tokio::test]
async fn checkout_validation_recovery_and_guards() {
    let app = app().await;
    let db = app.database();
    let (cookie, csrf) = guest_start(&app).await;
    let tee_s = variant_id(&app, "TEE-S").await;
    let standard_id = storefront::models::ShippingMethod::query(db)
        .where_eq("code", "standard")
        .first()
        .await
        .unwrap()
        .unwrap()
        .id
        .unwrap();
    let _ = add_to_cart(&app, &cookie, &csrf, tee_s, 1).await;
    let order = Order::query(db)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .unwrap();
    let order_id = order.id.unwrap();

    // Missing required fields and bad country are 422 and stay in the cart.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/address",
        "email=&address[first_name]=&address[last_name]=Lovelace&address[address1]=1+Main&address[city]=London&address[zipcode]=SW1A&address[country]=USA&address[state]=&address[address2]=&address[phone]=",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    let body = response.body_string();
    assert!(body.contains("first_name:"), "{body}");
    assert!(body.contains("email:"), "{body}");
    assert!(body.contains("two-letter code"), "{body}");
    assert_eq!(Address::count(db).await.unwrap(), 0);
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "cart");

    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/address",
        &address_body("guest@example.com", "Ada", "Lovelace", "US"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "address");
    assert_eq!(order.tax_total_cents, 200, "8% of 2500");
    assert_eq!(order.total_cents, 2700);

    // Invalid shipping method is 422 and creates no shipment.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/delivery",
        "shipping_method_id=9999",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("shipping_method_id:"));
    assert_eq!(Shipment::count(db).await.unwrap(), 0);
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "address");

    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/delivery",
        &format!("shipping_method_id={standard_id}"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Order::find(db, order_id).await.unwrap().total_cents, 3200);

    // Empty payment fields are 422.
    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/payment",
        "payment[card_name]=&payment[card_number]=",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    let body = response.body_string();
    assert!(body.contains("card_name:"), "{body}");
    assert!(body.contains("card_number:"), "{body}");
    assert_eq!(Payment::count(db).await.unwrap(), 0);
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "delivery");

    let response = submit(
        &app,
        &cookie,
        &csrf,
        "/checkout/payment",
        "payment[card_name]=Ada+Lovelace&payment[card_number]=4111+1111+1111+1111",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "payment");
    let payment = Payment::query(db)
        .where_eq("order_id", order_id)
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(payment.amount_cents, 3200);
    assert_eq!(payment.last4, "1111");

    // Complete is allowed from Payment when an authorized payment exists
    // (recovery path), skips re-authorization and is idempotent.
    let response = submit(&app, &cookie, &csrf, "/checkout/complete", "").await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "recovery complete failed: {}",
        response.body_string()
    );
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "complete");
    assert_eq!(
        Payment::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(Variant::find(db, tee_s).await.unwrap().stock_count, 9);
    let location = format!("/orders/{order_id}?number={}", order.number);
    assert_eq!(response.location(), Some(location.as_str()));

    let response = submit(&app, &cookie, &csrf, "/checkout/complete", "").await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(response.location(), Some(location.as_str()));
    assert_eq!(
        Payment::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(Variant::find(db, tee_s).await.unwrap().stock_count, 9);

    // A canceled order cannot be completed.
    let (_cookie2, _csrf2) = guest_start(&app).await;
    let _ = add_to_cart(&app, &cookie, &csrf, tee_s, 1).await;
    let second = Order::query(db)
        .where_not("id", order_id)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .unwrap();
    let second_id = second.id.unwrap();
    let mut canceled = second;
    canceled.state = "canceled".into();
    canceled.save(db).await.unwrap();
    let response = submit(&app, &cookie, &csrf, "/checkout/complete", "").await;
    assert_eq!(response.status, Status::FOUND);
    // The session's last completed order is the safe idempotent redirect.
    assert_eq!(response.location(), Some(location.as_str()));
    assert_eq!(Order::find(db, second_id).await.unwrap().state, "canceled");
    assert_eq!(Variant::find(db, tee_s).await.unwrap().stock_count, 9);
}

#[tokio::test]
async fn signed_in_order_history_and_admin_management() {
    let app = app().await;
    let db = app.database();
    let (admin_cookie, admin_csrf, admin_id) = sign_up(
        &app,
        None,
        "ada@example.com",
        "Ada",
        "Lovelace",
        "password123",
    )
    .await;
    assert!(User::find(db, admin_id).await.unwrap().admin);
    let (customer_cookie, customer_csrf, customer_id) = sign_up(
        &app,
        None,
        "grace@example.com",
        "Grace",
        "Hopper",
        "password123",
    )
    .await;
    assert!(!User::find(db, customer_id).await.unwrap().admin);
    let (carol_cookie, _carol_csrf, _carol_id) = sign_up(
        &app,
        None,
        "carol@example.com",
        "Carol",
        "Shaw",
        "password123",
    )
    .await;

    // Admin pages mount for the first user.
    for path in [
        "/admin/products",
        "/admin/products/new",
        "/admin/stock",
        "/admin/orders",
    ] {
        let page = get_page(&app, &admin_cookie, path).await;
        assert_eq!(page.status, Status::OK, "{path}: {}", page.body_string());
        assert!(page.body_string().contains("Admin"), "{path}");
    }
    let page = get_page(&app, &admin_cookie, "/admin/orders").await;
    assert!(page.body_string().contains("No orders yet"));

    let clothing = taxon_id(&app, "clothing").await;
    let tee_m = variant_id(&app, "TEE-M").await;

    // Customer places a full signed-in order.
    let response = add_to_cart(&app, &customer_cookie, &customer_csrf, tee_m, 1).await;
    assert_eq!(response.status, Status::FOUND);
    let order = Order::query(db)
        .where_eq("user_id", customer_id)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .unwrap();
    let order_id = order.id.unwrap();
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/address",
        &address_body("grace@example.com", "Grace", "Hopper", "US"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let standard_id = storefront::models::ShippingMethod::query(db)
        .where_eq("code", "standard")
        .first()
        .await
        .unwrap()
        .unwrap()
        .id
        .unwrap();
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/delivery",
        &format!("shipping_method_id={standard_id}"),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/payment",
        "payment[card_name]=Grace+Hopper&payment[card_number]=4242424242424242",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/confirm",
        "",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/complete",
        "",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "complete failed: {}",
        response.body_string()
    );
    assert_eq!(
        response.location(),
        Some(format!("/orders/{order_id}").as_str())
    );
    let completed = Order::find(db, order_id).await.unwrap();
    assert_eq!(completed.state, "complete");
    assert_eq!(completed.user_id, Some(customer_id));
    assert_eq!(completed.item_total_cents, 2500);
    assert_eq!(completed.tax_total_cents, 200);
    assert_eq!(completed.ship_total_cents, 500);
    assert_eq!(completed.total_cents, 3200);
    assert_eq!(Variant::find(db, tee_m).await.unwrap().stock_count, 7);

    // Order history and ownership.
    let page = get_page(&app, &customer_cookie, "/orders").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains(&completed.number));
    assert!(body.contains("$32.00"));
    assert!(body.contains("Complete"));
    let page = get_page(&app, &customer_cookie, &format!("/orders/{order_id}")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("Grace"));
    let page = get_page(&app, &carol_cookie, &format!("/orders/{order_id}")).await;
    assert_eq!(page.status, Status::FORBIDDEN);
    let (guest_cookie, _guest_csrf) = guest_start(&app).await;
    let page = get_page(&app, &guest_cookie, &format!("/orders/{order_id}")).await;
    assert_eq!(page.status, Status::FORBIDDEN);
    let page = get_page(&app, &admin_cookie, &format!("/orders/{order_id}")).await;
    assert_eq!(page.status, Status::OK);

    // Non-admin users get 403 on every admin page and mutation.
    for path in [
        "/admin/products",
        "/admin/products/new",
        "/admin/stock",
        "/admin/orders",
    ] {
        let page = get_page(&app, &customer_cookie, path).await;
        assert_eq!(page.status, Status::FORBIDDEN, "{path}");
        assert!(page.body_string().contains("Not allowed"));
    }
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/admin/products",
        "product[name]=Nope&variant_sku=NOPE-1&variant_price=1.00",
    )
    .await;
    assert_eq!(response.status, Status::FORBIDDEN);
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        &format!("/admin/stock/{tee_m}"),
        "stock_count=1",
    )
    .await;
    assert_eq!(response.status, Status::FORBIDDEN);
    assert_eq!(Variant::find(db, tee_m).await.unwrap().stock_count, 7);

    // Admin product create with first variant and taxon.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        "/admin/products",
        &format!(
            "product[name]=Travel+Cap&product[slug]=&product[description]=A+packable+cap&product[status]=active&product[available_on]=&product[discontinue_on]=&taxon_id={clothing}&variant_sku=CAP-1&variant_price=12.50&variant_stock_count=3&variant_track_inventory=1"
        ),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "product create failed: {}",
        response.body_string()
    );
    assert_eq!(response.location(), Some("/admin/products"));
    let cap = Product::query(db)
        .where_eq("slug", "travel-cap")
        .first()
        .await
        .unwrap()
        .expect("product saved");
    let cap_id = cap.id.unwrap();
    let cap_variant = Variant::query(db)
        .where_eq("sku", "CAP-1")
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cap_variant.price_cents, 1250);
    assert_eq!(cap_variant.stock_count, 3);
    assert!(cap_variant.track_inventory);
    assert!(cap_variant.is_master);
    assert_eq!(
        ProductTaxon::query(db)
            .where_eq("product_id", cap_id)
            .count()
            .await
            .unwrap(),
        1
    );
    let page = get_page(&app, &admin_cookie, "/admin/products").await;
    assert!(page.body_string().contains("Travel Cap"));
    let page = get_page(
        &app,
        &admin_cookie,
        &format!("/admin/products/{cap_id}/edit"),
    )
    .await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("CAP-1"));

    // Validation failures keep the form and save no row.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        "/admin/products",
        "product[name]=Bad+Price&product[slug]=bad-price&product[status]=active&variant_sku=BAD-1&variant_price=1.234&variant_stock_count=1",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("decimal places"));
    assert!(Product::query(db)
        .where_eq("slug", "bad-price")
        .first()
        .await
        .unwrap()
        .is_none());
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        "/admin/products",
        "product[name]=Duplicate&product[slug]=travel-cap&product[status]=active&variant_sku=CAP-X&variant_price=1&variant_stock_count=1",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response.body_string().contains("slug:"));
    assert!(response.body_string().contains("has already been taken"));

    // Public view of the new product, then draft status hides it.
    let cap_product_id = cap_id;
    let page = app
        .call(Request::get(format!("/products/{cap_product_id}")))
        .await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("Travel Cap"));
    assert!(page.body_string().contains("CAP-1"));
    assert!(page.body_string().contains("$12.50"));
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/products/{cap_product_id}"),
        &format!(
            "_method=patch&product[name]=Travel+Cap&product[slug]=travel-cap&product[description]=A+packable+cap&product[status]=draft&product[available_on]=&product[discontinue_on]=&taxon_id={clothing}"
        ),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(
        Product::find(db, cap_product_id).await.unwrap().status,
        "draft"
    );
    let page = app
        .call(Request::get(format!("/products/{cap_product_id}")))
        .await;
    assert_eq!(page.status, Status::NOT_FOUND);
    let page = app.call(Request::get("/products/search?q=travel")).await;
    assert!(!page.body_string().contains("Travel Cap"));
    let page = get_page(&app, &admin_cookie, &format!("/products/{cap_product_id}")).await;
    assert_eq!(page.status, Status::OK, "admin can preview a draft");
    assert!(page.body_string().contains("draft"));
    // Back to active.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/products/{cap_product_id}"),
        &format!(
            "_method=patch&product[name]=Travel+Cap&product[slug]=travel-cap&product[description]=A+packable+cap&product[status]=active&product[available_on]=&product[discontinue_on]=&taxon_id={clothing}"
        ),
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(
        Product::find(db, cap_product_id).await.unwrap().status,
        "active"
    );

    // Admin variant create, update, stock update and delete.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        "/admin/variants",
        &format!(
            "variant[product_id]={cap_product_id}&variant[sku]=CAP-2&variant[price]=14.95&variant[stock_count]=4&variant[track_inventory]=1"
        ),
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "variant create failed: {}",
        response.body_string()
    );
    let cap_two = Variant::query(db)
        .where_eq("sku", "CAP-2")
        .first()
        .await
        .unwrap()
        .expect("variant created");
    let cap_two_id = cap_two.id.unwrap();
    assert_eq!(cap_two.price_cents, 1495);
    assert_eq!(cap_two.stock_count, 4);

    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/variants/{cap_two_id}"),
        "_method=patch&variant[sku]=CAP-2B&variant[price]=15.00&variant[stock_count]=6&variant[track_inventory]=1",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "variant update failed: {}",
        response.body_string()
    );
    let updated = Variant::find(db, cap_two_id).await.unwrap();
    assert_eq!(updated.sku, "CAP-2B");
    assert_eq!(updated.price_cents, 1500);
    assert_eq!(updated.stock_count, 6);

    let page = get_page(&app, &admin_cookie, "/admin/stock").await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    assert!(page.body_string().contains("CAP-2B"));
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/stock/{cap_two_id}"),
        "stock_count=9",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Variant::find(db, cap_two_id).await.unwrap().stock_count, 9);

    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/stock/{cap_two_id}"),
        "stock_count=-2",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Variant::find(db, cap_two_id).await.unwrap().stock_count, 9);
    let page = get_page(&app, &admin_cookie, "/admin/stock").await;
    assert!(page
        .body_string()
        .contains("Stock count must be a whole number of zero or more."));

    // A variant and product with no order line items can be deleted.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/variants/{cap_two_id}"),
        "_method=delete",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert!(Variant::find(db, cap_two_id).await.is_err());
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/products/{cap_product_id}"),
        "_method=delete",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert!(Product::find(db, cap_product_id).await.is_err());

    // Admin order show and state rules.
    let page = get_page(&app, &admin_cookie, "/admin/orders").await;
    assert_eq!(page.status, Status::OK);
    let body = page.body_string();
    assert!(body.contains(&completed.number));
    assert!(body.contains("grace@example.com"));
    let page = get_page(&app, &admin_cookie, &format!("/admin/orders/{order_id}")).await;
    assert_eq!(page.status, Status::OK, "{}", page.body_string());
    let body = page.body_string();
    assert!(body.contains(&completed.number));
    assert!(body.contains("Payment and delivery"));
    assert!(body.contains("card ending 4242"));

    // Completed orders cannot be canceled.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/orders/{order_id}"),
        "_method=patch&decision=cancel",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Order::find(db, order_id).await.unwrap().state, "complete");
    let page = get_page(&app, &admin_cookie, &format!("/admin/orders/{order_id}")).await;
    assert!(page.body_string().contains("cannot be canceled"));

    // An open order can be canceled, and the decision sticks.
    let tote_n = variant_id(&app, "TOTE-N").await;
    let _ = add_to_cart(&app, &customer_cookie, &customer_csrf, tote_n, 1).await;
    let open = Order::query(db)
        .where_eq("user_id", customer_id)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .unwrap();
    let open_id = open.id.unwrap();
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/orders/{open_id}"),
        "_method=patch&decision=cancel",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    assert_eq!(Order::find(db, open_id).await.unwrap().state, "canceled");
    let page = get_page(&app, &admin_cookie, &format!("/admin/orders/{open_id}")).await;
    assert!(page.body_string().contains("Canceled"));
    assert!(page.body_string().contains("cannot be canceled"));

    let page = get_page(&app, &admin_cookie, "/admin/orders").await;
    assert!(page.body_string().contains("Canceled"));
}

#[tokio::test]
async fn insufficient_stock_at_complete_keeps_order_and_payment_retry_succeeds() {
    let app = app().await;
    let db = app.database();
    let (admin_cookie, admin_csrf, _admin_id) = sign_up(
        &app,
        None,
        "ada@example.com",
        "Ada",
        "Lovelace",
        "password123",
    )
    .await;
    let (customer_cookie, customer_csrf, customer_id) = sign_up(
        &app,
        None,
        "grace@example.com",
        "Grace",
        "Hopper",
        "password123",
    )
    .await;
    let hoodie_m = variant_id(&app, "HOOD-M").await;
    let standard_id = storefront::models::ShippingMethod::query(db)
        .where_eq("code", "standard")
        .first()
        .await
        .unwrap()
        .unwrap()
        .id
        .unwrap();

    let _ = add_to_cart(&app, &customer_cookie, &customer_csrf, hoodie_m, 2).await;
    let order = Order::query(db)
        .where_eq("user_id", customer_id)
        .where_eq("state", "cart")
        .first()
        .await
        .unwrap()
        .unwrap();
    let order_id = order.id.unwrap();
    let _ = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/address",
        &address_body("grace@example.com", "Grace", "Hopper", "CA"),
    )
    .await;
    let _ = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/delivery",
        &format!("shipping_method_id={standard_id}"),
    )
    .await;
    let _ = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/payment",
        "payment[card_name]=Grace+Hopper&payment[card_number]=4242424242424242",
    )
    .await;
    let _ = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/confirm",
        "",
    )
    .await;
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "confirm");
    // HOOD-M is 4800 * 2 = 9600, CA tax 5% = 480, standard 500 -> 10580.
    assert_eq!(order.tax_total_cents, 480);
    assert_eq!(order.total_cents, 10580);
    assert_eq!(
        Payment::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );

    // Admin drops stock below the cart quantity while the order waits.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/stock/{hoodie_m}"),
        "stock_count=1",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);

    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/complete",
        "",
    )
    .await;
    assert_eq!(response.status, Status::UNPROCESSABLE_ENTITY);
    assert!(response
        .body_string()
        .contains("Only 1 left in stock for HOOD-M."));
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "confirm");
    assert_eq!(
        Payment::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(Variant::find(db, hoodie_m).await.unwrap().stock_count, 1);

    // Restocking lets the same order complete without a second payment.
    let response = submit(
        &app,
        &admin_cookie,
        &admin_csrf,
        &format!("/admin/stock/{hoodie_m}"),
        "stock_count=7",
    )
    .await;
    assert_eq!(response.status, Status::FOUND);
    let response = submit(
        &app,
        &customer_cookie,
        &customer_csrf,
        "/checkout/complete",
        "",
    )
    .await;
    assert_eq!(
        response.status,
        Status::FOUND,
        "retry complete failed: {}",
        response.body_string()
    );
    assert_eq!(
        response.location(),
        Some(format!("/orders/{order_id}").as_str())
    );
    let order = Order::find(db, order_id).await.unwrap();
    assert_eq!(order.state, "complete");
    assert_eq!(
        Payment::query(db)
            .where_eq("order_id", order_id)
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(Variant::find(db, hoodie_m).await.unwrap().stock_count, 5);
    let page = get_page(&app, &customer_cookie, "/orders").await;
    assert!(page.body_string().contains(&order.number));
    let _ = json!({"done": true});
}

#[tokio::test]
async fn seeded_fixtures_and_helpers_match_expectations() {
    let app = app().await;
    let db = app.database();
    let taxons = Taxon::query(db).order_asc("position").all().await.unwrap();
    let names: Vec<&str> = taxons.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, vec!["Clothing", "Accessories"]);
    let methods = storefront::models::ShippingMethod::query(db)
        .order_asc("cost_cents")
        .all()
        .await
        .unwrap();
    let codes: Vec<&str> = methods.iter().map(|row| row.code.as_str()).collect();
    assert_eq!(codes, vec!["standard", "express"]);
    let promo = Promotion::query(db)
        .where_eq("code", "WELCOME10")
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!((promo.kind.as_str(), promo.value), ("percent", 10));
    let tee_variants = Variant::query(db)
        .where_eq("product_id", product_id(&app, "classic-cotton-tee").await)
        .all()
        .await
        .unwrap();
    assert_eq!(tee_variants.len(), 2);
    assert_eq!(Order::count(db).await.unwrap(), 0);
    assert_eq!(OrderState::parse("confirm"), Some(OrderState::Confirm));
    assert_eq!(OrderState::Complete.as_str(), "complete");
}
