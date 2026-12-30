//! Epic's store. The games given away come from a public feed. Epic closes the
//! rest of the catalogue to programs, so it is shown on Epic's own website.

use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::Url;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

use crate::error::{Error, Result};

const GIVEAWAYS_URL: &str =
    "https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions";
const WEBSITE: &str = "https://store.epicgames.com/";
const LOCALE: &str = "ru";

/// A page of the website.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StorePage {
    Home,
    Sale,
    New,
    FreeToPlay,
    Giveaways,
    Search {
        text: String,
    },
    /// From [`Giveaway::path`].
    Product {
        path: String,
    },
}

/// A game that is normally paid.
#[derive(Debug, PartialEq, Serialize)]
pub struct Giveaway {
    pub id: String,
    pub title: String,
    pub cover: Option<String>,
    /// Of its page on the website. Unknown while the game is a secret.
    pub path: Option<String>,
    /// ISO 8601.
    pub start: String,
    pub end: String,
}

#[derive(Debug, Serialize)]
pub struct StoreHighlights {
    pub current: Vec<Giveaway>,
    pub upcoming: Vec<Giveaway>,
}

impl StorePage {
    pub fn url(&self) -> Result<Url> {
        let (path, query): (&str, &[(&str, &str)]) = match self {
            Self::Home => ("", &[]),
            Self::Giveaways => ("free-games", &[]),
            Self::Sale => ("sales-and-specials", &[]),
            Self::New => (
                "browse",
                &[
                    ("sortBy", "releaseDate"),
                    ("sortDir", "DESC"),
                    ("category", "Game"),
                ],
            ),
            Self::FreeToPlay => ("collection/top-free-to-play", &[]),
            Self::Search { text } => ("browse", &[("q", text.trim())]),
            Self::Product { path } => {
                let is_safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/');
                if !path.chars().all(is_safe) {
                    return Err(Error::NotSupported("Некорректный адрес игры".to_owned()));
                }
                (path, &[])
            }
        };
        let mut url: Url = WEBSITE.parse().expect("the address of the store is valid");
        url.set_path(&format!("{}{path}", url.path()));
        url.query_pairs_mut()
            .append_pair("lang", LOCALE)
            .extend_pairs(query);
        Ok(url)
    }
}

pub async fn highlights(country: &str) -> Result<StoreHighlights> {
    let load = async {
        Client::builder()
            .user_agent("game-launcher/1.0")
            .timeout(Duration::from_secs(20))
            .build()?
            .get(GIVEAWAYS_URL)
            .query(&[
                ("locale", LOCALE),
                ("country", country),
                ("allowCountries", country),
            ])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    };
    // The address would only make the message harder to read.
    let answer: Answer = load.await.map_err(reqwest::Error::without_url)?;
    Ok(giveaways(answer.data.catalog.search_store.elements, &now()))
}

fn now() -> String {
    OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .ok()
        .and_then(|time| time.format(&Rfc3339).ok())
        .unwrap_or_default()
}

