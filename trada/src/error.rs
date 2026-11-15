
#[derive(Debug)]
pub enum ProgramErrorKind {
    ErrorInitConfig
}


#[derive(Debug)]
pub struct ProgramError {
    pub kind: ProgramErrorKind,
    pub msg: String
}


#[derive(Debug)]
pub struct AppError {
    msg: String
}
