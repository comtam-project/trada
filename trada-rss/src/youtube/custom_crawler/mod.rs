use crate::{error::ProgramError, youtube::{custom_crawler::{fetcher::fetch_channel_html, parser::get_videos_from_html}, models::video::Video}};

mod fetcher;
mod parser;

pub async fn get_video_from_channel(url: &str) -> Result<Vec<Video>, ProgramError> {
    let html = fetch_channel_html(url).await?;
    get_videos_from_html(&html, 5)
}