#[derive(Deserialize)]
struct Answer {
    data: Data,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Data {
    catalog: SearchStore,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchStore {
    search_store: Found,
}

#[derive(Deserialize)]
struct Found {
    elements: Vec<Offer>,
}

/// Epic leaves out or sets to null nearly anything here.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Offer {
    id: String,
    title: String,
    product_slug: Option<String>,
    categories: Option<Vec<Category>>,
    key_images: Option<Vec<KeyImage>>,
    offer_mappings: Option<Vec<Mapping>>,
    catalog_ns: Option<CatalogNs>,
    promotions: Option<Promotions>,
}

#[derive(Deserialize)]
struct Category {
    path: String,
}

#[derive(Deserialize)]
struct KeyImage {
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mapping {
    page_slug: String,
}

#[derive(Deserialize)]
struct CatalogNs {
    mappings: Option<Vec<Mapping>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Promotions {
    #[serde(default)]
    promotional_offers: Vec<PromotionGroup>,
    #[serde(default)]
    upcoming_promotional_offers: Vec<PromotionGroup>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PromotionGroup {
    promotional_offers: Vec<Promotion>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Promotion {
    start_date: Option<String>,
    end_date: Option<String>,
    discount_setting: DiscountSetting,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiscountSetting {
    /// What is left to pay, so 0 means free.
    discount_percentage: u32,
}

impl Offer {
    fn into_giveaway(self, start: String, end: String) -> Giveaway {
        let categories = self.categories.unwrap_or_default();
        let is_bundle = categories
            .iter()
            .any(|category| category.path.starts_with("bundles"));
        let images = self.key_images.unwrap_or_default();
        let cover = ["OfferImageTall", "DieselStoreFrontTall", "Thumbnail"]
            .iter()
            .find_map(|kind| images.iter().find(|image| image.kind == *kind))
            .and_then(image_url);
        let slug = self
            .offer_mappings
            .into_iter()
            .flatten()
            .chain(
                self.catalog_ns
                    .and_then(|ns| ns.mappings)
                    .into_iter()
                    .flatten(),
            )
            .map(|mapping| mapping.page_slug)
            .chain(self.product_slug)
            .map(|slug| slug.trim_end_matches("/home").to_owned())
            .find(|slug| !slug.is_empty() && slug != "[]");
        Giveaway {
            path: slug.map(|slug| format!("{}/{slug}", if is_bundle { "bundles" } else { "p" })),
            cover,
            id: self.id,
            title: self.title,
            start,
            end,
        }
    }
}

/// Without the query, as the interface asks for the size it needs.
fn image_url(image: &KeyImage) -> Option<String> {
    let url = image.url.split('?').next()?;
    url.starts_with("https://").then(|| url.to_owned())
}

/// Dates are compared as text, which works because all are in UTC and in the
/// same format.
fn giveaways(offers: Vec<Offer>, now: &str) -> StoreHighlights {
    let mut result = StoreHighlights {
        current: Vec::new(),
        upcoming: Vec::new(),
    };
    for mut offer in offers {
        let Some(promotions) = offer.promotions.take() else {
            continue;
        };
        let free = promotions
            .promotional_offers
            .into_iter()
            .chain(promotions.upcoming_promotional_offers)
            .flat_map(|group| group.promotional_offers)
            .filter(|promotion| promotion.discount_setting.discount_percentage == 0)
            .filter_map(|promotion| promotion.start_date.zip(promotion.end_date))
            .filter(|(_, end)| end.as_str() > now)
            .min();
        if let Some((start, end)) = free {
            let list = if start.as_str() <= now {
                &mut result.current
            } else {
                &mut result.upcoming
            };
            list.push(offer.into_giveaway(start, end));
        }
    }
    result.current.sort_by(|a, b| a.end.cmp(&b.end));
    result.upcoming.sort_by(|a, b| a.start.cmp(&b.start));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offers(json: &str) -> Vec<Offer> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn reads_an_offer() {
        let mut items = offers(
            r#"[
            {"id":"1","namespace":"firs","title":"Fir","description":"Fir","productSlug":"fir/home","seller":{"name":"Studio"},
             "categories":[{"path":"games"}],
             "keyImages":[{"type":"heroCarouselVideo","url":"com.epicgames.video://x"},
                {"type":"OfferImageTall","url":"https://cdn/tall.jpg?w=1"},{"type":"featuredMedia","url":"https://cdn/1.jpg"}]},
            {"id":"2","namespace":"oaks","title":"Oak","categories":[{"path":"bundles/games"}],
             "offerMappings":[],"catalogNs":{"mappings":[{"pageSlug":"oak-1"}]}}]"#,
        )
        .into_iter()
        .map(|offer| offer.into_giveaway(String::new(), String::new()));

        let fir = items.next().unwrap();
        assert_eq!(fir.path.as_deref(), Some("p/fir"));
        assert_eq!(fir.cover.as_deref(), Some("https://cdn/tall.jpg"));
        let oak = items.next().unwrap();
        assert_eq!(oak.path.as_deref(), Some("bundles/oak-1"));
    }

    #[test]
    fn finds_giveaways_among_other_promotions() {
        let offer = |id: &str, current: bool, left: u32, start: &str, end: &str| {
            let group = format!(
                r#"[{{"promotionalOffers":[{{"startDate":"{start}","endDate":"{end}","discountSetting":{{"discountPercentage":{left}}}}}]}}]"#
            );
            let (now, next) = if current {
                (group.as_str(), "[]")
            } else {
                ("[]", group.as_str())
            };
            format!(
                r#"{{"id":"{id}","namespace":"n","title":"{id}","promotions":{{"promotionalOffers":{now},"upcomingPromotionalOffers":{next}}}}}"#
            )
        };
        let json = [
            offer(
                "now",
                true,
                0,
                "2026-01-01T16:00:00.000Z",
                "2026-01-08T16:00:00.000Z",
            ),
            offer(
                "next",
                false,
                0,
                "2026-01-08T16:00:00.000Z",
                "2026-01-15T16:00:00.000Z",
            ),
            offer(
                "sale",
                true,
                30,
                "2026-01-01T16:00:00.000Z",
                "2026-01-08T16:00:00.000Z",
            ),
            offer(
                "over",
                true,
                0,
                "2025-01-01T16:00:00.000Z",
                "2025-01-08T16:00:00.000Z",
            ),
            r#"{"id":"plain","namespace":"n","title":"plain","promotions":null}"#.to_owned(),
        ];
        let found = giveaways(
            offers(&format!("[{}]", json.join(","))),
            "2026-01-05T00:00:00Z",
        );
        let ids = |list: &[Giveaway]| -> Vec<String> {
            list.iter().map(|giveaway| giveaway.id.clone()).collect()
        };
        assert_eq!(ids(&found.current), ["now"]);
        assert_eq!(ids(&found.upcoming), ["next"]);
    }

    #[test]
    fn builds_addresses_of_the_store_only() {
        let url = |page: StorePage| page.url().map(String::from);
        let product = |path: &str| url(StorePage::Product { path: path.into() });
        assert_eq!(
            product("p/fir-1").unwrap(),
            "https://store.epicgames.com/p/fir-1?lang=ru"
        );
        assert!(product("p/x?redirect=https://example.com").is_err());
        assert!(url(StorePage::Home).unwrap().starts_with(WEBSITE));
        let text = " fir & oak ".into();
        assert_eq!(
            url(StorePage::Search { text }).unwrap(),
            "https://store.epicgames.com/browse?lang=ru&q=fir+%26+oak"
        );
    }

    /// Asks Epic: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs the internet"]
    fn the_real_store_answers() {
        let highlights = tauri::async_runtime::block_on(highlights("US")).unwrap();
        println!("{highlights:?}");
        assert!(!highlights.current.is_empty());
    }
}
