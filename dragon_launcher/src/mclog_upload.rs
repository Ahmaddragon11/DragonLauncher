use ql_core::{
    CLIENT, Instance, InstanceConfigJson, IntoJsonError, IntoStringError, Loader,
    json::VersionDetails, request::check_for_success,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct MclogsResponse {
    success: bool,
    // pub id: Option<String>,
    url: Option<String>,
    // pub raw: Option<String>,
    error: Option<String>,
}

/// Uploads log content to <https://mclo.gs> and returns the URL if successful
pub async fn upload_log(content: String, instance: Instance) -> Result<String, String> {
    #[derive(serde::Serialize)]
    struct Metadata {
        key: &'static str,
        value: String,
        label: &'static str,
    }

    if content.trim().is_empty() {
        return Err("Cannot upload empty log".to_owned());
    }

    let (details, config) = tokio::try_join!(
        VersionDetails::load(&instance),
        InstanceConfigJson::read(&instance)
    )
    .strerr()?;

    let mut metadata = vec![Metadata {
        key: "version",
        value: details.id,
        label: "Minecraft version",
    }];

    if config.mod_type != Loader::Vanilla {
        metadata.push(Metadata {
            key: "loader",
            value: config.mod_type.to_string(),
            label: "Mod Loader",
        });
    }

    // Bound the upload so a hung connection cannot spin the
    // "uploading" UI forever; surface a clear error instead.
    const UPLOAD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
    let upload = async move {
        let response = CLIENT
            .post("https://api.mclo.gs/1/log")
            .json(&serde_json::json!({
                "content": content,
                "source": "github.com/Ahmaddragon11/DragonLauncher",
                "metadata": metadata,
            }))
            .send()
            .await
            .strerr()?;

        check_for_success(&response).strerr()?;
        response.text().await.strerr()
    };
    let response_text = tokio::time::timeout(UPLOAD_TIMEOUT, upload)
        .await
        .map_err(|_| {
            "Timed out uploading log to mclo.gs after 30 seconds. \
             Check your internet connection and try again."
                .to_owned()
        })??;

    let mclog_response: MclogsResponse = serde_json::from_str(&response_text)
        .json(response_text)
        .strerr()?;

    if mclog_response.success {
        match mclog_response.url {
            Some(url) if !url.trim().is_empty() => Ok(url),
            _ => Err("mclo.gs reported success but returned no URL".to_string()),
        }
    } else {
        Err(match mclog_response.error {
            Some(error) if !error.trim().is_empty() => error,
            _ => "mclo.gs rejected the upload (no further details given)".to_string(),
        })
    }
}
