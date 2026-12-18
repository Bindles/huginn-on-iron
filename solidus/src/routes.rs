//! Routes for the Solidus storefront port.
//!
//! Mutations are explicit POST routes; HTML forms use `_method` for update and
//! delete. The storefront has no session-only `:id` resource shortcuts.

use iron::prelude::*;

use crate::controllers::admin::{
    AdminOrdersController, AdminProductsController, AdminStockController, AdminVariantsController,
};
use crate::controllers::cart::CartController;
use crate::controllers::checkout::CheckoutController;
use crate::controllers::orders::OrdersController;
use crate::controllers::products::ProductsController;
use crate::controllers::sessions::SessionsController;
use crate::controllers::taxons::TaxonsController;
use crate::controllers::users::UsersController;

pub fn draw(app: &mut Application) {
    app.routes().root::<ProductsController>("index");

    app.routes().get::<ProductsController>("/products", "index");
    app.routes()
        .get::<ProductsController>("/products/search", "search");
    app.routes()
        .get::<ProductsController>("/products/:id", "show");
    app.routes().get::<TaxonsController>("/taxons/:id", "show");

    app.routes().get::<CartController>("/cart", "show");
    app.routes().post::<CartController>("/cart/add", "add");
    app.routes()
        .post::<CartController>("/cart/items/:id", "update_item");
    app.routes()
        .post::<CartController>("/cart/items/:id/remove", "remove_item");
    app.routes()
        .post::<CartController>("/cart/promo", "apply_promotion");
    app.routes()
        .post::<CartController>("/cart/promo_remove", "remove_promotion");

    app.routes().get::<CheckoutController>("/checkout", "show");
    app.routes()
        .post::<CheckoutController>("/checkout/address", "address");
    app.routes()
        .post::<CheckoutController>("/checkout/delivery", "delivery");
    app.routes()
        .post::<CheckoutController>("/checkout/payment", "payment");
    app.routes()
        .post::<CheckoutController>("/checkout/confirm", "confirm");
    app.routes()
        .post::<CheckoutController>("/checkout/complete", "complete");

    app.routes().get::<OrdersController>("/orders", "index");
    app.routes().get::<OrdersController>("/orders/:id", "show");

    app.routes().get::<UsersController>("/signup", "new");
    app.routes().post::<UsersController>("/signup", "create");
    app.routes()
        .resources_only::<SessionsController>("sessions", &["new", "create"]);
    app.routes()
        .post::<SessionsController>("/sessions/sign_out", "destroy");

    app.routes().namespace("admin", |admin| {
        admin.resources::<AdminProductsController>("products");
        admin.resources_only::<AdminVariantsController>(
            "variants",
            &["new", "create", "edit", "update", "destroy"],
        );
        admin.resources_only::<AdminOrdersController>("orders", &["index", "show", "update"]);
        admin.get::<AdminStockController>("/stock", "index");
        admin.post::<AdminStockController>("/stock/:id", "update");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutations_use_post_and_storefront_paths_are_mounted() {
        let mut app = Application::new("storefront");
        draw(&mut app);
        let table = app.route_table();
        let listing = table.listing();
        for (method, path) in [
            ("GET", "/products"),
            ("GET", "/products/search"),
            ("GET", "/products/:id"),
            ("GET", "/taxons/:id"),
            ("GET", "/cart"),
            ("POST", "/cart/add"),
            ("POST", "/cart/items/:id"),
            ("POST", "/cart/items/:id/remove"),
            ("POST", "/cart/promo"),
            ("POST", "/cart/promo_remove"),
            ("GET", "/checkout"),
            ("POST", "/checkout/address"),
            ("POST", "/checkout/delivery"),
            ("POST", "/checkout/payment"),
            ("POST", "/checkout/confirm"),
            ("POST", "/checkout/complete"),
            ("GET", "/orders"),
            ("GET", "/orders/:id"),
            ("GET", "/signup"),
            ("POST", "/signup"),
            ("POST", "/sessions/sign_out"),
            ("GET", "/admin/products"),
            ("POST", "/admin/products"),
            ("GET", "/admin/orders"),
            ("GET", "/admin/stock"),
            ("POST", "/admin/stock/:id"),
        ] {
            assert!(
                listing
                    .iter()
                    .any(|(_, listed_method, listed_path)| listed_method == method
                        && listed_path == path),
                "missing {method} {path}"
            );
        }
    }
}
