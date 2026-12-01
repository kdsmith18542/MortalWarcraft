use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

use crate::profile::Profile;

#[derive(Clone, Deserialize)]
pub struct ShopItem {
    pub sku: String,
    pub name: String,
    pub description: String,
    pub price: i64,
    pub kind: String,
}

#[derive(Clone)]
pub struct ShopView {
    pub balance: i64,
    pub items: Vec<ShopItem>,
    pub owned: Vec<String>,
}

#[derive(Deserialize)]
struct Catalog {
    items: Vec<ShopItem>,
}

#[derive(Deserialize)]
struct Wallet {
    balance: i64,
    owned: Vec<String>,
}

#[derive(Deserialize)]
pub struct BuyAck {
    pub balance: i64,
    pub name: String,
    pub price: i64,
}

#[derive(Deserialize)]
struct ErrBody {
    error: String,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build()
}

fn api(api_base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        api_base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

fn failure(error: ureq::Error, context: &str) -> anyhow::Error {
    match error {
        ureq::Error::Status(_, response) => match response.into_json::<ErrBody>() {
            Ok(body) => anyhow::anyhow!("{}: {}", context, body.error),
            Err(_) => anyhow::anyhow!("{}: request failed", context),
        },
        other => anyhow::Error::new(other).context(context.to_string()),
    }
}

pub fn load(api_base: &str, profile: &Profile) -> Result<ShopView> {
    let catalog: Catalog = agent()
        .get(&api(api_base, "/v1/shop"))
        .call()
        .map_err(|e| failure(e, "shop catalog"))?
        .into_json()
        .context("parse shop catalog")?;
    let wallet: Wallet = agent()
        .get(&api(
            api_base,
            &format!("/v1/profile/{}/wallet", profile.id),
        ))
        .set("Authorization", &format!("Bearer {}", profile.token))
        .call()
        .map_err(|e| failure(e, "wallet"))?
        .into_json()
        .context("parse wallet")?;
    Ok(ShopView {
        balance: wallet.balance,
        items: catalog.items,
        owned: wallet.owned,
    })
}

pub fn buy(api_base: &str, profile: &Profile, sku: &str) -> Result<BuyAck> {
    if sku.trim().is_empty() {
        bail!("missing item sku");
    }
    let ack: BuyAck = agent()
        .post(&api(
            api_base,
            &format!("/v1/profile/{}/shop/buy", profile.id),
        ))
        .set("Authorization", &format!("Bearer {}", profile.token))
        .send_json(serde_json::json!({ "sku": sku }))
        .map_err(|e| failure(e, "purchase"))?
        .into_json()
        .context("parse purchase")?;
    Ok(ack)
}
