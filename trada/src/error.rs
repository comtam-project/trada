#[derive(Debug)]
pub enum ProgramErrorKind {
    InitConfig,
    InitDatabase,
    Server,
}

#[derive(Debug)]
pub struct ProgramError {
    pub kind: ProgramErrorKind,
    pub msg: String,
    pub msg_from_err: String,
}

impl ProgramError {
    pub fn new(kind: ProgramErrorKind, msg: String, msg_from_err: String) -> Self {
        Self {
            kind,
            msg,
            msg_from_err,
        }
    }

    pub fn new_with_msg(kind: ProgramErrorKind, msg: String) -> Self {
        Self {
            kind,
            msg,
            msg_from_err: String::new(),
        }
    }
}

impl From<std::io::Error> for ProgramError {
    fn from(e: std::io::Error) -> Self {
        Self {
            kind: ProgramErrorKind::Server,
            msg: String::new(),
            msg_from_err: e.to_string(),
        }
    }
}

#[derive(Debug)]
pub enum AppErrorKind {
}


#[derive(Debug)]
pub struct AppError {
    msg: String,
}
