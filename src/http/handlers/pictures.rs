use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::pictures;

/// Open to everyone, because pictures are for the company's public site. The file always comes from this company's
/// folder, and its name can't be guessed.
pub async fn show(Params(file): Params<String>) -> laravel::Result<FileResponse> {
    storage::response(&pictures::path(&file).await?)
}
