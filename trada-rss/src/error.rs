
#[derive(Debug, Clone)]
pub enum ProgramErrorKind {
    Fetching,
    YoutubeCustomCrawlerParsing,
    NotKnown
}

#[derive(Debug, Clone)]
pub struct ProgramError {
    kind: ProgramErrorKind,
    msg: String,
    msg_from_err: String
}

impl ProgramError {
    pub fn new(kind: ProgramErrorKind, msg: String, msg_from_err: String) -> Self {
        Self { kind, msg, msg_from_err }
    }
}
