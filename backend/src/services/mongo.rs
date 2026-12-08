use mongodb::Client;
use tokio::sync::OnceCell;

static CLIENT: OnceCell<Client> = OnceCell::const_new();

pub async fn client() -> laravel::Result<&'static Client> {
    CLIENT
        .get_or_try_init(|| async {
            let uri = std::env::var("MONGODB_URI").map_err(|_| laravel::Error::msg("MONGODB_URI is not configured"))?;
            Client::with_uri_str(uri)
                .await
                .map_err(|error| laravel::Error::msg(error.to_string()))
        })
        .await
}

pub async fn database() -> laravel::Result<mongodb::Database> {
    let name = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "impaexplore".to_owned());
    Ok(client().await?.database(&name))
}
