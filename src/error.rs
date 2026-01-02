use core::{error, fmt};

#[derive(Debug,Eq,PartialEq)]
pub struct FromPrimitiveError(String);
impl FromPrimitiveError {
    pub fn new(s:String) -> Self {
        FromPrimitiveError(s)
    }
}
impl fmt::Display for FromPrimitiveError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FromPrimitiveError(s) => write!(f,"{}",s)
        }
    }
}
impl error::Error for FromPrimitiveError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        None
    }
    fn description(&self) -> &str {
        "An error occurred during conversion from a primitive type."
    }
}
