use rocket::fairing::{Fairing, Info, Kind};
use rocket::http::ContentType;
use rocket::{Request, Response};
use std::io::Cursor;

pub struct BaseUrl {
    base_url: String,
}

impl BaseUrl {
    pub fn new(base: &str) -> Self {
        Self { base_url: base.to_string().clone() }
    }
}

#[rocket::async_trait]
impl Fairing for BaseUrl {
    fn info(&self) -> Info {
        Info {
            name: "Text Search & Replace Fairing",
            kind: Kind::Response,
        }
    }

    async fn on_response<'r>(&self, req: &'r Request<'_>, res: &mut Response<'r>) {
        let is_target_type = matches!(
            res.content_type(),
            Some(ct) if ct == ContentType::CSS
                || ct == ContentType::HTML
                || ct == ContentType::JavaScript
                || ct == ContentType::Plain
        );

        let is_double_type = matches!(
            res.content_type(),
            Some(ct) if ct == ContentType::CSS
                || ct == ContentType::HTML
                || ct == ContentType::Plain
        );

        let is_register = matches!(
            req.uri().path().segments().last(),
            Some(thing) if thing == "registerSW.js"
        );

        if is_target_type || is_register {
            if let Ok(body_str) = res.body_mut().to_string().await {
                let mut updated = body_str
                    .replace("/__BASE_URL__", &self.base_url);
                if is_double_type {
                    updated = updated.replace("//", "/");
                }
                res.set_sized_body(updated.len(), Cursor::new(updated));
            }
        }
    }
}
