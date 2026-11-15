use crate::{error::ProgramError, youtube::custom_crawler::get_video_from_channel};

mod youtube;
mod error;


#[tokio::main]
async fn main() -> Result<(), ProgramError>{
    let videos = get_video_from_channel("https://www.youtube.com/@quangminhoncloud5738").await?;

    for video in videos {
        println!("{:#?}", video);
    }

    Ok(())
}
