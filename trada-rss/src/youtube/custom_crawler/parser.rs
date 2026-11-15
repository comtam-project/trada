use scraper::{Html, Selector};
use serde_json::Value;

use crate::{error::{ProgramError, ProgramErrorKind}, youtube::models::video::Video};

pub fn get_videos_from_html(html: &str, max_item: usize) -> Result<Vec<Video>, ProgramError> {
    let data_value = extract_javascript_object(html)?;

    let mut lockup_view_model = Vec::new();

    collect_lockup_view_model(&data_value, &mut lockup_view_model, max_item);


    let videos: Vec<Video> = lockup_view_model
        .into_iter()
        .filter_map(parse_video)
        .collect();


    Ok(videos)
}

fn parse_video(model: &Value) -> Option<Video> {

    let id = model
        .get("contentId")?
        .as_str()?
        .to_string();

    let title = model
        .pointer("/metadata/lockupMetadataViewModel/title/content")?
        .as_str()?
        .to_string();

    let thumbnail = model
        .pointer("/contentImage/thumbnailViewModel/image/sources")?
        .as_array()?
        .iter()
        .filter_map(|source| {
            let width = source.get("width")?.as_u64()?;
            let url = source.get("url")?.as_str()?;

            Some((width, url))
        })
        .max_by_key(|(w, _)| *w)?
        .1
        .to_string();

   let published_text = model
       .pointer("/metadata/lockupMetadataViewModel/metadata/contentMetadataViewModel/metadataRows")?
       .as_array()?
       .iter()
       .flat_map(|row| {
           row.get("metadataParts")
               .and_then(Value::as_array)
               .into_iter()
               .flatten()
       })
       .filter_map(|part| {
           part.pointer("/text/content")
               .and_then(Value::as_str)
       })
       .collect::<Vec<_>>()
       .join(", ")
       .replace('\u{a0}', " ");

    Some(Video {
        id,
        title,
        thumbnail,
        published_text
    })
}

fn collect_lockup_view_model<'a>(value: &'a Value, result: &mut Vec<&'a Value>, max_item: usize) {
    match value {
        Value::Object(map) => {
            if let Some(val) = map.get("lockupViewModel") {
                if result.len() < max_item {
                    result.push(val);
                } else {
                    return;
                }
            }
            for child in map.values() {
                collect_lockup_view_model(child, result, max_item);
            }
        }
        Value::Array(vec) => {
            for item in vec {
                collect_lockup_view_model(item, result, max_item);
            }
        }
        _ => {}
    }
}

fn extract_javascript_object(html: &str) -> Result<Value, ProgramError> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("script").map_err(|e| {
        ProgramError::new(
            ProgramErrorKind::YoutubeCustomCrawlerParsing,
            "".to_string(),
            e.to_string(),
        )
    })?;

    for script in document.select(&selector) {
        let content = script.text().collect::<String>();

        let Some(start) = content.find("var ytInitialData =") else {
            continue;
        };

        let content = &content[start..];

        let json_start = content.find("{").ok_or_else(|| {
            ProgramError::new(
                ProgramErrorKind::YoutubeCustomCrawlerParsing,
                "JSON object not found".to_string(),
                "".to_string(),
            )
        })?;

        let json = extract_json_object(&content[json_start..])?;

        let value = serde_json::from_str(json).map_err(|e| {
            ProgramError::new(
                ProgramErrorKind::YoutubeCustomCrawlerParsing,
                "serde_json can't parse json".to_string(),
                e.to_string(),
            )
        })?;

        return Ok(value);
    }

    Err(ProgramError::new(
        ProgramErrorKind::YoutubeCustomCrawlerParsing,
        "ytInitialData not found".to_string(),
        "".to_string(),
    ))
}

fn extract_json_object(input: &str) -> Result<&str, ProgramError> {
    let bytes = input.as_bytes();

    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;

    for (i, &byte) in bytes.iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false
            } else if byte == b'\\' {
                escaped = true
            } else if byte == b'"' {
                in_string = false
            }

            continue;
        }

        match byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(&input[..=i]);
                }
            }
            _ => {}
        }
    }

    Err(ProgramError::new(
        ProgramErrorKind::YoutubeCustomCrawlerParsing,
        "Can't parse the JSON of ytInitialData".to_string(),
        "".to_string(),
    ))
}
