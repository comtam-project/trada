use reqwest::Client;

use crate::error::{ProgramError, ProgramErrorKind};


pub async fn fetch_channel_html(channel_url: &str) -> Result<String, ProgramError> {

    let client = Client::builder()
        .user_agent(
        "Mozilla/5.0 (X11; Linux x86_64; rv:120.0) \
             Gecko/20100101 Firefox/120.0",
        )
        .http1_only()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| ProgramError::new(ProgramErrorKind::Fetching, "Can't initalize client".to_string(), e.to_string()))?;


    // let response = client.get(channel_url)
    //     .send()
    //     .await
    //     .map_err(|e| ProgramError::new(ProgramErrorKind::Fetching, "Error in get html from channel url (phase 1)".to_string(), e.to_string()))?
    //     .error_for_status()
    //     .map_err(|e| ProgramError::new(ProgramErrorKind::Fetching, "Error in get html from channel url (phase 2)".to_string(), e.to_string()))?;
    //
    //

    let response = client.get(channel_url)
        .send()
        .await
        .map_err(|e| {
            let mut causes = Vec::new();

            let mut source = std::error::Error::source(&e);

            while let Some(err) = source {
                causes.push(err.to_string());
                source = err.source();
            }

            ProgramError::new(
                ProgramErrorKind::Fetching,
                "Failed to send HTTP request".to_string(),
                format!(
                    "Error: {e}\nDebug: {e:#?}\nCauses: {causes:#?}\n\
                     Is timeout: {}\nIs connect: {}\nIs request: {}",
                    e.is_timeout(),
                    e.is_connect(),
                    e.is_request(),
                ),
            )
        })?
        .error_for_status()
        .map_err(|e| ProgramError::new(ProgramErrorKind::Fetching, "Error in get html from channel url (phase 2)".to_string(), e.to_string()))?;

    let text = response.text()
        .await
        .map_err(|e| ProgramError::new(ProgramErrorKind::Fetching, "Error in parse response to text".to_string(), e.to_string()))?;

    Ok(text)
}
