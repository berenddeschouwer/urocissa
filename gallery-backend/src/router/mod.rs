pub mod builder;
pub mod claims;
pub mod delete;
pub mod fairing;
pub mod get;
pub mod performance;
pub mod post;
pub mod put;
pub mod saved_searches;
pub mod selection;
pub use crate::public::error::{AppError, ErrorKind};
pub type AppResult<T> = Result<T, AppError>;
pub type GuardResult<T> = Result<T, AppError>;
pub type GuardError = AppError;
pub use builder::build_rocket;

use std::sync::LazyLock;
use std::path::Path;
use std::fs;

#[cfg(feature = "embed-frontend")]
use crate::public::embedded::FrontendAssets;

pub static BASE_URL: LazyLock<String> = LazyLock::new(|| {
    std::env::var("UROCISSA_BASE")
        .unwrap_or_else(|_| "/".to_string())
});

pub static INDEX_HTML: LazyLock<String> = LazyLock::new(|| {
    #[cfg(feature = "embed-frontend")]
    {
        if let Some(file) = FrontendAssets::get("index.html") {
            return std::str::from_utf8(&file.data)
                .expect("index.html is not valid UTF-8")
                .to_string()
        }
    }

    let prod_path = Path::new("index.html");
    if prod_path.exists() {
        fs::read_to_string(prod_path).expect("Unable to read index.html from current directory")
    } else {
        fs::read_to_string("../gallery-frontend/dist/index.html")
            .expect("Unable to read index.html from dev path")
    }
});
