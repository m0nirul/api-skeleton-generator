use std::error::Error;
use std::fmt;

use crate::templates::TemplateEngine;

#[derive(Debug)]
pub struct ApiError {
    details: String,
}

impl ApiError {
    pub fn new(msg: &str) -> ApiError {
        ApiError {
            details: msg.to_string(),
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.details)
    }
}

impl Error for ApiError {}

pub struct Api {
    template_engine: TemplateEngine,
}

impl Api {
    pub fn new(template_engine: TemplateEngine) -> Self {
        Api {
            template_engine,
        }
    }

    pub fn generate(&self, template_name: &str) -> Result<String, Box<dyn Error>> {
        match self.template_engine.render(template_name) {
            Ok(content) => Ok(content),
            Err(e) => Err(Box::new(ApiError::new(&format!("Failed to generate API: {}", e)))),
        }
    }
}
