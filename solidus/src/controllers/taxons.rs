//! Browse products by taxon.

use iron::prelude::*;
use serde_json::json;

use crate::auth;
use crate::controllers::products::{assign_listing, page_param, public_products};
use crate::models::{ProductTaxon, Taxon};

pub struct TaxonsController {
    ctx: Context,
}

#[async_trait]
impl Controller for TaxonsController {
    iron::controller_context!();

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn show(&mut self) -> Result<Response> {
        let _ = auth::load_user(&mut self.ctx).await?;
        let db = self.ctx.db().clone();
        let id = self.ctx.id()?;
        let taxon = Taxon::find(&db, id).await?;
        let links: Vec<ProductTaxon> = ProductTaxon::query(&db)
            .where_eq("taxon_id", id)
            .all()
            .await?;
        let allowed: std::collections::HashSet<i64> =
            links.iter().map(|link| link.product_id).collect();
        let products: Vec<_> = public_products(&db)
            .await?
            .into_iter()
            .filter(|product| allowed.contains(&product.id.unwrap_or_default()))
            .collect();
        let page = page_param(&self.ctx.params);
        let heading = taxon.name.clone();
        let lede = format!("Products in {}.", taxon.name);
        assign_listing(
            &mut self.ctx,
            &heading,
            &lede,
            &products,
            page,
            &format!("/taxons/{id}"),
            &[],
        )
        .await?;
        self.ctx.assign("query", json!(""));
        self.ctx
            .assign("taxon", json!({"id": id, "name": taxon.name}));
        self.ctx.assign("show_clear_search", json!(false));
        self.ctx.render_template("products/index")
    }
}
